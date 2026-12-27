use super::*;

pub fn blueprint() -> Blueprint {
    fox::blueprint()
}

pub const HABITS: Habits = Habits { name: "Ferret", ..fox::HABITS };
