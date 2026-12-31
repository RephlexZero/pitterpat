#![allow(unsafe_code)]

use rustix::fs::{Access, Mode, OFlags, inotify};
use rustix::ioctl::{Getter, Opcode, Setter, ioctl, opcode};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const EVENT: usize = std::mem::size_of::<libc_time::Pair>() + 8;
const EV_SYN: u16 = 0;
const EV_KEY: u16 = 1;
const EV_REL: u16 = 2;
const EV_ABS: u16 = 3;
const SYN_REPORT: u16 = 0;
const SYN_DROPPED: u16 = 3;
const BTN_LEFT: u16 = 0x110;
const BTN_TOOL_DOUBLETAP: u16 = 0x14D;
const ABS_Y: u16 = 1;
const REL_X: u16 = 0;
const REL_WHEEL: u16 = 8;
const REL_WHEEL_HI_RES: u16 = 11;
const FINE_STEPS_PER_NOTCH: f32 = 120.0;
const MM_PER_NOTCH: f32 = 8.0;
const USUAL_HEIGHT_MM: f32 = 65.0;

mod libc_time {
    pub struct Pair(#[allow(dead_code)] [std::ffi::c_long; 2]);
}

const DEVICES: &str = "/dev/input";
const SETTLES: Duration = Duration::from_millis(400);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Mouse,
    Touchpad,
}

struct Mouse {
    path: PathBuf,
    file: File,
    hand: Hand,
}

pub struct Mice {
    mice: Vec<Mouse>,
    news: Option<File>,
    look_at: Option<Instant>,
}

impl Mice {
    pub fn open() -> Mice {
        let mut mice = Mice { mice: Vec::new(), news: watch_devices().ok(), look_at: None };
        mice.look();
        mice
    }

    fn look(&mut self) {
        self.mice.retain(|m| may_read(&m.path));
        for (path, kind) in devices() {
            if !self.mice.iter().any(|m| m.path == path)
                && let Some(file) = open(&path, kind)
            {
                let hand = Hand { fingers_per_notch: finger_steps(&file, kind), ..Hand::default() };
                self.mice.push(Mouse { path, file, hand });
            }
        }
    }

    fn hear_of_devices(&mut self) {
        let mut buffer = [0u8; 4096];
        while self.news.as_mut().is_some_and(|n| n.read(&mut buffer).is_ok_and(|read| read > 0)) {
            self.look_at = Some(Instant::now() + SETTLES);
        }
        if self.look_at.take_if(|at| *at <= Instant::now()).is_some() {
            self.look();
        }
    }

    pub fn listen(&mut self) {
        self.hear_of_devices();
        let mut buffer = [0u8; EVENT * 64];
        self.mice.retain_mut(|Mouse { file, hand, .. }| {
            loop {
                match file.read(&mut buffer) {
                    Ok(0) => return false,
                    Ok(n) => buffer[..n].as_chunks::<EVENT>().0.iter().for_each(|e| hand.feel(e)),
                    Err(e) => return e.kind() == std::io::ErrorKind::WouldBlock,
                }
            }
        });
    }

    pub fn clicked(&mut self) -> bool {
        self.mice.iter_mut().filter_map(|m| std::mem::take(&mut m.hand.pressed).then_some(())).count() > 0
    }

    pub fn held(&self) -> bool {
        self.mice.iter().any(|m| m.hand.down)
    }

    pub fn scrolled(&mut self) -> f32 {
        self.mice.iter_mut().map(|m| std::mem::take(&mut m.hand.scroll)).sum()
    }
}

pub fn any_readable() -> bool {
    devices().any(|(path, _)| may_read(&path))
}

fn may_read(path: &Path) -> bool {
    rustix::fs::access(path, Access::READ_OK).is_ok()
}

fn watch_devices() -> rustix::io::Result<File> {
    let news = inotify::init(inotify::CreateFlags::NONBLOCK | inotify::CreateFlags::CLOEXEC)?;
    let kinds = inotify::WatchFlags::CREATE | inotify::WatchFlags::ATTRIB | inotify::WatchFlags::DELETE;
    inotify::add_watch(&news, DEVICES, kinds)?;
    Ok(File::from(news))
}

fn devices() -> impl Iterator<Item = (PathBuf, Kind)> {
    std::fs::read_dir(DEVICES).into_iter().flatten().flatten().filter_map(|entry| {
        let name = entry.file_name().into_string().ok().filter(|n| n.starts_with("event"))?;
        let about = Path::new("/sys/class/input").join(name).join("device/capabilities");
        let can = |what: &str| std::fs::read_to_string(about.join(what)).unwrap_or_default();
        Some((entry.path(), kind(&can("key"), &can("rel"), &can("abs"))?))
    })
}

fn kind(keys: &str, moves: &str, places: &str) -> Option<Kind> {
    if !has(keys, BTN_LEFT) {
        None
    } else if has(moves, REL_X) {
        Some(Kind::Mouse)
    } else if has(keys, BTN_TOOL_DOUBLETAP) && has(places, ABS_Y) {
        Some(Kind::Touchpad)
    } else {
        None
    }
}

