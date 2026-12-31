use super::aviary::*;
use super::duck::wings;
use super::*;
use glam::{vec2, vec3};

const SHANK: Paint = Paint::Fixed(vec3(0.52, 0.47, 0.52));
const INK: Paint = Paint::Fixed(vec3(0.27, 0.23, 0.30));

pub fn blueprint() -> Blueprint {
    let leg = Limb::new(
        vec3(-0.020, 0.080, 0.205),
        vec3(0.030, 0.092, 0.0),
        [0.0, 0.45, 0.80, 0.42],
        0.86,
        62.0,
        0.0,
        AHEAD,
    );
    let flesh = Flesh {
        girth: [0.064, 0.040, 0.028, 0.026],
        paw: vec3(0.062, 0.054, 0.022),
        toes: 0.024,
        paint: SHANK,
    };
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.130, 0.0, 0.290),
            waist: vec3(-0.025, 0.0, 0.290),
            neck: vec3(0.120, 0.0, 0.350),
            atlas: vec3(0.155, 0.0, 0.680),
            jaw: vec3(0.265, 0.0, 0.715),
            vertebrae: [13, 7, 1, 13, 7],
        },
        thorax: [vec3(0.050, 0.0, 0.285), vec3(0.165, 0.158, 0.148)],
        belly: [vec3(-0.060, 0.0, 0.275), vec3(0.185, 0.166, 0.145)],
        rump: [vec3(-0.170, 0.0, 0.295), vec3(0.135, 0.124, 0.112)],
        throat: [0.088, 0.066],
        head: [vec3(0.195, 0.0, 0.755), vec3(0.140, 0.132, 0.122)],
        ear: vec3(0.120, 0.0, 0.860),
        tail_from: vec3(-0.270, 0.0, 0.330),
        tail_to: vec3(-0.385, 0.0, 0.410),
        tail_rest: vec2(0.0, 0.0),
        fore: leg,
        hind: leg,
        fore_flesh: flesh,
        hind_flesh: flesh,
        wing: Some(Wing {
            root: vec3(0.040, 0.128, 0.350),
            bones: [0.135, 0.145, 0.150],
            folded: [vec3(-0.95, 0.32, -0.16), vec3(-0.90, -0.05, 0.12), vec3(-1.0, -0.20, 0.02)],
        }),
    };
    let mut p = f.body();
    let neck = [
        (vec3(0.115, 0.0, 0.335), 0.108),
        (vec3(0.200, 0.0, 0.440), 0.072),
        (vec3(0.165, 0.0, 0.590), 0.056),
        (vec3(0.180, 0.0, 0.715), 0.068),
    ];
    swanlike(&mut p, &neck);
    let bill = [vec3(0.300, 0.0, 0.742), vec3(0.430, 0.0, 0.708)];
    p.push(fin(HEAD, bill, [0.052, 0.042], Vec3::Z, 0.55, Paint::Accent, 0.012));
    p.push(fin(
        JAW,
        bill.map(|v| v - vec3(0.010, 0.0, 0.028)),
        [0.040, 0.034],
        Vec3::Z,
        0.40,
        Paint::Accent,
        0.010,
    ));
    p.push(ball(HEAD, vec3(0.322, 0.0, 0.782), vec3(0.036, 0.030, 0.028), INK, 0.012));
    quills(&f, [0.078, 0.066, 0.054, 0.044, 0.034, 0.024], 0.70, Paint::Fur, &mut p);
    wings(&f, [0.074, 0.100, 0.088, 0.040], 0.42, Paint::Fur, &mut p);
    let bird = f.finish(
        p,
        Nature {
            face: beaked(44.0, 6.0, [0.022, 0.026]),
            coats: COATS,
            gait: GaitStyle {
                strides: &[WADDLE],
                lift: 0.06,
                sway: 0.16,
                flutter: 0.35,
                max_speed: 2.2,
                max_turn: 3.8,
                thrust: 8.0,
                ..GaitStyle::PLAIN
            },
            temperament: FAMILIAR,
            voice_hz: 340.0,
        },
    );
    Blueprint { neck_ring: 0.086, ..bird }
}

const COATS: &[Coat] = &[
    coat("mute", [0xFFFEFB, 0xFFFFFF, 0xE7E5EF, 0xFFA66E], Pattern::Plain),
    coat("black", [0x5A5668, 0x7A7688, 0x47434F, 0xF27C78], Pattern::Plain),
    coat("cygnet", [0xCFC8C4, 0xF4F0EC, 0xB0A8A6, 0xA7A2AE], Pattern::Plain),
    coat("black-necked", [0xFFFEFB, 0x575263, 0xE7E5EF, 0xF7A3A0], Pattern::Eagle),
];

