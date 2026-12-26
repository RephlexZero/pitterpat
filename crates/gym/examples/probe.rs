use pitterpat_core::glam::{Vec3, vec3};
use pitterpat_core::{policy::Policy, sim::*, species::Species};

fn main() {
    for s in Species::ALL {
        let Ok(bytes) = std::fs::read(format!("assets/gaits/{}.gait", s.id())) else { continue };
        let p = Policy::decode(&bytes).unwrap();
        let body = Body::new(&s.blueprint());
        println!("{}", s.id());
        for (f, t, reach) in [
            (0.0, 0.0, false),
            (0.0, 0.9, false),
            (0.0, 0.0, true),
            (0.25, 0.0, false),
            (0.5, 0.3, false),
            (1.0, 0.0, false),
            (1.0, 0.45, false),
        ] {
            let mut sim = Sim::new(&body, Vec3::ZERO, 0.0);
            let (mut n, mut err, mut yaw, mut air, mut z) = (0, 0.0, 0.0, 0, (9.0f32, -9.0f32));
            for i in 0..300 {
                let k = (i as f32 / 20.0).min(1.0);
                sim.command = Command {
                    forward: f * body.gait.max_speed * k,
                    turn: t * body.gait.max_turn * k,
                    reach: (reach && i % 60 > 30).then_some((i / 60 % 2, vec3(0.35, 0.1, 0.0))),
                };
                sim.step(&body, &p);
                if sim.fallen(&body) {
                    break;
                }
                n += 1;
                if i > 60 {
                    let v = pitterpat_core::glam::Quat::from_rotation_z(-sim.heading()) * sim.velocity;
                    err += v.x;
                    yaw += sim.spin.z;
                    if body.legs().all(|l| sim.contact[l] == 0.0) {
                        air += 1;
                    }
                    z = (z.0.min(sim.position.z), z.1.max(sim.position.z));
                }
            }
            let m = (n - 61).max(1) as f32;
            println!(
                "  fwd {:.2} turn {:.2} reach {reach:5} | lasted {n:3} speed {:.2} yaw {:.2} air {:.0}% z {:.2}..{:.2} stand {:.2}",
                f * body.gait.max_speed,
                t * body.gait.max_turn,
                err / m,
                yaw / m,
                air as f32 / m * 100.0,
                z.0,
                z.1,
                body.stand
            );
        }
    }
}
