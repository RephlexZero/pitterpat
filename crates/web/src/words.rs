use pitterpat_core::cursor::Cursor;
use pitterpat_core::look::Look;
use pitterpat_core::moves::Mood;
use pitterpat_core::raster::Outline;
use pitterpat_core::species::Species;
use pitterpat_core::wear::Accessory;

pub struct Animal {
    pub name: &'static str,
    pub ground: &'static str,
    pub nap: &'static str,
    pub play: &'static str,
    pub fidget: &'static str,
    pub happy: &'static str,
}

const fn animal(
    name: &'static str,
    ground: &'static str,
    [nap, play, fidget, happy]: [&'static str; 4],
) -> Animal {
    Animal { name, ground, nap, play, fidget, happy }
}

pub const ANIMALS: [Animal; 10] = [
    animal("Cat", "#7fc4d6", ["Curl up", "Bat the cursor", "Wash its face", "Loaf and purr"]),
    animal("Shiba", "#9ccf8f", ["Sleep belly up", "Play bow", "Chase its tail", "Wag all over"]),
    animal("Fox", "#8fcfb4", ["Curl up in its tail", "Pounce", "Sniff around", "Roll about"]),
    animal("Bunny", "#f0a9b8", ["Flop over", "Binky", "Wash its face", "Melt"]),
    animal("Panda", "#abd479", ["Faceplant", "Somersault", "Eat bamboo", "Roll on its back"]),
    animal("Capybara", "#86c9c0", ["Wear a yuzu", "Consider playing", "Chew", "Flop over"]),
    animal("Axolotl", "#8fb6f0", ["Go flat", "Barrel roll", "Wiggle", "Float upright"]),
    animal("Frog", "#f5b9a6", ["Go flat", "Flick its tongue", "Croak", "Hop on the spot"]),
    animal("Duck", "#79bdea", ["Tuck its head in", "Flap into the air", "Shake and preen", "Dance"]),
    animal("Penguin", "#f7c566", ["Doze standing up", "Belly slide", "Flap", "Do a little dance"]),
];

impl Animal {
    pub fn of(species: Species) -> &'static Animal {
        &ANIMALS[species.index()]
    }

    pub fn moods(&self) -> [(Mood, &'static str); 4] {
        [
            (Mood::Nap, self.nap),
            (Mood::Play, self.play),
            (Mood::Fidget, self.fidget),
            (Mood::Happy, self.happy),
        ]
    }
}

pub struct System {
    pub id: &'static str,
    pub how: &'static str,
    pub command: &'static str,
    pub file: &'static str,
}

pub const SYSTEMS: [System; 3] = [
    System {
        id: "windows",
        how: "Open PowerShell, paste this and press Enter. Works on Windows 10 and 11, and needs no administrator rights.",
        command: "irm https://rephlexzero.github.io/pitterpat/install.ps1 | iex",
        file: "pitterpat-windows-x64.zip",
    },
    System {
        id: "mac",
        how: "Open Terminal, paste this and press Return. Works on Apple silicon and Intel.",
        command: "curl -fsSL https://rephlexzero.github.io/pitterpat/install.sh | sh",
        file: "pitterpat-macos-universal.tar.gz",
    },
    System {
        id: "linux",
        how: "Paste this into a terminal. Works on Wayland and X11. GNOME asks you to log out and in once, so the pet can see the cursor.",
        command: "curl -fsSL https://rephlexzero.github.io/pitterpat/install.sh | sh",
        file: "pitterpat-linux-x64.tar.gz",
    },
];

pub const STAGES: [&str; 5] = ["Round 0", "Round 130", "Round 433", "Round 1,300", "Round 2,600"];

pub const SIZES: [(&str, u32); 5] =
    [("Tiny", 64), ("Small", 80), ("Medium", 96), ("Large", 128), ("Huge", 176)];

pub fn label(id: &str) -> String {
    let words = id.replace('-', " ");
    let mut letters = words.chars();
    letters.next().map(|c| c.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

pub fn short_code(look: Look) -> String {
    let usual = Look::default();
    let mut code = format!("{}.{}", look.species.id(), look.coat_name());
    if look.accessory != Accessory::None {
        code += &format!(".{}", look.accessory.id());
    }
    if look.size != usual.size {
        code += &format!(".{}", look.size);
    }
    if look.outline != Outline::default() {
        code += &format!(".{}", look.outline.id());
    }
    code
}

pub fn wear_command(look: Look, cursor: Option<Cursor>) -> String {
    let wear = format!("pitterpat wear {}", short_code(look));
    cursor.map_or(wear.clone(), |c| format!("{wear}; pitterpat cursor {}", c.code()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animals_are_listed_in_species_order() {
        for s in Species::ALL {
            assert_eq!(Animal::of(s).name.to_lowercase(), s.id());
        }
    }

    #[test]
    fn short_codes_mean_the_same_as_the_full_look() {
        for species in Species::ALL {
            for accessory in Accessory::ALL {
                for outline in Outline::ALL {
                    for (_, size) in SIZES {
                        let look = Look { species, coat: 1, accessory, size, outline };
                        assert_eq!(Look::parse(&short_code(look)), Ok(look));
                    }
                }
            }
        }
    }

    #[test]
    fn labels_start_with_a_capital() {
        assert_eq!(label("party-hat"), "Party hat");
    }
}