fn has(capabilities: &str, code: u16) -> bool {
    let word = capabilities.split_whitespace().rev().nth(usize::from(code / 64));
    word.and_then(|w| u64::from_str_radix(w, 16).ok()).is_some_and(|w| w >> (code % 64) & 1 == 1)
}

fn open(path: &Path, kind: Kind) -> Option<File> {
    let how = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let file = File::from(rustix::fs::open(path, how, Mode::empty()).ok()?);
    leave_out_all_but(&file, wanted(kind)).ok()?;
    Some(file)
}

type Codes = (u16, &'static [u16]);

fn wanted(kind: Kind) -> &'static [Codes] {
    match kind {
        Kind::Mouse => &[
            (EV_KEY, &[BTN_LEFT]),
            (EV_REL, &[REL_WHEEL, REL_WHEEL_HI_RES]),
            (EV_ABS, &[]),
            (EV_SYN, &[EV_KEY, EV_REL]),
        ],
        Kind::Touchpad => &[
            (EV_KEY, &[BTN_LEFT, BTN_TOOL_DOUBLETAP]),
            (EV_REL, &[]),
            (EV_ABS, &[ABS_Y]),
            (EV_SYN, &[EV_KEY, EV_ABS]),
        ],
    }
}

#[repr(C)]
struct Mask {
    kind: u32,
    bytes: u32,
    codes: u64,
}

