use super::aviary::*;
use super::duck::wings;
use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let leg = Limb::new(
        vec3(-0.010, 0.064, 0.205),
        vec3(0.020, 0.078, 0.0),
        [0.0, 0.70, 1.00, 0.35],
        0.7,
        30.0,
        0.0,
        AHEAD,
    );
    let flesh = Flesh {
        girth: [0.066, 0.048, 0.036, 0.034],
        paw: vec3(0.050, 0.046, 0.026),
        toes: 0.004,
        paint: Paint::Accent,
    };
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.050, 0.0, 0.225),
            waist: vec3(-0.025, 0.0, 0.300),
            neck: vec3(0.0, 0.0, 0.420),
            atlas: vec3(0.010, 0.0, 0.490),
            jaw: vec3(0.180, 0.0, 0.560),
            vertebrae: [13, 7, 1, 13, 7],
        },
        thorax: [vec3(0.0, 0.0, 0.370), vec3(0.166, 0.186, 0.165)],
        belly: [vec3(-0.004, 0.0, 0.285), vec3(0.164, 0.180, 0.152)],
        rump: [vec3(-0.040, 0.0, 0.225), vec3(0.134, 0.148, 0.118)],
        throat: [0.165, 0.165],
        head: [vec3(0.030, 0.0, 0.600), vec3(0.200, 0.226, 0.182)],
        ear: vec3(0.0, 0.120, 0.750),
        tail_from: vec3(-0.130, 0.0, 0.210),
        tail_to: vec3(-0.275, 0.0, 0.125),
        tail_rest: vec2(0.0, 0.0),
        fore: leg,
        hind: leg,
        fore_flesh: flesh,
        hind_flesh: flesh,
        wing: Some(Wing {
            root: vec3(-0.005, 0.168, 0.440),
            bones: [0.110, 0.125, 0.125],
            folded: [vec3(-0.280, 0.440, -1.000), vec3(-0.400, 0.020, -1.000), vec3(-0.750, -0.180, -0.900)],
        }),
    };
    let mut p = f.body();
    talons(&mut p, vec3(0.020, 0.078, 0.0), 0.024, Paint::Accent);
    p.push(cone(
        HEAD,
        [vec3(0.225, 0.0, 0.602), vec3(0.252, 0.0, 0.548)],
        [0.030, 0.013],
        Paint::Accent,
        0.008,
    ));
    p.push(cone(
        JAW,
        [vec3(0.205, 0.0, 0.556), vec3(0.226, 0.0, 0.540)],
        [0.022, 0.012],
        Paint::Accent,
        0.006,
    ));
    cheeks(&mut p, vec3(0.130, 0.088, 0.600), vec3(0.092, 0.104, 0.112), Paint::Fur);
    quills(&f, [0.056, 0.056, 0.056, 0.056, 0.052, 0.042], 0.50, Paint::Dark, &mut p);
    wings(&f, [0.060, 0.080, 0.070, 0.034], 0.44, Paint::Fur, &mut p);
    let bird = f.finish(
        p,
        Nature {
            face: beaked(31.0, 3.0, [0.036, 0.040]),
            coats: COATS,
            gait: GaitStyle {
                strides: &[WADDLE, Stride { froude: 0.5, rest: 0.0, ..PERCH_HOP }],
                lift: 0.07,
                sway: 0.18,
                flutter: 0.60,
                max_speed: 2.4,
                max_turn: 4.2,
                thrust: 9.0,
                ..GaitStyle::PLAIN
            },
            temperament: FAMILIAR,
            voice_hz: 360.0,
        },
    );
    Blueprint { neck_ring: 0.165, ..bird }
}

const COATS: &[Coat] = &[
    coat("tawny", [0xB48F72, 0xFBEBD5, 0x84634F, 0xF7C988], Pattern::Owl),
    coat("barn", [0xF0CB94, 0xFFFDF7, 0xC79A66, 0xFBD9B6], Pattern::Owl),
    coat("snowy", [0xFDFCFA, 0xFFFFFF, 0xB9B7C8, 0xF7CE86], Pattern::Owl),
    coat("great grey", [0xA9A8B6, 0xEFEEF4, 0x777588, 0xFBD37E], Pattern::Owl),
];

