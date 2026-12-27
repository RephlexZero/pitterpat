use super::*;

pub fn blueprint() -> Blueprint {
    duck::blueprint()
}

pub const HABITS: Habits = Habits { name: "Parrot", ..duck::HABITS };
