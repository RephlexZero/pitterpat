use pitterpat_core::glam::vec2;
use pitterpat_core::{moves::*, pet::*, raster::*, species::Species, wear::Accessory};
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scale = 95.0;
    let who: Vec<Species> = args[2].split(',').filter_map(Species::from_id).collect();
    let moods = [Mood::Idle, Mood::Nap, Mood::Play, Mood::Fidget, Mood::Happy];
    let shots = [0.35f32, 0.75, 1.15];
    let mut cells = vec![];
    for s in &who {
        for m in moods {
            for t in shots {
                let mut pet = Pet::new(*s, 0, Accessory::None, 5);
                let near = Input { pointer: Some(vec2(0.55, -0.75)), clicked: false };
                for _ in 0..60 {
                    pet.update(1.0 / 60.0, near);
                }
                pet.start(m);
                let t = if m == Mood::Idle || m == Mood::Nap { t * 3.0 } else { t };
                for _ in 0..(t * 60.0) as usize {
                    pet.update(1.0 / 60.0, near);
                }
                let mut c = Canvas::default();
                pet.draw(&mut c, scale, Outline::Sticker);
                cells.push(c);
            }
        }
    }
    let cols = moods.len() * shots.len();
    let (w, h) = (cells[0].width, cells[0].height);
    let (cw, ch, ox0, oy0) = (w * 7 / 10, h * 85 / 100, w * 15 / 100, h * 15 / 100);
    let lines = cells.len() / cols;
    let mut out = vec![0u8; cw * cols * ch * lines * 3];
    for (i, c) in cells.iter().enumerate() {
        let (ox, oy) = (i % cols * cw, i / cols * ch);
        for y in 0..ch {
            for x in 0..cw {
                let p = c.pixels[(y + oy0) * w + x + ox0];
                let a = p >> 24;
                let o = ((oy + y) * cw * cols + ox + x) * 3;
                let bg =
                    if (i % cols / 3).is_multiple_of(2) { [0x9Fu32, 0xB8, 0xC8] } else { [0x5B, 0x6F, 0x82] };
                for k in 0..3 {
                    out[o + k] = (((p >> (8 * k)) & 255) + bg[k] * (255 - a) / 255).min(255) as u8;
                }
            }
        }
    }
    let mut f = std::fs::File::create(&args[1]).unwrap();
    writeln!(f, "P6 {} {} 255", cw * cols, ch * lines).unwrap();
    f.write_all(&out).unwrap();
}
