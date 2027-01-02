#![allow(unsafe_code)]

use crate::desk::{Desk, Screen};
use crate::menu::{Item, Order};
use crate::news::Question;
use crate::stage::{Failure, Frame, Patch, Stage, bgra};
use block2::RcBlock;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyObject, NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::*;
use objc2_core_foundation::{CFDictionary, CFNumber, CFRetained};
use objc2_core_graphics::{
    CGDisplayScreenSize, CGWindowListCopyWindowInfo, CGWindowListOption, kCGColorSpaceSRGB,
};
use objc2_foundation::*;
use objc2_io_surface::*;
use objc2_quartz_core::{CALayer, CATransaction};
use pitterpat_core::raster::Canvas;
use std::cell::{Cell, RefCell};
use std::ptr::NonNull;
use std::rc::Rc;
use std::time::{Duration, Instant};

pub fn prepare_console() {}

pub fn browse(page: &str) -> std::io::Result<()> {
    crate::news::finish(crate::news::quiet("open").arg(page))
}

pub fn ask(question: &Question) -> Option<bool> {
    let script = format!(
        "display dialog \"{}\" with title \"Pitterpat\" buttons {{\"{}\", \"{}\"}} default button 2",
        question.text, question.no, question.yes
    );
    let answer = std::process::Command::new("osascript").args(["-e", &script]).output().ok()?;
    let answer = String::from_utf8_lossy(&answer.stdout).into_owned();
    let chose = |button: &str| answer.trim().ends_with(&format!("button returned:{button}"));
    (chose(question.yes) || chose(question.no)).then(|| chose(question.yes))
}

pub fn tell(text: &str) {
    const SHOW: &str =
        "display dialog (item 1 of argv) with title \"Pitterpat\" buttons {\"OK\"} default button 1";
    let words = ["-e", "on run argv", "-e", SHOW, "-e", "end run", text];
    if let Err(e) = std::process::Command::new("osascript").args(words).output() {
        eprintln!("pitterpat: could not show a message: {e}");
    }
}

pub fn open() -> Result<Box<dyn Stage>, Failure> {
    let main = MainThreadMarker::new().ok_or("the pet must start on the main thread")?;
    Ok(Box::new(Mac::open(main)))
}

#[derive(Default)]
struct Choices {
    offered: RefCell<Vec<Order>>,
    picked: RefCell<Vec<Order>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PitterpatPicker"]
    #[ivars = Choices]
    struct Picker;

    unsafe impl NSObjectProtocol for Picker {}

    impl Picker {
        #[unsafe(method(pick:))]
        fn pick(&self, item: &NSMenuItem) {
            let order = self.ivars().offered.borrow().get(item.tag() as usize).copied();
            self.ivars().picked.borrow_mut().extend(order);
        }
    }
);

impl Picker {
    fn new(main: MainThreadMarker) -> Retained<Picker> {
        let this = Picker::alloc(main).set_ivars(Choices::default());
        unsafe { msg_send![super(this), init] }
    }
}

pub struct Mac {
    main: MainThreadMarker,
    app: Retained<NSApplication>,
    window: Retained<NSWindow>,
    lookouts: Vec<Retained<NSWindow>>,
    layer: Retained<CALayer>,
    pad: Pad,
    status: Retained<NSStatusItem>,
    picker: Retained<Picker>,
    sound: Option<Retained<NSSound>>,
    _awake: Retained<ProtocolObject<dyn NSObjectProtocol>>,
    top: f64,
    shown: bool,
    held: bool,
    pressed: bool,
    wheel: Option<Retained<AnyObject>>,
    scroll: Rc<Cell<f32>>,
}

impl Mac {
    fn open(main: MainThreadMarker) -> Mac {
        autoreleasepool(|_| {
            let app = NSApplication::sharedApplication(main);
            app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
            app.finishLaunching();
            let area = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
            let window = glass(main, area, NSWindowCollectionBehavior::FullScreenAuxiliary);
            let layer = CALayer::layer();
            let view = NSView::initWithFrame(NSView::alloc(main), area);
            view.setLayer(Some(&layer));
            view.setWantsLayer(true);
            window.setContentView(Some(&view));
            let status = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
            let awake = NSProcessInfo::processInfo().beginActivityWithOptions_reason(
                NSActivityOptions::UserInitiatedAllowingIdleSystemSleep,
                &NSString::from_str("the pet is walking"),
            );
            Mac {
                main,
                app,
                window,
                lookouts: Vec::new(),
                layer,
                pad: Pad::default(),
                status,
                picker: Picker::new(main),
                sound: None,
                _awake: awake,
                top: 0.0,
                shown: false,
                held: false,
                pressed: false,
                wheel: None,
                scroll: Rc::default(),
            }
        })
    }

