use crate::rig::Eyes;
use crate::species::Species;
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mood {
    #[default]
    Idle,
    Nap,
    Play,
    Fidget,
    Happy,
    Wake,
}

impl Mood {
    pub const ALL: [Mood; 6] = [Mood::Idle, Mood::Nap, Mood::Play, Mood::Fidget, Mood::Happy, Mood::Wake];

    pub fn id(self) -> &'static str {
        match self {
            Mood::Idle => "idle",
            Mood::Nap => "nap",
            Mood::Play => "play",
            Mood::Fidget => "fidget",
            Mood::Happy => "happy",
            Mood::Wake => "wake",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Posture {
    pub lift: f32,
    pub settle: f32,
    pub tuck: f32,
    pub pitch: f32,
    pub roll: f32,
    pub yaw: f32,
    pub stretch: f32,
    pub bend_pitch: f32,
    pub bend_yaw: f32,
    pub head_pitch: f32,
    pub head_yaw: f32,
    pub head_roll: f32,
    pub look: f32,
    pub ear_pitch: [f32; 2],
    pub ear_spread: [f32; 2],
    pub tail_pitch: f32,
    pub tail_yaw: f32,
    pub tail_curl: f32,
    pub tail_sway: f32,
    pub wings: [f32; 2],
    pub feet: [Vec3; 4],
    pub mouth: f32,
    pub tongue: f32,
    pub prop: f32,
}

pub const CHANNELS: usize = 38;

impl Posture {
    pub const STAND: Posture = Posture {
        lift: 0.0,
        settle: 0.0,
        tuck: 0.0,
        pitch: 0.0,
        roll: 0.0,
        yaw: 0.0,
        stretch: 1.0,
        bend_pitch: 0.0,
        bend_yaw: 0.0,
        head_pitch: 0.0,
        head_yaw: 0.0,
        head_roll: 0.0,
        look: 1.0,
        ear_pitch: [0.0; 2],
        ear_spread: [0.0; 2],
        tail_pitch: 0.0,
        tail_yaw: 0.0,
        tail_curl: 0.0,
        tail_sway: 0.0,
        wings: [0.0; 2],
        feet: [Vec3::ZERO; 4],
        mouth: 0.0,
        tongue: 0.0,
        prop: 0.0,
    };

    pub fn channels(&self) -> [f32; CHANNELS] {
        let mut c = [0.0; CHANNELS];
        c[..13].copy_from_slice(&[
            self.lift,
            self.settle,
            self.tuck,
            self.pitch,
            self.roll,
            self.yaw,
            self.stretch,
            self.bend_pitch,
            self.bend_yaw,
            self.head_pitch,
            self.head_yaw,
            self.head_roll,
            self.look,
        ]);
        c[13..15].copy_from_slice(&self.ear_pitch);
        c[15..17].copy_from_slice(&self.ear_spread);
        c[17..21].copy_from_slice(&[self.tail_pitch, self.tail_yaw, self.tail_curl, self.tail_sway]);
        c[21..23].copy_from_slice(&self.wings);
        for (i, f) in self.feet.iter().enumerate() {
            c[23 + i * 3..26 + i * 3].copy_from_slice(&f.to_array());
        }
        c[35..38].copy_from_slice(&[self.mouth, self.tongue, self.prop]);
        c
    }

    pub fn from_channels(c: &[f32; CHANNELS]) -> Posture {
        Posture {
            lift: c[0],
            settle: c[1],
            tuck: c[2],
            pitch: c[3],
            roll: c[4],
            yaw: c[5],
            stretch: c[6],
            bend_pitch: c[7],
            bend_yaw: c[8],
            head_pitch: c[9],
            head_yaw: c[10],
            head_roll: c[11],
            look: c[12],
            ear_pitch: [c[13], c[14]],
            ear_spread: [c[15], c[16]],
            tail_pitch: c[17],
            tail_yaw: c[18],
            tail_curl: c[19],
            tail_sway: c[20],
            wings: [c[21], c[22]],
            feet: std::array::from_fn(|i| vec3(c[23 + i * 3], c[24 + i * 3], c[25 + i * 3])),
            mouth: c[35],
            tongue: c[36],
            prop: c[37],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Act {
    pub posture: Posture,
    pub eyes: Eyes,
    pub drift: f32,
    pub snap: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub t: f32,
    pub aim: Vec3,
    pub variant: u32,
}

pub fn seconds(species: Species, mood: Mood) -> f32 {
    match (mood, species) {
        (Mood::Idle | Mood::Nap, _) => f32::INFINITY,
        (Mood::Wake, _) => 1.1,
        (Mood::Play, Species::Cat) => 1.7,
        (Mood::Play, Species::Shiba) => 1.6,
        (Mood::Play, Species::Fox) => 2.0,
        (Mood::Play, Species::Bunny) => 0.9,
        (Mood::Play, Species::Panda) => 1.9,
        (Mood::Play, Species::Capybara) => 2.4,
        (Mood::Play, Species::Axolotl) => 1.2,
        (Mood::Play, Species::Frog) => 0.8,
        (Mood::Play, Species::Duck) => 1.3,
        (Mood::Play, Species::Penguin) => 1.9,
        (Mood::Fidget, _) => 3.2,
        (Mood::Happy, _) => 2.6,
    }
}

pub fn perform(species: Species, mood: Mood, cue: Cue) -> Act {
    let mut act = Act { posture: Posture::STAND, eyes: Eyes::Open, drift: 0.0, snap: 1.0 };
    if mood == Mood::Wake {
        wake(species, cue.t, &mut act);
    } else {
        match species {
            Species::Cat => cat(mood, cue, &mut act),
            Species::Shiba => shiba(mood, cue, &mut act),
            Species::Fox => fox(mood, cue, &mut act),
            Species::Bunny => bunny(mood, cue, &mut act),
            Species::Panda => panda(mood, cue, &mut act),
            Species::Capybara => capybara(mood, cue, &mut act),
            Species::Axolotl => axolotl(mood, cue, &mut act),
            Species::Frog => frog(mood, cue, &mut act),
            Species::Duck => duck(mood, cue, &mut act),
            Species::Penguin => penguin(mood, cue, &mut act),
        }
    }
    if matches!(mood, Mood::Nap) {
        act.eyes = Eyes::Asleep;
        act.posture.look = 0.0;
        act.posture.stretch *= 1.0 + 0.035 * (cue.t * 1.7).sin();
    }
    if matches!(mood, Mood::Happy) {
        act.eyes = Eyes::Happy;
    }
    act
}

fn wave(t: f32, hz: f32) -> f32 {
    (t * hz * TAU).sin()
}

fn bump(t: f32, from: f32, to: f32) -> f32 {
    if t <= from || t >= to { 0.0 } else { ((t - from) / (to - from) * PI).sin() }
}

fn ramp(t: f32, from: f32, to: f32) -> f32 {
    let x = ((t - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn flick(t: f32, every: f32, shift: f32) -> f32 {
    let p = (t + shift).rem_euclid(every);
    if p < 0.28 { (p / 0.28 * TAU).sin() } else { 0.0 }
}

fn sit() -> Posture {
    Posture {
        settle: 1.0,
        pitch: -0.62,
        feet: [
            vec3(-0.01, -0.02, 0.0),
            vec3(-0.01, 0.02, 0.0),
            vec3(0.12, 0.05, 0.0),
            vec3(0.12, -0.05, 0.0),
        ],
        tail_pitch: 0.5,
        ..Posture::STAND
    }
}

fn loaf() -> Posture {
    Posture {
        settle: 1.0,
        feet: [vec3(0.0, -0.03, 0.02), vec3(0.0, 0.03, 0.02), vec3(0.05, 0.02, 0.0), vec3(0.05, -0.02, 0.0)],
        ..Posture::STAND
    }
}

fn curl() -> Posture {
    Posture {
        bend_yaw: 1.05,
        head_yaw: -0.45,
        head_pitch: 0.02,
        head_roll: 0.24,
        ear_pitch: [-0.25; 2],
        tail_pitch: -0.55,
        tail_yaw: -0.75,
        tail_sway: -0.62,
        tail_curl: -0.12,
        look: 0.0,
        ..loaf()
    }
}

fn on_back() -> Posture {
    Posture {
        settle: 1.0,
        tuck: 1.0,
        roll: PI,
        pitch: 0.42,
        head_pitch: 1.25,
        look: 0.0,
        feet: [
            vec3(-0.03, -0.01, 0.06),
            vec3(-0.03, 0.01, 0.06),
            vec3(-0.03, 0.05, 0.05),
            vec3(-0.03, -0.05, 0.05),
        ],
        ..Posture::STAND
    }
}

fn on_side() -> Posture {
    Posture {
        settle: 1.0,
        tuck: 1.0,
        roll: 1.32,
        head_roll: -0.35,
        head_pitch: 0.1,
        look: 0.15,
        feet: [vec3(0.09, 0.0, 0.03), vec3(0.06, 0.0, 0.03), vec3(-0.10, 0.0, 0.02), vec3(-0.07, 0.0, 0.02)],
        ..Posture::STAND
    }
}

fn wake(species: Species, t: f32, a: &mut Act) {
    let s = bump(t, 0.05, 1.05);
    let p = &mut a.posture;
    a.eyes = if t < 0.55 { Eyes::Asleep } else { Eyes::Open };
    p.mouth = bump(t, 0.1, 0.8);
    p.look = 1.0 - s;
    if matches!(species, Species::Duck | Species::Penguin) {
        p.stretch = 1.0 + 0.14 * s;
        p.wings = [1.2 * s; 2];
        p.head_pitch = -0.4 * s;
    } else {
        p.pitch = 0.34 * s;
        p.lift = -0.03 * s;
        p.head_pitch = -0.35 * s;
        p.feet[0].x = 0.13 * s;
        p.feet[1].x = 0.13 * s;
        p.tail_pitch = 0.6 * s;
        p.ear_pitch = [-0.4 * s; 2];
        p.bend_pitch = -0.2 * s;
    }
}

fn cat(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            a.posture = if c.variant.is_multiple_of(2) { sit() } else { loaf() };
            let p = &mut a.posture;
            p.tail_yaw = 0.85;
            p.tail_sway = 0.42 + 0.14 * wave(t, 0.35);
            p.tail_curl = -0.25 + 0.1 * wave(t, 0.35);
            p.ear_spread = [0.25 * flick(t, 3.7, 0.0), 0.25 * flick(t, 5.3, 1.1)];
        }
        Mood::Nap => a.posture = curl(),
        Mood::Play => {
            let p = &mut a.posture;
            let crouch = 1.0 - ramp(t, 0.55, 0.7);
            p.pitch = 0.22 * crouch;
            p.lift = -0.045 * crouch;
            p.bend_yaw = 0.24 * wave(t, 4.0) * crouch;
            p.tail_yaw = 0.5 * wave(t, 3.0) * crouch;
            p.tail_pitch = 0.4;
            p.ear_pitch = [0.25; 2];
            for (i, start) in [0.62, 0.92, 1.22].into_iter().enumerate() {
                let s = bump(t, start, start + 0.30);
                if s > 0.0 {
                    let paw = i % 2;
                    p.feet[paw] = c.aim * s + Vec3::Z * 0.10 * s;
                    p.pitch = -0.22 * s;
                    p.roll = if paw == 0 { -0.12 } else { 0.12 } * s;
                    p.head_roll = if paw == 0 { 0.16 } else { -0.16 } * s;
                }
            }
            a.snap = 2.6;
        }
        Mood::Fidget => {
            a.posture = sit();
            let p = &mut a.posture;
            let up = ramp(t, 0.1, 0.4) * (1.0 - ramp(t, 2.7, 3.1));
            let rub = wave(t, 1.7);
            p.feet[0] = vec3(0.19, -0.02, 0.32 + 0.055 * rub) * up;
            p.head_pitch = (-0.04 + 0.14 * rub) * up;
            p.head_roll = -0.26 * up;
            p.head_yaw = 0.18 * up;
            p.look = 1.0 - up;
            p.tail_yaw = 0.7;
            p.tail_sway = 0.4;
            p.tongue = 0.45 * up * (rub > 0.0) as u8 as f32;
            a.eyes = if up > 0.5 { Eyes::Happy } else { Eyes::Open };
        }
        _ => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.tail_pitch = 0.75;
            p.tail_curl = 0.12;
            p.tail_sway = 0.08 * wave(t, 9.0);
            p.head_pitch = -0.16;
            p.head_roll = 0.2 * wave(t, 0.7);
            p.stretch = 1.0 + 0.008 * wave(t, 13.0);
        }
    }
}

fn shiba(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            a.posture = sit();
            let p = &mut a.posture;
            let tilt = wave(t, 0.13);
            p.head_roll = if tilt > 0.35 {
                0.36
            } else if tilt < -0.35 {
                -0.36
            } else {
                0.0
            };
            p.tail_yaw = 0.24 * wave(t, 2.2);
            p.tongue = 0.6 * (wave(t, 0.09) > 0.5) as u8 as f32;
        }
        Mood::Nap => {
            a.posture = on_back();
            let p = &mut a.posture;
            p.roll = PI - 0.18;
            p.tongue = 0.8;
            let dream = flick(t, 4.5, 0.0);
            p.feet[2].x += 0.05 * dream;
            p.feet[3].x -= 0.05 * dream;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let bow = ramp(t, 0.0, 0.2) * (1.0 - ramp(t, 1.05, 1.25));
            let hop = bump(t, 1.1, 1.45);
            p.pitch = 0.46 * bow - 0.25 * hop;
            p.lift = -0.035 * bow + 0.22 * hop;
            p.tuck = hop;
            p.feet[0] = vec3(0.12, 0.05, 0.0) * bow;
            p.feet[1] = vec3(0.12, -0.05, 0.0) * bow;
            p.head_pitch = -0.32 * bow;
            p.tail_yaw = 0.65 * wave(t, 5.5);
            p.bend_yaw = 0.16 * wave(t, 5.5);
            p.mouth = 0.8;
            p.tongue = 0.9;
            a.snap = 1.8;
        }
        Mood::Fidget => {
            let p = &mut a.posture;
            let go = ramp(t, 0.1, 0.5) * (1.0 - ramp(t, 2.5, 3.0));
            p.yaw = TAU * 2.0 * ramp(t, 0.2, 2.8);
            p.bend_yaw = 0.95 * go;
            p.head_yaw = 0.8 * go;
            p.look = 1.0 - go;
            p.tail_yaw = 0.6 * go + 0.3 * wave(t, 4.0);
            let run = wave(t, 4.0) * go;
            p.feet[0].z = 0.06 * run.max(0.0);
            p.feet[3].z = 0.06 * run.max(0.0);
            p.feet[1].z = 0.06 * (-run).max(0.0);
            p.feet[2].z = 0.06 * (-run).max(0.0);
            p.mouth = 0.7 * go;
            a.snap = 2.0;
        }
        _ => {
            let p = &mut a.posture;
            let wag = wave(t, 4.5);
            p.bend_yaw = 0.30 * wag;
            p.tail_yaw = 0.9 * wag;
            p.lift = 0.05 * wave(t, 2.25).abs();
            p.head_roll = 0.22 * wave(t, 1.1);
            p.head_pitch = -0.2;
            p.ear_pitch = [-0.55; 2];
            p.tongue = 1.0;
            p.mouth = 0.8;
            a.snap = 2.5;
        }
    }
}

fn fox(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            a.posture = sit();
            let p = &mut a.posture;
            p.tail_yaw = -0.95;
            p.tail_sway = -0.55 + 0.05 * wave(t, 0.3);
            p.tail_pitch = 0.35;
            p.tail_curl = -0.1;
            p.ear_spread = [0.3 * wave(t, 0.21).max(0.0), -0.3 * wave(t, 0.17).max(0.0)];
            p.ear_pitch = [0.15 * wave(t, 0.19), 0.15 * wave(t, 0.23)];
        }
        Mood::Nap => {
            a.posture = curl();
            let p = &mut a.posture;
            p.tail_yaw = -1.0;
            p.tail_sway = -0.72;
            p.tail_pitch = -0.2;
            p.tail_curl = 0.05;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let crouch = ramp(t, 0.0, 0.25) * (1.0 - ramp(t, 0.42, 0.5));
            let leap = bump(t, 0.45, 1.0);
            let dive = ramp(t, 0.62, 0.95);
            let stuck = ramp(t, 0.95, 1.0) * (1.0 - ramp(t, 1.6, 1.85));
            p.lift = -0.05 * crouch + 0.62 * leap + 0.10 * stuck;
            p.pitch = 0.15 * crouch - 0.55 * bump(t, 0.45, 0.72) + 0.95 * dive * (1.0 - ramp(t, 1.6, 1.85));
            p.head_pitch = 0.75 * dive * (1.0 - ramp(t, 1.6, 1.85));
            p.tuck = ramp(t, 0.47, 0.55) * (1.0 - ramp(t, 1.65, 1.8));
            p.settle = 0.0;
            p.look = 0.0;
            p.bend_yaw = 0.26 * wave(t, 5.0) * stuck;
            p.tail_yaw = 0.7 * wave(t, 5.0) * stuck;
            p.tail_pitch = 0.5 * stuck;
            for f in &mut p.feet[2..] {
                f.x = -0.08 * leap + 0.05 * wave(t, 5.0) * stuck;
            }
            a.drift = if (0.45..1.0).contains(&t) { 1.1 } else { 0.0 };
            a.snap = 3.0;
        }
        Mood::Fidget => {
            let p = &mut a.posture;
            let down = ramp(t, 0.0, 0.4) * (1.0 - ramp(t, 2.6, 3.1));
            p.pitch = 0.24 * down;
            p.head_pitch = (0.48 + 0.07 * wave(t, 3.4)) * down;
            p.head_yaw = 0.45 * wave(t, 0.5) * down;
            p.look = 1.0 - down;
            p.tail_pitch = 0.45 * down;
            p.tail_yaw = 0.25 * wave(t, 0.8);
            p.feet[0].z = 0.05 * wave(t, 0.9).max(0.0);
            p.ear_pitch = [0.25 * down; 2];
        }
        _ => {
            a.posture = on_back();
            let p = &mut a.posture;
            p.bend_yaw = 0.42 * wave(t, 1.6);
            p.roll = PI + 0.35 * wave(t, 1.6);
            p.tail_yaw = 0.5 * wave(t, 1.6);
            for (i, f) in p.feet.iter_mut().enumerate() {
                f.x += 0.045 * wave(t + i as f32 * 0.13, 1.9);
            }
            p.mouth = 0.8;
        }
    }
}

fn bunny(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let upright = Posture {
        pitch: -1.0,
        feet: [
            vec3(-0.02, -0.03, 0.17),
            vec3(-0.02, 0.03, 0.17),
            vec3(0.13, 0.02, 0.0),
            vec3(0.13, -0.02, 0.0),
        ],
        ..sit()
    };
    match mood {
        Mood::Idle => {
            a.posture = if c.variant.is_multiple_of(3) { upright } else { loaf() };
            let p = &mut a.posture;
            p.ear_spread = [0.3 * wave(t, 0.16).max(0.0), -0.3 * wave(t, 0.13).max(0.0)];
            p.ear_pitch = [0.35 * wave(t, 0.11).max(0.0), -0.5 * (wave(t, 0.09) > 0.3) as u8 as f32];
            p.head_pitch = 0.025 * wave(t, 5.0);
        }
        Mood::Nap => {
            a.posture = on_side();
            a.posture.ear_pitch = [-0.75, -0.55];
        }
        Mood::Play => {
            let p = &mut a.posture;
            let leap = bump(t, 0.12, 0.72);
            p.lift = -0.05 * bump(t, 0.0, 0.14) + 0.62 * leap - 0.04 * bump(t, 0.7, 0.88);
            p.tuck = ramp(t, 0.12, 0.2) * (1.0 - ramp(t, 0.66, 0.74));
            p.bend_yaw = 1.0 * bump(t, 0.16, 0.7);
            p.roll = 0.62 * bump(t, 0.2, 0.7);
            p.yaw = TAU * 0.5 * ramp(t, 0.15, 0.7);
            p.ear_pitch = [-0.8 * leap, 0.4 * leap];
            p.feet[2].x = -0.13 * leap;
            p.feet[3].x = -0.11 * leap;
            p.look = 0.0;
            a.snap = 3.2;
        }
        Mood::Fidget => {
            a.posture = upright;
            let p = &mut a.posture;
            let rub = wave(t, 2.6);
            p.feet[0] = vec3(0.09, -0.02, 0.31 + 0.055 * rub);
            p.feet[1] = vec3(0.09, 0.02, 0.31 - 0.055 * rub);
            p.head_pitch = -0.02 + 0.1 * rub.abs();
            p.look = 0.0;
            p.ear_pitch = [-0.4, -0.4 + 0.5 * bump(t, 1.4, 2.6)];
            a.eyes = Eyes::Happy;
        }
        _ => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.stretch = 0.93 + 0.01 * wave(t, 11.0);
            p.ear_pitch = [-1.05; 2];
            p.head_pitch = -0.10;
            p.look = 0.3;
        }
    }
}

