use crate::policy::{ACT, OBS, Policy};
use crate::species::{Blueprint, GaitStyle, upper};
use glam::{Mat3, Quat, Vec3, vec3};

pub const POLICY_HZ: f32 = 60.0;
const SUBSTEPS: usize = 8;
const DT: f32 = 1.0 / (POLICY_HZ * SUBSTEPS as f32);
const GRAVITY: f32 = 18.0;
const FOOT_MASS: f32 = 0.04;
const LEG_STIFFNESS: f32 = 260.0;
const LEG_DAMPING: f32 = 7.0;
const LEG_LIMIT: f32 = 60.0;
const GROUND_STIFFNESS: f32 = 700.0;
const GROUND_DAMPING: f32 = 9.0;
const GRIP: f32 = 12.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Command {
    pub forward: f32,
    pub turn: f32,
    pub reach: Option<(usize, Vec3)>,
}

#[derive(Clone, Copy, Debug)]
pub struct Conditions {
    pub friction: f32,
    pub mass: f32,
}

impl Default for Conditions {
    fn default() -> Self {
        Conditions { friction: 1.0, mass: 1.0 }
    }
}

#[derive(Clone, Debug)]
pub struct Body {
    pub hips: [Vec3; 4],
    pub stand: f32,
    pub inertia: Vec3,
    pub biped: bool,
    pub gait: GaitStyle,
    pub sole: f32,
}

impl Body {
    pub fn new(b: &Blueprint) -> Body {
        let hips = std::array::from_fn(|leg| {
            let j = b.joints[upper(leg)] - b.centre;
            if b.biped { vec3(j.x, j.y, j.z) } else { j }
        });
        let size = vec3(0.36, 0.26, 0.30);
        Body {
            hips,
            stand: b.centre.z,
            inertia: vec3(
                size.y * size.y + size.z * size.z,
                size.x * size.x + size.z * size.z,
                size.x * size.x + size.y * size.y,
            ) / 5.0,
            biped: b.biped,
            gait: b.gait,
            sole: if b.biped { 0.09 } else { 0.0 },
        }
    }

    pub fn legs(&self) -> std::ops::Range<usize> {
        if self.biped { 2..4 } else { 0..4 }
    }
}

#[derive(Clone, Debug)]
pub struct Sim {
    pub position: Vec3,
    pub rotation: Quat,
    pub velocity: Vec3,
    pub spin: Vec3,
    pub feet: [Vec3; 4],
    pub feet_velocity: [Vec3; 4],
    pub contact: [f32; 4],
    pub phase: f32,
    pub action: [f32; ACT],
    pub command: Command,
    pub conditions: Conditions,
    pub effort: f32,
    pub slip: f32,
}

impl Sim {
    pub fn new(body: &Body, at: Vec3, heading: f32) -> Sim {
        let rotation = Quat::from_rotation_z(heading);
        let position = vec3(at.x, at.y, body.stand);
        Sim {
            position,
            rotation,
            velocity: Vec3::ZERO,
            spin: Vec3::ZERO,
            feet: std::array::from_fn(|i| (position + rotation * body.hips[i]).with_z(0.0)),
            feet_velocity: [Vec3::ZERO; 4],
            contact: [0.0; 4],
            phase: 0.0,
            action: [0.0; ACT],
            command: Command::default(),
            conditions: Conditions::default(),
            effort: 0.0,
            slip: 0.0,
        }
    }

    pub fn heading(&self) -> f32 {
        let f = self.rotation * Vec3::X;
        f.y.atan2(f.x)
    }

    pub fn upright(&self) -> f32 {
        (self.rotation * Vec3::Z).z
    }

    pub fn fallen(&self, body: &Body) -> bool {
        self.upright() < 0.55
            || self.position.z < body.stand * 0.45
            || self.position.z > body.stand + 1.2
            || !self.position.is_finite()
            || !self.rotation.is_finite()
    }

    pub fn observe(&self, body: &Body) -> [f32; OBS] {
        let inv = self.rotation.inverse();
        let up = inv * Vec3::Z;
        let v = inv * self.velocity;
        let w = inv * self.spin;
        let (s, c) = (self.phase * std::f32::consts::TAU).sin_cos();
        let mut o = [0.0; OBS];
        o[..3].copy_from_slice(&[up.x * 2.0, up.y * 2.0, 1.0 - up.z]);
        o[3..6].copy_from_slice(&(v * 0.4).to_array());
        o[6..9].copy_from_slice(&(w * 0.2).to_array());
        o[9] = (self.position.z - body.stand) * 6.0;
        o[10] = self.command.forward / body.gait.max_speed;
        o[11] = self.command.turn / body.gait.max_turn;
        o[12] = s;
        o[13] = c;
        for leg in body.legs() {
            let f = inv * (self.feet[leg] - self.position) - body.hips[leg];
            let f = f + Vec3::Z * (body.stand + body.hips[leg].z);
            o[14 + leg * 3..17 + leg * 3].copy_from_slice(&(f * 5.0).to_array());
            o[26 + leg] = self.contact[leg];
        }
        if let Some((paw, _)) = self.command.reach {
            o[30 + (paw & 1)] = 1.0;
        }
        o
    }

