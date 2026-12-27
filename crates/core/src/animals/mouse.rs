use super::*;

pub fn blueprint() -> Blueprint {
    capybara::blueprint()
}

pub const HABITS: Habits = Habits { name: "Mouse", ..capybara::HABITS };