const SWIVEL: Mood = Mood::Trick(0);
const HOOT: Mood = Mood::Trick(1);
const BOB: Mood = Mood::Trick(2);
const WINGS: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Owl",
    ground: "#a99fd0",
    grip: Grip::Flap,
    den: Den { kind: Kind::Leaves, wide: 0.36 },
    moves: &[
        Move::new(SWIVEL, "Turn its head right round", 3.8).seen(0.3),
        Move::new(HOOT, "Hoot at the moon", 3.0).heard(Sound::Call).seen(0.4),
        Move::new(BOB, "Bob its head", 3.0).heard(Sound::Greet).seen(0.1),
        Move::new(WINGS, "Fly without a sound", 3.4).seen(0.5),
        Move::new(Mood::Play, "Pounce on a leaf", 2.2).heard(Sound::Play).seen(0.7),
        Move::new(Mood::Nap, "Sleep through the day", f32::INFINITY).seen(0.3),
        Move::new(Mood::Happy, "Fluff up and sway", 2.8).heard(Sound::Happy).seen(0.2),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            p.head_yaw = 0.70 * sometimes(t, 0.11, 0.45) - 0.65 * sometimes(t, 0.08, 0.5);
            p.head_roll = 0.40 * sometimes(t, 0.14, 0.62);
            p.stretch = 1.0 + 0.015 * wave(t, 0.25);
            a.snap = 1.5;
        }
        Mood::Nap => {
            *p = Posture { settle: 0.9, stretch: 0.92, ..Posture::STAND };
            p.head_pitch = 0.18;
            p.head_roll = 0.10 * wave(t, 0.08);
        }
        SWIVEL => {
            let round = hold(t, [0.3, 1.5, 2.0, 3.2]);
            p.head_yaw = 2.7 * round;
            p.look = 1.0 - hold(t, [0.1, 0.3, 3.2, 3.6]);
            p.stretch = 1.0 + 0.04 * round;
            p.head_roll = 0.35 * bump(t, 3.2, 3.8);
            a.snap = 2.0;
        }
        HOOT => {
            let on = hold(t, [0.1, 0.5, 2.4, 2.9]);
            let hoo = [0.35, 1.0, 1.35, 1.7].map(|s| bump(t, s, s + 0.42)).iter().sum::<f32>().min(1.0);
            p.head_pitch = -0.26 * on;
            p.stretch = 1.0 + 0.05 * hoo - 0.03 * on;
            p.mouth = 0.55 * hoo;
            p.neck = 0.12 * hoo;
            p.look = 1.0 - on;
            a.eyes = if on > 0.5 { Eyes::Asleep } else { Eyes::Open };
            a.snap = 2.6;
        }
        BOB => {
            let on = hold(t, [0.1, 0.4, 2.5, 2.9]);
            p.head_yaw = 0.42 * wave(t, 0.75) * on;
            p.head_roll = 0.50 * wave(t + 0.33, 0.75) * on;
            p.stretch = 1.0 + 0.07 * wave(t, 1.5) * on;
            p.roll = 0.08 * wave(t, 0.75) * on;
            a.snap = 2.6;
        }
        WINGS => {
            let up = hold(t, [0.1, 0.8, 2.5, 3.2]);
            let open = (up * 3.0).min(1.0);
            p.lift = (0.36 + 0.05 * wave(t, 1.6)) * up;
            p.tuck = (up * 5.0).min(1.0);
            p.pitch = 0.20 * up;
            p.look = 1.0 - 0.7 * up;
            flap(p, open, (0.15 + 0.60 * wave(t, 1.6)) * open);
            p.tips = [0.30 * wave(t - 0.12, 1.6) * open; 2];
            a.snap = 2.6;
        }
        Mood::Play => {
            let crouch = hold(t, [0.1, 0.4, 0.6, 0.7]);
            let fly = bump(t, 0.65, 1.55);
            p.settle = crouch;
            p.head_yaw = 0.30 * wave(t, 2.5) * crouch;
            p.lift = 0.42 * fly;
            p.tuck = (fly * 4.0).min(1.0);
            p.feet[2] = vec3(0.09, 0.0, 0.03) * fly;
            p.feet[3] = p.feet[2];
            p.pitch = -0.30 * fly;
            flap(p, (fly * 3.0).min(1.0), 0.75 * wave(t, 3.6) * fly);
            a.drift = 1.1 * fly;
            a.eyes = if t > 1.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.2;
        }
        Mood::Hide => fly_in(c, a, 4.0),
        Mood::Emerge => fly_out(c, a, 4.0),
        _ => {
            let on = hold(t, [0.1, 0.4, 2.3, 2.7]);
            p.roll = 0.12 * wave(t, 1.0) * on;
            p.head_roll = -0.28 * wave(t, 1.0) * on;
            p.stretch = 1.0 - 0.04 * wave(t, 2.0).abs() * on;
            p.twist = 0.10 * wave(t, 5.0) * bump(t, 2.0, 2.7);
            flap(p, 0.22 * on, 0.10 * wave(t, 2.0) * on);
            a.eyes = Eyes::Happy;
            a.snap = 2.6;
        }
    }
}