fn panda(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let slump = Posture {
        pitch: -1.12,
        stretch: 0.97,
        feet: [
            vec3(0.06, -0.04, 0.16),
            vec3(0.06, 0.04, 0.16),
            vec3(0.32, 0.04, 0.05),
            vec3(0.32, -0.04, 0.05),
        ],
        ..sit()
    };
    match mood {
        Mood::Idle => {
            a.posture = slump;
            let p = &mut a.posture;
            p.head_roll = 0.13 * wave(t, 0.17);
            p.roll = 0.05 * wave(t, 0.21);
            p.feet[2].z += 0.03 * wave(t, 0.8).max(0.0);
        }
        Mood::Nap => {
            a.posture = Posture {
                yaw: 1.3,
                pitch: 0.40,
                head_pitch: 0.62,
                tuck: 0.0,
                feet: [
                    vec3(0.02, 0.10, 0.0),
                    vec3(0.02, -0.10, 0.0),
                    vec3(0.07, 0.03, 0.0),
                    vec3(0.07, -0.03, 0.0),
                ],
                ear_pitch: [0.1; 2],
                ..loaf()
            };
        }
        Mood::Play => {
            let spin = ramp(t, 0.15, 1.1);
            let rolling = ramp(t, 0.12, 0.2) * (1.0 - ramp(t, 1.05, 1.15));
            a.posture = slump;
            let p = &mut a.posture;
            if t < 1.12 {
                p.pitch = TAU * spin;
                p.head_pitch = TAU * spin + 0.55 * rolling;
                p.lift = 0.12 * rolling;
                p.settle = 1.0;
                p.tuck = rolling;
                p.look = 0.0;
                p.feet = [Vec3::Z * 0.05; 4];
                a.eyes = Eyes::Happy;
            } else {
                p.pitch = -1.12 + 0.22 * wave(t - 1.12, 2.2) * (1.9 - t).max(0.0);
                p.head_roll = 0.3 * wave(t - 1.12, 1.8) * (1.9 - t).max(0.0);
            }
            a.drift = if (0.15..1.1).contains(&t) { 0.9 } else { 0.0 };
            a.snap = 4.0;
        }
        Mood::Fidget => {
            a.posture = slump;
            let p = &mut a.posture;
            let bite = wave(t, 2.8);
            p.prop = ramp(t, 0.0, 0.25) * (1.0 - ramp(t, 2.8, 3.1));
            p.feet[0] = vec3(0.17, 0.00, 0.33);
            p.feet[1] = vec3(0.17, 0.00, 0.33);
            p.mouth = 0.5 * bite.max(0.0);
            p.head_pitch = 0.10 + 0.05 * bite;
            p.look = 0.35;
        }
        _ => {
            a.posture = on_back();
            let p = &mut a.posture;
            p.roll = PI + 0.5 * wave(t, 0.8);
            p.feet[2] = vec3(0.06, -0.02, -0.02 + 0.04 * wave(t, 1.6));
            p.feet[3] = vec3(0.06, 0.02, -0.02 - 0.04 * wave(t, 1.6));
            p.mouth = 0.6;
        }
    }
}

