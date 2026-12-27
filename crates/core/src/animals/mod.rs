use crate::anatomy::*;
use crate::den::{Den, Kind};
use crate::glide::{Glide, Medium};
use crate::moves::*;
use crate::raster::Glyph;
use crate::rig::Eyes;
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

mod axolotl;
mod birb;
mod bunny;
mod capybara;
mod cat;
mod dragon;
mod duck;
mod ferret;
mod fox;
mod frog;
mod gecko;
pub(crate) mod hedgehog;
mod mouse;
mod panda;
mod parrot;
mod penguin;
mod rat;
mod shiba;
mod stoat;
mod tortoise;
mod wolf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Species {
    #[default]
    Cat,
    Shiba,
    Fox,
    Bunny,
    Panda,
    Capybara,
    Axolotl,
    Frog,
    Duck,
    Penguin,
    Wolf,
    Stoat,
    Ferret,
    Mouse,
    Rat,
    Hedgehog,
    Birb,
    Parrot,
    Gecko,
    Dragon,
    Tortoise,
}

impl Species {
    pub const ALL: [Species; 21] = [
        Species::Cat,
        Species::Shiba,
        Species::Fox,
        Species::Bunny,
        Species::Panda,
        Species::Capybara,
        Species::Axolotl,
        Species::Frog,
        Species::Duck,
        Species::Penguin,
        Species::Wolf,
        Species::Stoat,
        Species::Ferret,
        Species::Mouse,
        Species::Rat,
        Species::Hedgehog,
        Species::Birb,
        Species::Parrot,
        Species::Gecko,
        Species::Dragon,
        Species::Tortoise,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Species::Cat => "cat",
            Species::Shiba => "shiba",
            Species::Fox => "fox",
            Species::Bunny => "bunny",
            Species::Panda => "panda",
            Species::Capybara => "capybara",
            Species::Axolotl => "axolotl",
            Species::Frog => "frog",
            Species::Duck => "duck",
            Species::Penguin => "penguin",
            Species::Wolf => "wolf",
            Species::Stoat => "stoat",
            Species::Ferret => "ferret",
            Species::Mouse => "mouse",
            Species::Rat => "rat",
            Species::Hedgehog => "hedgehog",
            Species::Birb => "birb",
            Species::Parrot => "parrot",
            Species::Gecko => "gecko",
            Species::Dragon => "dragon",
            Species::Tortoise => "tortoise",
        }
    }

    pub fn from_id(id: &str) -> Option<Species> {
        Species::ALL.into_iter().find(|s| s.id().eq_ignore_ascii_case(id.trim()))
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn blueprint(self) -> Blueprint {
        match self {
            Species::Cat => cat::blueprint(),
            Species::Shiba => shiba::blueprint(),
            Species::Fox => fox::blueprint(),
            Species::Bunny => bunny::blueprint(),
            Species::Panda => panda::blueprint(),
            Species::Capybara => capybara::blueprint(),
            Species::Axolotl => axolotl::blueprint(),
            Species::Frog => frog::blueprint(),
            Species::Duck => duck::blueprint(),
            Species::Penguin => penguin::blueprint(),
            Species::Wolf => wolf::blueprint(),
            Species::Stoat => stoat::blueprint(),
            Species::Ferret => ferret::blueprint(),
            Species::Mouse => mouse::blueprint(),
            Species::Rat => rat::blueprint(),
            Species::Hedgehog => hedgehog::blueprint(),
            Species::Birb => birb::blueprint(),
            Species::Parrot => parrot::blueprint(),
            Species::Gecko => gecko::blueprint(),
            Species::Dragon => dragon::blueprint(),
            Species::Tortoise => tortoise::blueprint(),
        }
    }
}

impl Species {
    pub fn is_bird(self) -> bool {
        matches!(self, Species::Duck | Species::Penguin | Species::Birb | Species::Parrot)
    }

    pub fn glide(self) -> Option<Glide> {
        let robin = Glide {
            medium: Medium::Air,
            speed: 4.4,
            push: 10.5,
            turn: 6.5,
            height: 0.55,
            beat: 7.5,
            prone: 0.22,
            from: 1.9,
            stop: 1.15,
        };
        match self {
            Species::Birb => Some(robin),
            Species::Parrot => Some(Glide { speed: 4.8, beat: 5.5, prone: 0.80, height: 0.62, ..robin }),
            Species::Duck => Some(Glide {
                speed: 4.2,
                push: 8.5,
                beat: 6.5,
                prone: 0.12,
                height: 0.45,
                from: 2.6,
                ..robin
            }),
            Species::Penguin => Some(Glide {
                medium: Medium::Belly,
                speed: 4.0,
                push: 7.5,
                turn: 4.5,
                height: 0.16,
                beat: 2.4,
                prone: 1.52,
                from: 2.0,
                stop: 1.2,
            }),
            _ => None,
        }
    }

    pub fn habits(self) -> &'static Habits {
        match self {
            Species::Cat => &cat::HABITS,
            Species::Shiba => &shiba::HABITS,
            Species::Fox => &fox::HABITS,
            Species::Bunny => &bunny::HABITS,
            Species::Panda => &panda::HABITS,
            Species::Capybara => &capybara::HABITS,
            Species::Axolotl => &axolotl::HABITS,
            Species::Frog => &frog::HABITS,
            Species::Duck => &duck::HABITS,
            Species::Penguin => &penguin::HABITS,
            Species::Wolf => &wolf::HABITS,
            Species::Stoat => &stoat::HABITS,
            Species::Ferret => &ferret::HABITS,
            Species::Mouse => &mouse::HABITS,
            Species::Rat => &rat::HABITS,
            Species::Hedgehog => &hedgehog::HABITS,
            Species::Birb => &birb::HABITS,
            Species::Parrot => &parrot::HABITS,
            Species::Gecko => &gecko::HABITS,
            Species::Dragon => &dragon::HABITS,
            Species::Tortoise => &tortoise::HABITS,
        }
    }
}

const BACK: Vec3 = vec3(-1.0, 0.0, 0.0);
const AHEAD: Vec3 = vec3(1.0, 0.0, 0.0);

fn both(parts: &mut Vec<Part>, bones: [usize; 2], make: impl Fn(usize, f32) -> Part) {
    parts.push(make(bones[0], 1.0));
    parts.push(make(bones[1], -1.0));
}

fn pointed_ears(parts: &mut Vec<Part>, base: Vec3, tip: Vec3, [wide, sharp]: [f32; 2]) {
    both(parts, [EAR_L, EAR_R], |bone, s| {
        let ends = [mirror(base, s), mirror(tip, s)];
        fin(bone, ends, [wide, sharp], vec3(1.0, 0.35 * s, 0.1), 0.5, Paint::Fur, 0.045)
    });
}

fn cheeks(parts: &mut Vec<Part>, at: Vec3, r: Vec3, paint: Paint) {
    both(parts, [HEAD, HEAD], |bone, s| ball(bone, mirror(at, s), r, paint, 0.05));
}

const fn coat(name: &'static str, tones: [u32; 4], pattern: Pattern) -> Coat {
    let [fur, light, dark, accent] = tones;
    Coat { name, fur, light, dark, accent, pattern }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_round_trip() {
        for s in Species::ALL {
            assert_eq!(Species::from_id(s.id()), Some(s));
            assert_eq!(Species::ALL[s.index()], s);
        }
    }

    #[test]
    fn every_animal_has_a_choice_of_coats() {
        for s in Species::ALL {
            assert!(s.blueprint().coats.len() >= 2, "{}", s.id());
        }
    }
}
