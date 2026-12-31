use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Sweep,
    speed: 4.6,
    push: 9.0,
    turn: 4.2,
    beat: 2.2,
    reach: 0.40,
    prone: 0.0,
    fins: 0.85,
};

const SAIL: [f32; 4] = [0.080, 0.092, 0.076, 0.046];

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.120, 0.0, 0.415), vec3(0.170, 0.142, 0.142)],
        thorax: [vec3(-0.020, 0.0, 0.415), vec3(0.185, 0.130, 0.150)],
        belly: [vec3(-0.160, 0.0, 0.415), vec3(0.165, 0.104, 0.120)],
        rump: [vec3(-0.275, 0.0, 0.415), vec3(0.120, 0.070, 0.082)],
        throat: 0.135,
        tail: [vec3(-0.345, 0.0, 0.416), vec3(-0.540, 0.0, 0.420)],
        curl: vec2(0.02, 0.0),
        wing: Some(Wing {
            root: vec3(0.020, 0.105, 0.345),
            bones: [0.080, 0.075, 0.060],
            folded: [vec3(-0.500, 1.000, -0.300); 3],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    p.push(cone(HEAD, [vec3(0.200, 0.0, 0.415), vec3(0.310, 0.0, 0.425)], [0.100, 0.044], Paint::Fur, 0.06));
    p.push(cone(
        HEAD,
        [vec3(0.290, 0.0, 0.428), vec3(0.538, 0.0, 0.450)],
        [0.042, 0.022],
        Paint::Dark,
        0.025,
    ));
    f.tail_parts([0.062, 0.050, 0.042, 0.036, 0.034, 0.034], [Paint::Fur; 5], 0.75, &mut p);
    let sail = [
        vec3(0.050, 0.0, 0.565),
        vec3(-0.030, 0.0, 0.715),
        vec3(-0.165, 0.0, 0.640),
        vec3(-0.290, 0.0, 0.510),
    ];
    for (i, bone) in [THORAX, LUMBAR, PELVIS].into_iter().enumerate() {
        blade(&mut p, bone, [sail[i], sail[i + 1]], [SAIL[i], SAIL[i + 1]], Paint::Accent);
    }
    blade(
        &mut p,
        PELVIS,
        [vec3(-0.260, 0.0, 0.340), vec3(-0.320, 0.0, 0.275)],
        [0.048, 0.028],
        Paint::Accent,
    );
    forked(
        &mut p,
        vec3(-0.530, 0.0, 0.420),
        [vec3(-0.640, 0.0, 0.590), vec3(-0.640, 0.0, 0.250)],
        [0.066, 0.046],
    );
    wings(&f, [0.044, 0.042, 0.034, 0.022], 0.34, Paint::Accent, &mut p);
    f.finish(
        p,
        Nature {
            face: fish_face(50.0, 10.0, -24.0),
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.2, wag: 0.3, floppy: 0.0 },
            voice_hz: 330.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("blue", [0x6E9CDC, 0xF7FBFF, 0x4468A8, 0x5C82CC], Pattern::Barred),
    coat("sailfish", [0x8FB4E0, 0xFFFFFF, 0x50629C, 0x7A72C8], Pattern::Barred),
    coat("black", [0x5B6684, 0xEFF3FA, 0x3E4762, 0x4C5674], Pattern::Underside),
    coat("sunset", [0xF2A58E, 0xFFF4E6, 0xB9647C, 0xF7C873], Pattern::Barred),
];

const FENCE: Mood = Mood::Trick(0);
const SALUTE: Mood = Mood::Trick(1);
const BREACH: Mood = Mood::Trick(2);
const TWIRL: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Marlin",
    ground: "#86bfe8",
    grip: Grip::Wriggle,
    den: Den { kind: Kind::Pond, wide: 0.40 },
    moves: &[
        Move::new(FENCE, "Fence with its bill", 3.0).heard(Sound::Greet).seen(0.9),
        Move::new(SALUTE, "Salute", 2.6).heard(Sound::Greet).seen(0.7),
        Move::new(BREACH, "Leap like a champion", 2.6).heard(Sound::Play).seen(1.0),
        Move::new(TWIRL, "Dance on its tail", 3.2).heard(Sound::Happy).seen(0.8),
        Move::new(Mood::Play, "Skip over the waves", 2.6).heard(Sound::Play).seen(1.0),
        Move::new(Mood::Nap, "Drift off", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Shake its sail", 2.8).heard(Sound::Happy).seen(0.8),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            wiggle(p, t, 0.45, 0.32);
            p.head_roll = 0.10 * sometimes(t, 0.13, 0.5);
            p.head_pitch = -0.08 * sometimes(t, 0.09, 0.4);
        }
        Mood::Nap => {
            lie_down(p, t, 0.16);
            p.bend_yaw = 0.16;
        }
        FENCE => {
            let on = hold(t, [0.1, 0.5, 2.4, 2.9]);
            let lunge = bump(t, 0.7, 1.1) + bump(t, 1.4, 1.8);
            let sweep = hold(t, [1.8, 1.9, 2.3, 2.4]);
            p.pitch = -0.16 * on + 0.10 * lunge;
            p.reach = 0.12 * lunge;
            p.head_yaw = 0.30 * wave(t, 2.6) * sweep;
            p.head_pitch = 0.22 * wave(t + 0.1, 2.6) * sweep;
            p.bend_yaw = 0.14 * on;
            p.tail_sway = 0.12 * wave(t, 2.0) * on;
            p.look = 1.0 - on;
            a.drift = 1.9 * lunge - 0.9 * bump(t, 1.05, 1.45) - 0.9 * bump(t, 1.8, 2.4);
            a.snap = 3.4;
        }
        SALUTE => {
            let up = hold(t, [0.1, 0.5, 1.7, 2.3]);
            p.pitch = -0.72 * up;
            p.head_pitch = -0.10 * up;
            p.lift = 0.10 * up;
            p.stretch = 1.0 + 0.03 * up;
            p.look = 1.0 - up;
            flap(p, up, 0.3 * up);
            a.eyes = if up > 0.6 { Eyes::Happy } else { Eyes::Open };
        }
        BREACH => {
            breach(p, t, [0.3, 1.7], 0.46);
            let up = bump(t, 0.3, 1.7);
            p.tail_sway = 0.26 * wave(t, 3.4) * up;
            p.roll = 0.35 * wave(t, 1.4) * up;
            p.look = 1.0 - up;
            a.scatter = splash(t, &[0.35, 1.65]);
            a.eyes = if t > 0.6 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.6;
        }
        TWIRL => {
            let up = hold(t, [0.1, 0.7, 2.4, 3.0]);
            p.pitch = -1.10 * up;
            p.head_pitch = 0.20 * up;
            p.lift = 0.24 * up;
            p.yaw = over(t, 0.5, 2.6);
            p.tail_sway = 0.26 * wave(t, 2.6) * up;
            p.look = 1.0 - up;
            flap(p, up, 0.3 * wave(t, 1.3) * up);
            a.eyes = if up > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.4;
        }
        Mood::Play => {
            breach(p, t, [0.1, 0.8], 0.20);
            breach(p, t, [0.8, 1.5], 0.26);
            breach(p, t, [1.5, 2.3], 0.20);
            a.scatter = splash(t, &[0.8, 1.5, 2.25]);
            a.drift = 0.8 * bump(t, 0.1, 1.2) - 0.8 * bump(t, 1.2, 2.3);
            a.eyes = Eyes::Happy;
            a.snap = 2.8;
        }
        Mood::Hide => dive(c, a, 0.32, 0.8),
        Mood::Emerge => rise(c, a, 0.5),
        _ => {
            wiggle(p, t, 2.0, 1.0);
            p.roll = 0.16 * wave(t, 2.0);
            a.eyes = Eyes::Happy;
            a.snap = 2.8;
        }
    }
}
