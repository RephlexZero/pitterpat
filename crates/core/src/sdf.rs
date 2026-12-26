use glam::{Quat, Vec3};

#[derive(Clone, Copy, Debug)]
pub enum Shape {
    Ball { c: Vec3, r: Vec3, q: Quat },
    Cone { a: Vec3, b: Vec3, ra: f32, rb: f32, flat: Vec3, squash: f32 },
    Ring { c: Vec3, q: Quat, major: f32, minor: f32 },
}

impl Shape {
    pub fn distance(&self, p: Vec3) -> f32 {
        match *self {
            Shape::Ball { c, r, q } => {
                let l = q.inverse() * (p - c);
                let k0 = (l / r).length();
                let k1 = (l / (r * r)).length();
                if k1 < 1e-6 { -r.min_element() } else { k0 * (k0 - 1.0) / k1 }
            }
            Shape::Cone { a, b, ra, rb, flat, squash } => {
                let ab = b - a;
                let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
                let d = p - (a + ab * t);
                let n = d.dot(flat);
                let r = ra + (rb - ra) * t;
                let stretched = d + flat * (n / squash - n);
                let len = stretched.length();
                if len < 1e-6 {
                    return -r * squash;
                }
                (len - r) * (d.length() / len)
            }
            Shape::Ring { c, q, major, minor } => {
                let l = q.inverse() * (p - c);
                let radial = (l.x * l.x + l.y * l.y).sqrt() - major;
                (radial * radial + l.z * l.z).sqrt() - minor
            }
        }
    }

    pub fn bounds(&self) -> (Vec3, Vec3) {
        match *self {
            Shape::Ball { c, r, .. } => {
                let e = Vec3::splat(r.max_element());
                (c - e, c + e)
            }
            Shape::Cone { a, b, ra, rb, .. } => {
                let e = Vec3::splat(ra.max(rb));
                (a.min(b) - e, a.max(b) + e)
            }
            Shape::Ring { c, major, minor, .. } => {
                let e = Vec3::splat(major + minor);
                (c - e, c + e)
            }
        }
    }
}

pub fn smooth_min(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_is_negative_inside_and_positive_outside() {
        let shapes = [
            Shape::Ball { c: Vec3::ZERO, r: Vec3::new(0.2, 0.3, 0.4), q: Quat::IDENTITY },
            Shape::Cone { a: -Vec3::Z * 0.1, b: Vec3::Z * 0.1, ra: 0.2, rb: 0.1, flat: Vec3::X, squash: 0.5 },
        ];
        for s in shapes {
            assert!(s.distance(Vec3::ZERO) < 0.0);
            assert!(s.distance(Vec3::splat(2.0)) > 0.0);
        }
    }

    #[test]
    fn smooth_min_never_exceeds_hard_min() {
        for i in -10..10 {
            let b = i as f32 * 0.02;
            assert!(smooth_min(0.0, b, 0.1) <= 0.0f32.min(b));
        }
    }
}
