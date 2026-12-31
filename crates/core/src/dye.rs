use crate::anatomy::{Coat, rgb};
use glam::{Mat3, Vec3, Vec3Swizzles, vec3};

const NEAR: f32 = 0.09;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Main,
    Pale,
    Marks,
    Detail,
    Wear,
    Trim,
}

impl Tone {
    pub const ALL: [Tone; 6] = [Tone::Main, Tone::Pale, Tone::Marks, Tone::Detail, Tone::Wear, Tone::Trim];
    pub const COAT: [Tone; 4] = [Tone::Main, Tone::Pale, Tone::Marks, Tone::Detail];
    pub const ACCESSORY: [Tone; 2] = [Tone::Wear, Tone::Trim];

    pub fn id(self) -> &'static str {
        match self {
            Tone::Main => "main",
            Tone::Pale => "pale",
            Tone::Marks => "marks",
            Tone::Detail => "detail",
            Tone::Wear => "wear",
            Tone::Trim => "trim",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Dyes([Option<u32>; Tone::ALL.len()]);

impl Dyes {
    pub fn get(&self, tone: Tone) -> Option<u32> {
        self.0[tone as usize]
    }

    pub fn put(&mut self, tone: Tone, hex: u32) {
        self.0[tone as usize] = Some(hex & 0xFF_FFFF);
    }

    pub fn wash(&mut self, tones: &[Tone]) {
        tones.iter().for_each(|t| self.0[*t as usize] = None);
    }

    pub fn has_any(&self, tones: &[Tone]) -> bool {
        tones.iter().any(|t| self.get(*t).is_some())
    }

    pub fn words(&self) -> impl Iterator<Item = String> {
        let dyes = *self;
        Tone::ALL.into_iter().filter_map(move |t| Some(format!("{}-{:06x}", t.id(), dyes.get(t)?)))
    }

    pub fn learn(&mut self, word: &str) -> bool {
        let dye = word.split_once('-').and_then(|(id, hex)| {
            let tone = Tone::ALL.into_iter().find(|t| t.id().eq_ignore_ascii_case(id))?;
            Some((tone, parse(hex)?))
        });
        if let Some((tone, hex)) = dye {
            self.put(tone, hex);
        }
        dye.is_some()
    }

    pub fn coat(&self, coat: Coat) -> Coat {
        let [main, pale, marks, detail] = Tone::COAT.map(|t| self.get(t));
        let light = pale.unwrap_or(coat.light);
        let follow = |own: u32| main.map_or(own, |new| hex(shade(rgb(coat.fur), rgb(new), rgb(own))));
        let accent = if coat.accent == coat.light { light } else { follow(coat.accent) };
        Coat {
            fur: main.unwrap_or(coat.fur),
            light,
            dark: marks.unwrap_or_else(|| follow(coat.dark)),
            accent: detail.unwrap_or(accent),
            ..coat
        }
    }

    pub fn accessory(&self, own: Vec3, [wear, trim]: [Option<Vec3>; 2]) -> Vec3 {
        let follows = |of: &Vec3| own == *of || is_shade(*of, own);
        let base = wear.filter(follows).map(|w| (w, Tone::Wear));
        let base = base.or_else(|| trim.filter(follows).map(|t| (t, Tone::Trim)));
        base.and_then(|(old, tone)| Some(shade(old, rgb(self.get(tone)?), own))).unwrap_or(own)
    }
}

pub fn leading(colours: impl Iterator<Item = (Vec3, f32)>) -> [Option<Vec3>; 2] {
    let mut sizes: Vec<(Vec3, f32)> = Vec::new();
    for (colour, size) in colours {
        match sizes.iter_mut().find(|(c, _)| *c == colour) {
            Some((_, sum)) => *sum += size,
            None => sizes.push((colour, size)),
        }
    }
    sizes.sort_by(|a, b| b.1.total_cmp(&a.1));
    let wear = sizes.first().map(|s| s.0);
    let trim = wear.and_then(|w| sizes.iter().map(|s| s.0).find(|c| *c != w && !is_shade(w, *c)));
    [wear, trim]
}

pub fn parse(text: &str) -> Option<u32> {
    let text = text.trim().trim_start_matches('#');
    let is_colour = text.len() == 6 && text.bytes().all(|b| b.is_ascii_hexdigit());
    u32::from_str_radix(text, 16).ok().filter(|_| is_colour)
}

pub fn hex(c: Vec3) -> u32 {
    let [r, g, b] = (c.clamp(Vec3::ZERO, Vec3::ONE) * 255.0).round().to_array().map(|v| v as u32);
    r << 16 | g << 8 | b
}

fn is_shade(of: Vec3, c: Vec3) -> bool {
    let apart = oklab(of) - oklab(c);
    apart.yz().length() < NEAR
}

fn shade(old: Vec3, new: Vec3, own: Vec3) -> Vec3 {
    if own == old {
        return new;
    }
    if !is_shade(old, own) {
        return own;
    }
    let (from, to, c) = (oklab(old), oklab(new), oklab(own));
    let ratio = c.x / from.x.max(0.05);
    srgb(to * ratio)
}

fn cones() -> Mat3 {
    Mat3::from_cols(
        vec3(0.412_221_47, 0.211_903_5, 0.088_302_46),
        vec3(0.536_332_54, 0.680_699_5, 0.281_718_84),
        vec3(0.051_445_995, 0.107_396_96, 0.629_978_7),
    )
}

fn opponents() -> Mat3 {
    Mat3::from_cols(
        vec3(0.210_454_26, 1.977_998_5, 0.025_904_037),
        vec3(0.793_617_8, -2.428_592_2, 0.782_771_77),
        vec3(-0.004_072_047, 0.450_593_7, -0.808_675_77),
    )
}

fn oklab(c: Vec3) -> Vec3 {
    let linear = c.map(|v| if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) });
    opponents() * (cones() * linear).map(f32::cbrt)
}

