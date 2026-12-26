use crate::settings::Settings;
use crate::{autostart, pointer};
use pitterpat_core::cursor::{Colour, Cursor, Shape};
use pitterpat_core::look::Look;
use pitterpat_core::pet::Pet;
use pitterpat_core::raster::{Canvas, Outline};
use pitterpat_core::species::Species;
use pitterpat_core::wear::Accessory;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Order {
    Wear(Look),
    Point(Option<Cursor>),
    Sound(bool),
    Pause(bool),
    StartWithComputer(bool),
    Quit,
}

#[derive(Clone, Debug)]
pub enum Item {
    Line,
    Group(String, Vec<Item>),
    Pick(String, bool, Order),
    Tick(String, bool, Order),
    Act(String, Order),
}

pub fn build(s: &Settings) -> Vec<Item> {
    let look = s.look;
    let coats = look.species.blueprint().coats;
    let animals = Species::ALL
        .into_iter()
        .map(|a| {
            let new = Look { species: a, coat: 0, ..look };
            Item::Pick(title(a.id()), a == look.species, Order::Wear(new))
        })
        .collect();
    let coat = coats
        .iter()
        .enumerate()
        .map(|(i, c)| {
            Item::Pick(title(c.name), i == look.coat % coats.len(), Order::Wear(Look { coat: i, ..look }))
        })
        .collect();
    let wear = Accessory::ALL
        .into_iter()
        .map(|a| Item::Pick(title(a.id()), a == look.accessory, Order::Wear(Look { accessory: a, ..look })))
        .collect();
    let size = [("Tiny", 64), ("Small", 80), ("Medium", 96), ("Large", 128), ("Huge", 176)]
        .into_iter()
        .map(|(n, px)| Item::Pick(n.into(), px == look.size, Order::Wear(Look { size: px, ..look })))
        .collect();
    let outline = Outline::ALL
        .into_iter()
        .map(|o| Item::Pick(title(o.id()), o == look.outline, Order::Wear(Look { outline: o, ..look })))
        .collect();
    let starts = autostart::enabled();
    let mut menu = vec![
        Item::Group("Animal".into(), animals),
        Item::Group("Coat".into(), coat),
        Item::Group("Accessory".into(), wear),
        Item::Group("Size".into(), size),
        Item::Group("Outline".into(), outline),
        Item::Line,
        Item::Tick("Sounds".into(), s.sound, Order::Sound(!s.sound)),
        Item::Tick("Start with computer".into(), starts, Order::StartWithComputer(!starts)),
        Item::Tick("Pause".into(), s.paused, Order::Pause(!s.paused)),
        Item::Line,
        Item::Act("Quit".into(), Order::Quit),
    ];
    if pointer::SUPPORTED {
        menu.insert(5, Item::Group("Cursor".into(), cursors(s.cursor)));
    }
    menu
}

fn cursors(now: Option<Cursor>) -> Vec<Item> {
    let mut items = vec![Item::Pick("Normal".into(), now.is_none(), Order::Point(None))];
    for shape in Shape::ALL {
        items.push(Item::Line);
        for colour in Colour::ALL {
            let c = Cursor { shape, colour };
            let name = format!("{} {}", title(colour.id()), shape.id());
            items.push(Item::Pick(name, now == Some(c), Order::Point(Some(c))));
        }
    }
    items
}

pub fn title(id: &str) -> String {
    let mut out = String::new();
    for (i, word) in id.split('-').enumerate() {
        if i > 0 {
            out.push(' ');
            out.push_str(word);
        } else {
            out.extend(word.chars().next().map(|c| c.to_ascii_uppercase()));
            out.push_str(word.get(1..).unwrap_or(""));
        }
    }
    out
}

pub fn icon(look: Look, side: usize) -> Vec<u32> {
    let pet = Pet::new(look.species, look.coat, look.accessory, 3);
    let mut canvas = Canvas::default();
    pet.draw_portrait(&mut canvas, side as f32 * 1.12, look.outline);
    let [x0, y0, x1, y1] = canvas.solid_bounds();
    let cx = (x0 + x1) as i64 / 2;
    let top = (y0 as i64 - 1).max((y0 + y1) as i64 / 2 - side as i64 / 2);
    let mut out = vec![0; side * side];
    for y in 0..side as i64 {
        for x in 0..side as i64 {
            let (sx, sy) = (cx - side as i64 / 2 + x, top + y);
            if (0..canvas.width as i64).contains(&sx) && (0..canvas.height as i64).contains(&sy) {
                out[(y * side as i64 + x) as usize] = canvas.pixels[sy as usize * canvas.width + sx as usize];
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exactly_one_choice_is_picked_in_every_group() {
        let s = Settings::default();
        for item in build(&s) {
            if let Item::Group(name, items) = item {
                let picked = items.iter().filter(|i| matches!(i, Item::Pick(_, true, _))).count();
                assert_eq!(picked, 1, "{name}");
            }
        }
    }

    #[test]
    fn icons_fill_a_good_part_of_the_square() {
        for species in Species::ALL {
            let look = Look { species, ..Look::default() };
            let filled = icon(look, 32).iter().filter(|p| **p >> 24 > 128).count();
            assert!(filled > 250, "{} {filled}", species.id());
        }
    }

    #[test]
    fn titles_read_well() {
        assert_eq!(title("party-hat"), "Party hat");
    }
}
