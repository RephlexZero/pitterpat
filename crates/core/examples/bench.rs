use pitterpat_core::{model::Model, raster::*, rig::Pose, species::Species, wear::Accessory};
use std::time::Instant;

fn main() {
    let m = Model::build(Species::Cat, 0, Accessory::Scarf);
    println!("{} vertices, {} triangles", m.body.vertices.len(), m.body.triangles.len());
    let pose = Pose::rest(&m.blueprint);
    for scale in [60.0, 90.0, 160.0] {
        for outline in [Outline::Sticker, Outline::None] {
            let mut c = Canvas::default();
            let shot = Shot { scale, outline, shadow: true, ghost: 1.0 };
            c.draw(&m, &pose, &shot);
            let t = Instant::now();
            for _ in 0..500 {
                c.draw(&m, &pose, &shot);
            }
            println!(
                "scale {scale} {outline:?}: {:?} per frame, {}x{}",
                t.elapsed() / 500,
                c.width,
                c.height
            );
        }
    }
}
