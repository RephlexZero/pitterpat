use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Sweep,
    speed: 2.8,
    push: 5.4,
    turn: 4.4,
    beat: 1.5,
    reach: 0.52,
    prone: 0.0,
    fins: 0.8,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.185, 0.0, 0.390), vec3(0.185, 0.195, 0.130)],
        thorax: [vec3(0.020, 0.0, 0.392), vec3(0.190, 0.160, 0.132)],
        belly: [vec3(-0.120, 0.0, 0.395), vec3(0.170, 0.112, 0.112)],
        rump: [vec3(-0.240, 0.0, 0.398), vec3(0.125, 0.078, 0.086)],
        throat: 0.135,
        tail: [vec3(-0.310, 0.0, 0.400), vec3(-0.590, 0.0, 0.405)],
        curl: vec2(0.02, 0.0),
        wing: Some(Wing {
            root: vec3(0.050, 0.135, 0.345),
            bones: [0.070, 0.065, 0.050],
            folded: [vec3(-0.550, 0.950, -0.250); 3],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    p.push(ball(HEAD, vec3(0.295, 0.0, 0.372), vec3(0.082, 0.140, 0.072), Paint::Fur, 0.05));
    both(&mut p, [EAR_L, EAR_R], |bone, s| {
        let ends = [vec3(0.300, 0.130 * s, 0.372), vec3(0.190, 0.315 * s, 0.305)];
        cone(bone, ends, [0.026, 0.017], Paint::Dark, 0.012)
    });
    both(&mut p, [HEAD, HEAD], |bone, s| {
        let ends = [vec3(0.345, 0.055 * s, 0.320), vec3(0.350, 0.085 * s, 0.245)];
        cone(bone, ends, [0.019, 0.014], Paint::Dark, 0.010)
    });
    f.tail_parts([0.076, 0.066, 0.058, 0.052, 0.046, 0.040], [Paint::Fur; 5], 0.7, &mut p);
    blade(&mut p, THORAX, [vec3(-0.010, 0.0, 0.510), vec3(-0.080, 0.0, 0.590)], [0.056, 0.034], Paint::Dark);
    blade(&mut p, TAIL, [vec3(-0.300, 0.0, 0.335), vec3(-0.470, 0.0, 0.345)], [0.046, 0.036], Paint::Dark);
    forked(
        &mut p,
        vec3(-0.565, 0.0, 0.405),
        [vec3(-0.655, 0.0, 0.485), vec3(-0.655, 0.0, 0.325)],
        [0.062, 0.048],
    );
    wings(&f, [0.046, 0.050, 0.042, 0.028], 0.34, Paint::Dark, &mut p);
    f.finish(
        p,
        Nature {
            face: Face { mouth: Mouth::Grin, ..fish_face(44.0, 22.0, -10.0) },
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.7, wag: 0.3, floppy: 0.7 },
            voice_hz: 190.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("channel", [0x9FB0C2, 0xFDFBF2, 0x6E8096, 0xD6C59A], Pattern::Trout),
    coat("albino", [0xFFE1D4, 0xFFFFFF, 0xF4B3A8, 0xFFC9BE], Pattern::Underside),
    coat("flathead", [0xC8AE74, 0xFFF4D4, 0x8C7248, 0xA88C58], Pattern::Trout),
    coat("midnight", [0x6F6C8C, 0xD8D3EA, 0x4E4B69, 0x9A95B8], Pattern::Underside),
];

const TWIDDLE: Mood = Mood::Trick(0);
const PURR: Mood = Mood::Trick(1);
const BARREL: Mood = Mood::Trick(2);
const SNUFFLE: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Catfish",
    ground: "#c2c79c",
    grip: Grip::Belly,
    den: Den { kind: Kind::Mud, wide: 0.38 },
    moves: &[
        Move::new(TWIDDLE, "Twiddle its whiskers", 3.0).heard(Sound::Greet).seen(0.2),
        Move::new(PURR, "Purr like a cat", 3.4).heard(Sound::Call).seen(0.4),
        Move::new(BARREL, "Do a barrel roll", 2.6).heard(Sound::Play).seen(1.0),
        Move::new(SNUFFLE, "Snuffle along the bottom", 3.4).seen(0.9),
        Move::new(Mood::Play, "Pounce like a kitten", 2.2).heard(Sound::Play).seen(0.8),
        Move::new(Mood::Nap, "Loaf in the mud", f32::INFINITY).seen(0.5),
        Move::new(Mood::Happy, "Wiggle its whiskers", 2.8).heard(Sound::Happy).seen(0.3),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            wiggle(p, t, 0.36, 0.42);
            feel(p, 0.22 * wave(t, 0.45) + 0.4 * flick(t, 4.3, 0.0));
            p.mouth = 0.18 * wave(t, 0.4).max(0.0);
        }
        Mood::Nap => {
            lie_down(p, t, 0.0);
            p.tail_yaw = 0.45 * ramp(t, 0.3, 1.8);
            p.tail_sway = 0.30 * ramp(t, 0.3, 1.8);
            feel(p, -0.35 * ramp(t, 0.0, 1.4));
        }
        TWIDDLE => {
            let go = hold(t, [0.1, 0.5, 2.4, 2.9]);
            p.ear_pitch = [0.75 * wave(t, 1.6) * go, 0.75 * wave(t + 0.31, 1.6) * go];
            p.ear_spread = [0.45 * wave(t + 0.16, 1.6) * go, -0.45 * wave(t + 0.47, 1.6) * go];
            p.head_roll = 0.16 * wave(t, 0.8) * go;
            p.head_pitch = -0.12 * go;
            a.eyes = if go > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.4;
        }
        PURR => {
            let on = hold(t, [0.2, 0.7, 2.8, 3.3]);
            p.settle = on;
            p.twist = 0.025 * wave(t, 11.0) * on;
            p.head_roll = 0.26 * on;
            p.head_pitch = -0.10 * on;
            p.tail_yaw = 0.35 * wave(t, 0.5) * on;
            p.tail_curl = 0.10 * on;
            feel(p, 0.18 * on);
            a.eyes = if on > 0.4 { Eyes::Asleep } else { Eyes::Open };
            a.scatter = (on > 0.9 && t.rem_euclid(0.8) < 0.04).then_some(Glyph::Heart);
            a.snap = 3.0;
        }
        BARREL => {
            p.roll = over(t, 0.3, 1.9);
            p.lift = 0.22 * bump(t, 0.1, 2.2);
            p.look = 1.0 - hold(t, [0.1, 0.3, 2.0, 2.4]);
            feel(p, 0.6 * bump(t, 0.3, 2.0));
            a.drift = 0.7 * bump(t, 0.2, 2.1);
            a.eyes = Eyes::Happy;
            a.snap = 2.2;
        }
        SNUFFLE => {
            let down = hold(t, [0.1, 0.6, 2.8, 3.3]);
            wiggle(p, t, 0.9, 0.7 * down);
            p.pitch = 0.20 * down;
            p.settle = 0.6 * down;
            p.head_yaw = 0.35 * wave(t, 0.6) * down;
            p.look = 1.0 - down;
            p.ear_pitch = [0.5 * wave(t, 2.0) * down, 0.5 * wave(t + 0.25, 2.0) * down];
            a.drift = 0.40 * down;
            a.scatter = (down > 0.8 && t.rem_euclid(0.5) < 0.04).then_some(Glyph::Dust);
        }
        Mood::Play => {
            let crouch = hold(t, [0.1, 0.4, 0.7, 0.85]);
            p.settle = crouch;
            p.tail_yaw = 0.40 * wave(t, 3.0) * crouch;
            p.stretch = 1.0 - 0.08 * crouch;
            breach(p, t, [0.75, 1.7], 0.32);
            feel(p, 0.5 * bump(t, 0.7, 1.8));
            a.drift = 1.3 * bump(t, 0.8, 1.7);
            a.eyes = if t > 0.8 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.8;
        }
        Mood::Hide => slip_in(c, a, 0.5),
        Mood::Emerge => rise(c, a, 0.3),
        _ => {
            wiggle(p, t, 1.7, 0.9);
            feel(p, 0.55 * wave(t, 3.4));
            p.mouth = 0.4;
            a.eyes = Eyes::Happy;
            a.snap = 2.8;
        }
    }
}
