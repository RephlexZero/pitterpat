use super::*;

pub fn blueprint() -> Blueprint {
    fox::blueprint()
}

pub const HABITS: Habits = Habits { name: "Stoat", ..fox::HABITS };
