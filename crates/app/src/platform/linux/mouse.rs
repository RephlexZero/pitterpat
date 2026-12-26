use rustix::fs::{Mode, OFlags};
use std::collections::BTreeSet;
use std::fs::File;
use std::io::Read;

const EVENT: usize = std::mem::size_of::<libc_time::Pair>() + 8;
const EV_KEY: u16 = 1;
const BTN_LEFT: u16 = 0x110;

mod libc_time {
    pub struct Pair(#[allow(dead_code)] [std::ffi::c_long; 2]);
}

pub struct Mice {
    files: Vec<File>,
}

impl Mice {
    pub fn open() -> Mice {
        let mut paths = BTreeSet::new();
        for folder in ["/dev/input/by-id", "/dev/input/by-path"] {
            for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
                if entry.file_name().to_string_lossy().ends_with("-event-mouse")
                    && let Ok(p) = entry.path().canonicalize()
                {
                    paths.insert(p);
                }
            }
        }
        let files = paths
            .into_iter()
            .filter_map(|p| {
                rustix::fs::open(p, OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC, Mode::empty()).ok()
            })
            .map(File::from)
            .collect();
        Mice { files }
    }

    pub fn clicked(&mut self) -> bool {
        let mut pressed = false;
        let mut buffer = [0u8; EVENT * 64];
        self.files.retain_mut(|f| {
            loop {
                match f.read(&mut buffer) {
                    Ok(0) => return false,
                    Ok(n) => pressed |= buffer[..n].as_chunks::<EVENT>().0.iter().any(|e| is_left_press(e)),
                    Err(e) => return e.kind() == std::io::ErrorKind::WouldBlock,
                }
            }
        });
        pressed
    }
}

fn is_left_press(event: &[u8]) -> bool {
    let at = EVENT - 8;
    let word = |i: usize| u16::from_ne_bytes([event[at + i], event[at + i + 1]]);
    let value = i32::from_ne_bytes([event[at + 4], event[at + 5], event[at + 6], event[at + 7]]);
    word(0) == EV_KEY && word(2) == BTN_LEFT && value == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_left_button_going_down_counts() {
        let event = |kind: u16, code: u16, value: i32| {
            let mut e = vec![0u8; EVENT - 8];
            e.extend(kind.to_ne_bytes());
            e.extend(code.to_ne_bytes());
            e.extend(value.to_ne_bytes());
            e
        };
        assert!(is_left_press(&event(1, 0x110, 1)));
        assert!(!is_left_press(&event(1, 0x110, 0)));
        assert!(!is_left_press(&event(1, 30, 1)));
        assert!(!is_left_press(&event(2, 0x110, 1)));
    }
}
