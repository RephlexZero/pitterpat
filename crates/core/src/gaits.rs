use crate::animals::Species;
use crate::policy::Policy;

macro_rules! gait {
    ($name:literal) => {
        include_bytes!(concat!("../../../assets/gaits/", $name, ".gait"))
    };
}

pub fn trained(species: Species) -> Policy {
    let bytes: &[u8] = match species {
        Species::Cat => gait!("cat"),
        Species::Shiba => gait!("shiba"),
        Species::Fox => gait!("fox"),
        Species::Bunny => gait!("bunny"),
        Species::Panda => gait!("panda"),
        Species::Capybara => gait!("capybara"),
        Species::Axolotl => gait!("axolotl"),
        Species::Frog => gait!("frog"),
        Species::Duck => gait!("duck"),
        Species::Penguin => gait!("penguin"),
        Species::Wolf => gait!("wolf"),
        Species::Stoat => gait!("stoat"),
        Species::Ferret => gait!("ferret"),
        Species::Mouse => gait!("mouse"),
        Species::Rat => gait!("rat"),
        Species::Hedgehog => gait!("hedgehog"),
        Species::Birb => gait!("birb"),
        Species::Parrot => gait!("parrot"),
    };
    Policy::decode(bytes).unwrap_or_else(Policy::zero)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Body, Command, Sim};
    use glam::Vec3;

    fn walk(species: Species, forward: f32, turn: f32) -> (Sim, Body, f32) {
        let body = Body::new(&species.blueprint());
        let policy = trained(species);
        let mut sim = Sim::new(&body, Vec3::ZERO, 0.0);
        let mut turned = 0.0;
        for i in 0..240 {
            let ease = (i as f32 / 30.0).min(1.0);
            let goal = Command { forward: forward * ease, turn: turn * ease };
            sim.steer(&body, goal);
            sim.step(&body, &policy);
            turned += sim.spin.z / crate::sim::POLICY_HZ;
            assert!(!sim.fallen(&body), "{} fell at step {i}", species.id());
        }
        (sim, body, turned)
    }

    #[test]
    fn trained_animals_walk_and_run_where_they_are_told() {
        for s in Species::ALL {
            for pace in [0.3, 0.6, 0.95] {
                let want = s.blueprint().gait.max_speed * pace;
                let (sim, _, _) = walk(s, want, 0.0);
                let went = sim.position.truncate().length() / 3.75;
                assert!(
                    went > want * 0.65 && went < want * 1.35,
                    "{} asked for {want:.2} got {went:.2}",
                    s.id()
                );
            }
        }
    }

    #[test]
    fn trained_animals_turn_both_ways_on_the_spot() {
        for s in Species::ALL {
            let turn = s.blueprint().gait.max_turn * 0.6;
            assert!(walk(s, 0.0, turn).2 > 1.2, "{} left", s.id());
            assert!(walk(s, 0.0, -turn).2 < -1.2, "{} right", s.id());
        }
    }
}