fn capybara(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.look = 0.45;
            p.head_pitch = -0.06;
            p.ear_spread = [0.4 * flick(t, 4.1, 0.0), 0.4 * flick(t, 6.7, 2.0)];
            a.eyes = if wave(t, 0.08) > 0.2 { Eyes::Asleep } else { Eyes::Open };
        }
        Mood::Nap => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.stretch = 0.92;
            p.head_pitch = -0.06;
            p.prop = 1.0;
            p.feet[0] = vec3(0.16, 0.05, 0.0);
            p.feet[1] = vec3(0.16, -0.05, 0.0);
            p.feet[2].x = -0.12;
            p.feet[3].x = -0.12;
        }
        Mood::Play => {
            let p = &mut a.posture;
            p.ear_spread = [0.55 * flick(t, 0.5, 0.0) * (t < 0.9) as u8 as f32, 0.0];
            p.head_roll = 0.10 * ramp(t, 0.6, 1.4);
            p.look = 0.5;
            a.eyes = if (0.9..1.8).contains(&t) { Eyes::Asleep } else { Eyes::Open };
        }
        Mood::Fidget => {
            let p = &mut a.posture;
            p.head_roll = 0.09 * wave(t, 1.8);
            p.head_yaw = 0.05 * (t * 1.8 * TAU).cos();
            p.head_pitch = 0.14;
            p.mouth = 0.35 * wave(t, 1.8).max(0.0);
            p.ear_spread = [0.3 * flick(t, 1.6, 0.0), 0.0];
        }
        _ => {
            a.posture = on_side();
            let p = &mut a.posture;
            p.roll = 1.2;
            p.feet[2].x += 0.035 * wave(t, 1.2);
            p.head_roll = -0.5;
        }
    }
}

