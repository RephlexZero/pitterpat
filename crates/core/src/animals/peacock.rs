use super::aviary::*;
use super::duck::wings;
use super::*;
use glam::{vec2, vec3};

const SHANK: Paint = Paint::Fixed(vec3(0.66, 0.58, 0.58));
const INK: Paint = Paint::Fixed(vec3(0.27, 0.23, 0.30));

pub fn blueprint() -> Blueprint {
    let leg = Limb::new(
        vec3(-0.015, 0.072, 0.245),
        vec3(0.026, 0.078, 0.0),
        [0.0, 0.50, 0.85, 0.46],
        0.86,
        64.0,
        0.0,
        AHEAD,
    );
    let flesh = Flesh {
        girth: [0.064, 0.038, 0.024, 0.023],
        paw: vec3(0.060, 0.050, 0.020),
        toes: 0.02,
        paint: SHANK,
    };
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.115, 0.0, 0.330),
            waist: vec3(-0.020, 0.0, 0.330),
            neck: vec3(0.095, 0.0, 0.390),
            atlas: vec3(0.135, 0.0, 0.610),
            jaw: vec3(0.230, 0.0, 0.650),
            vertebrae: [13, 7, 1, 13, 7],
        },
        thorax: [vec3(0.055, 0.0, 0.330), vec3(0.150, 0.142, 0.145)],
        belly: [vec3(-0.045, 0.0, 0.308), vec3(0.158, 0.146, 0.140)],
        rump: [vec3(-0.135, 0.0, 0.325), vec3(0.124, 0.114, 0.112)],
        throat: [0.108, 0.076],
        head: [vec3(0.160, 0.0, 0.700), vec3(0.142, 0.140, 0.130)],
        ear: vec3(0.130, 0.0, 0.810),
        tail_from: vec3(-0.215, 0.0, 0.350),
        tail_to: vec3(-0.665, 0.0, 0.155),
        tail_rest: vec2(0.0, 0.0),
        fore: leg,
        hind: leg,
        fore_flesh: flesh,
        hind_flesh: flesh,
        wing: Some(Wing {
            root: vec3(0.045, 0.118, 0.365),
            bones: [0.105, 0.115, 0.120],
            folded: [vec3(-0.800, 0.620, -0.350), vec3(0.100, 0.100, -0.350), vec3(-1.000, -0.050, 0.0)],
        }),
    };
    let mut p = f.body();
    p.push(cone(HEAD, [vec3(0.275, 0.0, 0.696), vec3(0.355, 0.0, 0.672)], [0.040, 0.015], INK, 0.010));
    p.push(cone(JAW, [vec3(0.265, 0.0, 0.670), vec3(0.325, 0.0, 0.656)], [0.027, 0.012], INK, 0.008));
    for (bone, lean, high) in [(EAR_L, 0.045, 0.930), (EAR_L, -0.018, 0.950), (EAR_L, -0.080, 0.925)] {
        let tip = vec3(0.140 + lean, 0.0, high);
        p.push(cone(bone, [vec3(0.140, 0.0, 0.810), tip], [0.014, 0.012], Paint::Fur, 0.008));
        p.push(ball(bone, tip, vec3(0.028, 0.026, 0.028), Paint::Accent, 0.008));
    }
    quills(&f, [0.090, 0.112, 0.128, 0.136, 0.134, 0.105], 0.50, Paint::Fur, &mut p);
    wings(&f, [0.058, 0.072, 0.062, 0.030], 0.42, Paint::Fur, &mut p);
    let bird = f.finish(
        p,
        Nature {
            face: beaked(44.0, 5.0, [0.023, 0.027]),
            coats: COATS,
            gait: GaitStyle {
                strides: &[WADDLE],
                lift: 0.075,
                sway: 0.08,
                flutter: 0.35,
                max_speed: 2.4,
                max_turn: 3.8,
                thrust: 9.0,
                ..GaitStyle::PLAIN
            },
            temperament: FAMILIAR,
            voice_hz: 560.0,
        },
    );
    Blueprint { neck_ring: 0.1, ..bird }
}

const COATS: &[Coat] = &[
    coat("blue", [0x5C93E2, 0xFFF0C8, 0x4470BE, 0x7CCBA4], Pattern::Peacock),
    coat("white", [0xFFFEFC, 0xF2EEF8, 0xDCD7EA, 0xFBFAFF], Pattern::Peacock),
    coat("emerald", [0x5FBF97, 0xFBEFB4, 0x3F8F7C, 0x9BD67E], Pattern::Peacock),
    coat("violet", [0xA487DC, 0xFFE9D0, 0x7A60B4, 0xF0A9CC], Pattern::Peacock),
];