const BUSK: Mood = Mood::Trick(0);
const GLIDE: Mood = Mood::Trick(1);
const PREEN: Mood = Mood::Trick(2);
const COURT: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Swan",
    ground: "#a8d4ea",
    grip: Grip::Flap,
    den: Den { kind: Kind::Pond, wide: 0.38 },
    moves: &[
        Move::new(BUSK, "Raise its wings", 3.4).heard(Sound::Greet).seen(0.6),
        Move::new(GLIDE, "Glide across the lake", 4.6).seen(1.0),
        Move::new(PREEN, "Preen its feathers", 3.4).seen(0.8),
        Move::new(COURT, "Bow like a dancer", 3.2).heard(Sound::Happy).seen(1.1),
        Move::new(Mood::Play, "Run on the water", 1.9).heard(Sound::Play).seen(0.8),
        Move::new(Mood::Nap, "Rest its head on its back", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Sway its long neck", 2.8).heard(Sound::Happy).seen(0.6),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            p.neck = 0.08 * wave(t, 0.16);
            p.head_pitch = 0.10 * wave(t + 1.0, 0.16);
            p.head_yaw = 0.26 * sometimes(t, 0.12, 0.5);
            p.tail_yaw = 0.40 * flick(t, 5.3, 0.0);
            a.snap = 1.2;
        }
        Mood::Nap => {
            let down = ramp(t, 0.0, 1.2);
            p.settle = down;
            p.neck = -0.55 * down;
            p.reach = -0.34 * down;
            p.head_pitch = 0.30 * down;
            p.head_yaw = 0.45 * down;
        }
        BUSK => {
            let up = hold(t, [0.1, 0.8, 2.6, 3.2]);
            flap(p, 0.62 * up, (0.70 + 0.05 * wave(t, 0.8)) * up);
            p.neck = -0.20 * up;
            p.head_pitch = 0.32 * up;
            p.stretch = 1.0 + 0.04 * up;
            p.tail_pitch = 0.30 * up;
            a.snap = 2.0;
        }
        GLIDE => {
            let on = hold(t, [0.1, 0.8, 3.7, 4.4]);
            p.den = on;
            p.sink = 0.17 * on;
            p.lift = 0.10 * (bump(t, 0.3, 0.8) + bump(t, 3.7, 4.2));
            p.roll = 0.035 * wave(t, 0.5) * on;
            p.neck = 0.08 * wave(t, 0.5) * on;
            p.head_pitch = 0.20 * on;
            p.yaw = 0.35 * wave(t, 0.27) * on;
            flap(p, 0.30 * on, 0.35 * on);
            a.eyes = if on > 0.8 { Eyes::Happy } else { Eyes::Open };
            a.scatter = (on > 0.9 && t.rem_euclid(0.9) < 0.04).then_some(Glyph::Bubble);
        }
        PREEN => {
            let on = hold(t, [0.1, 0.8, 2.7, 3.2]);
            p.head_yaw = 1.25 * on;
            p.head_pitch = (0.45 + 0.10 * wave(t, 2.4)) * on;
            p.neck = 0.12 * wave(t, 1.2) * on;
            p.reach = -0.12 * on;
            p.spread = [0.40 * on, 0.0];
            p.mouth = 0.25 * wave(t, 4.8).max(0.0) * on;
            p.look = 1.0 - on;
            a.eyes = if on > 0.6 { Eyes::Asleep } else { Eyes::Open };
            a.snap = 1.8;
        }
        COURT => {
            let bow = hold(t, [0.2, 0.9, 1.4, 2.0]);
            let rise = hold(t, [1.8, 2.2, 2.6, 3.0]);
            p.neck = 0.55 * bow - 0.12 * rise;
            p.head_pitch = 0.62 * bow - 0.20 * rise;
            p.pitch = 0.18 * bow - 0.08 * rise;
            p.look = 1.0 - bow;
            flap(p, 0.35 * bow + 0.80 * rise, 0.30 * bow + 0.45 * rise);
            a.eyes = if bow > 0.5 {
                Eyes::Asleep
            } else if rise > 0.5 {
                Eyes::Happy
            } else {
                Eyes::Open
            };
            a.scatter = (rise > 0.8 && t.rem_euclid(0.4) < 0.04).then_some(Glyph::Heart);
            a.snap = 2.0;
        }
        Mood::Play => flutter_up(t, 0.26, 3.6, a),
        Mood::Hide => fly_in(c, a, 3.6),
        Mood::Emerge => fly_out(c, a, 3.6),
        _ => {
            let on = hold(t, [0.1, 0.4, 2.3, 2.7]);
            p.neck = 0.18 * wave(t, 1.1) * on;
            p.head_roll = 0.26 * wave(t, 0.55) * on;
            p.head_yaw = 0.24 * wave(t + 0.4, 0.55) * on;
            p.tail_yaw = 0.55 * wave(t, 3.2) * on;
            flap(p, 0.25 * on, 0.20 * wave(t, 2.2) * on);
            a.eyes = Eyes::Happy;
            a.snap = 2.4;
        }
    }
}