    fn listen_to_wheel(&mut self, on: bool) {
        if let Some(old) = self.wheel.take() {
            unsafe { NSEvent::removeMonitor(&old) };
        }
        self.scroll.set(0.0);
        if on {
            let scroll = self.scroll.clone();
            let turned = RcBlock::new(move |event: NonNull<NSEvent>| {
                let event = unsafe { event.as_ref() };
                let turn = notches(event.scrollingDeltaY(), event.hasPreciseScrollingDeltas());
                scroll.set(scroll.get() + turn);
            });
            self.wheel =
                NSEvent::addGlobalMonitorForEventsMatchingMask_handler(NSEventMask::ScrollWheel, &turned);
        }
    }

    fn menu(&self, items: &[Item], offered: &mut Vec<Order>) -> Retained<NSMenu> {
        let menu = NSMenu::new(self.main);
        menu.setAutoenablesItems(false);
        for item in items {
            let (name, ticked, order) = match item {
                Item::Line => {
                    menu.addItem(&NSMenuItem::separatorItem(self.main));
                    continue;
                }
                Item::Group(name, inside) => {
                    let entry = NSMenuItem::new(self.main);
                    entry.setTitle(&NSString::from_str(name));
                    entry.setSubmenu(Some(&self.menu(inside, offered)));
                    menu.addItem(&entry);
                    continue;
                }
                Item::Pick(name, on, order) | Item::Tick(name, on, order) => (name, *on, *order),
                Item::Act(name, order) => (name, false, *order),
            };
            let entry = NSMenuItem::new(self.main);
            entry.setTitle(&NSString::from_str(name));
            entry.setState(if ticked { NSControlStateValueOn } else { NSControlStateValueOff });
            entry.setTag(offered.len() as isize);
            offered.push(order);
            unsafe {
                entry.setTarget(Some(&self.picker));
                entry.setAction(Some(sel!(pick:)));
            }
            menu.addItem(&entry);
        }
        menu
    }
}

fn glass(
    main: MainThreadMarker,
    area: NSRect,
    in_full_screen: NSWindowCollectionBehavior,
) -> Retained<NSWindow> {
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(main),
            area,
            NSWindowStyleMask::Borderless,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    unsafe { window.setReleasedWhenClosed(false) };
    window.setOpaque(false);
    window.setBackgroundColor(Some(&NSColor::clearColor()));
    window.setHasShadow(false);
    window.setIgnoresMouseEvents(true);
    window.setLevel(NSStatusWindowLevel);
    window.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle
            | in_full_screen,
    );
    window
}

fn lookout(main: MainThreadMarker) -> Retained<NSWindow> {
    let speck = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
    let window = glass(main, speck, NSWindowCollectionBehavior::FullScreenNone);
    window.orderFrontRegardless();
    window
}

fn is_sent_away(lookout: &NSWindow, screen: NSRect) -> bool {
    let post = NSPoint::new(screen.origin.x + 10.0, screen.origin.y + 300.0);
    if lookout.frame().origin != post {
        lookout.setFrameOrigin(post);
        return false;
    }
    !lookout.isOnActiveSpace() && !lookout.occlusionState().contains(NSWindowOcclusionState::Visible)
}

fn image(pixels: &[u32], width: usize, height: usize, size: NSSize) -> Option<Retained<NSImage>> {
    let rep = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            width as isize,
            height as isize,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            (width * 4) as isize,
            32,
        )
    }?;
    let data = rep.bitmapData();
    if data.is_null() {
        return None;
    }
    unsafe { std::ptr::copy_nonoverlapping(pixels.as_ptr().cast::<u8>(), data, width * height * 4) };
    let image = NSImage::initWithSize(NSImage::alloc(), size);
    image.addRepresentation(&rep);
    Some(image)
}

const BGRA: i32 = i32::from_be_bytes(*b"BGRA");

struct Sheet {
    surface: CFRetained<IOSurfaceRef>,
    drawn: Option<Patch>,
}

