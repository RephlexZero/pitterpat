use crate::species::*;
use glam::{Affine3A, Mat3, Quat, Vec2, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Eyes {
    #[default]
    Open,
    Happy,
    Asleep,
}

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub position: Vec3,
    pub rotation: Quat,
    pub bend: Vec2,
    pub head: Quat,
    pub ears: [Vec2; 2],
    pub tail: [Vec2; TAIL_LINKS],
    pub wings: [f32; 2],
    pub feet: [Vec3; 4],
    pub stretch: f32,
    pub eyes: Eyes,
    pub eye_open: f32,
    pub mouth: f32,
    pub tongue: f32,
    pub prop: f32,
}

impl Pose {
    pub fn rest(b: &Blueprint) -> Pose {
        Pose {
            position: b.centre,
            rotation: Quat::IDENTITY,
            bend: Vec2::ZERO,
            head: Quat::IDENTITY,
            ears: [Vec2::ZERO; 2],
            tail: [Vec2::ZERO; TAIL_LINKS],
            wings: [0.0; 2],
            feet: b.feet,
            stretch: 1.0,
            eyes: Eyes::Open,
            eye_open: 1.0,
            mouth: 0.0,
            tongue: 0.0,
            prop: 0.0,
        }
    }

    pub fn lerp(&self, to: &Pose, t: f32) -> Pose {
        let f = |a: f32, b: f32| a + (b - a) * t;
        let v = |a: [Vec2; 2], b: [Vec2; 2]| [a[0].lerp(b[0], t), a[1].lerp(b[1], t)];
        Pose {
            position: self.position.lerp(to.position, t),
            rotation: self.rotation.slerp(to.rotation, t),
            bend: self.bend.lerp(to.bend, t),
            head: self.head.slerp(to.head, t),
            ears: v(self.ears, to.ears),
            tail: std::array::from_fn(|i| self.tail[i].lerp(to.tail[i], t)),
            wings: [f(self.wings[0], to.wings[0]), f(self.wings[1], to.wings[1])],
            feet: std::array::from_fn(|i| self.feet[i].lerp(to.feet[i], t)),
            stretch: f(self.stretch, to.stretch),
            eyes: if t < 0.5 { self.eyes } else { to.eyes },
            eye_open: f(self.eye_open, to.eye_open),
            mouth: f(self.mouth, to.mouth),
            tongue: f(self.tongue, to.tongue),
            prop: f(self.prop, to.prop),
        }
    }

    pub fn apart(&self, from: &Pose) -> f32 {
        if self.eyes != from.eyes {
            return f32::MAX;
        }
        let turn = |a: Quat, b: Quat| a.angle_between(b) * 0.4;
        let bend = |a: Vec2, b: Vec2| a.distance(b) * 0.3;
        let slide = |a: f32, b: f32| (a - b).abs() * 0.3;
        let mut most = self.position.distance(from.position);
        for d in [
            turn(self.rotation, from.rotation),
            turn(self.head, from.head),
            bend(self.bend, from.bend),
            bend(self.ears[0], from.ears[0]),
            bend(self.ears[1], from.ears[1]),
            slide(self.wings[0], from.wings[0]),
            slide(self.wings[1], from.wings[1]),
            slide(self.stretch, from.stretch),
            slide(self.eye_open, from.eye_open),
            slide(self.mouth, from.mouth),
            slide(self.tongue, from.tongue),
            slide(self.prop, from.prop),
        ] {
            most = most.max(d);
        }
        let tail: f32 = self.tail.iter().zip(&from.tail).map(|(a, b)| bend(*a, *b)).sum();
        let feet = self.feet.iter().zip(&from.feet).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
        most.max(tail).max(feet)
    }

    pub fn shifted(mut self, by: Vec3) -> Pose {
        self.position += by;
        for f in &mut self.feet {
            *f += by;
        }
        self
    }

    pub fn is_finite(&self) -> bool {
        self.position.is_finite()
            && self.rotation.is_finite()
            && self.head.is_finite()
            && self.feet.iter().all(|f| f.is_finite())
    }