    pub fn step(&mut self, body: &Body, policy: &Policy) {
        let raw = policy.act(&self.observe(body));
        for (a, r) in self.action.iter_mut().zip(raw) {
            *a += (r - *a) * 0.4;
        }
        let g = &body.gait;
        let pace = (self.command.forward.abs() / g.max_speed).min(1.0);
        let moving = (self.command.forward.abs() / 0.5 + self.command.turn.abs() / 1.2).min(1.0);
        let hz = (g.slow_hz + (g.fast_hz - g.slow_hz) * pace.sqrt()) * (1.0 + 0.3 * self.action[0]);
        self.phase = (self.phase + hz / POLICY_HZ * moving).fract();
        let duty = (g.duty - 0.12 * pace).clamp(0.3, 0.75);
        let lift = g.lift * (1.0 + 0.6 * self.action[1]) * moving;

        let mut target = [Vec3::ZERO; 4];
        for leg in body.legs() {
            let blend = (pace * 1.6 - 0.3).clamp(0.0, 1.0);
            let learned = if leg == 0 { 0.0 } else { self.action[1 + leg] * 0.12 };
            let offset = g.walk[leg] + wrap(g.run[leg] - g.walk[leg]) * blend + learned;
            let phase = (self.phase + offset).rem_euclid(1.0);
            let hip = body.hips[leg];
            let sweep =
                vec3(self.command.forward - self.command.turn * hip.y, self.command.turn * hip.x, 0.0)
                    * (duty / hz);
            let sweep = sweep.clamp_length_max(0.38);
            let (along, up) = if phase < duty {
                (0.5 - phase / duty, 0.0)
            } else {
                let t = (phase - duty) / (1.0 - duty);
                let ease = t * t * (3.0 - 2.0 * t);
                (ease - 0.5, (t * std::f32::consts::PI).sin())
            };
            let r = &self.action[5 + leg * 3..8 + leg * 3];
            target[leg] = hip + sweep * along + vec3(r[0] * 0.10, r[1] * 0.07, r[2] * 0.08 + up * lift)
                - Vec3::Z * (body.stand + hip.z);
        }
        if let Some((paw, at)) = self.command.reach
            && !body.biped
        {
            target[paw & 1] = at;
        }

        self.effort = 0.0;
        self.slip = 0.0;
        for _ in 0..SUBSTEPS {
            self.substep(body, &target);
        }
        self.effort /= SUBSTEPS as f32;
        self.slip /= SUBSTEPS as f32;
    }

    fn substep(&mut self, body: &Body, target: &[Vec3; 4]) {
        let mass = self.conditions.mass;
        let mut force = Vec3::NEG_Z * GRAVITY * mass;
        let mut torque = Vec3::ZERO;
        for leg in body.legs() {
            let goal = self.position + self.rotation * target[leg];
            let arm = goal - self.position;
            let goal_velocity = self.velocity + self.spin.cross(arm);
            let push = ((goal - self.feet[leg]) * LEG_STIFFNESS
                + (goal_velocity - self.feet_velocity[leg]) * LEG_DAMPING)
                .clamp_length_max(LEG_LIMIT);
            self.effort += push.length_squared();
            force -= push;
            torque -= (self.feet[leg] - self.position).cross(push);

            let depth = -self.feet[leg].z;
            let mut foot_force = push - Vec3::Z * GRAVITY * FOOT_MASS;
            let mut load = 0.0;
            if depth > 0.0 {
                let v = self.feet_velocity[leg];
                load = (depth * GROUND_STIFFNESS - v.z * GROUND_DAMPING).max(0.0);
                let drag = (-v.with_z(0.0) * GRIP).clamp_length_max(load * self.conditions.friction);
                foot_force += drag + Vec3::Z * load;
                self.slip += v.truncate().length();
            }
            self.contact[leg] = if load > 0.5 { 1.0 } else { 0.0 };
            if body.sole > 0.0 && load > 0.0 {
                let up = self.rotation * Vec3::Z;
                let correct = up.cross(Vec3::Z) * 14.0 - self.spin.with_z(0.0) * 1.2;
                torque += correct.clamp_length_max(load * body.sole);
            }
            self.feet_velocity[leg] += foot_force / FOOT_MASS * DT;
        }
        self.velocity += force / mass * DT;
        let r = Mat3::from_quat(self.rotation);
        let local = r.transpose() * torque;
        self.spin += r * (local / (body.inertia * mass)) * DT;
        self.spin *= 1.0 - 0.4 * DT;
        self.position += self.velocity * DT;
        self.rotation = (Quat::from_scaled_axis(self.spin * DT) * self.rotation).normalize();
        for leg in body.legs() {
            self.feet[leg] += self.feet_velocity[leg] * DT;
        }
    }
}

fn wrap(x: f32) -> f32 {
    x - x.round()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species::Species;

    #[test]
    fn untrained_quadrupeds_can_at_least_stand_still() {
        for s in Species::ALL {
            let body = Body::new(&s.blueprint());
            let mut sim = Sim::new(&body, Vec3::ZERO, 0.0);
            for _ in 0..180 {
                sim.step(&body, &Policy::zero());
            }
            assert!(!sim.fallen(&body), "{} fell over", s.id());
            assert!(sim.velocity.length() < 0.1);
        }
    }

    #[test]
    fn heading_is_the_yaw_it_was_created_with() {
        let body = Body::new(&Species::Cat.blueprint());
        assert!((Sim::new(&body, Vec3::ZERO, 1.2).heading() - 1.2).abs() < 1e-4);
    }
}
