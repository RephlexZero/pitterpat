use super::aviary::*;
use super::duck::wings;
use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let leg = Limb::new(
        vec3(-0.010, 0.076, 0.225),
        vec3(0.022, 0.090, 0.0),
        [0.0, 0.70, 1.00, 0.35],
        0.7,
        30.0,
        0.0,
        AHEAD,
    );
    let flesh = Flesh {
        girth: [0.082, 0.056, 0.036, 0.032],
        paw: vec3(0.054, 0.050, 0.028),
        toes: 0.004,
        paint: Paint::Accent,
    };
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.050, 0.0, 0.235),
            waist: vec3(-0.025, 0.0, 0.325),
            neck: vec3(0.010, 0.0, 0.480),
            atlas: vec3(0.030, 0.0, 0.560),
            jaw: vec3(0.205, 0.0, 0.615),
            vertebrae: [13, 7, 1, 13, 7],
        },
        thorax: [vec3(0.012, 0.0, 0.395), vec3(0.172, 0.182, 0.170)],
        belly: [vec3(0.0, 0.0, 0.295), vec3(0.156, 0.168, 0.150)],
        rump: [vec3(-0.038, 0.0, 0.230), vec3(0.130, 0.142, 0.118)],
        throat: [0.135, 0.130],
        head: [vec3(0.060, 0.0, 0.660), vec3(0.178, 0.182, 0.164)],
        ear: vec3(-0.020, 0.0, 0.800),
        tail_from: vec3(-0.130, 0.0, 0.215),
        tail_to: vec3(-0.385, 0.0, 0.095),
        tail_rest: vec2(0.0, 0.0),
        fore: leg,
        hind: leg,
        fore_flesh: flesh,
        hind_flesh: flesh,
        wing: Some(Wing {
            root: vec3(-0.005, 0.165, 0.485),
            bones: [0.130, 0.145, 0.150],
            folded: [vec3(-0.280, 0.460, -1.000), vec3(-0.400, 0.040, -1.000), vec3(-0.750, -0.180, -0.900)],
        }),
    };
    let mut p = f.body();
    talons(&mut p, vec3(0.022, 0.090, 0.0), 0.027, Paint::Accent);
    for (from, to, wide) in [
        (vec3(0.215, 0.0, 0.668), vec3(0.300, 0.0, 0.654), [0.058, 0.046]),
        (vec3(0.300, 0.0, 0.654), vec3(0.340, 0.0, 0.606), [0.046, 0.028]),
        (vec3(0.340, 0.0, 0.606), vec3(0.334, 0.0, 0.566), [0.028, 0.012]),
    ] {
        p.push(cone(HEAD, [from, to], wide, Paint::Accent, 0.02));
    }
    p.push(cone(
        JAW,
        [vec3(0.205, 0.0, 0.612), vec3(0.270, 0.0, 0.596)],
        [0.036, 0.022],
        Paint::Accent,
        0.008,
    ));
    both(&mut p, [HEAD, HEAD], |bone, s| {
        let ends = [vec3(0.205, 0.050 * s, 0.722), vec3(0.120, 0.150 * s, 0.752)];
        cone(bone, ends, [0.026, 0.030], Paint::Fur, 0.02)
    });
    for (bone, root, tip) in [
        (EAR_L, vec3(-0.060, 0.045, 0.745), vec3(-0.165, 0.055, 0.735)),
        (EAR_R, vec3(-0.060, -0.045, 0.745), vec3(-0.165, -0.055, 0.735)),
    ] {
        p.push(cone(bone, [root, tip], [0.050, 0.020], Paint::Light, 0.03));
    }
    quills(&f, [0.056, 0.058, 0.064, 0.070, 0.072, 0.062], 0.42, Paint::Fur, &mut p);
    wings(&f, [0.064, 0.088, 0.078, 0.034], 0.42, Paint::Fur, &mut p);
    let bird = f.finish(
        p,
        Nature {
            face: beaked(41.0, 6.0, [0.026, 0.031]),
            coats: COATS,
            gait: GaitStyle {
                strides: &[WADDLE, Stride { froude: 0.5, rest: 0.0, ..PERCH_HOP }],
                lift: 0.07,
                sway: 0.18,
                flutter: 0.60,
                max_speed: 2.5,
                max_turn: 4.2,
                thrust: 9.0,
                ..GaitStyle::PLAIN
            },
            temperament: FAMILIAR,
            voice_hz: 720.0,
        },
    );
    Blueprint { neck_ring: 0.135, ..bird }
}

const COATS: &[Coat] = &[
    coat("bald", [0x8F7264, 0xFFFDF8, 0x6E5650, 0xFFCB62], Pattern::Eagle),
    coat("golden", [0xA5805F, 0xE8BE82, 0x7F6050, 0xFFD071], Pattern::Eagle),
    coat("harpy", [0x8E95A8, 0xEDEFF5, 0x646B80, 0xF3CF86], Pattern::Eagle),
    coat("osprey", [0xFFFBF4, 0xFFFFFF, 0x8D7468, 0xA9B9CC], Pattern::Heron),
];

