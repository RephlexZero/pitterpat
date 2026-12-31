use super::aviary::*;
use super::duck::wings;
use super::*;
use glam::{vec2, vec3};

const INK: Paint = Paint::Fixed(vec3(0.27, 0.23, 0.30));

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
        girth: [0.062, 0.044, 0.032, 0.030],
        paw: vec3(0.050, 0.046, 0.026),
        toes: 0.004,
        paint: Paint::Accent,
    };
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.045, 0.0, 0.220),
            waist: vec3(-0.025, 0.0, 0.290),
            neck: vec3(0.005, 0.0, 0.390),
            atlas: vec3(0.020, 0.0, 0.460),
            jaw: vec3(0.190, 0.0, 0.525),
            vertebrae: [13, 7, 1, 13, 7],
        },
        thorax: [vec3(0.005, 0.0, 0.345), vec3(0.152, 0.164, 0.150)],
        belly: [vec3(-0.004, 0.0, 0.275), vec3(0.150, 0.162, 0.142)],
        rump: [vec3(-0.040, 0.0, 0.215), vec3(0.124, 0.134, 0.110)],
        throat: [0.150, 0.145],
        head: [vec3(0.045, 0.0, 0.560), vec3(0.205, 0.208, 0.180)],
        ear: vec3(-0.090, 0.0, 0.690),
        tail_from: vec3(-0.125, 0.0, 0.205),
        tail_to: vec3(-0.285, 0.0, 0.135),
        tail_rest: vec2(0.0, 0.0),
        fore: leg,
        hind: leg,
        fore_flesh: flesh,
        hind_flesh: flesh,
        wing: Some(Wing {
            root: vec3(0.0, 0.150, 0.410),
            bones: [0.095, 0.105, 0.110],
            folded: [vec3(-0.300, 0.420, -1.000), vec3(-0.420, 0.020, -1.000), vec3(-0.750, -0.180, -0.900)],
        }),
    };
    let mut p = f.body();
    talons(&mut p, vec3(0.020, 0.078, 0.0), 0.024, Paint::Accent);
    p.push(cone(HEAD, [vec3(0.215, 0.0, 0.560), vec3(0.485, 0.0, 0.545)], [0.050, 0.013], INK, 0.008));
    p.push(cone(JAW, [vec3(0.205, 0.0, 0.530), vec3(0.440, 0.0, 0.526)], [0.036, 0.012], INK, 0.008));
    for (bone, root, tip) in [
        (EAR_L, vec3(-0.060, 0.0, 0.700), vec3(-0.170, 0.0, 0.775)),
        (EAR_R, vec3(-0.110, 0.0, 0.650), vec3(-0.215, 0.0, 0.690)),
    ] {
        p.push(cone(bone, [root, tip], [0.052, 0.022], Paint::Fur, 0.03));
    }
    quills(&f, [0.050, 0.046, 0.044, 0.042, 0.038, 0.030], 0.55, Paint::Dark, &mut p);
    wings(&f, [0.050, 0.066, 0.056, 0.026], 0.44, Paint::Fur, &mut p);
    let bird = f.finish(
        p,
        Nature {
            face: beaked(40.0, 5.0, [0.029, 0.035]),
            coats: COATS,
            gait: GaitStyle {
                strides: &[PERCH_HOP],
                lift: 0.08,
                flutter: 0.75,
                max_speed: 2.5,
                max_turn: 4.8,
                thrust: 10.0,
                ..GaitStyle::PLAIN
            },
            temperament: FAMILIAR,
            voice_hz: 1320.0,
        },
    );
    Blueprint { neck_ring: 0.150, ..bird }
}

const COATS: &[Coat] = &[
    coat("common", [0x62B9E4, 0xFFFBF2, 0x3F88C6, 0xF9A868], Pattern::Kingfisher),
    coat("belted", [0x8EA4C8, 0xFFFFFF, 0x66799F, 0xDDE4F0], Pattern::Kingfisher),
    coat("emerald", [0x74CFA8, 0xFFFDF0, 0x469C86, 0xF7B77C], Pattern::Kingfisher),
    coat("ruddy", [0xF0937A, 0xFFEBD8, 0xC46A72, 0xF7C08C], Pattern::Kingfisher),
];