fn axolotl(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let flutter = |s: f32| [0.16 * wave(t, 0.9 * s), 0.16 * wave(t + 0.2, 0.9 * s)];
    match mood {
        Mood::Idle => {
            let p = &mut a.posture;
            p.lift = 0.13 + 0.035 * wave(t, 0.4);
            p.tuck = 1.0;
            p.pitch = -0.08 + 0.05 * wave(t + 0.4, 0.4);
            for (i, f) in p.feet.iter_mut().enumerate() {
                *f = vec3(0.04 * wave(t + i as f32 * 0.31, 0.7), 0.0, 0.03);
            }
            p.ear_pitch = flutter(1.0);
            p.tail_yaw = 0.22 * wave(t, 0.5);
            p.tail_sway = 0.24 * wave(t - 0.3, 0.5);
        }
        Mood::Nap => {
            a.posture = loaf();
            let p = &mut a.posture;
            p.stretch = 0.9;
            p.feet[0] = vec3(0.02, 0.10, 0.0);
            p.feet[1] = vec3(0.02, -0.10, 0.0);
            p.feet[2] = vec3(-0.05, 0.09, 0.0);
            p.feet[3] = vec3(-0.05, -0.09, 0.0);
            p.ear_spread = [-0.55, 0.55];
            p.tail_pitch = -0.12;
            p.tail_curl = -0.10;
            p.tail_sway = 0.18;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let up = ramp(t, 0.0, 0.2) * (1.0 - ramp(t, 0.95, 1.2));
            p.lift = 0.30 * up;
            p.tuck = up;
            p.roll = TAU * ramp(t, 0.15, 0.95);
            p.tail_sway = 0.45 * wave(t, 3.0);
            p.ear_pitch = [-0.5 * up; 2];
            p.look = 0.0;
            a.drift = 1.3 * up;
            a.snap = 4.0;
        }
        Mood::Fidget => {
            let p = &mut a.posture;
            p.lift = 0.05;
            p.tuck = 0.6;
            p.bend_yaw = 0.35 * wave(t, 1.0);
            p.tail_yaw = 0.45 * wave(t - 0.12, 1.0);
            p.tail_sway = 0.5 * wave(t - 0.24, 1.0);
            p.mouth = bump(t, 0.8, 2.2);
            p.ear_pitch = flutter(2.2);
        }
        _ => {
            let p = &mut a.posture;
            p.lift = 0.20 + 0.04 * wave(t, 1.0);
            p.tuck = 1.0;
            p.pitch = -0.72;
            p.feet[0] = vec3(0.03, 0.10, 0.10 + 0.07 * wave(t, 2.2));
            p.feet[1] = vec3(0.03, -0.10, 0.10 - 0.07 * wave(t, 2.2));
            p.ear_pitch = flutter(2.5);
            p.head_roll = 0.2 * wave(t, 1.1);
            p.tail_sway = 0.3 * wave(t, 1.1);
            p.mouth = 0.6;
        }
    }
}

