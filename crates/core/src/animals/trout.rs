use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Sweep,
    speed: 3.7,
    push: 7.6,
    turn: 5.4,
    beat: 2.3,
    reach: 0.50,
    prone: 0.0,
    fins: 0.75,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.200, 0.0, 0.410), vec3(0.165, 0.140, 0.140)],
        thorax: [vec3(0.040, 0.0, 0.410), vec3(0.185, 0.130, 0.150)],
        belly: [vec3(-0.110, 0.0, 0.412), vec3(0.175, 0.112, 0.132)],
        rump: [vec3(-0.235, 0.0, 0.415), vec3(0.130, 0.080, 0.096)],
        throat: 0.13,
        tail: [vec3(-0.310, 0.0, 0.418), vec3(-0.560, 0.0, 0.425)],
        curl: vec2(0.02, 0.0),
        wing: Some(Wing {
            root: vec3(0.080, 0.105, 0.340),
            bones: [0.060, 0.055, 0.045],
            folded: [vec3(-0.700, 0.800, -0.450); 3],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    p.push(cone(HEAD, [vec3(0.250, 0.0, 0.400), vec3(0.350, 0.0, 0.390)], [0.105, 0.066], Paint::Fur, 0.06));
    f.tail_parts([0.072, 0.060, 0.050, 0.044, 0.042, 0.038], [Paint::Fur; 5], 0.7, &mut p);
    blade(&mut p, LUMBAR, [vec3(-0.030, 0.0, 0.545), vec3(-0.120, 0.0, 0.610)], [0.085, 0.045], Paint::Fur);
    blade(&mut p, TAIL, [vec3(-0.330, 0.0, 0.490), vec3(-0.380, 0.0, 0.520)], [0.034, 0.028], Paint::Accent);
    blade(&mut p, PELVIS, [vec3(-0.220, 0.0, 0.330), vec3(-0.280, 0.0, 0.275)], [0.055, 0.034], Paint::Fur);
    forked(
        &mut p,
        vec3(-0.530, 0.0, 0.424),
        [vec3(-0.625, 0.0, 0.525), vec3(-0.625, 0.0, 0.322)],
        [0.062, 0.040],
    );
    wings(&f, [0.046, 0.048, 0.042, 0.028], 0.34, Paint::Fur, &mut p);
    f.finish(
        p,
        Nature {
            face: fish_face(46.0, 10.0, -16.0),
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.3, wag: 0.5, floppy: 0.0 },
            voice_hz: 720.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("brown", [0xD9B878, 0xFFF5DA, 0x8E6A48, 0xE98A6A], Pattern::Trout),
    coat("rainbow", [0xAFC7B2, 0xFBFFF8, 0x6A7F78, 0xF59CA8], Pattern::Trout),
    coat("brook", [0x86A07C, 0xFFD9B4, 0x5D7458, 0xF4E7A6], Pattern::Starry),
    coat("sockeye", [0xEE7F72, 0x9CBE92, 0xB9534F, 0xF3B08C], Pattern::Hood),
];

const FALLS: Mood = Mood::Trick(0);
const FLY: Mood = Mood::Trick(1);
const HOLD: Mood = Mood::Trick(2);
const GLINT: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Trout",
    ground: "#a5d6cf",
    grip: Grip::Wriggle,
    den: Den { kind: Kind::Pond, wide: 0.36 },
    moves: &[
        Move::new(FALLS, "Leap up a waterfall", 2.8).heard(Sound::Play).seen(0.8),
        Move::new(FLY, "Snap up a fly", 2.4).heard(Sound::Greet).seen(0.7),
        Move::new(HOLD, "Hold still in the current", 3.6).seen(1.1),
        Move::new(GLINT, "Glint in the sun", 2.8).heard(Sound::Happy).seen(1.4),
        Move::new(Mood::Play, "Splash about", 2.4).heard(Sound::Play).seen(0.8),
        Move::new(Mood::Nap, "Doze behind a stone", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Shimmy upstream", 2.8).heard(Sound::Happy).seen(0.7),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            wiggle(p, t, 0.55, 0.42);
            p.mouth = 0.22 * wave(t, 0.7).max(0.0);
            flap(p, 0.15, 0.22 * wave(t, 1.1));
        }
        Mood::Nap => {
            lie_down(p, t, 0.08);
            p.bend_yaw = -0.16;
            p.tail_sway = 0.10 * wave(t, 0.22);
        }
        FALLS => {
            for (from, high) in [(0.2, 0.22), (1.1, 0.42)] {
                breach(p, t, [from, from + 0.85], high);
                let up = bump(t, from, from + 0.85);
                p.tail_sway += 0.26 * wave(t, 4.0) * up;
            }
            a.eyes = if t > 1.9 { Eyes::Happy } else { Eyes::Open };
            a.scatter = splash(t, &[0.25, 1.05, 1.95]);
            a.snap = 2.8;
        }
        FLY => {
            let aim = hold(t, [0.1, 0.5, 0.8, 0.95]);
            let snap = bump(t, 0.85, 1.35);
            p.pitch = -0.30 * aim - 0.70 * snap;
            p.head_pitch = -0.15 * aim;
            p.lift = 0.30 * snap;
            p.mouth =
                0.95 * bump(t, 0.80, 1.15) + 0.35 * wave(t, 4.0).max(0.0) * hold(t, [1.4, 1.5, 1.9, 2.1]);
            p.tail_sway = 0.12 * wave(t, 5.0) * aim;
            a.eyes = if t > 1.3 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.4;
        }
        HOLD => {
            let on = hold(t, [0.1, 0.6, 3.0, 3.5]);
            wiggle(p, t, 1.5, 0.75 * on);
            p.head_roll = 0.0;
            p.roll = 0.08 * wave(t, 0.5) * on;
            flap(p, 0.5 * on, 0.20 * wave(t, 1.5) * on);
            a.drift = 0.22 * wave(t, 0.5) * on;
        }
        GLINT => {
            let turn = hold(t, [0.2, 0.7, 1.7, 2.4]);
            p.roll = -0.75 * turn;
            p.bend_yaw = 0.24 * turn;
            p.tail_sway = 0.10 * wave(t, 1.6) * turn;
            p.lift = 0.10 * turn;
            a.scatter = (turn > 0.8 && t.rem_euclid(0.3) < 0.04).then_some(Glyph::Spark);
            a.eyes = if turn > 0.5 { Eyes::Happy } else { Eyes::Open };
        }
        Mood::Play => {
            breach(p, t, [0.15, 1.05], 0.30);
            p.roll = over(t, 1.1, 1.9);
            p.look = 1.0 - hold(t, [0.1, 0.3, 1.9, 2.2]);
            a.scatter = splash(t, &[0.2, 1.0]);
            a.eyes = Eyes::Happy;
            a.snap = 2.6;
        }
        Mood::Hide => dive(c, a, 0.30, 0.6),
        Mood::Emerge => rise(c, a, 0.4),
        _ => {
            wiggle(p, t, 2.1, 1.15);
            p.lift = 0.05 * wave(t, 2.1).abs();
            flap(p, 0.4, 0.3 * wave(t, 4.2));
            a.eyes = Eyes::Happy;
            a.snap = 2.8;
        }
    }
}
