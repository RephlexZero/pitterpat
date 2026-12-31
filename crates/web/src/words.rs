use pitterpat_core::cursor::Cursor;
use pitterpat_core::den::Kind;
use pitterpat_core::look::Look;
use pitterpat_core::raster::Outline;
use pitterpat_core::wear::Accessory;

pub fn hiding(kind: Kind) -> &'static str {
    match kind {
        Kind::Box => "Hide in a box",
        Kind::Burrow => "Dig in and hide",
        Kind::Pond => "Dive out of sight",
        Kind::Ice => "Slip under the ice",
        Kind::Hay => "Hide in the hay",
        Kind::Mud => "Sink into the mud",
        Kind::Leaves => "Hide in the leaves",
        Kind::Weed => "Hide in the seaweed",
        Kind::Anemone => "Hide in the anemone",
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
        how: "Or open PowerShell, paste this and press Enter. Works on Windows 10 and 11, and needs no administrator rights.",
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

pub fn moved(from_store: bool) -> (&'static str, Option<(&'static str, &'static str)>) {
    match from_store {
        true => (
            "The settings now live inside Pitterpat itself, and your copy is from before that. The Microsoft Store brings you the new version by itself. If its page has an Update button, you can have it now. Until then, most settings are in the tray menu too.",
            Some(("Open the Microsoft Store", "https://apps.microsoft.com/detail/9PDSW1P0888D")),
        ),
        false => (
            "The settings now live inside Pitterpat itself, and your copy is from before that. Choose Update at the top of its tray menu. If that isn’t there, tick “Check for updates” in the same menu and wait a moment, or install it again as shown below, which keeps your settings.",
            None,
        ),
    }
}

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
    code + &look.dye_words()
}

pub fn wear_command(look: Look, cursor: Option<Cursor>) -> String {
    let wear = format!("pitterpat wear {}", short_code(look));
    cursor.map_or(wear.clone(), |c| format!("{wear}; pitterpat cursor {}", c.code()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitterpat_core::animals::Species;
    use pitterpat_core::dye::Tone;

    #[test]
    fn short_codes_mean_the_same_as_the_full_look() {
        for species in Species::ALL {
            for accessory in Accessory::ALL {
                for outline in Outline::ALL {
                    for (_, size) in SIZES {
                        let mut look = Look { species, coat: 1, accessory, size, outline, ..Look::default() };
                        assert_eq!(Look::parse(&short_code(look)), Ok(look));
                        look.dyes.put(Tone::Main, 0x7EC8E8);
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
