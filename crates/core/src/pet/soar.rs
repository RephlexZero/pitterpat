use super::{Pet, State, TICK, smooth};
use crate::glide::{Glide, Medium, Wish};
use crate::raster::Glyph;
use crate::rig::Pose;
use crate::sim::Sim;
use glam::{Quat, Vec2, Vec3, vec2, vec3};

const LEGS_OUT: f32 = 0.30;
const DIHEDRAL: f32 = 0.30;
const WINGSPAN: f32 = 1.65;
const TIED_FROM: f32 = 0.45;

impl Pet {
    pub(super) fn glides(&mut self) -> bool {
        let Some(g) = self.species.glide() else {
            return false;
        };
        let travels = self.state == State::Travel;
        let tied = self.leash.taut.then_some(self.leash.velocity);
        let gap = self.gap().unwrap_or(Vec2::ZERO);
        if self.glider.up && !travels {
            self.glider.give_up();
        } else if travels && !self.glider.up && self.is_worth_it(&g, gap, tied) {
            self.glider.set_off(self.sim.velocity.truncate(), self.sim.heading());
            self.airy = 0.0;
            self.rush = 0.0;
            for _ in 0..3 {
                self.scatter(Glyph::Dust);
            }
        }
        if self.glider.aloft <= 0.0 && !self.glider.up {
            return false;
        }
        let thrill = if self.thrill > 0.0 { 1.15 } else { 1.0 };
        let zest = self.zest() * self.temper.speed.clamp(0.3, 1.0) * thrill;
        self.glider.tick(&g, Wish { gap, zest, tied, stay: self.pointer.is_none() }, TICK);
        if !self.glider.up {
            return false;
        }
        let v = self.glider.velocity;
        let at = self.sim.position + v.extend(0.0) * TICK;
        self.sim = Sim::new(&self.body, at, self.glider.heading);
        self.sim.velocity = v.clamp_length_max(self.body.gait.max_speed).extend(0.0);
        true
    }

    fn is_worth_it(&self, g: &Glide, gap: Vec2, tied: Option<Vec2>) -> bool {
        match tied {
            Some(v) => v.length() > g.speed * TIED_FROM,
            None => gap.length() > g.from && self.clock > 0.12,
        }
    }

    pub(super) fn soaring_pose(&self, g: &Glide) -> Pose {
        let b = &self.model.blueprint;
        let s = &self.glider;
        let heading = Quat::from_rotation_z(self.sim.heading());
        let stroke = s.stroke();
        let under = b.mass.centre.with_z(0.0);
        let pitch = g.prone - s.nose.at;
        let bank = Quat::from_rotation_x(-s.bank.at);
        let mut pose = Pose::rest(b);
        pose.rotation = heading * bank * Quat::from_rotation_y(pitch);
        pose.position = heading * (b.centre - under);
        pose.head = heading
            * Quat::from_rotation_z(self.look[0].at * 0.5)
            * Quat::from_rotation_x(-s.bank.at * 0.3)
            * Quat::from_rotation_y((self.look[1].at * 0.5 - s.nose.at * 0.25).clamp(-0.45, 0.35));
        let landing = match g.medium {
            Medium::Air => smooth(1.0 - s.height / LEGS_OUT) * smooth(-s.climb * 4.0 + 0.2),
            Medium::Belly => 0.0,
        };
        let trail = match g.medium {
            Medium::Air => vec3(-0.07, 0.0, 0.05).lerp(vec3(0.07, 0.0, -0.01), landing),
            Medium::Belly => vec3(-0.10 + 0.03 * stroke * s.effort, 0.0, 0.10),
        };
        pose.wings = match g.medium {
            Medium::Air => {
                let fold = if s.is_rising_wing() { 0.40 * (1.0 - stroke.abs()) } else { 0.0 };
                let beat = DIHEDRAL + stroke * (0.35 + 0.65 * s.effort) * s.effort.min(1.0);
                [vec2(beat, WINGSPAN - fold * s.effort); 2]
            }
            Medium::Belly => {
                let row = 0.12 + 0.55 * stroke * s.effort;
                [vec2(row - s.bank.at * 0.5, 0.62), vec2(row + s.bank.at * 0.5, 0.62)]
            }
        };
        pose.tail[0].x += -0.12 - 0.5 * s.nose.at.max(0.0);
        pose.stretch = 1.0 - 0.02 * stroke * s.effort;

        pose.feet =
            std::array::from_fn(|leg| pose.position + pose.rotation * (b.foot(leg) + trail - b.centre));
        let bob = match g.medium {
            Medium::Air => -0.028 * stroke * s.effort,
            Medium::Belly => 0.0,
        };
        let low = self.lowest(&pose);
        let up = match g.medium {
            Medium::Air => (s.height + bob).max(-low),
            Medium::Belly => s.height - low,
        };
        pose.position.z += up;
        pose.feet = pose.feet.map(|f| (f + Vec3::Z * up).with_z((f.z + up).max(0.0)));
        pose
    }
}