    pub fn bones(&self, b: &Blueprint) -> [Affine3A; BONES] {
        let mut m = [Affine3A::IDENTITY; BONES];
        let wide = self.stretch.max(0.3).sqrt().recip();
        let squash = Vec3::new(wide, wide, self.stretch);
        let half = |sign: f32| {
            Affine3A::from_rotation_translation(self.rotation, self.position)
                * Affine3A::from_scale(squash)
                * Affine3A::from_quat(
                    Quat::from_rotation_z(self.bend.y * 0.5 * sign)
                        * Quat::from_rotation_y(self.bend.x * 0.5 * sign),
                )
                * Affine3A::from_translation(-b.centre)
        };
        m[HIPS] = half(-1.0);
        m[CHEST] = half(1.0);
        let neck = m[CHEST].transform_point3(b.joints[HEAD]);
        m[HEAD] = Affine3A::from_scale_rotation_translation(squash, self.head, neck)
            * Affine3A::from_translation(-b.joints[HEAD]);
        for (i, bone) in [EAR_L, EAR_R].into_iter().enumerate() {
            m[bone] = m[HEAD]
                * about(
                    b.joints[bone],
                    Quat::from_rotation_x(self.ears[i].y) * Quat::from_rotation_y(self.ears[i].x),
                );
        }
        let mut parent = m[HIPS];
        for i in 0..TAIL_LINKS {
            parent *= about(
                b.joints[TAIL + i],
                Quat::from_rotation_z(self.tail[i].y) * Quat::from_rotation_y(self.tail[i].x),
            );
            m[TAIL + i] = parent;
        }
        for (i, bone) in [WING_L, WING_R].into_iter().enumerate() {
            let side = if i == 0 { 1.0 } else { -1.0 };
            m[bone] = m[CHEST] * about(b.joints[bone], Quat::from_rotation_x(self.wings[i] * side));
        }

        let bx = self.rotation * Vec3::X;
        let by = self.rotation * Vec3::Y;
        for leg in 0..4 {
            let rest_hip = b.joints[upper(leg)];
            let rest_knee = b.joints[lower(leg)];
            let hip = m[if leg < 2 && !b.biped { CHEST } else { HIPS }].transform_point3(rest_hip);
            let foot = self.feet[leg];
            let (l1, l2) = (rest_hip.z - rest_knee.z, rest_knee.z);
            let reach = foot - hip;
            let dist = reach.length().max(1e-4);
            let s = (dist / (l1 + l2)).max(1.0) * 1.005;
            let (l1s, l2s) = (l1 * s, l2 * s);
            let along = ((l1s * l1s - l2s * l2s + dist * dist) / (2.0 * dist)).clamp(-l1s, l1s);
            let out = (l1s * l1s - along * along).max(0.0).sqrt().min(l1 * 0.7);
            let dir = reach / dist;
            let forward = if leg < 2 { -bx } else { bx };
            let bow = (forward - dir * forward.dot(dir)).normalize_or(forward);
            let knee = hip + dir * along + bow * out;
            m[upper(leg)] = strut(knee, hip, l1, bx, by, rest_knee);
            m[lower(leg)] = strut(foot, knee, l2, bx, by, rest_knee.with_z(0.0));
        }
        m
    }
}

fn about(joint: Vec3, q: Quat) -> Affine3A {
    Affine3A::from_translation(joint) * Affine3A::from_quat(q) * Affine3A::from_translation(-joint)
}

fn strut(low: Vec3, high: Vec3, rest: f32, bx: Vec3, by: Vec3, rest_low: Vec3) -> Affine3A {
    let z = (high - low) / rest;
    let n = z.normalize_or(Vec3::Z);
    let level = |axis: Vec3| (axis - n * axis.dot(n) * 0.6).normalize_or(axis);
    Affine3A::from_mat3_translation(Mat3::from_cols(level(bx), level(by), z), low)
        * Affine3A::from_translation(-rest_low)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rest_pose_leaves_the_model_where_it_was_built() {
        for s in Species::ALL {
            let b = s.blueprint();
            for (i, m) in Pose::rest(&b).bones(&b).iter().enumerate() {
                let p = b.joints[i];
                assert!(m.transform_point3(p).distance(p) < 0.02, "{} bone {i}", s.id());
            }
        }
    }

    #[test]
    fn paws_reach_their_targets() {
        let b = Species::Cat.blueprint();
        let mut pose = Pose::rest(&b);
        pose.feet[0] += Vec3::new(0.12, 0.02, 0.1);
        let sole = pose.bones(&b)[lower(0)].transform_point3(b.feet[0]);
        assert!(sole.distance(pose.feet[0]) < 1e-3);
    }
}
