use crate::sdf::Shape;
use glam::{EulerRot, Quat, Vec2, Vec3, vec2, vec3};

pub const HIPS: usize = 0;
pub const CHEST: usize = 1;
pub const HEAD: usize = 2;
pub const EAR_L: usize = 3;
pub const EAR_R: usize = 4;
pub const TAIL: usize = 5;
pub const TAIL_LINKS: usize = 4;
pub const LEGS: usize = 9;
pub const WING_L: usize = 17;
pub const WING_R: usize = 18;
pub const BONES: usize = 19;

pub const fn upper(leg: usize) -> usize {
    LEGS + leg * 2
}

pub const fn lower(leg: usize) -> usize {
    LEGS + leg * 2 + 1
}

pub fn rgb(hex: u32) -> Vec3 {
    vec3(((hex >> 16) & 255) as f32, ((hex >> 8) & 255) as f32, (hex & 255) as f32) / 255.0
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Paint {
    Fur,
    Light,
    Dark,
    Accent,
    Fixed(Vec3),
}

#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub bone: usize,
    pub shape: Shape,
    pub paint: Paint,
    pub k: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    Plain,
    Countershade,
    Tabby,
    Patches,
    Tuxedo,
    Points,
    Socks,
    Panda,
    Spots,
    Mask,
}