const SOAR: Mood = Mood::Trick(0);
const CRY: Mood = Mood::Trick(1);
const MANTLE: Mood = Mood::Trick(2);
const GLARE: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Eagle",
    ground: "#a9c4e4",
    grip: Grip::Flap,
    den: Den { kind: Kind::Leaves, wide: 0.38 },
    moves: &[
        Move::new(SOAR, "Soar on the wind", 4.4).seen(0.5),
        Move::new(CRY, "Cry from the peak", 2.8).heard(Sound::Call).seen(0.7),
        Move::new(MANTLE, "Spread its great wings", 3.4).heard(Sound::Greet).seen(0.2),
        Move::new(GLARE, "Stare you down", 3.0).seen(0.1),
        Move::new(Mood::Play, "Swoop", 1.9).heard(Sound::Play).seen(0.6),
        Move::new(Mood::Nap, "Roost with its head down", f32::INFINITY).seen(0.6),
        Move::new(Mood::Happy, "Beat its wings", 2.8).heard(Sound::Happy).seen(0.3),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            p.head_yaw = 0.45 * sometimes(t, 0.13, 0.45) - 0.40 * sometimes(t, 0.09, 0.5);
            p.head_roll = 0.18 * sometimes(t, 0.11, 0.6);
            flap(p, 0.16 * flick(t, 6.1, 1.0).abs(), 0.0);
            p.stretch = 1.0 + 0.02 * wave(t, 0.25);
            a.snap = 1.8;
        }
        Mood::Nap => {
            *p = Posture { settle: 0.7, stretch: 0.93, ..Posture::STAND };
            p.head_pitch = 0.34;
            p.head_yaw = 0.25;
        }
        SOAR => {
            let up = hold(t, [0.1, 0.9, 3.4, 4.2]);
            let open = (up * 3.0).min(1.0);
            let beat = bump(t, 0.1, 1.1) + bump(t, 3.3, 4.2);
            p.lift = 0.40 * up;
            p.tuck = (up * 5.0).min(1.0);
            p.pitch = 0.55 * up;
            p.head_pitch = -0.10 * up;
            p.roll = 0.32 * wave(t - 0.9, 0.42) * hold(t, [0.9, 1.3, 3.0, 3.4]);
            p.tail_pitch = -0.25 * up;
            p.look = 1.0 - up;
            flap(p, open, 0.16 * open + 0.60 * wave(t, 3.2) * beat);
            p.tips = [0.22 * open; 2];
            a.snap = 2.6;
        }
        CRY => {
            let up = hold(t, [0.1, 0.45, 2.1, 2.6]);
            p.head_pitch = -0.55 * up;
            p.mouth = (0.85 + 0.15 * wave(t, 9.0)) * hold(t, [0.3, 0.45, 1.9, 2.1]);
            p.stretch = 1.0 + 0.07 * up;
            p.pitch = -0.10 * up;
            flap(p, 0.30 * up, 0.25 * up);
            p.look = 1.0 - up;
            a.snap = 2.8;
        }
        MANTLE => {
            let up = hold(t, [0.1, 0.8, 2.6, 3.2]);
            flap(p, up, (0.50 + 0.06 * wave(t, 0.9)) * up);
            p.tips = [0.30 * up; 2];
            p.stretch = 1.0 + 0.06 * up;
            p.head_pitch = -0.16 * up;
            p.head_yaw = 0.30 * wave(t, 0.4) * up;
            a.snap = 2.4;
        }
        GLARE => {
            let near = hold(t, [0.2, 0.8, 2.3, 2.8]);
            p.pitch = 0.20 * near;
            p.head_pitch = 0.05 * near;
            p.head_roll = 0.55 * hold(t, [1.0, 1.2, 1.6, 1.75]) - 0.55 * hold(t, [1.65, 1.85, 2.2, 2.5]);
            flap(p, 0.14 * near, 0.0);
            a.snap = 3.0;
        }
        Mood::Play => flutter_up(t, 0.42, 4.2, a),
        Mood::Hide => fly_in(c, a, 4.2),
        Mood::Emerge => fly_out(c, a, 4.2),
        _ => {
            let on = hold(t, [0.1, 0.4, 2.3, 2.7]);
            flap(p, 0.95 * on, (0.25 + 0.55 * wave(t, 2.4)) * on);
            p.lift = 0.06 * wave(t - 0.1, 2.4).max(0.0) * on;
            p.head_pitch = -0.14 * on;
            a.eyes = Eyes::Happy;
            a.snap = 2.8;
        }
    }
}
