use super::aviary::*;
use super::duck::wings;
use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let leg = Limb::new(
        vec3(-0.020, 0.052, 0.345),
        vec3(0.030, 0.056, 0.0),
        [0.0, 0.62, 0.95, 0.42],
        0.88,
        64.0,
        0.0,
        AHEAD,
    );
    let flesh = Flesh {
        girth: [0.050, 0.030, 0.021, 0.021],
        paw: vec3(0.060, 0.044, 0.018),
        toes: 0.02,
        paint: Paint::Accent,
    };
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.110, 0.0, 0.430),
            waist: vec3(-0.020, 0.0, 0.435),
            neck: vec3(0.105, 0.0, 0.470),
            atlas: vec3(0.110, 0.0, 0.760),
            jaw: vec3(0.200, 0.0, 0.807),
            vertebrae: [13, 7, 1, 13, 7],
        },
        thorax: [vec3(0.050, 0.0, 0.435), vec3(0.135, 0.118, 0.118)],
        belly: [vec3(-0.045, 0.0, 0.420), vec3(0.150, 0.120, 0.112)],
        rump: [vec3(-0.135, 0.0, 0.420), vec3(0.112, 0.094, 0.088)],
        throat: [0.080, 0.062],
        head: [vec3(0.140, 0.0, 0.852), vec3(0.134, 0.130, 0.120)],
        ear: vec3(0.030, 0.0, 0.902),
        tail_from: vec3(-0.205, 0.0, 0.420),
        tail_to: vec3(-0.330, 0.0, 0.375),
        tail_rest: vec2(0.0, 0.0),
        fore: leg,
        hind: leg,
        fore_flesh: flesh,
        hind_flesh: flesh,
        wing: Some(Wing {
            root: vec3(0.045, 0.100, 0.470),
            bones: [0.125, 0.140, 0.150],
            folded: [vec3(-0.950, 0.340, -0.250), vec3(-0.750, -0.020, -0.360), vec3(-1.000, -0.120, -0.160)],
        }),
    };
    let mut p = f.body();
    let neck = [
        (vec3(0.095, 0.0, 0.460), 0.088),
        (vec3(0.180, 0.0, 0.575), 0.058),
        (vec3(0.105, 0.0, 0.710), 0.052),
        (vec3(0.120, 0.0, 0.820), 0.066),
    ];
    swanlike(&mut p, &neck);
    p.push(cone(
        HEAD,
        [vec3(0.240, 0.0, 0.850), vec3(0.525, 0.0, 0.827)],
        [0.042, 0.012],
        Paint::Accent,
        0.010,
    ));
    p.push(cone(
        JAW,
        [vec3(0.235, 0.0, 0.826), vec3(0.475, 0.0, 0.809)],
        [0.030, 0.011],
        Paint::Accent,
        0.008,
    ));
    p.push(cone(
        EAR_L,
        [vec3(0.040, 0.0, 0.905), vec3(-0.165, 0.0, 0.850)],
        [0.030, 0.014],
        Paint::Dark,
        0.02,
    ));
    quills(&f, [0.056, 0.052, 0.048, 0.044, 0.038, 0.028], 0.50, Paint::Fur, &mut p);
    wings(&f, [0.062, 0.078, 0.070, 0.032], 0.42, Paint::Fur, &mut p);
    let bird = f.finish(
        p,
        Nature {
            face: beaked(44.0, 6.0, [0.021, 0.025]),
            coats: COATS,
            gait: GaitStyle {
                strides: &[WADDLE],
                lift: 0.09,
                sway: 0.06,
                flutter: 0.35,
                max_speed: 2.4,
                max_turn: 3.8,
                thrust: 9.0,
                ..GaitStyle::PLAIN
            },
            temperament: FAMILIAR,
            voice_hz: 300.0,
        },
    );
    Blueprint { neck_ring: 0.082, ..bird }
}

const COATS: &[Coat] = &[
    coat("grey", [0xAEBBCF, 0xFBFCFF, 0x5E6A86, 0xF6BE74], Pattern::Heron),
    coat("egret", [0xFDFDFB, 0xFFFFFF, 0xE3E2EC, 0xFFCF70], Pattern::Heron),
    coat("purple", [0xB49BC0, 0xF3D2B8, 0x6E5A86, 0xF3C078], Pattern::Heron),
    coat("little blue", [0x8398C6, 0xAEB6DC, 0x5B6CA0, 0xC3CBE6], Pattern::Heron),
];

