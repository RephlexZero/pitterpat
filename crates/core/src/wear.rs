use crate::sdf::Shape;
use crate::species::*;
use glam::{EulerRot, Quat, Vec3, vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Accessory {
    #[default]
    None,
    Scarf,
    Bow,
    PartyHat,
    Crown,
    Flower,
    Beanie,
    Bell,
}

impl Accessory {
    pub const ALL: [Accessory; 8] = [
        Accessory::None,
        Accessory::Scarf,
        Accessory::Bow,
        Accessory::PartyHat,
        Accessory::Crown,
        Accessory::Flower,
        Accessory::Beanie,
        Accessory::Bell,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Accessory::None => "none",
            Accessory::Scarf => "scarf",
            Accessory::Bow => "bow",
            Accessory::PartyHat => "party-hat",
            Accessory::Crown => "crown",
            Accessory::Flower => "flower",
            Accessory::Beanie => "beanie",
            Accessory::Bell => "bell",
        }
    }

    pub fn from_id(id: &str) -> Option<Accessory> {
        Accessory::ALL.into_iter().find(|a| a.id().eq_ignore_ascii_case(id.trim()))
    }

    pub fn parts(self, b: &Blueprint) -> Vec<Part> {
        let crown = b.head_centre + vec3(-0.02, 0.0, b.head_radius.z * 0.94);
        let neck = b.joints[HEAD];
        let lean = Quat::from_euler(EulerRot::ZYX, 0.0, 0.42, 0.0);
        let collar = b.neck_ring * if b.biped { 0.86 } else { 0.80 };
        let part = |bone, shape, hex: u32| Part { bone, shape, paint: Paint::Fixed(rgb(hex)), k: 0.022 };
        let ball = |bone, c, r, hex| part(bone, Shape::Ball { c, r, q: Quat::IDENTITY }, hex);
        let cone = |bone, a, b, ra, rb, hex| {
            part(bone, Shape::Cone { a, b, ra, rb, flat: Vec3::X, squash: 1.0 }, hex)
        };
        let ring = |bone, c, q, major, minor, hex| part(bone, Shape::Ring { c, q, major, minor }, hex);
        match self {
            Accessory::None => vec![],
            Accessory::Scarf => {
                let knot = neck + lean * vec3(collar * 0.92, 0.09, -0.01);
                vec![
                    ring(CHEST, neck, lean, collar, 0.046, 0xE4572E),
                    ball(CHEST, knot, Vec3::splat(0.052), 0xE4572E),
                    cone(CHEST, knot, knot + vec3(0.03, 0.035, -0.17), 0.036, 0.046, 0xF2C14E),
                ]
            }
            Accessory::Bow => {
                let c = b.head_centre + vec3(0.06, b.head_radius.y * 0.52, b.head_radius.z * 0.86);
                vec![
                    cone(HEAD, c, c + vec3(0.0, 0.100, 0.035), 0.026, 0.066, 0xF25F8B),
                    cone(HEAD, c, c + vec3(0.0, -0.100, 0.045), 0.026, 0.066, 0xF25F8B),
                    ball(HEAD, c + vec3(0.015, 0.0, 0.01), Vec3::splat(0.044), 0xFFD1DE),
                ]
            }
            Accessory::PartyHat => vec![
                cone(HEAD, crown, crown + Vec3::Z * 0.09, 0.105, 0.075, 0x3FA7D6),
                cone(HEAD, crown + Vec3::Z * 0.09, crown + Vec3::Z * 0.18, 0.072, 0.046, 0xFAC05E),
                cone(HEAD, crown + Vec3::Z * 0.18, crown + Vec3::Z * 0.26, 0.046, 0.028, 0x3FA7D6),
                ball(HEAD, crown + Vec3::Z * 0.29, Vec3::splat(0.038), 0xEE6352),
            ],
            Accessory::Crown => {
                let mut v = vec![ring(HEAD, crown, Quat::IDENTITY, 0.10, 0.040, 0xF5C542)];
                for i in 0..5 {
                    let a = i as f32 / 5.0 * std::f32::consts::TAU;
                    let at = crown + vec3(a.cos() * 0.10, a.sin() * 0.10, 0.0);
                    v.push(cone(HEAD, at, at + Vec3::Z * 0.115, 0.048, 0.030, 0xF5C542));
                }
                v
            }
            Accessory::Flower => {
                let c = b.head_centre + vec3(0.07, -b.head_radius.y * 0.55, b.head_radius.z * 0.82);
                let mut v = vec![ball(HEAD, c + vec3(0.02, 0.0, 0.0), Vec3::splat(0.046), 0xF7C948)];
                for i in 0..5 {
                    let a = i as f32 / 5.0 * std::f32::consts::TAU;
                    v.push(ball(
                        HEAD,
                        c + vec3(0.0, a.cos() * 0.066, a.sin() * 0.066),
                        vec3(0.030, 0.046, 0.046),
                        0xC7B5FF,
                    ));
                }
                v
            }
            Accessory::Beanie => vec![
                ball(
                    HEAD,
                    crown - Vec3::Z * 0.045,
                    vec3(b.head_radius.x * 0.72, b.head_radius.y * 0.66, 0.13),
                    0x5B8E7D,
                ),
                ring(
                    HEAD,
                    crown - Vec3::Z * 0.035,
                    Quat::IDENTITY,
                    b.head_radius.x.min(b.head_radius.y) * 0.70,
                    0.034,
                    0xF4E285,
                ),
                ball(HEAD, crown + Vec3::Z * 0.10, Vec3::splat(0.048), 0xF4E285),
            ],
            Accessory::Bell => vec![
                ring(CHEST, neck, lean, collar, 0.026, 0xD7263D),
                ball(CHEST, neck + lean * vec3(collar + 0.045, 0.0, -0.028), Vec3::splat(0.050), 0xF5C542),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_round_trip() {
        for a in Accessory::ALL {
            assert_eq!(Accessory::from_id(a.id()), Some(a));
        }
    }
}