impl Sheet {
    fn new(width: usize, height: usize) -> Option<Sheet> {
        let numbers = [width as i32, height as i32, 4, BGRA].map(CFNumber::new_i32);
        let surface = unsafe {
            let names = [kIOSurfaceWidth, kIOSurfaceHeight, kIOSurfaceBytesPerElement, kIOSurfacePixelFormat];
            let details = CFDictionary::from_slices(&names, &numbers.each_ref().map(|n| &**n));
            IOSurfaceRef::new(details.as_opaque())?
        };
        unsafe { surface.set_value(kIOSurfaceColorSpace, kCGColorSpaceSRGB) };
        Some(Sheet { surface, drawn: None })
    }

    fn hold<T>(&mut self, work: impl FnOnce(&mut [u32], usize) -> T) -> Option<T> {
        let across = self.surface.bytes_per_row() / size_of::<u32>();
        let (options, seed) = (IOSurfaceLockOptions::empty(), std::ptr::null_mut());
        unsafe {
            if self.surface.lock(options, seed) != 0 {
                return None;
            }
            let start = self.surface.base_address().cast::<u32>().as_ptr();
            let done = work(std::slice::from_raw_parts_mut(start, across * self.surface.height()), across);
            self.surface.unlock(options, seed);
            Some(done)
        }
    }

    fn paint(&mut self, canvas: &Canvas) -> Option<()> {
        let stale = Patch::since(self.drawn, canvas);
        self.hold(|dots, across| {
            for (to, from) in dots.chunks_exact_mut(across).skip(stale.top).zip(stale.rows(canvas)) {
                to[stale.left..].iter_mut().zip(from).for_each(|(to, from)| *to = bgra(*from));
            }
        })?;
        self.drawn = Some(Patch::drawn(canvas));
        Some(())
    }
}

#[derive(Default)]
struct Pad(Vec<Sheet>);

impl Pad {
    const MOST: usize = 8;

    fn blank(&mut self, width: usize, height: usize) -> Option<&mut Sheet> {
        self.0.retain(|s| (s.surface.width(), s.surface.height()) == (width, height));
        let older = self.0.len().saturating_sub(1);
        let free = self.0[..older].iter().position(|s| !s.surface.is_in_use());
        let sheet = match free {
            Some(i) => self.0.remove(i),
            None => Sheet::new(width, height)?,
        };
        self.0.drain(..self.0.len().saturating_sub(Pad::MOST - 1));
        self.0.push(sheet);
        self.0.last_mut()
    }
}

fn notches(content_down: f64, precise: bool) -> f32 {
    const POINTS_PER_NOTCH: f64 = 40.0;
    if precise {
        (-content_down / POINTS_PER_NOTCH) as f32
    } else if content_down == 0.0 {
        0.0
    } else {
        -content_down.signum() as f32
    }
}

const MENU_BAR_LAYER: f64 = 24.0;

#[derive(Clone, Copy, Debug)]
struct Pane {
    layer: f64,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

fn panes() -> Vec<Pane> {
    let options = CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements;
    let Some(list) = CGWindowListCopyWindowInfo(options, 0) else {
        return Vec::new();
    };
    let list = unsafe { &*(&raw const *list).cast::<NSArray<NSDictionary<NSString, NSObject>>>() };
    let number = |of: &NSDictionary<NSString, NSObject>, key: &str| {
        let value = of.objectForKey(&NSString::from_str(key))?;
        value.downcast_ref::<NSNumber>().map(|n| n.doubleValue())
    };
    let pane = |window: Retained<NSDictionary<NSString, NSObject>>| {
        let bounds = window.objectForKey(&NSString::from_str("kCGWindowBounds"))?;
        let bounds = unsafe { &*(&raw const *bounds).cast::<NSDictionary<NSString, NSObject>>() };
        Some(Pane {
            layer: number(&window, "kCGWindowLayer")?,
            x: number(bounds, "X")?,
            y: number(bounds, "Y")?,
            w: number(bounds, "Width")?,
            h: number(bounds, "Height")?,
        })
    };
    list.iter().filter_map(pane).collect()
}

fn covered(screen: &Screen, panes: &[Pane]) -> bool {
    const NOTCH: f64 = 40.0;
    let on = |p: &&Pane| (p.x - screen.x).abs() < 1.0 && p.w >= screen.w - 1.0;
    let bar = panes.iter().filter(on).any(|p| p.layer == MENU_BAR_LAYER && (p.y - screen.y).abs() < 1.0);
    let full_below = |edge: f64| {
        let reaches = |p: &Pane| p.y <= screen.y + edge && p.y + p.h >= screen.y + screen.h - 1.0;
        panes.iter().filter(on).any(|p| p.layer == 0.0 && reaches(p))
    };
    full_below(1.0) || (full_below(NOTCH) && !bar)
}

fn wide_mm(screen: &NSScreen) -> f64 {
    let number = screen.deviceDescription().objectForKey(ns_string!("NSScreenNumber"));
    let id = number.and_then(|n| n.downcast::<NSNumber>().ok()).map(|n| n.unsignedIntValue());
    id.map_or(0.0, |id| CGDisplayScreenSize(id).width)
}

impl Stage for Mac {
    fn desk(&mut self) -> Desk {
        autoreleasepool(|_| {
            let screens = NSScreen::screens(self.main);
            self.top = screens.iter().next().map_or(0.0, |s| s.frame().size.height);
            let panes = panes();
            self.lookouts.resize_with(screens.len(), || lookout(self.main));
            Desk::new(
                screens
                    .iter()
                    .zip(&self.lookouts)
                    .map(|(s, lookout)| {
                        let f = s.frame();
                        let screen = Screen {
                            x: f.origin.x,
                            y: self.top - f.origin.y - f.size.height,
                            w: f.size.width,
                            h: f.size.height,
                            scale: 1.0,
                            density: s.backingScaleFactor(),
                            covered: false,
                            wide_mm: wide_mm(&s),
                        };
                        let covered = is_sent_away(lookout, f) || covered(&screen, &panes);
                        Screen { covered, ..screen }
                    })
                    .collect(),
            )
        })
    }