fn frog(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let squat = Posture {
        pitch: -0.12,
        feet: [vec3(0.02, 0.03, 0.0), vec3(0.02, -0.03, 0.0), vec3(0.10, 0.06, 0.0), vec3(0.10, -0.06, 0.0)],
        ..loaf()
    };
    match mood {
        Mood::Idle => {
            a.posture = squat;
            a.posture.stretch = 1.0 + 0.028 * wave(t, 1.6);
        }
        Mood::Nap => {
            a.posture = squat;
            let p = &mut a.posture;
            p.stretch = 0.76;
            p.head_pitch = -0.1;
            for (i, f) in p.feet.iter_mut().enumerate() {
                f.y += if i % 2 == 0 { 0.08 } else { -0.08 };
            }
        }
        Mood::Play => {
            a.posture = squat;
            let p = &mut a.posture;
            let zap = bump(t, 0.16, 0.46);
            p.tongue = zap;
            p.mouth = ramp(t, 0.05, 0.14) * (1.0 - ramp(t, 0.5, 0.6));
            p.pitch = -0.12 - 0.12 * zap;
            p.stretch = 1.0 - 0.10 * bump(t, 0.0, 0.16) + 0.08 * zap - 0.05 * bump(t, 0.5, 0.7);
            a.eyes = if t > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 6.0;
        }
        Mood::Fidget => {
            a.posture = squat;
            let p = &mut a.posture;
            let croak = bump(t, 0.3, 0.9) + bump(t, 1.2, 1.8) + bump(t, 2.1, 2.7);
            p.stretch = 1.0 + 0.17 * croak;
            p.mouth = croak;
            p.head_pitch = -0.16 * croak;
            a.snap = 1.8;
        }
        _ => {
            a.posture = squat;
            let p = &mut a.posture;
            let hop = wave(t, 1.3).max(0.0);
            p.settle = 1.0;
            p.lift = 0.24 * hop;
            p.tuck = (hop * 4.0).min(1.0);
            p.stretch = 1.0 + 0.12 * wave(t, 1.3);
            p.roll = 0.14 * wave(t, 0.65);
            p.mouth = 0.5;
            a.snap = 3.0;
        }
    }
}