const FAN: Mood = Mood::Trick(0);
const STRUT: Mood = Mood::Trick(1);
const CALL: Mood = Mood::Trick(2);
const CURTSY: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Peacock",
    ground: "#9ad6bd",
    grip: Grip::Flap,
    den: Den { kind: Kind::Leaves, wide: 0.38 },
    moves: &[
        Move::new(FAN, "Fan its tail", 4.8).heard(Sound::Greet).seen(0.25),
        Move::new(STRUT, "Strut about", 3.2).heard(Sound::Happy).seen(0.8),
        Move::new(CALL, "Call from the garden wall", 2.8).heard(Sound::Call).seen(0.8),
        Move::new(CURTSY, "Curtsy to the crowd", 2.8).seen(0.5),
        Move::new(Mood::Play, "Flutter up with a flourish", 1.9).heard(Sound::Play).seen(0.7),
        Move::new(Mood::Nap, "Rest on its train", f32::INFINITY).seen(0.9),
        Move::new(Mood::Happy, "Shimmer", 3.2).heard(Sound::Happy).seen(0.3),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            p.head_yaw = 0.32 * sometimes(t, 0.13, 0.45) - 0.28 * sometimes(t, 0.09, 0.5);
            p.neck = 0.05 * wave(t, 0.2);
            p.ear_pitch = [0.25 * flick(t, 3.9, 0.0), 0.0];
            p.tail_yaw = 0.10 * wave(t, 0.18);
            a.snap = 1.6;
        }
        Mood::Nap => {
            *p = Posture { settle: 1.0, stretch: 0.95, ..Posture::STAND };
            p.head_pitch = 0.26;
            p.neck = -0.18;
            p.reach = -0.16;
        }
        FAN => {
            let up = hold(t, [0.3, 1.1, 3.9, 4.5]);
            let rattle = hold(t, [1.6, 1.8, 2.3, 2.5]) + hold(t, [2.9, 3.1, 3.5, 3.7]);
            p.prop = up;
            p.tail_pitch = 0.30 * up;
            p.twist = 0.035 * wave(t, 9.0) * rattle;
            p.stretch = 1.0 + 0.05 * up;
            p.head_pitch = -0.10 * up;
            p.head_yaw = 0.35 * wave(t, 0.45) * up;
            p.yaw = 0.22 * wave(t, 0.30) * up;
            flap(p, 0.22 * up, -0.10 * up);
            a.scatter = (rattle > 0.8 && t.rem_euclid(0.25) < 0.04).then_some(Glyph::Spark);
            a.eyes = if rattle > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.6;
        }
        STRUT => {
            let on = hold(t, [0.1, 0.4, 2.7, 3.1]);
            let step = wave(t, 1.0);
            p.feet[2] = vec3(0.05, 0.0, 0.11) * step.max(0.0) * on;
            p.feet[3] = vec3(0.05, 0.0, 0.11) * (-step).max(0.0) * on;
            p.roll = 0.06 * step * on;
            p.neck = 0.14 * wave(t, 2.0) * on;
            p.head_pitch = -0.16 * on;
            p.stretch = 1.0 + 0.04 * on;
            p.tail_yaw = 0.18 * step * on;
            p.look = 1.0 - 0.7 * on;
            a.drift = 0.5 * on;
            a.snap = 2.2;
        }
        CALL => {
            let up = hold(t, [0.1, 0.4, 2.2, 2.6]);
            let cry = hold(t, [0.3, 0.4, 0.9, 1.05]) + hold(t, [1.3, 1.4, 1.9, 2.05]);
            p.head_pitch = -0.42 * up;
            p.reach = 0.12 * cry;
            p.mouth = 0.95 * cry;
            p.stretch = 1.0 + 0.05 * cry;
            p.ear_pitch = [0.35 * cry, 0.0];
            p.look = 1.0 - up;
            a.snap = 3.0;
        }
        CURTSY => {
            let bow = hold(t, [0.2, 0.9, 1.6, 2.4]);
            p.pitch = 0.34 * bow;
            p.neck = 0.30 * bow;
            p.head_pitch = 0.42 * bow;
            p.feet[3] = vec3(-0.07, 0.0, 0.0) * bow;
            p.tail_pitch = 0.36 * bow;
            p.look = 1.0 - bow;
            flap(p, 0.60 * bow, 0.25 * bow);
            a.eyes = if bow > 0.5 { Eyes::Asleep } else { Eyes::Open };
        }
        Mood::Play => flutter_up(t, 0.32, 4.6, a),
        Mood::Hide => fly_in(c, a, 4.6),
        Mood::Emerge => fly_out(c, a, 4.6),
        _ => {
            let on = hold(t, [0.1, 0.5, 2.6, 3.1]);
            p.prop = 0.75 * on;
            p.twist = 0.07 * wave(t, 5.0) * on;
            p.lift = 0.05 * wave(t, 1.6).abs() * on;
            p.head_roll = 0.18 * wave(t, 0.8) * on;
            a.eyes = Eyes::Happy;
            a.snap = 2.6;
        }
    }
}