    fn pointer(&mut self) -> Option<(f64, f64)> {
        let down = NSEvent::pressedMouseButtons() & 1 != 0;
        self.pressed |= down && !self.held;
        self.held = down;
        let p = NSEvent::mouseLocation();
        Some((p.x, self.top - p.y))
    }

    fn clicked(&mut self) -> bool {
        std::mem::take(&mut self.pressed)
    }

    fn held(&self) -> bool {
        self.held
    }

    fn scrolled(&mut self) -> f32 {
        self.scroll.take()
    }

    fn show(&mut self, f: &Frame) -> Result<(), Failure> {
        autoreleasepool(|_| {
            let (w, h) = (f.canvas.width, f.canvas.height);
            let size = NSSize::new(w as f64 / f.screen.density, h as f64 / f.screen.density);
            let origin = NSPoint::new(f64::from(f.left), self.top - f64::from(f.top) - size.height);
            let sheet = self.pad.blank(w, h).ok_or("could not make a picture")?;
            sheet.paint(f.canvas).ok_or("could not paint the picture")?;
            CATransaction::begin();
            CATransaction::setDisableActions(true);
            unsafe { self.layer.setContents(Some(sheet.surface.as_ref())) };
            self.window.setFrame_display(NSRect::new(origin, size), true);
            CATransaction::commit();
            if !self.shown {
                self.window.orderFrontRegardless();
                self.shown = true;
                self.listen_to_wheel(true);
            }
            Ok(())
        })
    }

    fn hide(&mut self) {
        self.window.orderOut(None);
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        unsafe { self.layer.setContents(None) };
        CATransaction::commit();
        self.pad = Pad::default();
        self.shown = false;
        self.listen_to_wheel(false);
    }

    fn tray(&mut self, items: Vec<Item>, icon: Vec<u32>, side: usize) {
        autoreleasepool(|_| {
            let mut offered = Vec::new();
            let menu = self.menu(&items, &mut offered);
            *self.picker.ivars().offered.borrow_mut() = offered;
            self.status.setMenu(Some(&menu));
            if let Some(button) = self.status.button(self.main) {
                button.setImage(image(&icon, side, side, NSSize::new(20.0, 20.0)).as_deref());
            }
        });
    }

    fn orders(&mut self) -> Vec<Order> {
        self.picker.ivars().picked.take()
    }

    fn wait(&mut self, time: Duration) -> Result<(), Failure> {
        let end = Instant::now() + time;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            let heard = autoreleasepool(|_| {
                let until = NSDate::dateWithTimeIntervalSinceNow(left.as_secs_f64());
                let event = self.app.nextEventMatchingMask_untilDate_inMode_dequeue(
                    NSEventMask::Any,
                    Some(&until),
                    unsafe { NSDefaultRunLoopMode },
                    true,
                );
                if let Some(e) = &event {
                    self.app.sendEvent(e);
                }
                event.is_some()
            });
            if !heard && Instant::now() >= end {
                return Ok(());
            }
        }
    }