fn duck(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let nest = Posture { settle: 1.0, ..Posture::STAND };
    match mood {
        Mood::Idle => {
            a.posture = if c.variant.is_multiple_of(2) { nest } else { Posture::STAND };
            let p = &mut a.posture;
            p.head_roll = 0.24 * (wave(t, 0.14) > 0.4) as u8 as f32;
            p.bend_yaw = 0.22 * flick(t, 4.4, 0.0);
        }
        Mood::Nap => {
            a.posture = nest;
            let p = &mut a.posture;
            p.head_yaw = 2.55;
            p.head_pitch = 0.42;
            p.stretch = 0.95;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let fly = bump(t, 0.12, 1.15);
            p.lift = 0.36 * fly;
            p.tuck = (fly * 5.0).min(1.0);
            p.wings = [(0.7 + 0.75 * wave(t, 7.0)) * (fly * 3.0).min(1.0); 2];
            p.pitch = -0.22 * fly;
            p.mouth = 1.0;
            for f in &mut p.feet[2..] {
                f.x = 0.04 * wave(t, 6.0) * fly;
            }
            a.snap = 4.0;
        }
        Mood::Fidget => {
            let p = &mut a.posture;
            let shake = bump(t, 0.2, 1.4);
            p.bend_yaw = 0.42 * wave(t, 6.0) * shake;
            p.wings = [0.35 * shake + 0.15 * wave(t, 6.0) * shake; 2];
            let preen = bump(t, 1.6, 3.0);
            p.head_yaw = 1.5 * preen;
            p.head_pitch = (0.45 + 0.1 * wave(t, 4.0)) * preen;
            p.look = 1.0 - preen;
            a.snap = 2.5;
        }
        _ => {
            let p = &mut a.posture;
            p.stretch = 1.0 + 0.09 * wave(t, 2.4);
            p.roll = 0.17 * wave(t, 1.2);
            p.head_roll = -0.2 * wave(t, 1.2);
            p.bend_yaw = 0.25 * wave(t, 2.4);
            p.wings = [0.35 + 0.3 * wave(t, 2.4); 2];
            a.snap = 2.0;
        }
    }
}