#[derive(Clone, Copy, Debug)]
pub struct Coat {
    pub name: &'static str,
    pub fur: u32,
    pub light: u32,
    pub dark: u32,
    pub accent: u32,
    pub eye: u32,
    pub pattern: Pattern,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mouth {
    Whisker,
    Smile,
    Beak,
}

#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub eye_az: f32,
    pub eye_el: f32,
    pub eye_size: Vec2,
    pub nose_el: f32,
    pub nose_size: Vec3,
    pub mouth: Mouth,
    pub mouth_el: f32,
    pub blush: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct GaitStyle {
    pub walk: [f32; 4],
    pub run: [f32; 4],
    pub slow_hz: f32,
    pub fast_hz: f32,
    pub duty: f32,
    pub lift: f32,
    pub bounce: f32,
    pub max_speed: f32,
    pub max_turn: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Temperament {
    pub energy: f32,
    pub playful: f32,
    pub sleepy: f32,
    pub wag: f32,
}

#[derive(Clone, Debug)]
pub struct Blueprint {
    pub parts: Vec<Part>,
    pub joints: [Vec3; BONES],
    pub feet: [Vec3; 4],
    pub biped: bool,
    pub centre: Vec3,
    pub head_centre: Vec3,
    pub head_radius: Vec3,
    pub chest_radius: Vec3,
    pub rump_radius: Vec3,
    pub neck_ring: f32,
    pub face: Face,
    pub coats: &'static [Coat],
    pub gait: GaitStyle,
    pub temperament: Temperament,
    pub voice_hz: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Species {
    #[default]
    Cat,
    Shiba,
    Fox,
    Bunny,
    Panda,
    Capybara,
    Axolotl,
    Frog,
    Duck,
    Penguin,
}

impl Species {
    pub const ALL: [Species; 10] = [
        Species::Cat,
        Species::Shiba,
        Species::Fox,
        Species::Bunny,
        Species::Panda,
        Species::Capybara,
        Species::Axolotl,
        Species::Frog,
        Species::Duck,
        Species::Penguin,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Species::Cat => "cat",
            Species::Shiba => "shiba",
            Species::Fox => "fox",
            Species::Bunny => "bunny",
            Species::Panda => "panda",
            Species::Capybara => "capybara",
            Species::Axolotl => "axolotl",
            Species::Frog => "frog",
            Species::Duck => "duck",
            Species::Penguin => "penguin",
        }
    }

    pub fn from_id(id: &str) -> Option<Species> {
        Species::ALL.into_iter().find(|s| s.id().eq_ignore_ascii_case(id.trim()))
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn blueprint(self) -> Blueprint {
        let mut b = match self {
            Species::Cat => cat(),
            Species::Shiba => shiba(),
            Species::Fox => fox(),
            Species::Bunny => bunny(),
            Species::Panda => panda(),
            Species::Capybara => capybara(),
            Species::Axolotl => axolotl(),
            Species::Frog => frog(),
            Species::Duck => duck(),
            Species::Penguin => penguin(),
        };
        for p in &mut b.parts {
            if !(LEGS..WING_L).contains(&p.bone) {
                p.k = p.k * 1.35 + 0.012;
            }
        }
        b
    }
}

const PINK: u32 = 0xF29CA3;
const TROT: [f32; 4] = [0.0, 0.5, 0.5, 0.0];
const AMBLE: [f32; 4] = [0.25, 0.75, 0.0, 0.5];
const BOUND: [f32; 4] = [0.5, 0.6, 0.0, 0.08];
const HOP: [f32; 4] = [0.45, 0.45, 0.0, 0.0];
const WADDLE: [f32; 4] = [0.0, 0.0, 0.0, 0.5];

fn ball(bone: usize, c: Vec3, r: Vec3, paint: Paint, k: f32) -> Part {
    tilted(bone, c, r, 0.0, 0.0, 0.0, paint, k)
}

#[allow(clippy::too_many_arguments)]
fn tilted(bone: usize, c: Vec3, r: Vec3, yaw: f32, pitch: f32, roll: f32, paint: Paint, k: f32) -> Part {
    Part {
        bone,
        shape: Shape::Ball {
            c,
            r,
            q: Quat::from_euler(EulerRot::ZYX, yaw.to_radians(), pitch.to_radians(), roll.to_radians()),
        },
        paint,
        k,
    }
}

fn cone(bone: usize, a: Vec3, b: Vec3, ra: f32, rb: f32, paint: Paint, k: f32) -> Part {
    flat_cone(bone, a, b, ra, rb, Vec3::X, 1.0, paint, k)
}

#[allow(clippy::too_many_arguments)]
fn flat_cone(
    bone: usize,
    a: Vec3,
    b: Vec3,
    ra: f32,
    rb: f32,
    flat: Vec3,
    squash: f32,
    paint: Paint,
    k: f32,
) -> Part {
    Part { bone, shape: Shape::Cone { a, b, ra, rb, flat: flat.normalize(), squash }, paint, k }
}

fn mirrored(parts: &mut Vec<Part>, left: usize, right: usize, make: impl Fn(usize, f32) -> Part) {
    parts.push(make(left, 1.0));
    parts.push(make(right, -1.0));
}

struct Frame {
    hip_z: f32,
    front: Vec3,
    rear: Vec3,
    leg_r: f32,
    paw: Vec3,
    chest: Vec3,
    chest_r: Vec3,
    rump: Vec3,
    rump_r: Vec3,
    neck: Vec3,
    head: Vec3,
    head_r: Vec3,
    tail: [Vec3; TAIL_LINKS + 1],
    ear: Vec3,
    leg_paint: Paint,
    flat_feet: bool,
}

impl Frame {
    fn joints(&self) -> [Vec3; BONES] {
        let mut j = [Vec3::ZERO; BONES];
        j[HIPS] = self.rump;
        j[CHEST] = self.chest;
        j[HEAD] = self.neck;
        j[EAR_L] = self.ear;
        j[EAR_R] = flip(self.ear);
        j[TAIL..TAIL + TAIL_LINKS].copy_from_slice(&self.tail[..TAIL_LINKS]);
        for leg in 0..4 {
            let hip = self.hip(leg);
            j[upper(leg)] = hip;
            j[lower(leg)] = vec3(hip.x, hip.y, hip.z * 0.52);
        }
        j[WING_L] = vec3(self.chest.x, self.chest_r.y, self.chest.z + 0.05);
        j[WING_R] = flip(j[WING_L]);
        j
    }

    fn hip(&self, leg: usize) -> Vec3 {
        let base = if leg < 2 { self.front } else { self.rear };
        let side = if leg.is_multiple_of(2) { 1.0 } else { -1.0 };
        vec3(base.x, base.y * side, self.hip_z)
    }

    fn feet(&self) -> [Vec3; 4] {
        std::array::from_fn(|leg| {
            let h = self.hip(leg);
            vec3(h.x, h.y, 0.0)
        })
    }

    fn body(&self) -> Vec<Part> {
        let mut p = vec![
            ball(CHEST, self.chest, self.chest_r, Paint::Fur, 0.0),
            ball(HIPS, self.rump, self.rump_r, Paint::Fur, 0.22),
            ball(HEAD, self.head, self.head_r, Paint::Fur, 0.05),
        ];
        for leg in 0..4 {
            let hip = self.hip(leg);
            let knee = vec3(hip.x, hip.y, hip.z * 0.52);
            let foot = self.leg_r * 1.12;
            p.push(cone(upper(leg), hip, knee, self.leg_r, self.leg_r, Paint::Fur, 0.05));
            p.push(cone(lower(leg), knee, vec3(hip.x, hip.y, foot), self.leg_r, foot, self.leg_paint, 0.02));
            if self.flat_feet {
                p.push(ball(
                    lower(leg),
                    vec3(hip.x + self.paw.x * 0.35, hip.y, self.paw.z),
                    self.paw,
                    self.leg_paint,
                    0.02,
                ));
            }
        }
        p
    }

    fn tail(&self, radii: [f32; TAIL_LINKS + 1], paints: [Paint; TAIL_LINKS], parts: &mut Vec<Part>) {
        for i in 0..TAIL_LINKS {
            parts.push(cone(
                TAIL + i,
                self.tail[i],
                self.tail[i + 1],
                radii[i],
                radii[i + 1],
                paints[i],
                0.04,
            ));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn finish(
        self,
        parts: Vec<Part>,
        face: Face,
        coats: &'static [Coat],
        gait: GaitStyle,
        temperament: Temperament,
        voice_hz: f32,
        biped: bool,
    ) -> Blueprint {
        Blueprint {
            joints: self.joints(),
            feet: self.feet(),
            biped,
            centre: (self.chest + self.rump) * 0.5,
            head_centre: self.head,
            head_radius: self.head_r,
            chest_radius: self.chest_r,
            rump_radius: self.rump_r,
            neck_ring: self.chest_r.y,
            parts,
            face,
            coats,
            gait,
            temperament,
            voice_hz,
        }
    }
}

fn flip(v: Vec3) -> Vec3 {
    vec3(v.x, -v.y, v.z)
}

fn cat_frame() -> Frame {
    Frame {
        hip_z: 0.20,
        front: vec3(0.13, 0.095, 0.0),
        rear: vec3(-0.17, 0.105, 0.0),
        leg_r: 0.070,
        paw: vec3(0.078, 0.066, 0.052),
        chest: vec3(0.09, 0.0, 0.28),
        chest_r: vec3(0.175, 0.170, 0.165),
        rump: vec3(-0.12, 0.0, 0.275),
        rump_r: vec3(0.200, 0.195, 0.190),
        neck: vec3(0.13, 0.0, 0.38),
        head: vec3(0.17, 0.0, 0.60),
        head_r: vec3(0.285, 0.330, 0.270),
        tail: [
            vec3(-0.29, 0.0, 0.32),
            vec3(-0.40, 0.0, 0.35),
            vec3(-0.48, 0.0, 0.44),
            vec3(-0.50, 0.0, 0.56),
            vec3(-0.45, 0.0, 0.67),
        ],
        ear: vec3(0.15, 0.19, 0.79),
        leg_paint: Paint::Fur,
        flat_feet: false,
    }
}

fn pointed_ears(p: &mut Vec<Part>, at: Vec3, tip: Vec3, r: f32) {
    mirrored(p, EAR_L, EAR_R, |b, s| {
        let m = |v: Vec3| vec3(v.x, v.y * s, v.z);
        flat_cone(b, m(at), m(tip), r, 0.050, vec3(1.0, 0.25 * s, 0.0), 0.6, Paint::Fur, 0.07)
    });
}

fn muzzle(p: &mut Vec<Part>, head: Vec3, head_r: Vec3, r: Vec3, drop: f32, reach: f32) {
    p.push(ball(
        HEAD,
        vec3(head.x + head_r.x * reach, 0.0, head.z - head_r.z * drop),
        r,
        Paint::Light,
        0.045,
    ));
}

const BEAD: Face = Face {
    eye_az: 32.0,
    eye_el: -9.0,
    eye_size: vec2(0.072, 0.094),
    nose_el: -14.0,
    nose_size: vec3(0.018, 0.026, 0.018),
    mouth: Mouth::Whisker,
    mouth_el: -21.5,
    blush: true,
};

fn cat() -> Blueprint {
    let f = cat_frame();
    let mut p = f.body();
    muzzle(&mut p, f.head, f.head_r, vec3(0.070, 0.120, 0.068), 0.40, 0.82);
    pointed_ears(&mut p, vec3(0.15, 0.185, 0.77), vec3(0.14, 0.250, 0.955), 0.120);
    f.tail([0.052, 0.052, 0.052, 0.052, 0.052], [Paint::Fur; 4], &mut p);
    f.finish(
        p,
        BEAD,
        &[
            Coat {
                name: "ginger",
                fur: 0xF2A65A,
                light: 0xFFF1DC,
                dark: 0xD67B34,
                accent: 0xFFF1DC,
                eye: 0x241A20,
                pattern: Pattern::Tabby,
            },
            Coat {
                name: "tuxedo",
                fur: 0x45455A,
                light: 0xFBF7F0,
                dark: 0x2F2F40,
                accent: 0xFBF7F0,
                eye: 0xB9E27C,
                pattern: Pattern::Tuxedo,
            },
            Coat {
                name: "calico",
                fur: 0xFFF6E9,
                light: 0xFFFFFF,
                dark: 0x4A3F41,
                accent: 0xEE9B4F,
                eye: 0x241A20,
                pattern: Pattern::Patches,
            },
            Coat {
                name: "siamese",
                fur: 0xF3E4CE,
                light: 0xFBF2E4,
                dark: 0x6B4E45,
                accent: 0x6B4E45,
                eye: 0x241A20,
                pattern: Pattern::Points,
            },
            Coat {
                name: "smoke",
                fur: 0x9AA3B5,
                light: 0xE9ECF2,
                dark: 0x6F7890,
                accent: 0xE9ECF2,
                eye: 0x241A20,
                pattern: Pattern::Tabby,
            },
            Coat {
                name: "midnight",
                fur: 0x3E3B4E,
                light: 0x55516A,
                dark: 0x2C2A39,
                accent: 0x55516A,
                eye: 0xF7D25C,
                pattern: Pattern::Plain,
            },
        ],
        GaitStyle {
            walk: AMBLE,
            run: TROT,
            slow_hz: 1.9,
            fast_hz: 5.4,
            duty: 0.58,
            lift: 0.085,
            bounce: 0.25,
            max_speed: 4.0,
            max_turn: 5.0,
        },
        Temperament { energy: 0.7, playful: 0.8, sleepy: 0.6, wag: 0.15 },
        620.0,
        false,
    )
}

fn shiba() -> Blueprint {
    let mut f = cat_frame();
    f.chest_r = vec3(0.185, 0.180, 0.175);
    f.rump_r = vec3(0.200, 0.195, 0.190);
    f.leg_r = 0.072;
    f.head = vec3(0.17, 0.0, 0.60);
    f.head_r = vec3(0.280, 0.330, 0.270);
    f.tail = [
        vec3(-0.27, 0.0, 0.36),
        vec3(-0.35, 0.0, 0.45),
        vec3(-0.32, 0.0, 0.55),
        vec3(-0.23, 0.0, 0.57),
        vec3(-0.17, 0.0, 0.51),
    ];
    let mut p = f.body();
    muzzle(&mut p, f.head, f.head_r, vec3(0.100, 0.110, 0.080), 0.38, 0.90);
    mirrored(&mut p, HEAD, HEAD, |b, s| {
        ball(b, vec3(0.25, 0.175 * s, 0.51), vec3(0.14, 0.15, 0.13), Paint::Light, 0.05)
    });
    pointed_ears(&mut p, vec3(0.15, 0.175, 0.79), vec3(0.165, 0.215, 0.935), 0.098);
    f.tail([0.062, 0.075, 0.078, 0.070, 0.045], [Paint::Fur; 4], &mut p);
    f.finish(
        p,
        Face {
            nose_el: -14.0,
            nose_size: vec3(0.022, 0.034, 0.024),
            eye_el: -6.0,
            eye_az: 32.0,
            eye_size: vec2(0.070, 0.082),
            mouth_el: -25.0,
            ..BEAD
        },
        &[
            Coat {
                name: "toast",
                fur: 0xE8954A,
                light: 0xFFF3E0,
                dark: 0xC4712F,
                accent: 0xFFF3E0,
                eye: 0x241A20,
                pattern: Pattern::Mask,
            },
            Coat {
                name: "sesame",
                fur: 0x5A5058,
                light: 0xF8E9D6,
                dark: 0x3D353C,
                accent: 0xE3A56B,
                eye: 0x17101A,
                pattern: Pattern::Mask,
            },
            Coat {
                name: "cream",
                fur: 0xF7E3C4,
                light: 0xFFFBF3,
                dark: 0xE2C396,
                accent: 0xFFFBF3,
                eye: 0x241A20,
                pattern: Pattern::Mask,
            },
        ],
        GaitStyle {
            walk: AMBLE,
            run: TROT,
            slow_hz: 2.0,
            fast_hz: 5.7,
            duty: 0.55,
            lift: 0.095,
            bounce: 0.4,
            max_speed: 4.2,
            max_turn: 5.0,
        },
        Temperament { energy: 0.95, playful: 0.9, sleepy: 0.3, wag: 1.0 },
        380.0,
        false,
    )
}

fn fox() -> Blueprint {
    let mut f = cat_frame();
    f.leg_paint = Paint::Dark;
    f.leg_r = 0.066;
    f.head_r = vec3(0.265, 0.325, 0.250);
    f.tail = [
        vec3(-0.26, 0.0, 0.29),
        vec3(-0.40, 0.0, 0.30),
        vec3(-0.54, 0.0, 0.37),
        vec3(-0.64, 0.0, 0.48),
        vec3(-0.67, 0.0, 0.60),
    ];
    let mut p = f.body();
    p.push(cone(HEAD, vec3(0.33, 0.0, 0.53), vec3(0.475, 0.0, 0.52), 0.105, 0.040, Paint::Light, 0.05));
    mirrored(&mut p, HEAD, HEAD, |b, s| {
        ball(b, vec3(0.23, 0.205 * s, 0.52), vec3(0.13, 0.145, 0.11), Paint::Light, 0.05)
    });
    pointed_ears(&mut p, vec3(0.14, 0.185, 0.755), vec3(0.13, 0.265, 0.985), 0.130);
    f.tail([0.06, 0.11, 0.150, 0.135, 0.05], [Paint::Fur, Paint::Fur, Paint::Fur, Paint::Light], &mut p);
    f.finish(
        p,
        Face {
            nose_el: -14.5,
            nose_size: vec3(0.026, 0.030, 0.024),
            eye_el: -5.0,
            eye_az: 33.0,
            eye_size: vec2(0.065, 0.086),
            mouth_el: -27.0,
            ..BEAD
        },
        &[
            Coat {
                name: "ember",
                fur: 0xEE7B3C,
                light: 0xFFF4E6,
                dark: 0x4A2F2C,
                accent: 0xFFF4E6,
                eye: 0x241A20,
                pattern: Pattern::Socks,
            },
            Coat {
                name: "arctic",
                fur: 0xF4F6FA,
                light: 0xFFFFFF,
                dark: 0xD4DAE6,
                accent: 0xFFFFFF,
                eye: 0x241A20,
                pattern: Pattern::Socks,
            },
            Coat {
                name: "silver",
                fur: 0x5B6072,
                light: 0xDCE0EA,
                dark: 0x30323F,
                accent: 0xDCE0EA,
                eye: 0x241A20,
                pattern: Pattern::Socks,
            },
        ],
        GaitStyle {
            walk: AMBLE,
            run: BOUND,
            slow_hz: 2.0,
            fast_hz: 5.2,
            duty: 0.5,
            lift: 0.10,
            bounce: 0.6,
            max_speed: 4.6,
            max_turn: 5.4,
        },
        Temperament { energy: 0.85, playful: 0.95, sleepy: 0.45, wag: 0.4 },
        720.0,
        false,
    )
}

fn bunny() -> Blueprint {
    let mut f = cat_frame();
    f.hip_z = 0.17;
    f.front = vec3(0.12, 0.085, 0.0);
    f.rear = vec3(-0.13, 0.125, 0.0);
    f.leg_r = 0.066;
    f.paw = vec3(0.085, 0.058, 0.046);
    f.chest = vec3(0.07, 0.0, 0.24);
    f.chest_r = vec3(0.165, 0.160, 0.155);
    f.rump = vec3(-0.09, 0.0, 0.25);
    f.rump_r = vec3(0.210, 0.205, 0.205);
    f.neck = vec3(0.12, 0.0, 0.34);
    f.head = vec3(0.16, 0.0, 0.54);
    f.head_r = vec3(0.265, 0.290, 0.245);
    f.tail = [
        vec3(-0.27, 0.0, 0.29),
        vec3(-0.30, 0.0, 0.31),
        vec3(-0.32, 0.0, 0.33),
        vec3(-0.335, 0.0, 0.34),
        vec3(-0.35, 0.0, 0.35),
    ];
    f.ear = vec3(0.12, 0.095, 0.74);
    let mut p = f.body();
    muzzle(&mut p, f.head, f.head_r, vec3(0.060, 0.100, 0.060), 0.38, 0.86);
    mirrored(&mut p, EAR_L, EAR_R, |b, s| {
        flat_cone(
            b,
            vec3(0.11, 0.095 * s, 0.74),
            vec3(0.03, 0.135 * s, 1.03),
            0.072,
            0.066,
            vec3(1.0, 0.0, 0.2),
            0.48,
            Paint::Fur,
            0.03,
        )
    });
    mirrored(&mut p, EAR_L, EAR_R, |b, s| {
        flat_cone(
            b,
            vec3(0.138, 0.100 * s, 0.80),
            vec3(0.074, 0.134 * s, 1.01),
            0.042,
            0.038,
            vec3(1.0, 0.0, 0.2),
            0.42,
            Paint::Fixed(rgb(PINK)),
            0.004,
        )
    });
    p.push(ball(TAIL, vec3(-0.30, 0.0, 0.31), Vec3::splat(0.100), Paint::Light, 0.02));
    f.finish(
        p,
        Face {
            eye_az: 38.0,
            eye_el: -6.0,
            nose_el: -14.0,
            nose_size: vec3(0.014, 0.022, 0.015),
            eye_size: vec2(0.075, 0.094),
            ..BEAD
        },
        &[
            Coat {
                name: "oat",
                fur: 0xD9B48F,
                light: 0xFFF6EA,
                dark: 0xB58B64,
                accent: 0xFFF6EA,
                eye: 0x241A20,
                pattern: Pattern::Countershade,
            },
            Coat {
                name: "snow",
                fur: 0xFBF8F6,
                light: 0xFFFFFF,
                dark: 0xE6DEDC,
                accent: 0xFFFFFF,
                eye: 0x241A20,
                pattern: Pattern::Plain,
            },
            Coat {
                name: "cocoa",
                fur: 0x7A5548,
                light: 0xEBD7C6,
                dark: 0x5A3C33,
                accent: 0xEBD7C6,
                eye: 0x241A20,
                pattern: Pattern::Countershade,
            },
            Coat {
                name: "dutch",
                fur: 0x5B5566,
                light: 0xFFFBF6,
                dark: 0x443F4E,
                accent: 0xFFFBF6,
                eye: 0x17101A,
                pattern: Pattern::Tuxedo,
            },
        ],
        GaitStyle {
            walk: HOP,
            run: HOP,
            slow_hz: 2.1,
            fast_hz: 4.0,
            duty: 0.42,
            lift: 0.12,
            bounce: 1.0,
            max_speed: 4.0,
            max_turn: 5.0,
        },
        Temperament { energy: 0.8, playful: 0.6, sleepy: 0.5, wag: 0.3 },
        950.0,
        false,
    )
}

fn panda() -> Blueprint {
    let mut f = cat_frame();
    f.hip_z = 0.18;
    f.front = vec3(0.13, 0.125, 0.0);
    f.rear = vec3(-0.16, 0.135, 0.0);
    f.leg_r = 0.092;
    f.paw = vec3(0.095, 0.086, 0.062);
    f.chest = vec3(0.08, 0.0, 0.30);
    f.chest_r = vec3(0.200, 0.215, 0.200);
    f.rump = vec3(-0.11, 0.0, 0.29);
    f.rump_r = vec3(0.235, 0.245, 0.230);
    f.neck = vec3(0.14, 0.0, 0.41);
    f.head = vec3(0.18, 0.0, 0.64);
    f.head_r = vec3(0.290, 0.345, 0.275);
    f.tail = [
        vec3(-0.31, 0.0, 0.31),
        vec3(-0.34, 0.0, 0.32),
        vec3(-0.36, 0.0, 0.33),
        vec3(-0.37, 0.0, 0.34),
        vec3(-0.38, 0.0, 0.35),
    ];
    f.leg_paint = Paint::Dark;
    f.ear = vec3(0.14, 0.23, 0.84);
    let mut p = f.body();
    muzzle(&mut p, f.head, f.head_r, vec3(0.080, 0.120, 0.072), 0.40, 0.84);
    mirrored(&mut p, EAR_L, EAR_R, |b, s| {
        tilted(b, vec3(0.14, 0.250 * s, 0.86), vec3(0.060, 0.100, 0.100), 0.0, 0.0, 0.0, Paint::Dark, 0.015)
    });
    p.push(ball(TAIL, vec3(-0.33, 0.0, 0.33), Vec3::splat(0.07), Paint::Light, 0.02));
    f.finish(
        p,
        Face {
            eye_az: 27.0,
            eye_el: -8.0,
            eye_size: vec2(0.065, 0.082),
            nose_el: -17.0,
            nose_size: vec3(0.020, 0.036, 0.022),
            ..BEAD
        },
        &[
            Coat {
                name: "bamboo",
                fur: 0xFFFBF4,
                light: 0xFFFFFF,
                dark: 0x45424F,
                accent: 0x45424F,
                eye: 0x140F1A,
                pattern: Pattern::Panda,
            },
            Coat {
                name: "qinling",
                fur: 0xF6E7D2,
                light: 0xFFF7EA,
                dark: 0x8A6248,
                accent: 0x8A6248,
                eye: 0x24140E,
                pattern: Pattern::Panda,
            },
        ],
        GaitStyle {
            walk: AMBLE,
            run: AMBLE,
            slow_hz: 1.5,
            fast_hz: 4.0,
            duty: 0.6,
            lift: 0.075,
            bounce: 0.2,
            max_speed: 2.6,
            max_turn: 3.8,
        },
        Temperament { energy: 0.35, playful: 0.6, sleepy: 0.9, wag: 0.1 },
        260.0,
        false,
    )
}

fn capybara() -> Blueprint {
    let mut f = cat_frame();
    f.hip_z = 0.17;
    f.front = vec3(0.15, 0.115, 0.0);
    f.rear = vec3(-0.20, 0.125, 0.0);
    f.leg_r = 0.070;
    f.paw = vec3(0.080, 0.064, 0.046);
    f.chest = vec3(0.09, 0.0, 0.30);
    f.chest_r = vec3(0.225, 0.215, 0.205);
    f.rump = vec3(-0.16, 0.0, 0.295);
    f.rump_r = vec3(0.240, 0.235, 0.225);
    f.neck = vec3(0.17, 0.0, 0.42);
    f.head = vec3(0.22, 0.0, 0.58);
    f.head_r = vec3(0.260, 0.255, 0.225);
    f.tail = [
        vec3(-0.36, 0.0, 0.31),
        vec3(-0.37, 0.0, 0.31),
        vec3(-0.38, 0.0, 0.31),
        vec3(-0.39, 0.0, 0.31),
        vec3(-0.40, 0.0, 0.31),
    ];
    f.leg_paint = Paint::Dark;
    f.ear = vec3(0.11, 0.17, 0.76);
    let mut p = f.body();
    p.push(ball(HEAD, vec3(0.40, 0.0, 0.525), vec3(0.150, 0.180, 0.145), Paint::Accent, 0.09));
    mirrored(&mut p, EAR_L, EAR_R, |b, s| {
        tilted(b, vec3(0.10, 0.175 * s, 0.785), vec3(0.034, 0.054, 0.056), 0.0, 0.0, 0.0, Paint::Dark, 0.015)
    });
    f.finish(
        p,
        Face {
            eye_az: 44.0,
            eye_el: 10.0,
            eye_size: vec2(0.056, 0.062),
            nose_el: -6.0,
            nose_size: vec3(0.022, 0.050, 0.026),
            mouth_el: -20.0,
            ..BEAD
        },
        &[
            Coat {
                name: "river",
                fur: 0xB9825A,
                light: 0xD9AE86,
                dark: 0x7E543C,
                accent: 0x96664A,
                eye: 0x241A20,
                pattern: Pattern::Countershade,
            },
            Coat {
                name: "honey",
                fur: 0xD9A566,
                light: 0xF2D3A2,
                dark: 0xA3713F,
                accent: 0xBC864E,
                eye: 0x241A20,
                pattern: Pattern::Countershade,
            },
        ],
        GaitStyle {
            walk: AMBLE,
            run: TROT,
            slow_hz: 1.6,
            fast_hz: 4.5,
            duty: 0.62,
            lift: 0.065,
            bounce: 0.1,
            max_speed: 2.6,
            max_turn: 3.6,
        },
        Temperament { energy: 0.2, playful: 0.25, sleepy: 0.95, wag: 0.05 },
        330.0,
        false,
    )
}

fn axolotl() -> Blueprint {
    let mut f = cat_frame();
    f.hip_z = 0.13;
    f.front = vec3(0.10, 0.145, 0.0);
    f.rear = vec3(-0.16, 0.135, 0.0);
    f.leg_r = 0.056;
    f.paw = vec3(0.062, 0.056, 0.034);
    f.chest = vec3(0.06, 0.0, 0.20);
    f.chest_r = vec3(0.190, 0.165, 0.145);
    f.rump = vec3(-0.14, 0.0, 0.18);
    f.rump_r = vec3(0.170, 0.140, 0.125);
    f.neck = vec3(0.13, 0.0, 0.27);
    f.head = vec3(0.21, 0.0, 0.42);
    f.head_r = vec3(0.265, 0.340, 0.230);
    f.tail = [
        vec3(-0.25, 0.0, 0.19),
        vec3(-0.36, 0.0, 0.20),
        vec3(-0.47, 0.0, 0.22),
        vec3(-0.57, 0.0, 0.25),
        vec3(-0.66, 0.0, 0.30),
    ];
    f.ear = vec3(0.13, 0.28, 0.49);
    let mut p = f.body();
    for (i, lift) in [0.24f32, 0.13, 0.01].into_iter().enumerate() {
        let back = 0.05 * i as f32;
        mirrored(&mut p, EAR_L, EAR_R, |b, s| {
            cone(
                b,
                vec3(0.13 - back, 0.26 * s, 0.50 - 0.050 * i as f32),
                vec3(0.03 - back, (0.43 + 0.015 * i as f32) * s, 0.50 + lift),
                0.042,
                0.036,
                Paint::Accent,
                0.018,
            )
        });
    }
    for i in 0..TAIL_LINKS {
        let r = [0.110, 0.120, 0.120, 0.100, 0.045];
        p.push(flat_cone(
            TAIL + i,
            f.tail[i],
            f.tail[i + 1],
            r[i],
            r[i + 1],
            Vec3::Y,
            0.42,
            Paint::Fur,
            0.04,
        ));
    }
    f.finish(
        p,
        Face {
            eye_az: 50.0,
            eye_el: -2.0,
            eye_size: vec2(0.061, 0.066),
            nose_el: -8.0,
            nose_size: Vec3::ZERO,
            mouth: Mouth::Smile,
            mouth_el: -10.0,
            blush: true,
        },
        &[
            Coat {
                name: "blossom",
                fur: 0xFBC4CF,
                light: 0xFFE8EC,
                dark: 0xEE9BB0,
                accent: 0xEC6F92,
                eye: 0x241A20,
                pattern: Pattern::Countershade,
            },
            Coat {
                name: "wild",
                fur: 0x6E7B62,
                light: 0xA9B394,
                dark: 0x4B5743,
                accent: 0x9B6A86,
                eye: 0x241A20,
                pattern: Pattern::Spots,
            },
            Coat {
                name: "golden",
                fur: 0xFBE08A,
                light: 0xFFF6CF,
                dark: 0xE8BF52,
                accent: 0xF29A6B,
                eye: 0x241A20,
                pattern: Pattern::Countershade,
            },
            Coat {
                name: "lagoon",
                fur: 0x9FD3E6,
                light: 0xDDF3FA,
                dark: 0x6DAFCB,
                accent: 0x7C83D8,
                eye: 0x241A20,
                pattern: Pattern::Spots,
            },
        ],
        GaitStyle {
            walk: TROT,
            run: TROT,
            slow_hz: 1.8,
            fast_hz: 5.9,
            duty: 0.56,
            lift: 0.055,
            bounce: 0.05,
            max_speed: 2.5,
            max_turn: 4.2,
        },
        Temperament { energy: 0.45, playful: 0.6, sleepy: 0.7, wag: 0.8 },
        1100.0,
        false,
    )
}

fn frog() -> Blueprint {
    let mut f = cat_frame();
    f.flat_feet = true;
    f.hip_z = 0.15;
    f.front = vec3(0.17, 0.15, 0.0);
    f.rear = vec3(-0.14, 0.20, 0.0);
    f.leg_r = 0.056;
    f.paw = vec3(0.086, 0.078, 0.030);
    f.chest = vec3(0.05, 0.0, 0.25);
    f.chest_r = vec3(0.235, 0.240, 0.195);
    f.rump = vec3(-0.09, 0.0, 0.22);
    f.rump_r = vec3(0.215, 0.230, 0.175);
    f.neck = vec3(0.07, 0.0, 0.33);
    f.head = vec3(0.12, 0.0, 0.44);
    f.head_r = vec3(0.265, 0.320, 0.200);
    f.tail = [vec3(-0.24, 0.0, 0.22); TAIL_LINKS + 1];
    for (i, t) in f.tail.iter_mut().enumerate() {
        t.x -= 0.005 * i as f32;
    }
    f.ear = vec3(0.13, 0.18, 0.60);
    let mut p = f.body();
    mirrored(&mut p, HEAD, HEAD, |b, s| {
        ball(b, vec3(0.16, 0.185 * s, 0.61), vec3(0.108, 0.108, 0.108), Paint::Fur, 0.04)
    });
    mirrored(&mut p, upper(2), upper(3), |b, s| {
        tilted(b, vec3(-0.12, 0.215 * s, 0.17), vec3(0.15, 0.075, 0.105), 0.0, 0.0, 0.0, Paint::Fur, 0.04)
    });
    f.finish(
        p,
        Face {
            eye_az: 50.0,
            eye_el: 37.0,
            eye_size: vec2(0.068, 0.074),
            nose_el: 0.0,
            nose_size: Vec3::ZERO,
            mouth: Mouth::Smile,
            mouth_el: -7.0,
            blush: true,
        },
        &[
            Coat {
                name: "lily",
                fur: 0x86C45B,
                light: 0xF3F6C6,
                dark: 0x5C9A3C,
                accent: 0xF3F6C6,
                eye: 0x241A20,
                pattern: Pattern::Countershade,
            },
            Coat {
                name: "dart",
                fur: 0x3F7FE0,
                light: 0xA8CDFB,
                dark: 0x1F2C54,
                accent: 0xF4C542,
                eye: 0x241A20,
                pattern: Pattern::Spots,
            },
            Coat {
                name: "peach",
                fur: 0xF6A97F,
                light: 0xFFEBD6,
                dark: 0xDC7F55,
                accent: 0xFFEBD6,
                eye: 0x241A20,
                pattern: Pattern::Countershade,
            },
        ],
        GaitStyle {
            walk: HOP,
            run: HOP,
            slow_hz: 1.7,
            fast_hz: 3.2,
            duty: 0.44,
            lift: 0.10,
            bounce: 1.0,
            max_speed: 3.5,
            max_turn: 4.6,
        },
        Temperament { energy: 0.5, playful: 0.5, sleepy: 0.6, wag: 0.0 },
        210.0,
        false,
    )
}

fn bird_frame() -> Frame {
    Frame {
        hip_z: 0.13,
        front: vec3(0.0, 0.10, 0.0),
        rear: vec3(0.0, 0.10, 0.0),
        leg_r: 0.040,
        paw: vec3(0.095, 0.078, 0.030),
        chest: vec3(0.02, 0.0, 0.26),
        chest_r: vec3(0.205, 0.205, 0.185),
        rump: vec3(-0.10, 0.0, 0.26),
        rump_r: vec3(0.200, 0.195, 0.165),
        neck: vec3(0.05, 0.0, 0.38),
        head: vec3(0.09, 0.0, 0.59),
        head_r: vec3(0.255, 0.265, 0.240),
        tail: [
            vec3(-0.27, 0.0, 0.32),
            vec3(-0.32, 0.0, 0.36),
            vec3(-0.35, 0.0, 0.40),
            vec3(-0.37, 0.0, 0.43),
            vec3(-0.38, 0.0, 0.46),
        ],
        ear: vec3(0.07, 0.0, 0.81),
        leg_paint: Paint::Accent,
        flat_feet: true,
    }
}

fn drop_front_legs(p: &mut Vec<Part>) {
    p.retain(|q| !(upper(0)..=lower(1)).contains(&q.bone));
    for q in p.iter_mut() {
        if (upper(2)..=lower(3)).contains(&q.bone) {
            q.paint = Paint::Accent;
        }
    }
}

const WADDLER: GaitStyle = GaitStyle {
    walk: WADDLE,
    run: WADDLE,
    slow_hz: 2.0,
    fast_hz: 5.4,
    duty: 0.58,
    lift: 0.06,
    bounce: 0.3,
    max_speed: 2.3,
    max_turn: 4.2,
};

fn duck() -> Blueprint {
    let f = bird_frame();
    let mut p = f.body();
    drop_front_legs(&mut p);
    p.push(flat_cone(
        HEAD,
        vec3(0.30, 0.0, 0.535),
        vec3(0.41, 0.0, 0.53),
        0.088,
        0.080,
        Vec3::Z,
        0.42,
        Paint::Accent,
        0.012,
    ));
    p.push(cone(TAIL, vec3(-0.22, 0.0, 0.31), vec3(-0.34, 0.0, 0.42), 0.09, 0.034, Paint::Fur, 0.06));
    p.push(cone(EAR_L, vec3(0.09, 0.0, 0.81), vec3(0.02, 0.0, 0.89), 0.042, 0.034, Paint::Fur, 0.04));
    mirrored(&mut p, WING_L, WING_R, |b, s| {
        tilted(b, vec3(-0.06, 0.200 * s, 0.28), vec3(0.150, 0.050, 0.100), 0.0, 14.0, 0.0, Paint::Dark, 0.015)
    });
    f.finish(
        p,
        Face {
            eye_az: 38.0,
            eye_el: 0.0,
            eye_size: vec2(0.055, 0.069),
            nose_el: 0.0,
            nose_size: Vec3::ZERO,
            mouth: Mouth::Beak,
            mouth_el: 0.0,
            blush: true,
        },
        &[
            Coat {
                name: "duckling",
                fur: 0xFFDE6B,
                light: 0xFFF0B0,
                dark: 0xF6C644,
                accent: 0xF58F3C,
                eye: 0x241A20,
                pattern: Pattern::Countershade,
            },
            Coat {
                name: "pond",
                fur: 0xFDFBF5,
                light: 0xFFFFFF,
                dark: 0xE9E4D8,
                accent: 0xF7A03C,
                eye: 0x241A20,
                pattern: Pattern::Plain,
            },
            Coat {
                name: "mallard",
                fur: 0xC2AE98,
                light: 0xE4D7C6,
                dark: 0x8B7663,
                accent: 0xEFA73E,
                eye: 0x241A20,
                pattern: Pattern::Points,
            },
        ],
        WADDLER,
        Temperament { energy: 0.7, playful: 0.6, sleepy: 0.5, wag: 0.7 },
        480.0,
        true,
    )
}

fn penguin() -> Blueprint {
    let mut f = bird_frame();
    f.hip_z = 0.12;
    f.rear = vec3(0.0, 0.10, 0.0);
    f.front = f.rear;
    f.leg_r = 0.050;
    f.paw = vec3(0.095, 0.075, 0.030);
    f.chest = vec3(0.0, 0.0, 0.35);
    f.chest_r = vec3(0.205, 0.225, 0.205);
    f.rump = vec3(-0.01, 0.0, 0.25);
    f.rump_r = vec3(0.230, 0.250, 0.200);
    f.neck = vec3(0.0, 0.0, 0.47);
    f.head = vec3(0.03, 0.0, 0.67);
    f.head_r = vec3(0.260, 0.290, 0.245);
    f.tail = [
        vec3(-0.19, 0.0, 0.18),
        vec3(-0.23, 0.0, 0.16),
        vec3(-0.26, 0.0, 0.15),
        vec3(-0.28, 0.0, 0.14),
        vec3(-0.30, 0.0, 0.14),
    ];
    let mut p = f.body();
    drop_front_legs(&mut p);
    p.push(cone(HEAD, vec3(0.25, 0.0, 0.605), vec3(0.335, 0.0, 0.59), 0.050, 0.024, Paint::Accent, 0.012));
    p.push(cone(TAIL, vec3(-0.17, 0.0, 0.20), vec3(-0.29, 0.0, 0.14), 0.06, 0.02, Paint::Fur, 0.04));
    mirrored(&mut p, WING_L, WING_R, |b, s| {
        tilted(b, vec3(0.0, 0.250 * s, 0.33), vec3(0.080, 0.038, 0.140), 0.0, 0.0, 14.0 * s, Paint::Fur, 0.02)
    });
    f.finish(
        p,
        Face {
            eye_az: 34.0,
            eye_el: -5.0,
            eye_size: vec2(0.061, 0.074),
            nose_el: 0.0,
            nose_size: Vec3::ZERO,
            mouth: Mouth::Beak,
            mouth_el: 0.0,
            blush: true,
        },
        &[
            Coat {
                name: "chick",
                fur: 0x8E97AB,
                light: 0xFFFFFF,
                dark: 0x474D60,
                accent: 0xF2A03D,
                eye: 0x241A20,
                pattern: Pattern::Mask,
            },
            Coat {
                name: "adelie",
                fur: 0x353B50,
                light: 0xFFFFFF,
                dark: 0x252A3A,
                accent: 0xF58B3C,
                eye: 0x241A20,
                pattern: Pattern::Mask,
            },
            Coat {
                name: "fairy",
                fur: 0x5B8FCB,
                light: 0xFAFCFF,
                dark: 0x3F6CA3,
                accent: 0xF7B2A0,
                eye: 0x241A20,
                pattern: Pattern::Mask,
            },
        ],
        GaitStyle { max_speed: 1.9, slow_hz: 1.9, ..WADDLER },
        Temperament { energy: 0.55, playful: 0.7, sleepy: 0.5, wag: 0.4 },
        540.0,
        true,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_round_trip() {
        for s in Species::ALL {
            assert_eq!(Species::from_id(s.id()), Some(s));
            assert_eq!(Species::ALL[s.index()], s);
        }
    }

    #[test]
    fn every_animal_has_a_choice_of_coats() {
        for s in Species::ALL {
            assert!(s.blueprint().coats.len() >= 2, "{}", s.id());
        }
    }

    #[test]
    fn feet_rest_on_the_ground_below_their_hips() {
        for s in Species::ALL {
            let b = s.blueprint();
            for leg in 0..4 {
                assert_eq!(b.feet[leg].z, 0.0);
                assert!(b.joints[upper(leg)].z > 0.1);
            }
        }
    }
}
