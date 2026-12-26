use crate::desk::{Desk, Screen};
use crate::menu::{Item, Order};
use crate::stage::{Failure, Frame, Stage};
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::*;
use objc2_foundation::*;
use std::cell::RefCell;
use std::time::{Duration, Instant};

pub fn prepare_console() {}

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
    view: Retained<NSImageView>,
    status: Retained<NSStatusItem>,
    picker: Retained<Picker>,
    sound: Option<Retained<NSSound>>,
    _awake: Retained<ProtocolObject<dyn NSObjectProtocol>>,
    top: f64,
    shown: bool,
    held: bool,
    pressed: bool,
}

impl Mac {
    fn open(main: MainThreadMarker) -> Mac {
        autoreleasepool(|_| {
            let app = NSApplication::sharedApplication(main);
            app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
            app.finishLaunching();
            let area = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0));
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
                    | NSWindowCollectionBehavior::FullScreenAuxiliary,
            );
            let view = NSImageView::initWithFrame(NSImageView::alloc(main), area);
            view.setImageScaling(NSImageScaling::ScaleAxesIndependently);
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
                view,
                status,
                picker: Picker::new(main),
                sound: None,
                _awake: awake,
                top: 0.0,
                shown: false,
                held: false,
                pressed: false,
            }
        })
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

impl Stage for Mac {
    fn desk(&mut self) -> Desk {
        autoreleasepool(|_| {
            let screens = NSScreen::screens(self.main);
            self.top = screens.iter().next().map_or(0.0, |s| s.frame().size.height);
            Desk::new(
                screens
                    .iter()
                    .map(|s| {
                        let f = s.frame();
                        Screen {
                            x: f.origin.x,
                            y: self.top - f.origin.y - f.size.height,
                            w: f.size.width,
                            h: f.size.height,
                            scale: 1.0,
                            density: s.backingScaleFactor(),
                        }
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

    fn show(&mut self, f: &Frame) -> Result<(), Failure> {
        autoreleasepool(|_| {
            let (w, h) = (f.canvas.width, f.canvas.height);
            let size = NSSize::new(w as f64 / f.screen.density, h as f64 / f.screen.density);
            let picture = image(&f.canvas.pixels, w, h, size).ok_or("could not make a picture")?;
            self.view.setImage(Some(&picture));
            let origin = NSPoint::new(f64::from(f.left), self.top - f64::from(f.top) - size.height);
            self.window.setFrame_display(NSRect::new(origin, size), true);
            if !self.shown {
                self.window.orderFrontRegardless();
                self.shown = true;
            }
            Ok(())
        })
    }

    fn hide(&mut self) {
        self.window.orderOut(None);
        self.shown = false;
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
