use pitterpat_core::glam::{Vec3, vec3};
use pitterpat_core::policy::Policy;
use pitterpat_core::sim::{Body, Command, Conditions, POLICY_HZ, Sim};

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }

    pub fn normal(&mut self) -> f32 {
        let r = (-2.0 * self.unit().max(1e-7).ln()).sqrt();
        r * (std::f32::consts::TAU * self.unit()).cos()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Report {
    pub score: f32,
    pub tracking: f32,
    pub falls: f32,
}

const SECONDS: f32 = 7.0;

pub fn run(body: &Body, policy: &Policy, seed: u64) -> Report {
    let mut rng = Rng::new(seed);
    let mut sim = Sim::new(body, Vec3::ZERO, rng.range(-3.0, 3.0));
    sim.conditions = Conditions { friction: rng.range(0.7, 1.3), mass: rng.range(0.85, 1.15) };
    sim.phase = rng.unit();
    let g = body.gait;
    let steps = (SECONDS * POLICY_HZ) as usize;
    let (mut until_command, mut until_push) = (0usize, rng.range(40.0, 160.0) as usize);
    let mut reach_left = 0usize;
    let mut goal = Command::default();
    let mut total = 0.0;
    let mut error = 0.0;
    let mut last = sim.action;
    let mut alive = 0;
    for _ in 0..steps {
        if until_command == 0 {
            until_command = rng.range(50.0, 130.0) as usize;
            let roll = rng.unit();
            goal.forward = if roll < 0.28 { 0.0 } else { g.max_speed * rng.range(0.12, 1.0) };
            goal.turn = if roll > 0.2 && rng.unit() < 0.35 { 0.0 } else { g.max_turn * rng.range(-0.9, 0.9) };
            if goal.forward > g.max_speed * 0.6 {
                goal.turn *= 0.5;
            }
            goal.reach = None;
            if roll < 0.12 && !body.biped {
                let paw = (rng.next() & 1) as usize;
                let side = if paw == 0 { 1.0 } else { -1.0 };
                let at = vec3(rng.range(0.28, 0.42), side * rng.range(0.02, 0.2), rng.range(-0.1, 0.12));
                goal.reach = Some((paw, at));
                goal.turn = 0.0;
                reach_left = rng.range(14.0, 34.0) as usize;
            }
        }
        until_command -= 1;
        if reach_left > 0 {
            reach_left -= 1;
            if reach_left == 0 {
                goal.reach = None;
            }
        }
        if until_push == 0 {
            until_push = rng.range(80.0, 220.0) as usize;
            sim.velocity += vec3(rng.range(-0.8, 0.8), rng.range(-0.8, 0.8), 0.0);
        }
        until_push -= 1;
        sim.command.forward += (goal.forward - sim.command.forward) * 0.12;
        sim.command.turn += (goal.turn - sim.command.turn) * 0.15;
        sim.command.reach = goal.reach;
        sim.step(body, policy);
        if sim.fallen(body) {
            break;
        }
        alive += 1;
        let (r, e) = reward(body, &sim, &last);
        total += r;
        error += e;
        last = sim.action;
    }
    Report {
        score: total / steps as f32,
        tracking: error / alive.max(1) as f32,
        falls: if alive < steps { 1.0 } else { 0.0 },
    }
}

fn reward(body: &Body, sim: &Sim, last: &[f32]) -> (f32, f32) {
    let heading = pitterpat_core::glam::Quat::from_rotation_z(-sim.heading());
    let v = heading * sim.velocity;
    let g = body.gait;
    let off = ((v.x - sim.command.forward).powi(2) + v.y * v.y).sqrt();
    let turn_off = sim.spin.z - sim.command.turn;
    let pace = (sim.command.forward / g.max_speed).clamp(0.0, 1.0);
    let airborne = body.legs().all(|l| sim.contact[l] == 0.0);
    let twitch: f32 = sim.action.iter().zip(last).map(|(a, b)| (a - b) * (a - b)).sum();
    let wobble = sim.spin.truncate().length_squared();
    let height = (sim.position.z - body.stand) / body.stand;
    let r = 1.0 * (-off * off * 1.6).exp()
        + 0.25 * (-off * 0.9).exp()
        + 0.4 * (-turn_off * turn_off * 0.5).exp()
        + 0.5 * (-turn_off.abs() * 0.5).exp()
        + 0.25 * sim.upright()
        + 0.35 * g.bounce * pace * if airborne { 1.0 } else { 0.0 }
        - 0.30 * (1.0 - g.bounce * pace) * height.abs().min(1.0)
        - 0.05 * (1.0 - 0.7 * g.bounce) * sim.velocity.z.powi(2).min(4.0)
        - 0.020 * wobble.min(20.0)
        - 0.10 * sim.slip.min(4.0)
        - 0.00012 * sim.effort.min(3000.0)
        - 0.35 * twitch.min(2.0);
    (r, off)
}
