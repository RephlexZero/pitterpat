use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Sweep,
    speed: 4.2,
    push: 9.5,
    turn: 4.4,
    beat: 2.0,
    reach: 0.42,
    prone: 0.0,
    fins: 0.6,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.200, 0.0, 0.410), vec3(0.165, 0.118, 0.118)],
        thorax: [vec3(0.040, 0.0, 0.410), vec3(0.185, 0.106, 0.114)],
        belly: [vec3(-0.110, 0.0, 0.410), vec3(0.180, 0.100, 0.110)],
        rump: [vec3(-0.250, 0.0, 0.412), vec3(0.140, 0.084, 0.094)],
        throat: 0.108,
        tail: [vec3(-0.330, 0.0, 0.414), vec3(-0.590, 0.0, 0.420)],
        curl: vec2(0.0, 0.0),
        wing: Some(Wing {
            root: vec3(0.060, 0.085, 0.350),
            bones: [0.050, 0.050, 0.040],
            folded: [vec3(-0.700, 0.800, -0.400); 3],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    let bill = [vec3(0.280, 0.0, 0.400), vec3(0.425, 0.0, 0.388)];
    p.push(fin(HEAD, bill, [0.098, 0.074], Vec3::Z, 0.62, Paint::Fur, 0.06));
    f.tail_parts([0.076, 0.064, 0.052, 0.045, 0.040, 0.036], [Paint::Fur; 5], 0.75, &mut p);
    let back = [vec3(-0.330, 0.0, 0.490), vec3(-0.420, 0.0, 0.545)];
    blade(&mut p, TAIL, back, [0.072, 0.048], Paint::Accent);
    blade(&mut p, TAIL, back.map(|v| vec3(v.x, 0.0, 0.826 - v.z)), [0.064, 0.044], Paint::Accent);
    blade(
        &mut p,
        LUMBAR,
        [vec3(-0.080, 0.0, 0.315), vec3(-0.130, 0.0, 0.270)],
        [0.042, 0.030],
        Paint::Accent,
    );
    forked(
        &mut p,
        vec3(-0.560, 0.0, 0.420),
        [vec3(-0.665, 0.0, 0.520), vec3(-0.665, 0.0, 0.320)],
        [0.056, 0.038],
    );
    wings(&f, [0.036, 0.040, 0.036, 0.026], 0.34, Paint::Accent, &mut p);
    f.finish(
        p,
        Nature {
            face: Face { mouth: Mouth::Grin, ..fish_face(52.0, 16.0, -14.0) },
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.4, wag: 0.2, floppy: 0.0 },
            voice_hz: 260.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("northern", [0x8FAE72, 0xFBF8D8, 0x64804F, 0xF0E08E], Pattern::Starry),
    coat("muskie", [0xC3C795, 0xFFFDEB, 0x7F8A5C, 0xE8AE84], Pattern::Barred),
    coat("silver", [0xB4C4D2, 0xFFFFFF, 0x8093A6, 0xDCE7F0], Pattern::Underside),
    coat("golden", [0xEBCB7C, 0xFFF9E0, 0xBE955A, 0xF6A97A], Pattern::Barred),
];

const LURK: Mood = Mood::Trick(0);
const STRIKE: Mood = Mood::Trick(1);
const TEETH: Mood = Mood::Trick(2);
const REVERSE: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Pike",
    ground: "#a7cf9f",
    grip: Grip::Wriggle,
    den: Den { kind: Kind::Weed, wide: 0.36 },
    moves: &[
        Move::new(LURK, "Lurk in the reeds", 3.8).seen(1.0),
        Move::new(STRIKE, "Strike like lightning", 2.4).heard(Sound::Play).seen(0.9),
        Move::new(TEETH, "Show all its teeth", 2.8).heard(Sound::Greet).seen(0.3),
        Move::new(REVERSE, "Creep backwards", 3.0).seen(0.8),
        Move::new(Mood::Play, "Roll like a log", 2.4).heard(Sound::Play).seen(0.9),
        Move::new(Mood::Nap, "Rest like a sunken branch", f32::INFINITY).seen(1.1),
        Move::new(Mood::Happy, "Swish its tail", 2.8).heard(Sound::Happy).seen(0.7),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            wiggle(p, t, 0.35, 0.28);
            p.head_roll = 0.12 * sometimes(t, 0.12, 0.5);
            flap(p, 0.3, 0.30 * wave(t, 1.6));
        }
        Mood::Nap => {
            lie_down(p, t, 0.22);
            p.pitch = -0.05;
        }
        LURK => {
            let low = hold(t, [0.2, 0.9, 3.0, 3.6]);
            p.settle = 0.75 * low;
            p.pitch = -0.08 * low;
            p.head_yaw = 0.40 * wave(t, 0.32) * low;
            p.look = 1.0 - 0.8 * low;
            p.tail_sway = 0.05 * wave(t, 0.8) * low;
            flap(p, 0.4 * low, 0.35 * wave(t, 1.8) * low);
            a.scatter = (low > 0.9 && t.rem_euclid(0.9) < 0.04).then_some(Glyph::Bubble);
        }
        STRIKE => {
            let coil = hold(t, [0.1, 0.7, 0.9, 1.0]);
            let go = bump(t, 0.95, 1.45);
            p.bend_yaw = 0.42 * coil;
            p.tail_yaw = 0.40 * coil;
            p.tail_sway = -0.34 * coil + 0.24 * wave(t, 6.0) * go;
            p.stretch = 1.0 + 0.05 * coil - 0.08 * go;
            p.mouth = 1.1 * bump(t, 1.0, 1.4);
            p.look = 1.0 - coil;
            a.drift = 4.2 * go - 1.4 * bump(t, 1.5, 2.3);
            a.eyes = if t > 1.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 4.0;
        }
        TEETH => {
            let up = hold(t, [0.1, 0.5, 2.1, 2.6]);
            p.mouth = 1.05 * up;
            p.head_pitch = -0.24 * up;
            p.head_roll = 0.20 * wave(t, 0.6) * up;
            p.stretch = 1.0 + 0.03 * up;
            a.eyes = if up > 0.5 { Eyes::Happy } else { Eyes::Open };
        }
        REVERSE => {
            let go = hold(t, [0.1, 0.5, 2.0, 2.4]);
            flap(p, 0.8 * go, 0.55 * wave(t, 3.0) * go);
            p.pitch = -0.10 * go;
            p.tail_sway = 0.08 * wave(t, 1.5) * go;
            a.drift = -0.45 * go + 0.9 * bump(t, 2.2, 3.0);
        }
        Mood::Play => {
            p.roll = over(t, 0.2, 2.0);
            p.lift = 0.16 * bump(t, 0.1, 2.2);
            p.tail_sway = 0.18 * wave(t, 2.4) * bump(t, 0.1, 2.2);
            p.look = 1.0 - hold(t, [0.1, 0.3, 1.9, 2.3]);
            a.eyes = Eyes::Happy;
            a.snap = 2.4;
        }
        Mood::Hide => slip_in(c, a, -0.6),
        Mood::Emerge => rise(c, a, -0.4),
        _ => {
            wiggle(p, t, 1.6, 1.0);
            p.tail_yaw = 0.26 * wave(t, 1.6);
            a.eyes = Eyes::Happy;
            a.snap = 2.6;
        }
    }
}
