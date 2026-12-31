use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Slither,
    speed: 3.0,
    push: 5.6,
    turn: 4.6,
    beat: 1.7,
    reach: 0.92,
    prone: 0.0,
    fins: 0.5,
};

const CREST: Vec3 = vec3(0.0, 0.0, 0.095);
const HEM: [f32; 6] = [0.056, 0.058, 0.056, 0.050, 0.040, 0.024];
const RIBBON_FIN: [f32; 4] = [0.026, 0.050, 0.056, 0.056];

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.345, 0.0, 0.440), vec3(0.142, 0.128, 0.122)],
        thorax: [vec3(0.190, 0.0, 0.405), vec3(0.120, 0.082, 0.090)],
        belly: [vec3(0.050, 0.0, 0.390), vec3(0.125, 0.078, 0.086)],
        rump: [vec3(-0.080, 0.0, 0.385), vec3(0.110, 0.076, 0.084)],
        throat: 0.092,
        tail: [vec3(-0.150, 0.0, 0.385), vec3(-0.850, 0.0, 0.385)],
        curl: vec2(0.02, -0.03),
        wing: Some(Wing {
            root: vec3(0.195, 0.070, 0.385),
            bones: [0.045, 0.045, 0.035],
            folded: [vec3(-0.70, 0.80, -0.20); 3],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    p.push(cone(HEAD, [vec3(0.400, 0.0, 0.420), vec3(0.500, 0.0, 0.408)], [0.092, 0.062], Paint::Fur, 0.06));
    let girth = [0.080, 0.078, 0.072, 0.062, 0.046, 0.020];
    f.tail_parts(girth, [Paint::Fur; 5], 0.80, &mut p);
    let at = f.tail();
    let crest = [vec3(0.265, 0.0, 0.535), vec3(0.130, 0.0, 0.515), vec3(-0.010, 0.0, 0.500), at[0] + CREST];
    for (i, bone) in [THORAX, LUMBAR, PELVIS].into_iter().enumerate() {
        blade(&mut p, bone, [crest[i], crest[i + 1]], [RIBBON_FIN[i], RIBBON_FIN[i + 1]], Paint::Accent);
    }
    for i in 0..TAIL_LINKS {
        let keel = |j: usize| at[j] + CREST * (1.0 - 0.12 * j as f32);
        let hem = |j: usize| at[j] - CREST * (0.75 - 0.09 * j as f32);
        blade(&mut p, TAIL + i, [keel(i), keel(i + 1)], [HEM[i], HEM[i + 1]], Paint::Accent);
        blade(&mut p, TAIL + i, [hem(i), hem(i + 1)], [HEM[i] * 0.75, HEM[i + 1] * 0.75], Paint::Accent);
    }
    wings(&f, [0.034, 0.038, 0.034, 0.024], 0.40, Paint::Accent, &mut p);
    f.finish(
        p,
        Nature {
            face: fish_face(42.0, 14.0, -14.0),
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.5, wag: 0.3, floppy: 0.0 },
            voice_hz: 540.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("moray", [0xA9C67C, 0xF6F6D2, 0x6E8C52, 0xF6E48C], Pattern::Starry),
    coat("ribbon", [0x6F9FEA, 0xDCEBFF, 0x4A6FBC, 0xFFDF6E], Pattern::Underside),
    coat("electric", [0x8D86A6, 0xF7C4A2, 0x68617F, 0xA79FC4], Pattern::Underside),
    coat("snowflake", [0xFBF6EC, 0xFFFFFF, 0xCFC4B4, 0xF2B58C], Pattern::Starry),
];

const ZAP: Mood = Mood::Trick(0);
const KNOT: Mood = Mood::Trick(1);
const GAPE: Mood = Mood::Trick(2);
const RIBBON: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Eel",
    ground: "#a9d3b0",
    grip: Grip::Scruff,
    den: Den { kind: Kind::Burrow, wide: 0.32 },
    moves: &[
        Move::new(ZAP, "Make sparks", 2.8).heard(Sound::Play).seen(0.8),
        Move::new(KNOT, "Tie itself in a knot", 3.8).seen(0.9),
        Move::new(GAPE, "Open wide", 3.0).heard(Sound::Yawn).seen(0.4),
        Move::new(RIBBON, "Dance like a ribbon", 3.8).heard(Sound::Happy).seen(0.7),
        Move::new(Mood::Play, "Loop the loop", 2.8).heard(Sound::Play).seen(1.1),
        Move::new(Mood::Nap, "Curl up in a coil", f32::INFINITY).seen(0.6),
        Move::new(Mood::Happy, "Wriggle", 2.8).heard(Sound::Happy).seen(0.7),
    ],
    perform,
};

fn slither(p: &mut Posture, t: f32, hz: f32, much: f32) {
    p.bend_yaw = 0.30 * wave(t, hz) * much;
    p.tail_yaw = 0.40 * wave(t - 0.18 / hz, hz) * much;
    p.tail_sway = 0.42 * wave(t - 0.42 / hz, hz) * much;
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            slither(p, t, 0.32, 0.55);
            p.mouth = 0.10 * wave(t, 0.4).max(0.0);
            p.head_roll = 0.16 * sometimes(t, 0.13, 0.3);
        }
        Mood::Nap => {
            let down = ramp(t, 0.0, 2.0);
            p.settle = down;
            p.bend_yaw = -0.45 * down;
            p.tail_yaw = -0.66 * down;
            p.tail_sway = -0.68 * down;
            p.head_yaw = -0.20 * down;
            p.head_pitch = 0.12 * down;
        }
        ZAP => {
            let ready = hold(t, [0.1, 0.6, 0.8, 1.0]);
            let on = hold(t, [0.8, 0.95, 1.9, 2.3]);
            p.stretch = 1.0 - 0.08 * ready;
            p.roll = 0.10 * wave(t, 9.0) * on;
            p.bend_pitch = -0.20 * on;
            p.tail_pitch = 0.40 * on;
            p.tail_sway = 0.10 * wave(t, 8.0) * on;
            p.lift = 0.08 * on;
            a.scatter = (on > 0.6 && t.rem_euclid(0.16) < 0.06).then_some(Glyph::Spark);
            a.eyes = if on > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.4;
        }
        KNOT => {
            let tied = hold(t, [0.1, 1.3, 2.4, 3.3]);
            let tug = bump(t, 1.5, 2.3);
            p.bend_yaw = 0.35 * tied;
            p.tail_yaw = 0.95 * tied;
            p.tail_sway = (1.20 + 0.10 * tug) * tied;
            p.tail_curl = 0.12 * tied;
            p.roll = 0.12 * wave(t, 3.0) * tug;
            p.head_roll = -0.28 * tied;
            p.look = 1.0 - 0.6 * tied;
            a.snap = 2.2;
        }
        GAPE => {
            let wide = hold(t, [0.2, 0.9, 1.7, 2.5]);
            slither(p, t, 0.32, 0.5);
            p.mouth = 1.1 * wide;
            p.head_pitch = -0.28 * wide;
            p.reach = 0.10 * wide;
            a.eyes = if wide > 0.6 { Eyes::Happy } else { Eyes::Open };
        }
        RIBBON => {
            let up = hold(t, [0.1, 0.8, 3.0, 3.7]);
            p.pitch = -0.85 * up;
            p.head_pitch = 0.75 * up;
            p.lift = 0.20 * up;
            slither(p, t, 0.9, 1.15 * up);
            p.head_roll = -0.14 * wave(t, 0.9) * up;
            p.yaw = 0.35 * wave(t, 0.45) * up;
            a.eyes = if up > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.2;
        }
        Mood::Play => {
            let go = bump(t, 0.1, 2.6);
            p.pitch = -over(t, 0.3, 2.3);
            p.lift = 0.34 * go;
            p.bend_pitch = -0.25 * go;
            p.tail_curl = 0.16 * go;
            p.look = 1.0 - hold(t, [0.1, 0.3, 2.2, 2.6]);
            a.eyes = Eyes::Happy;
            a.snap = 2.0;
        }
        Mood::Hide => {
            dive(c, a, 0.26, 0.8);
            a.posture.sink *= 1.45;
        }
        Mood::Emerge => {
            rise(c, a, 0.7);
            a.posture.head_roll = 0.3 * bump(t, 1.4, 2.0);
        }
        _ => {
            slither(p, t, 1.7, 1.0);
            p.head_roll = -0.14 * wave(t, 1.7);
            p.lift = 0.04 * wave(t, 1.7).abs();
            a.eyes = Eyes::Happy;
            a.snap = 2.8;
        }
    }
}