fn leave_out_all_but(mouse: &File, wanted: &[Codes]) -> rustix::io::Result<()> {
    const SET_MASK: Opcode = opcode::write::<Mask>(b'E', 0x93);
    for (kind, codes) in wanted {
        let bits = bits(codes);
        let mask = Mask { kind: (*kind).into(), bytes: bits.len() as u32, codes: bits.as_ptr() as u64 };
        unsafe { ioctl(mouse, Setter::<SET_MASK, Mask>::new(mask))? };
    }
    Ok(())
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Axis {
    value: i32,
    least: i32,
    most: i32,
    fuzz: i32,
    flat: i32,
    steps_per_mm: i32,
}

fn finger_steps(file: &File, kind: Kind) -> f32 {
    const GET_Y: Opcode = opcode::read::<Axis>(b'E', 0x40 + ABS_Y as u8);
    if kind == Kind::Mouse {
        return 0.0;
    }
    let axis = unsafe { ioctl(file, Getter::<GET_Y, Axis>::new()) }.unwrap_or_default();
    steps_per_notch(&axis)
}

fn steps_per_notch(axis: &Axis) -> f32 {
    if axis.steps_per_mm > 0 {
        axis.steps_per_mm as f32 * MM_PER_NOTCH
    } else {
        (axis.most as f32 - axis.least as f32) * MM_PER_NOTCH / USUAL_HEIGHT_MM
    }
}

fn bits(codes: &[u16]) -> [u8; 96] {
    let mut bits = [0; 96];
    for code in codes {
        bits[usize::from(code / 8)] |= 1 << (code % 8);
    }
    bits
}

#[derive(Default)]
struct Hand {
    down: bool,
    pressed: bool,
    scroll: f32,
    coarse: i32,
    fine: i32,
    is_fine: bool,
    fingers_per_notch: f32,
    two_fingers: bool,
    finger: Option<i32>,
}

impl Hand {
    fn feel(&mut self, event: &[u8; EVENT]) {
        let at = EVENT - 8;
        let word = |i: usize| u16::from_ne_bytes([event[at + i], event[at + i + 1]]);
        let value = i32::from_ne_bytes([event[at + 4], event[at + 5], event[at + 6], event[at + 7]]);
        match (word(0), word(2)) {
            (EV_KEY, BTN_LEFT) => {
                self.down = value != 0;
                self.pressed |= value == 1;
            }
            (EV_KEY, BTN_TOOL_DOUBLETAP) => {
                self.two_fingers = value != 0;
                self.finger = None;
            }
            (EV_ABS, ABS_Y) if self.two_fingers && self.fingers_per_notch > 0.0 => {
                let moved = self.finger.map_or(0, |was| value - was);
                self.scroll += moved as f32 / self.fingers_per_notch;
                self.finger = Some(value);
            }
            (EV_REL, REL_WHEEL) => self.coarse += value,
            (EV_REL, REL_WHEEL_HI_RES) => {
                self.fine += value;
                self.is_fine = true;
            }
            (EV_SYN, SYN_REPORT) => {
                self.scroll -=
                    if self.is_fine { self.fine as f32 / FINE_STEPS_PER_NOTCH } else { self.coarse as f32 };
                (self.coarse, self.fine) = (0, 0);
            }
            (EV_SYN, SYN_DROPPED) => {
                (self.down, self.two_fingers) = (false, false);
                (self.coarse, self.fine) = (0, 0);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(kind: u16, code: u16, value: i32) -> [u8; EVENT] {
        let mut e = [0u8; EVENT];
        e[EVENT - 8..EVENT - 6].copy_from_slice(&kind.to_ne_bytes());
        e[EVENT - 6..EVENT - 4].copy_from_slice(&code.to_ne_bytes());
        e[EVENT - 4..].copy_from_slice(&value.to_ne_bytes());
        e
    }

    fn hand(events: &[(u16, u16, i32)]) -> Hand {
        let mut hand = Hand::default();
        for (kind, code, value) in events {
            hand.feel(&event(*kind, *code, *value));
        }
        hand
    }

    const REPORT: (u16, u16, i32) = (EV_SYN, SYN_REPORT, 0);

    #[test]
    fn only_a_left_button_going_down_counts() {
        assert!(hand(&[(1, 0x110, 1)]).pressed);
        assert!(!hand(&[(1, 0x110, 0)]).pressed);
        assert!(!hand(&[(1, 30, 1)]).pressed);
        assert!(!hand(&[(2, 0x110, 1)]).pressed);
    }

    #[test]
    fn the_left_button_is_held_until_it_goes_up() {
        assert!(hand(&[(1, 0x110, 1), REPORT, (1, 0x111, 1), (1, 0x111, 0), REPORT]).down);
        let quick = hand(&[(1, 0x110, 1), REPORT, (1, 0x110, 0), REPORT]);
        assert!(quick.pressed && !quick.down);
        assert!(!hand(&[(1, 0x110, 1), REPORT, (EV_SYN, SYN_DROPPED, 0)]).down, "a lost release sticks");
    }

    #[test]
    fn a_wheel_that_reports_both_ways_is_counted_once() {
        let plain = hand(&[(2, REL_WHEEL, -1), REPORT, (2, REL_WHEEL, -2), REPORT]);
        assert_eq!(plain.scroll, 3.0);
        let both = hand(&[(2, REL_WHEEL, 1), (2, REL_WHEEL_HI_RES, 120), REPORT]);
        assert_eq!(both.scroll, -1.0);
        let parts = hand(&[
            (2, REL_WHEEL_HI_RES, -60),
            REPORT,
            (2, REL_WHEEL, -1),
            (2, REL_WHEEL_HI_RES, -60),
            REPORT,
            (2, REL_WHEEL_HI_RES, -30),
            REPORT,
        ]);
        assert_eq!(parts.scroll, 1.25);
    }

    #[test]
    fn moving_and_sideways_wheels_do_not_scroll() {
        assert_eq!(hand(&[(2, 0, 9), (2, 1, 9), (2, 6, 1), (2, 12, 120), REPORT]).scroll, 0.0);
    }

    #[test]
    fn the_kernel_is_asked_for_nothing_but_the_left_button_and_scrolling() {
        let on = |b: [u8; 96]| (0..768u16).filter(|c| b[usize::from(c / 8)] >> (c % 8) & 1 == 1).collect();
        let all = |kind| -> Vec<(u16, Vec<u16>)> {
            wanted(kind).iter().filter(|w| w.0 != EV_SYN).map(|(k, codes)| (*k, on(bits(codes)))).collect()
        };
        let wheel = vec![REL_WHEEL, REL_WHEEL_HI_RES];
        assert_eq!(all(Kind::Mouse), [(EV_KEY, vec![BTN_LEFT]), (EV_REL, wheel), (EV_ABS, vec![])]);
        let keys = vec![BTN_LEFT, BTN_TOOL_DOUBLETAP];
        assert_eq!(all(Kind::Touchpad), [(EV_KEY, keys), (EV_REL, vec![]), (EV_ABS, vec![ABS_Y])]);
    }

    #[test]
    fn two_fingers_on_a_touchpad_scroll_and_one_does_not() {
        let swipe = |fingers: u16| {
            let mut hand = Hand { fingers_per_notch: 100.0, ..Hand::default() };
            for (kind, code, value) in [(EV_KEY, fingers, 1), (EV_ABS, ABS_Y, 900), (EV_ABS, ABS_Y, 1150)] {
                hand.feel(&event(kind, code, value));
            }
            hand.feel(&event(EV_KEY, fingers, 0));
            hand.feel(&event(EV_ABS, ABS_Y, 100));
            hand.scroll
        };
        assert_eq!((swipe(BTN_TOOL_DOUBLETAP), swipe(0x145)), (2.5, 0.0));
    }

    #[test]
    fn a_touchpad_without_a_known_size_is_taken_for_a_usual_one() {
        let known = Axis { most: 1000, steps_per_mm: 12, ..Axis::default() };
        let unknown = Axis { most: 650, ..Axis::default() };
        assert_eq!((steps_per_notch(&known), steps_per_notch(&unknown)), (96.0, 80.0));
    }

    #[test]
    fn mice_and_touchpads_are_told_from_keyboards_by_what_they_can_do() {
        let mouse = kind("ff0000 0 0 0 0", "1943", "0");
        assert_eq!(mouse, Some(Kind::Mouse));
        let pad = kind("e520 10000 0 0 0 0", "0", "2e0800000000003");
        assert_eq!(pad, Some(Kind::Touchpad));
        let keyboard = "1000000000007 ff9f207ac14057ff febeffdfffefffff fffffffffffffffe";
        for (keys, moves, places) in [(keyboard, "0", "0"), (keyboard, "1040", "0"), ("", "", "")] {
            assert_eq!(kind(keys, moves, places), None);
        }
    }
}
