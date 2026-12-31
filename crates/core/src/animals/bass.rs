use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Sweep,
    speed: 3.4,
    push: 8.2,
    turn: 5.2,
    beat: 2.0,
    reach: 0.46,
    prone: 0.0,
    fins: 0.7,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.175, 0.0, 0.415), vec3(0.195, 0.165, 0.170)],
        thorax: [vec3(0.025, 0.0, 0.415), vec3(0.195, 0.150, 0.175)],
        belly: [vec3(-0.115, 0.0, 0.415), vec3(0.170, 0.122, 0.148)],
        rump: [vec3(-0.230, 0.0, 0.415), vec3(0.120, 0.084, 0.104)],
        throat: 0.155,
        tail: [vec3(-0.295, 0.0, 0.416), vec3(-0.530, 0.0, 0.420)],
        curl: vec2(0.02, 0.0),
        wing: Some(Wing {
            root: vec3(0.055, 0.125, 0.335),
            bones: [0.060, 0.055, 0.045],
            folded: [vec3(-0.650, 0.850, -0.400); 3],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    p.push(fin(
        HEAD,
        [vec3(0.250, 0.0, 0.365), vec3(0.375, 0.0, 0.372)],
        [0.112, 0.074],
        Vec3::Z,
        0.72,
        Paint::Light,
        0.05,
    ));
    f.tail_parts([0.080, 0.066, 0.056, 0.050, 0.046, 0.042], [Paint::Fur; 5], 0.7, &mut p);
    for (x, z, r) in [(0.070, 0.600, 0.056), (0.000, 0.640, 0.058), (-0.070, 0.625, 0.056)] {
        blade(
            &mut p,
            THORAX,
            [vec3(x, 0.0, z - 0.040), vec3(x - 0.030, 0.0, z + 0.020)],
            [r, 0.040],
            Paint::Dark,
        );
    }
    blade(&mut p, PELVIS, [vec3(-0.170, 0.0, 0.530), vec3(-0.235, 0.0, 0.590)], [0.066, 0.044], Paint::Dark);
    blade(&mut p, PELVIS, [vec3(-0.220, 0.0, 0.325), vec3(-0.275, 0.0, 0.265)], [0.056, 0.036], Paint::Dark);
    forked(
        &mut p,
        vec3(-0.505, 0.0, 0.420),
        [vec3(-0.605, 0.0, 0.515), vec3(-0.605, 0.0, 0.325)],
        [0.066, 0.050],
    );
    wings(&f, [0.048, 0.052, 0.046, 0.032], 0.34, Paint::Fur, &mut p);
    f.finish(
        p,
        Nature {
            face: Face { mouth: Mouth::Grin, ..fish_face(48.0, 14.0, -17.0) },
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.3, wag: 0.5, floppy: 0.0 },
            voice_hz: 240.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("largemouth", [0x9DB87E, 0xFDFBE2, 0x5F7A50, 0xC3D69A], Pattern::Lateral),
    coat("smallmouth", [0xC9A873, 0xFFF3D6, 0x8D6C48, 0xE8C78E], Pattern::Barred),
    coat("peacock", [0xF0D274, 0xFFF8D8, 0x6C8C62, 0xF29A6C], Pattern::Barred),
    coat("sea bass", [0xB3C3D0, 0xFFFFFF, 0x74879A, 0xDDE7EF], Pattern::Lateral),
];

const GULP: Mood = Mood::Trick(0);
const TAILWALK: Mood = Mood::Trick(1);
const HEADSHAKE: Mood = Mood::Trick(2);
const NEST: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Bass",
    ground: "#a3d2b4",
    grip: Grip::Wriggle,
    den: Den { kind: Kind::Weed, wide: 0.37 },
    moves: &[
        Move::new(GULP, "Open its big mouth", 2.8).heard(Sound::Greet).seen(0.3),
        Move::new(TAILWALK, "Walk on its tail", 3.0).heard(Sound::Play).seen(0.8),
        Move::new(HEADSHAKE, "Shake off the hook", 2.4).seen(0.6),
        Move::new(NEST, "Guard its nest", 3.2).seen(0.9),
        Move::new(Mood::Play, "Leap for the lure", 2.2).heard(Sound::Play).seen(0.9),
        Move::new(Mood::Nap, "Nap under a log", f32::INFINITY).seen(1.0),
        Move::new(Mood::Happy, "Wag all over", 2.8).heard(Sound::Happy).seen(0.5),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            wiggle(p, t, 0.50, 0.36);
            p.mouth = 0.20 * wave(t, 0.55).max(0.0);
            flap(p, 0.35, 0.28 * wave(t, 1.2));
            p.head_roll = 0.14 * sometimes(t, 0.12, 0.5);
        }
        Mood::Nap => {
            lie_down(p, t, -0.14);
            p.tail_yaw = 0.18;
        }
        GULP => {
            let wide = hold(t, [0.3, 0.6, 1.8, 2.3]);
            p.mouth = 1.35 * wide;
            p.head_pitch = -0.30 * wide;
            p.reach = 0.08 * wide;
            p.stretch = 1.0 - 0.06 * bump(t, 0.0, 0.4) + 0.05 * wide;
            flap(p, 0.8 * wide, 0.2 * wave(t, 2.0) * wide);
            a.eyes = if wide > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.6;
        }
        TAILWALK => {
            let up = hold(t, [0.15, 0.6, 2.2, 2.8]);
            p.pitch = -1.15 * up;
            p.head_pitch = 0.45 * up;
            p.lift = (0.26 + 0.05 * wave(t, 3.0)) * up;
            p.tail_sway = 0.34 * wave(t, 3.0) * up;
            p.bend_yaw = -0.24 * wave(t, 3.0) * up;
            p.mouth = 0.6 * up;
            p.look = 1.0 - 0.7 * up;
            flap(p, up, 0.5 * wave(t, 3.0) * up);
            a.drift = 0.8 * bump(t, 0.6, 1.4) - 0.8 * bump(t, 1.4, 2.2);
            a.scatter = (up > 0.7 && t.rem_euclid(0.2) < 0.04).then_some(Glyph::Bubble);
            a.eyes = if up > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.8;
        }
        HEADSHAKE => {
            let on = hold(t, [0.2, 0.4, 1.5, 1.8]);
            p.head_yaw = 0.42 * wave(t, 3.6) * on;
            p.bend_yaw = 0.24 * wave(t, 3.6) * on;
            p.tail_sway = -0.20 * wave(t, 3.6) * on;
            p.mouth = 0.55 * on;
            p.pitch = -0.25 * on;
            p.lift = 0.12 * on;
            p.look = 1.0 - on;
            a.eyes = if t > 1.7 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.6;
        }
        NEST => {
            let go = hold(t, [0.1, 0.5, 2.6, 3.0]);
            p.yaw = over(t, 0.2, 2.9);
            p.bend_yaw = 0.34 * go;
            p.pitch = 0.14 * go;
            p.tail_sway = 0.14 * wave(t, 2.0) * go;
            p.look = 1.0 - go;
            flap(p, 0.6 * go, 0.3 * wave(t, 2.0) * go);
            a.drift = 0.9 * go;
            a.snap = 2.0;
        }
        Mood::Play => {
            breach(p, t, [0.25, 1.35], 0.42);
            p.mouth = 1.1 * bump(t, 0.55, 1.0);
            p.roll = 0.6 * bump(t, 0.8, 1.5);
            a.scatter = splash(t, &[0.3, 1.3]);
            a.eyes = Eyes::Happy;
            a.snap = 3.0;
        }
        Mood::Hide => slip_in(c, a, 0.8),
        Mood::Emerge => rise(c, a, 0.4),
        _ => {
            wiggle(p, t, 1.9, 1.3);
            p.twist = 0.08 * wave(t, 1.9);
            p.mouth = 0.35;
            a.eyes = Eyes::Happy;
            a.snap = 2.8;
        }
    }
}
