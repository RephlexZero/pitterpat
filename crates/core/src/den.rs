use crate::anatomy::{BONES, rgb};
use crate::model::{Mesh, Vertex};
use glam::{Affine3A, Quat, Vec2, Vec3, vec2, vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Burrow,
    Pond,
    Ice,
    Box,
}

#[derive(Clone, Copy, Debug)]
pub struct Den {
    pub kind: Kind,
    pub wide: f32,
}

pub const BONES_AT_HOME: [Affine3A; BONES] = [Affine3A::IDENTITY; BONES];
const RIM: f32 = 1.22;
const TURN: f32 = 0.42;
const WALL: f32 = 0.27;

impl Den {
    pub fn paint(&self, at: Vec2, open: f32) -> Option<Vec3> {
        let size = self.wide * open;
        if size < 0.01 {
            return None;
        }
        if self.kind == Kind::Box {
            let q = Vec2::from_angle(-TURN).rotate(at).abs() / size;
            return (q.max_element() < 1.0).then(|| rgb(0xC79A72));
        }
        let ripple = 1.0 + 0.035 * (at.to_angle() * 5.0 + 0.6).sin();
        let far = at.length() / (size * ripple);
        let back = (at.y / size).clamp(-1.0, 1.0);
        let (rim, light, dark) = match self.kind {
            Kind::Burrow => (rgb(0xD8B08C), rgb(0x9A735C), rgb(0x4C3544)),
            Kind::Pond => (rgb(0xD9F3FB), rgb(0xA6DDF3), rgb(0x7DBFE8)),
            _ => (rgb(0xF4FBFF), rgb(0x9CCBEA), rgb(0x6A9BD0)),
        };
        if far > RIM {
            None
        } else if far > 1.0 {
            Some(rim)
        } else if self.kind == Kind::Burrow {
            Some(dark.lerp(light, (back * 0.8 + far * far * 0.35).clamp(0.0, 1.0)))
        } else {
            let ring = (1.0 - ((far - 0.62).abs() * 14.0)).clamp(0.0, 1.0) * 0.45;
            Some(dark.lerp(light, (0.5 + back * 0.5).clamp(0.0, 1.0)).lerp(rim, ring))
        }
    }

    pub fn swallows(&self, at: Vec2, open: f32) -> bool {
        self.kind != Kind::Burrow || at.length() > self.wide * open
    }

    pub fn walls(&self) -> Option<Mesh> {
        if self.kind != Kind::Box {
            return None;
        }
        let mut mesh = Mesh::default();
        let turn = Quat::from_rotation_z(TURN);
        let w = self.wide;
        for side in 0..4 {
            let face = turn * Quat::from_rotation_z(side as f32 * std::f32::consts::FRAC_PI_2);
            let tone = rgb(0xEBC49C);
            slab(&mut mesh, face, [vec3(w, -w - 0.02, 0.0), vec3(w + 0.022, w + 0.02, WALL)], 0.0, tone);
            let flap = [vec3(w, -w * 0.94, WALL - 0.01), vec3(w + 0.022, w * 0.94, WALL + 0.13)];
            slab(&mut mesh, face, flap, 0.95, rgb(0xF6D8B6));
        }
        Some(mesh)
    }
}

fn slab(mesh: &mut Mesh, turn: Quat, [lo, hi]: [Vec3; 2], lean: f32, colour: Vec3) {
    let hinge = vec3(hi.x, 0.0, lo.z);
    let tip = |p: Vec3| turn * (hinge + Quat::from_rotation_y(lean) * (p - hinge));
    for axis in 0..3 {
        for end in [0.0f32, 1.0] {
            let base = mesh.vertices.len() as u32;
            let mut normal = Vec3::ZERO;
            normal[axis] = end * 2.0 - 1.0;
            let normal = turn * Quat::from_rotation_y(lean) * normal;
            for corner in [vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 1.0)] {
                let mut t = Vec3::splat(end);
                t[(axis + 1) % 3] = corner.x;
                t[(axis + 2) % 3] = corner.y;
                let pos = tip(lo + (hi - lo) * t);
                let (bones, weights) = ([0; 3], [1.0, 0.0, 0.0]);
                mesh.vertices.push(Vertex {
                    pos,
                    normal,
                    colour,
                    ao: 1.0,
                    flat: 0.0,
                    slot: 0,
                    bones,
                    weights,
                });
            }
            let [a, b, c, d] = [base, base + 1, base + 2, base + 3];
            let sides = if end > 0.5 { [[a, b, c], [a, c, d]] } else { [[a, c, b], [a, d, c]] };
            mesh.triangles.extend(sides);
        }
    }
}