    fn sound(&mut self, wav: Vec<u8>) {
        autoreleasepool(|_| {
            self.sound = NSSound::initWithData(NSSound::alloc(), &NSData::with_bytes(&wav));
            if let Some(s) = &self.sound {
                s.play();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitterpat_core::glam::vec2;
    use pitterpat_core::raster::{Glyph, Sprite};

    #[test]
    fn a_sheet_holds_the_newest_picture_and_nothing_of_the_last() {
        let mut canvas = Canvas::for_scale(40.0);
        let mut sheet = Sheet::new(canvas.width, canvas.height).unwrap();
        for (x, y) in [(0.0, 0.5), (0.4, 0.9), (-0.5, 0.2), (-0.5, 0.2)] {
            canvas.pixels.fill(0);
            canvas.sprite(&Sprite { glyph: Glyph::Heart, at: vec2(x, -y), size: 0.15, alpha: 1.0 }, 40.0);
            sheet.paint(&canvas).unwrap();
            let same = sheet.hold(|dots, across| {
                let rows = dots.chunks_exact(across).flat_map(|row| &row[..canvas.width]);
                rows.copied().eq(canvas.pixels.iter().map(|p| bgra(*p)))
            });
            assert_eq!(same, Some(true), "{x},{y}");
        }
    }

    #[test]
    fn a_sheet_that_may_be_on_screen_is_left_alone() {
        let mut pad = Pad::default();
        let mut next = |width| pad.blank(width, 20).unwrap().surface.clone();
        let (first, second) = (next(10), next(10));
        assert_ne!(first.id(), second.id());
        assert_eq!(next(10).id(), first.id());
        second.increment_use_count();
        assert!(![first.id(), second.id()].contains(&next(10).id()));
        assert_eq!(next(11).width(), 11);
        let busy: Vec<_> = (0..20).map(|_| next(11)).inspect(|s| s.increment_use_count()).collect();
        assert!(busy.iter().all(|s| s.use_count() == 1), "a picture on screen was painted over");
        assert_eq!(pad.0.len(), Pad::MOST);
    }

    #[test]
    fn a_slow_screen_gets_the_same_few_pictures_again() {
        let mut pad = Pad::default();
        let mut on_screen = std::collections::VecDeque::new();
        let mut seen = std::collections::HashSet::new();
        for _ in 0..100 {
            let sheet = pad.blank(20, 20).unwrap().surface.clone();
            seen.insert(sheet.id());
            sheet.increment_use_count();
            on_screen.push_back(sheet);
            if on_screen.len() > 5 {
                on_screen.pop_front().unwrap().decrement_use_count();
            }
        }
        assert!(seen.len() <= Pad::MOST, "{} pictures were made", seen.len());
    }

    #[test]
    fn a_click_of_the_wheel_is_one_notch_however_fast_and_touchpads_scroll_in_parts() {
        assert_eq!([0.1, -0.1, -12.0, 0.0].map(|d| notches(d, false)), [-1.0, 1.0, 1.0, 0.0]);
        assert_eq!([-20.0, 40.0, 0.0].map(|d| notches(d, true)), [0.5, -1.0, 0.0]);
    }

    #[test]
    fn a_full_screen_window_has_no_menu_bar_above_it() {
        let screen = Screen {
            x: 0.0,
            y: 0.0,
            w: 1512.0,
            h: 982.0,
            scale: 1.0,
            density: 2.0,
            covered: false,
            wide_mm: 0.0,
        };
        let film = Pane { layer: 0.0, x: 0.0, y: 38.0, w: 1512.0, h: 944.0 };
        let bar = Pane { layer: MENU_BAR_LAYER, x: 0.0, y: 0.0, w: 1512.0, h: 38.0 };
        assert!(covered(&screen, &[film]));
        assert!(!covered(&screen, &[bar, film]));
        assert!(!covered(&screen, &[Pane { w: 900.0, ..film }]));
    }

    #[test]
    fn a_window_over_the_menu_bar_covers_the_screen_even_while_the_bar_is_still_listed() {
        let screen = Screen {
            x: 0.0,
            y: 0.0,
            w: 1710.0,
            h: 1112.0,
            scale: 1.0,
            density: 2.0,
            covered: false,
            wide_mm: 0.0,
        };
        let film = Pane { layer: 0.0, x: 0.0, y: 0.0, w: 1710.0, h: 1112.0 };
        let bar = Pane { layer: MENU_BAR_LAYER, h: 38.0, ..film };
        assert!(covered(&screen, &[bar, film]));
        assert!(!covered(&screen, &[bar, Pane { y: 38.0, h: 1074.0, ..film }]));
    }
}