fn penguin(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => {
            let p = &mut a.posture;
            p.wings = [0.32 + 0.08 * wave(t, 0.5); 2];
            p.roll = 0.045 * wave(t, 0.35);
            p.head_roll = 0.2 * (wave(t, 0.12) > 0.5) as u8 as f32;
        }
        Mood::Nap => {
            let p = &mut a.posture;
            p.roll = 0.09 * wave(t, 0.22);
            p.head_pitch = 0.34 + 0.12 * wave(t, 0.22).max(0.0);
            p.wings = [0.05; 2];
            p.stretch = 0.94;
        }
        Mood::Play => {
            let p = &mut a.posture;
            let flat = ramp(t, 0.12, 0.38) * (1.0 - ramp(t, 1.45, 1.8));
            p.pitch = 1.32 * flat;
            p.settle = flat;
            p.tuck = flat;
            p.lift = 0.20 * bump(t, 0.05, 0.4);
            p.head_pitch = 0.12 * flat;
            p.wings = [1.15 * flat + 0.1 * wave(t, 3.0) * flat; 2];
            p.feet[2] = vec3(-0.05, 0.0, 0.0) * flat;
            p.feet[3] = vec3(-0.05, 0.0, 0.0) * flat;
            a.eyes = if flat > 0.6 { Eyes::Happy } else { Eyes::Open };
            a.drift = 3.4 * ramp(t, 0.25, 0.4) * (1.0 - ramp(t, 0.6, 1.5));
            a.snap = 2.6;
        }
        Mood::Fidget => {
            let p = &mut a.posture;
            let flap = bump(t, 0.2, 2.2);
            p.wings = [(0.75 + 0.55 * wave(t, 4.0)) * flap; 2];
            p.head_pitch = -0.36 * flap;
            p.stretch = 1.0 + 0.06 * flap;
            p.mouth = flap;
            p.look = 1.0 - flap;
            p.bend_yaw = 0.3 * wave(t, 6.0) * bump(t, 2.3, 3.0);
            a.snap = 2.0;
        }
        _ => {
            let p = &mut a.posture;
            p.wings = [1.45 + 0.2 * wave(t, 3.0); 2];
            p.roll = 0.2 * wave(t, 1.5);
            p.feet[2].z = 0.05 * wave(t, 1.5).max(0.0);
            p.feet[3].z = 0.05 * (-wave(t, 1.5)).max(0.0);
            p.lift = 0.03 * wave(t, 3.0).abs();
            a.snap = 2.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels_round_trip() {
        let c: [f32; CHANNELS] = std::array::from_fn(|i| i as f32 + 0.5);
        assert_eq!(Posture::from_channels(&c).channels(), c);
    }

    #[test]
    fn every_animal_has_its_own_take_on_every_mood() {
        for mood in [Mood::Idle, Mood::Nap, Mood::Play, Mood::Fidget, Mood::Happy] {
            for (i, a) in Species::ALL.into_iter().enumerate() {
                for b in &Species::ALL[i + 1..] {
                    let differs = (0..20).any(|k| {
                        let cue = Cue { t: k as f32 * 0.09, aim: Vec3::X, variant: 0 };
                        perform(a, mood, cue).posture.channels() != perform(*b, mood, cue).posture.channels()
                    });
                    assert!(differs, "{} and {} share {}", a.id(), b.id(), mood.id());
                }
            }
        }
    }

    #[test]
    fn naps_are_taken_with_closed_eyes() {
        for s in Species::ALL {
            let cue = Cue { t: 1.0, aim: Vec3::X, variant: 0 };
            assert_eq!(perform(s, Mood::Nap, cue).eyes, Eyes::Asleep);
        }
    }
}
