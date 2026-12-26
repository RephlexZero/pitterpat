use pitterpat_core::glam::Quat;
use pitterpat_core::{model::Model, raster::*, rig::Pose, species::Species, wear::Accessory};
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let scale: f32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(120.0);
    let only = args.get(3).and_then(|s| Species::from_id(s));
    let yaws = [-90.0f32, -45.0, 0.0, 135.0];
    let mut rows = vec![];
    for s in Species::ALL {
        if only.is_some_and(|o| o != s) {
            continue;
        }
        let coats = s.blueprint().coats.len();
        let picks: Vec<(usize, Accessory)> = if only.is_some() {
            (0..coats.max(8)).map(|i| (i, Accessory::ALL[i % 8])).collect()
        } else {
            vec![(0, Accessory::None)]
        };
        for (coat, acc) in picks {
            let t = std::time::Instant::now();
            let m = Model::build(s, coat, acc);
            let built = t.elapsed();
            let mut row = vec![];
            let t = std::time::Instant::now();
            for yaw in yaws {
                let mut pose = Pose::rest(&m.blueprint);
                let q = Quat::from_rotation_z(yaw.to_radians());
                pose.position = q * pose.position;
                pose.rotation = q;
                pose.head = q;
                pose.feet = pose.feet.map(|f| q * f);
                let mut c = Canvas::default();
                c.draw(&m, &pose, &Shot { scale, outline: Outline::Sticker, shadow: true, ghost: 1.0 });
                row.push(c);
            }
            eprintln!(
                "{} {} tris, build {:?}, draw {:?}",
                s.id(),
                m.body.triangles.len(),
                built,
                t.elapsed() / 4
            );
            rows.push(row);
        }
    }
    let per = 2;
    let (w, h) = (rows[0][0].width, rows[0][0].height);
    let cols = 4 * per;
    let lines = rows.len().div_ceil(per);
    let mut out = vec![0u8; w * cols * h * lines * 3];
    for (r, row) in rows.iter().enumerate() {
        for (i, c) in row.iter().enumerate() {
            let (ox, oy) = ((r % per * 4 + i) * w, r / per * h);
            for y in 0..h {
                for x in 0..w {
                    let p = c.pixels[y * w + x];
                    let a = p >> 24;
                    let o = ((oy + y) * w * cols + ox + x) * 3;
                    for (k, bg) in [0xE8u32, 0xEE, 0xF2].into_iter().enumerate() {
                        out[o + k] = (((p >> (8 * k)) & 255) + bg * (255 - a) / 255).min(255) as u8;
                    }
                }
            }
        }
    }
    let mut f = std::fs::File::create(&args[1]).unwrap();
    writeln!(f, "P6 {} {} 255", w * cols, h * lines).unwrap();
    f.write_all(&out).unwrap();
}