const ONELEG: Mood = Mood::Trick(0);
const SPEAR: Mood = Mood::Trick(1);
const STALK: Mood = Mood::Trick(2);
const PARASOL: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Heron",
    ground: "#9fc7c8",
    grip: Grip::Flap,
    den: Den { kind: Kind::Weed, wide: 0.36 },
    moves: &[
        Move::new(ONELEG, "Stand on one leg", 4.0).seen(0.4),
        Move::new(SPEAR, "Spear a fish", 3.2).heard(Sound::Play).seen(1.0),
        Move::new(STALK, "Stalk the shallows", 3.6).seen(1.0),
        Move::new(PARASOL, "Open its wings like a parasol", 3.4).seen(0.5),
        Move::new(Mood::Play, "Leap and flap", 1.9).heard(Sound::Play).seen(0.6),
        Move::new(Mood::Nap, "Tuck in its neck", f32::INFINITY).seen(0.6),
        Move::new(Mood::Happy, "Bow and bob", 2.8).heard(Sound::Happy).seen(0.7),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            p.neck = 0.10 * wave(t, 0.14);
            p.head_yaw = 0.30 * sometimes(t, 0.12, 0.5);
            p.head_roll = 0.18 * sometimes(t, 0.10, 0.6);
            p.ear_pitch = [0.3 * sometimes(t, 0.09, 0.6), 0.0];
            a.snap = 1.3;
        }
        Mood::Nap => {
            p.reach = -0.30;
            p.head_pitch = 0.24;
            p.feet[2] = vec3(0.01, -0.02, 0.15);
            p.roll = 0.05 + 0.015 * wave(t, 0.2);
        }
        ONELEG => {
            let up = hold(t, [0.2, 0.9, 3.1, 3.8]);
            p.feet[2] = vec3(0.03, -0.03, 0.20) * up;
            p.roll = (0.08 + 0.02 * wave(t, 0.7)) * up;
            p.stretch = 1.0 + 0.02 * up;
            p.head_roll = -0.10 * up;
            a.eyes = if up > 0.8 { Eyes::Asleep } else { Eyes::Open };
        }
        SPEAR => {
            let aim = hold(t, [0.1, 0.8, 1.2, 1.3]);
            let stab = bump(t, 1.22, 1.62);
            let proud = hold(t, [1.6, 1.8, 2.7, 3.1]);
            p.pitch = 0.18 * aim + 0.62 * stab;
            p.neck = -0.20 * aim + 0.45 * stab;
            p.reach = -0.16 * aim + 0.16 * stab;
            p.head_pitch = 0.40 * aim + 0.80 * stab - 0.32 * proud;
            p.look = 1.0 - hold(t, [0.1, 0.5, 2.6, 3.0]);
            p.prop = hold(t, [1.42, 1.48, 2.6, 2.95]);
            p.ear_pitch = [0.7 * proud, 0.0];
            a.eyes = if proud > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 4.0;
        }
        STALK => {
            let on = hold(t, [0.1, 0.5, 3.0, 3.5]);
            let step = wave(t, 0.6);
            p.feet[2] = vec3(0.06, 0.0, 0.15) * step.max(0.0) * on;
            p.feet[3] = vec3(0.06, 0.0, 0.15) * (-step).max(0.0) * on;
            p.roll = 0.05 * step * on;
            p.pitch = 0.16 * on;
            p.neck = 0.18 * wave(t, 1.2) * on;
            p.head_pitch = 0.16 * on;
            p.look = 1.0 - 0.8 * on;
            a.drift = 0.35 * on;
            a.snap = 1.8;
        }
        PARASOL => {
            let up = hold(t, [0.1, 0.8, 2.6, 3.2]);
            flap(p, up, (0.10 - 0.04 * wave(t, 0.8)) * up);
            p.tips = [-0.50 * up; 2];
            p.pitch = 0.30 * up;
            p.head_pitch = 0.22 * up;
            p.head_yaw = 0.35 * wave(t, 0.5) * up;
            p.look = 1.0 - up;
            a.snap = 2.0;
        }
        Mood::Play => flutter_up(t, 0.30, 3.8, a),
        Mood::Hide => fly_in(c, a, 3.8),
        Mood::Emerge => fly_out(c, a, 3.8),
        _ => {
            let on = hold(t, [0.1, 0.4, 2.3, 2.7]);
            let bob = wave(t, 1.4);
            p.neck = 0.22 * bob * on;
            p.head_pitch = -0.20 * bob * on;
            p.pitch = 0.08 * bob * on;
            p.ear_pitch = [0.6 * on, 0.0];
            flap(p, 0.35 * on, 0.35 * bob * on);
            a.eyes = Eyes::Happy;
            a.snap = 2.4;
        }
    }
}