const DIVE: Mood = Mood::Trick(0);
const HOVER: Mood = Mood::Trick(1);
const BASH: Mood = Mood::Trick(2);
const RATTLE: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Kingfisher",
    ground: "#8fd6d2",
    grip: Grip::Flap,
    den: Den { kind: Kind::Pond, wide: 0.33 },
    moves: &[
        Move::new(DIVE, "Dive for a fish", 4.0).heard(Sound::Play).seen(0.7),
        Move::new(HOVER, "Hover on the spot", 3.0).seen(0.6),
        Move::new(BASH, "Show off its catch", 3.0).heard(Sound::Happy).seen(0.7),
        Move::new(RATTLE, "Rattle its call", 2.6).heard(Sound::Call).seen(0.7),
        Move::new(Mood::Play, "Dart into the air", 1.9).heard(Sound::Play).seen(0.6),
        Move::new(Mood::Nap, "Nod off on the bank", f32::INFINITY).seen(0.6),
        Move::new(Mood::Happy, "Bob up and down", 2.8).heard(Sound::Happy).seen(0.5),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            p.head_pitch = 0.30 * sometimes(t, 0.17, 0.5);
            p.head_roll = 0.26 * sometimes(t, 0.12, 0.55);
            p.lift = 0.025 * flick(t, 3.7, 0.0).abs();
            p.tail_pitch = 0.35 * flick(t, 3.7, 0.0);
            p.ear_pitch = [0.4 * sometimes(t, 0.10, 0.6); 2];
            a.snap = 2.0;
        }
        Mood::Nap => {
            *p = Posture { settle: 1.0, stretch: 0.93, ..Posture::STAND };
            p.head_pitch = 0.26;
            p.head_roll = 0.14;
            p.ear_pitch = [-0.25; 2];
        }
        DIVE => {
            let aim = hold(t, [0.1, 0.4, 0.6, 0.7]);
            let under = hold(t, [1.05, 1.25, 1.75, 1.95]);
            let drop = hold(t, [0.80, 1.05, 1.25, 1.40]);
            let back = bump(t, 1.75, 2.55);
            p.den = hold(t, [0.3, 0.6, 2.4, 2.9]);
            p.lift = 0.40 * bump(t, 0.6, 1.2) + 0.34 * back;
            p.pitch = 0.25 * aim + 1.25 * drop - 0.20 * back;
            p.head_pitch = 0.35 * aim;
            p.sink = 0.85 * c.tall * under;
            p.look = 1.0 - hold(t, [0.1, 0.4, 2.2, 2.6]);
            flap(p, 0.95 * back + 0.4 * bump(t, 0.6, 0.9), 0.75 * wave(t, 7.0) * back);
            p.prop = hold(t, [1.5, 1.6, 3.4, 3.8]);
            p.tuck = hold(t, [0.6, 0.8, 2.3, 2.6]);
            p.head_roll = 0.22 * hold(t, [2.6, 2.8, 3.3, 3.6]);
            a.scatter = ((1.05..1.3).contains(&t) || (1.75..1.95).contains(&t)).then_some(Glyph::Bubble);
            a.eyes = if t > 2.0 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.6;
        }
        HOVER => {
            let up = hold(t, [0.1, 0.6, 2.3, 2.9]);
            let open = (up * 3.0).min(1.0);
            p.lift = (0.38 + 0.03 * wave(t, 1.2)) * up;
            p.tuck = (up * 5.0).min(1.0);
            p.pitch = -0.30 * up;
            p.head_pitch = 0.55 * up;
            p.tail_pitch = 0.45 * up;
            flap(p, open, (0.20 + 0.75 * wave(t, 8.0)) * open);
            p.look = 1.0 - up;
            a.snap = 3.6;
        }
        BASH => {
            let on = hold(t, [0.1, 0.4, 2.5, 2.9]);
            let whack = [0.7, 1.15, 1.6].map(|s| bump(t, s, s + 0.36)).iter().sum::<f32>();
            p.prop = on;
            p.head_yaw = 0.60 * whack;
            p.head_pitch = -0.20 * on + 0.55 * whack;
            p.pitch = 0.14 * whack;
            p.stretch = 1.0 + 0.05 * on;
            p.look = 1.0 - on;
            p.ear_pitch = [0.6 * on; 2];
            a.eyes = if t > 1.9 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.6;
        }
        RATTLE => {
            let on = hold(t, [0.1, 0.35, 2.0, 2.4]);
            p.mouth = (0.55 + 0.45 * wave(t, 8.0)) * on;
            p.head_pitch = -0.28 * on;
            p.stretch = 1.0 + 0.07 * on;
            p.ear_pitch = [0.9 * on; 2];
            p.tail_pitch = 0.30 * wave(t, 4.0) * on;
            flap(p, 0.18 * on, 0.0);
            a.eyes = if on > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.4;
        }
        Mood::Play => flutter_up(t, 0.44, 7.5, a),
        Mood::Hide => fly_in(c, a, 7.5),
        Mood::Emerge => fly_out(c, a, 7.5),
        _ => dance(t, 1.3, 0.5, a),
    }
}