fn srgb(lab: Vec3) -> Vec3 {
    let linear = cones().inverse() * (opponents().inverse() * lab).map(|v| v * v * v);
    linear
        .clamp(Vec3::ZERO, Vec3::ONE)
        .map(|v| if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animals::Species;

    #[test]
    fn colours_survive_the_trip_through_oklab() {
        for own in [0x000000, 0xFFFFFF, 0xF9A877, 0x3FA7D6, 0x123456] {
            assert_eq!(hex(srgb(oklab(rgb(own)))), own, "{own:06x}");
        }
    }

    #[test]
    fn only_whole_colours_are_read() {
        assert_eq!(parse("#7EC8e8"), Some(0x7EC8E8));
        for junk in ["", "fff", "7ec8e", "7ec8e8f", "+ec8e8", "blue12", "éé1"] {
            assert_eq!(parse(junk), None, "{junk}");
        }
    }

    #[test]
    fn no_dye_changes_nothing() {
        for species in Species::ALL {
            let b = species.blueprint();
            for coat in b.coats {
                let same = Dyes::default().coat(*coat);
                let tones = |c: &Coat| [c.fur, c.light, c.dark, c.accent];
                assert_eq!(tones(&same), tones(coat), "{} {}", coat.name, species.id());
            }
        }
    }

    #[test]
    fn stripes_follow_the_fur_until_they_have_a_colour_of_their_own() {
        let ginger = Species::Cat.blueprint().coats[0];
        let mut dyes = Dyes::default();
        dyes.put(Tone::Main, 0x7EC8E8);
        let blue = dyes.coat(ginger);
        let [r, _, b] = rgb(blue.dark).to_array();
        assert!(blue.fur == 0x7EC8E8 && b > r + 0.1, "the stripes stayed {:06x}", blue.dark);
        dyes.put(Tone::Marks, 0x112233);
        assert_eq!(dyes.coat(ginger).dark, 0x112233);
    }
}
