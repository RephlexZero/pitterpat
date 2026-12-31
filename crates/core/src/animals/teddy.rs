use super::duck::wings;
use super::*;
use glam::{vec2, vec3};

pub fn blueprint() -> Blueprint {
    let leg = Limb::new(
        vec3(-0.005, 0.084, 0.225),
        vec3(0.006, 0.100, 0.0),
        [0.0, 1.0, 0.95, 0.40],
        0.86,
        24.0,
        0.0,
        vec3(1.0, 0.4, -0.9),
    );
    let flesh = Flesh {
        girth: [0.092, 0.078, 0.066, 0.062],
        paw: vec3(0.100, 0.080, 0.054),
        toes: 0.030,
        paint: Paint::Fur,
    };
    let f = Frame {
        spine: Spine {
            sacrum: vec3(-0.030, 0.0, 0.255),
            waist: vec3(-0.022, 0.0, 0.330),
            neck: vec3(-0.005, 0.0, 0.450),
            atlas: vec3(0.005, 0.0, 0.515),
            jaw: vec3(0.10, 0.0, 0.555),
            vertebrae: [7, 14, 6, 5, 4],
        },
        thorax: [vec3(-0.004, 0.0, 0.385), vec3(0.112, 0.124, 0.115)],
        belly: [vec3(0.014, 0.0, 0.290), vec3(0.160, 0.174, 0.142)],
        rump: [vec3(-0.012, 0.0, 0.255), vec3(0.146, 0.164, 0.115)],
        throat: [0.104, 0.110],
        head: [vec3(0.020, 0.0, 0.640), vec3(0.202, 0.242, 0.192)],
        ear: vec3(-0.005, 0.166, 0.775),
        tail_from: vec3(-0.140, 0.0, 0.235),
        tail_to: vec3(-0.190, 0.0, 0.235),
        tail_rest: vec2(0.0, 0.0),
        fore: leg,
        hind: leg,
        fore_flesh: flesh,
        hind_flesh: flesh,
        wing: Some(Wing {
            root: vec3(0.004, 0.096, 0.408),
            bones: [0.095, 0.092, 0.058],
            folded: [vec3(0.10, 0.85, -1.0), vec3(0.24, 0.34, -1.0), vec3(0.35, 0.10, -1.0)],
        }),
    };
    let mut p = f.body();
    p.push(ball(HEAD, vec3(0.178, 0.0, 0.590), vec3(0.082, 0.092, 0.070), Paint::Light, 0.022));
    p.push(ball(JAW, vec3(0.160, 0.0, 0.545), vec3(0.070, 0.062, 0.036), Paint::Light, 0.022));
    cheeks(&mut p, vec3(0.045, 0.120, 0.580), vec3(0.120, 0.112, 0.102), Paint::Fur);
    both(&mut p, [EAR_L, EAR_R], |b, s| {
        ball(b, vec3(-0.005, 0.192 * s, 0.808), vec3(0.046, 0.084, 0.082), Paint::Fur, 0.016)
    });
    both(&mut p, [EAR_L, EAR_R], |b, s| {
        ball(b, vec3(0.031, 0.192 * s, 0.810), vec3(0.018, 0.052, 0.051), Paint::Light, 0.004)
    });
    p.push(ball(TAIL, vec3(-0.150, 0.0, 0.240), Vec3::splat(0.046), Paint::Fur, 0.02));
    wings(&f, [0.052, 0.050, 0.056, 0.068], 0.92, Paint::Fur, &mut p);
    f.finish(
        p,
        Nature {
            face: Face {
                eye_az: 34.0,
                eye_el: 5.0,
                eye_size: vec2(0.028, 0.032),
                nose_el: -9.0,
                nose_size: vec3(0.020, 0.036, 0.024),
                mouth: Mouth::Whisker,
                mouth_el: -19.0,
                cheek: vec2(56.0, -13.0),
            },
            coats: COATS,
            gait: GaitStyle {
                strides: &[WADDLE, SCAMPER],
                lift: 0.090,
                sway: 0.16,
                toddle: 1.0,
                max_speed: 2.5,
                max_turn: 4.2,
                thrust: 8.0,
                ..GaitStyle::PLAIN
            },
            temperament: Temperament { sleepy: 0.6, wag: 0.2, floppy: 0.8 },
            voice_hz: 300.0,
        },
    )
}

const COATS: &[Coat] = &[
    coat("caramel", [0xDDAE7E, 0xFBE9CC, 0xA9785A, 0xEE8A8A], Pattern::Teddy),
    coat("vanilla", [0xFBEBCF, 0xFFFBF2, 0xD3B79A, 0x8DB9E8], Pattern::Teddy),
    coat("cocoa", [0xA47C6C, 0xEBD0B8, 0x75544E, 0xF7CB74], Pattern::Teddy),
    coat("rose", [0xF7C0CB, 0xFFF0EE, 0xD58E9F, 0x93C4EA], Pattern::Teddy),
    coat("bluebell", [0xA9C3EC, 0xF1F6FF, 0x7892C6, 0xFBD98A], Pattern::Teddy),
];

const HEART: Mood = Mood::Trick(0);
const HELLO: Mood = Mood::Trick(1);
const HUG: Mood = Mood::Trick(2);
const FLOP: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Teddy bear",
    ground: "#f2b8b5",
    grip: Grip::Flap,
    den: Den { kind: Kind::Box, wide: 0.36 },
    moves: &[
        Move::new(HEART, "Give you its heart", 4.0).heard(Sound::Greet).seen(0.2),
        Move::new(HELLO, "Wave hello", 3.0).heard(Sound::Greet).seen(0.3),
        Move::new(HUG, "Ask for a hug", 3.2).heard(Sound::Call).seen(0.3),
        Move::new(FLOP, "Flop over", 3.6).seen(1.0),
        Move::new(Mood::Play, "Jump for joy", 2.4).heard(Sound::Play).seen(0.4),
        Move::new(Mood::Nap, "Doze sitting up", f32::INFINITY).seen(0.5),
        Move::new(Mood::Happy, "Dance", 3.0).heard(Sound::Happy).seen(0.3),
    ],
    perform,
};

fn plop(down: f32) -> Posture {
    let leg = vec3(0.17, 0.045, 0.055) * down;
    Posture {
        settle: down,
        pitch: -0.14 * down,
        head_pitch: 0.06 * down,
        feet: [Vec3::ZERO, Vec3::ZERO, leg, mirror(leg, -1.0)],
        ..Posture::STAND
    }
}

fn arms(p: &mut Posture, open: [f32; 2], raise: [f32; 2], curl: f32) {
    p.spread = open;
    p.wings = raise;
    p.tips = [curl; 2];
}

fn march(p: &mut Posture, t: f32, hz: f32, much: f32) {
    let beat = wave(t, hz);
    p.roll += 0.13 * beat * much;
    p.twist += 0.16 * wave(t - 0.06 / hz, hz) * much;
    p.head_roll -= 0.20 * wave(t - 0.09 / hz, hz) * much;
    p.feet[2].z += 0.075 * (-beat).max(0.0) * much;
    p.feet[3].z += 0.075 * beat.max(0.0) * much;
    p.stretch *= 1.0 - 0.05 * wave(t * 2.0 + 0.2 / hz, hz) * much;
    p.ear_spread = [0.18 * wave(t - 0.14 / hz, hz) * much; 2];
}

fn fidget(t: f32, variant: u32, a: &mut Act) {
    match variant % 4 {
        0 => {
            a.posture = plop(1.0);
            let p = &mut a.posture;
            let kick = 0.4 + 0.6 * sometimes(t, 0.11, -0.2);
            p.feet[2].z += 0.045 * wave(t, 0.9).max(0.0) * kick;
            p.feet[3].z += 0.045 * (-wave(t, 0.9)).max(0.0) * kick;
            p.head_roll = 0.17 * wave(t, 0.45) * kick;
            p.roll = 0.045 * wave(t - 0.1, 0.45) * kick;
            arms(p, [0.20 + 0.08 * wave(t, 0.9), 0.20 - 0.08 * wave(t, 0.9)], [0.0; 2], 0.12);
        }
        1 => {
            let p = &mut a.posture;
            let sway = wave(t, 0.38);
            p.roll = 0.085 * sway;
            p.twist = 0.20 * wave(t - 0.25, 0.38);
            p.head_roll = -0.17 * wave(t - 0.35, 0.38);
            arms(p, [0.30 + 0.16 * sway, 0.30 - 0.16 * sway], [0.0; 2], 0.22 * wave(t - 0.5, 0.38));
        }
        2 => {
            let peek = sometimes(t, 0.13, 0.1);
            let p = &mut a.posture;
            p.pitch = 0.05 * wave(t, 0.5) + 0.16 * peek;
            p.head_pitch = 0.30 * peek;
            p.head_roll = 0.22 * peek;
            p.look = 1.0 - 0.8 * peek;
            arms(p, [0.22 + 0.60 * peek; 2], [0.10 * wave(t, 1.4) * peek; 2], 0.5 * wave(t, 1.4) * peek);
            p.reaching = [0.85 * peek; 2];
            p.feet[2].x = 0.02 * wave(t, 0.5);
        }
        _ => {
            a.posture = plop(1.0);
            let p = &mut a.posture;
            let clap = sometimes(t, 0.12, 0.0);
            let beat = wave(t, 2.0);
            arms(p, [0.24 + 0.66 * clap; 2], [0.12 * clap; 2], 0.0);
            p.reaching = [(1.05 + 0.32 * beat) * clap; 2];
            p.stretch = 1.0 + 0.02 * beat * clap;
            p.head_pitch -= 0.10 * clap;
            p.head_roll = 0.14 * wave(t, 0.5) * clap;
            p.feet[2].z += 0.03 * beat.max(0.0) * clap;
            p.feet[3].z += 0.03 * beat.max(0.0) * clap;
            p.mouth = 0.35 * clap;
        }
    }
    let p = &mut a.posture;
    p.stretch *= 1.0 + 0.012 * wave(t, 0.33);
    p.ear_spread = [0.35 * flick(t, 4.3, 0.0), 0.35 * flick(t, 5.7, 2.1)];
}

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    match mood {
        Mood::Idle => fidget(t, c.variant, a),
        Mood::Nap => {
            a.posture = plop(1.0);
            let p = &mut a.posture;
            let nod = wave(t, 0.2);
            let jolt = flick(t, 9.0, 4.0).max(0.0);
            p.pitch = -0.04 + 0.05 * nod;
            p.head_pitch = 0.34 + 0.10 * nod - 0.22 * jolt;
            p.head_roll = 0.20 + 0.04 * nod;
            p.roll = 0.05;
            arms(p, [0.14 + 0.10 * jolt; 2], [0.0; 2], 0.10);
            p.stretch = 0.97;
        }
        HEART => {
            let shy = hold(t, [0.0, 0.25, 0.45, 0.75]);
            let have = hold(t, [0.45, 0.75, 3.4, 3.7]);
            let offer = hold(t, [0.75, 1.1, 2.9, 3.3]);
            let p = &mut a.posture;
            p.prop = have;
            march(p, t - 0.8, 1.0, 0.7 * offer);
            p.twist += 0.35 * shy;
            p.head_pitch = 0.26 * shy - 0.16 * offer;
            p.head_roll += 0.22 * shy;
            p.pitch = -0.08 * shy + 0.17 * offer;
            p.stretch *= 1.0 - 0.06 * shy + 0.05 * bump(t, 0.5, 1.0);
            let open = 0.22 + 0.62 * have;
            arms(p, [open; 2], [0.04 * have + 0.05 * wave(t, 2.0) * offer; 2], 0.0);
            p.reaching = [1.02 * have; 2];
            a.eyes = if (1.0..3.1).contains(&t) { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.0;
        }
        HELLO => {
            let ready = bump(t, 0.0, 0.40);
            let up = hold(t, [0.2, 0.5, 2.4, 2.8]);
            let p = &mut a.posture;
            let shake = wave(t, 2.1);
            p.spread = [0.22 + 0.20 * up, 0.22 + 0.80 * up];
            p.wings = [0.08 * shake * up, (0.52 + 0.30 * shake) * up];
            p.tips = [0.10, (0.25 + 0.55 * wave(t - 0.08, 2.1)) * up];
            p.stretch = 1.0 - 0.07 * ready + (0.04 + 0.02 * wave(t, 4.2)) * up;
            p.roll = -0.12 * up + 0.03 * shake * up;
            p.feet[2].z = 0.055 * hold(t, [0.4, 0.7, 2.1, 2.5]);
            p.head_roll = 0.24 * up;
            p.mouth = 0.6 * up;
            a.eyes = if (0.9..2.2).contains(&t) { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.6;
        }
        HUG => {
            let ready = bump(t, 0.0, 0.45);
            let ask = hold(t, [0.25, 0.65, 2.5, 3.0]);
            let p = &mut a.posture;
            march(p, t, 1.25, 0.8 * ask);
            let grab = wave(t, 2.5);
            arms(p, [0.22 + 0.80 * ask; 2], [(0.36 + 0.14 * grab) * ask; 2], (0.35 + 0.35 * grab) * ask);
            p.reaching = [(0.45 + 0.16 * grab) * ask; 2];
            p.pitch = -0.07 * ready + 0.13 * ask;
            p.head_pitch = 0.12 * ready - 0.30 * ask;
            p.stretch *= 1.0 - 0.06 * ready + 0.05 * ask;
            p.mouth = 0.5 * ask;
            a.snap = 2.2;
        }
        FLOP => {
            let wobble = wave(t, 2.4) * hold(t, [0.0, 0.15, 0.45, 0.6]);
            let over = hold(t, [0.45, 0.80, 2.7, 3.2]);
            let bounce = bump(t, 0.80, 1.05) - 0.6 * bump(t, 1.05, 1.25);
            let p = &mut a.posture;
            p.settle = over;
            p.tuck = over;
            p.pitch = 0.16 * wobble - 1.42 * over;
            p.lift = 0.08 * bump(t, 0.80, 1.10);
            p.stretch = 1.0 + 0.10 * bounce;
            p.head_pitch = -0.55 * over;
            p.head_roll = 0.10 * wave(t, 0.8) * over;
            p.look = 1.0 - over;
            let windmill = hold(t, [0.0, 0.1, 0.5, 0.7]);
            let spin = wave(t, 4.0) * windmill;
            let angel = 0.35 * wave(t, 1.1) * hold(t, [1.1, 1.3, 2.5, 2.7]);
            arms(
                p,
                [0.22 + 0.80 * windmill.max(over); 2],
                [0.7 * spin + angel, -0.7 * spin + angel],
                0.5 * wave(t - 0.06, 4.0) * windmill,
            );
            p.feet[2] = vec3(0.10, 0.03, 0.10 + 0.06 * wave(t, 1.6)) * over;
            p.feet[3] = vec3(0.10, -0.03, 0.10 - 0.06 * wave(t, 1.6)) * over;
            p.mouth = 0.5 * over;
            a.eyes = if over > 0.7 { Eyes::Happy } else { Eyes::Open };
            a.snap = 2.8;
        }
        Mood::Play => {
            let on = hold(t, [0.0, 0.15, 2.05, 2.3]);
            let beat = (t * 1.9).fract();
            let air = bump(beat, 0.22, 0.86) * on;
            let squat = (bump(beat, 0.86, 1.22) + bump(beat, -0.14, 0.22)) * on;
            let side = if ((t * 1.9) as u32).is_multiple_of(2) { 1.0 } else { -1.0 };
            let p = &mut a.posture;
            p.lift = 0.27 * air;
            p.tuck = (air * 3.0).min(1.0);
            p.stretch = 1.0 + 0.09 * air - 0.15 * squat;
            p.roll = 0.13 * side * air;
            p.head_roll = -0.16 * side * air;
            p.head_pitch = -0.22 * air + 0.12 * squat;
            let up = 0.95 * air - 0.25 * squat;
            arms(p, [0.22 + 0.80 * on; 2], [up + 0.12 * on; 2], 0.6 * (air - squat));
            p.ear_pitch = [-0.35 * air + 0.25 * squat; 2];
            p.feet[2].y = 0.05 * air;
            p.feet[3].y = -0.05 * air;
            p.mouth = 0.8 * on;
            a.eyes = if on > 0.5 { Eyes::Happy } else { Eyes::Open };
            a.snap = 3.6;
        }
        Mood::Hide => {
            plunge(c, a, 0.32);
            let up = bump(t, 0.5, 1.3);
            arms(&mut a.posture, [0.2 + 0.8 * up; 2], [0.9 * up; 2], 0.4 * up);
            a.scatter = None;
        }
        Mood::Emerge => {
            pop_up(c, a);
            let up = bump(t, 1.05, 1.9);
            arms(&mut a.posture, [0.2 + 0.8 * up; 2], [0.9 * up; 2], 0.4 * up);
            a.posture.mouth = 0.6 * up;
        }
        _ => {
            let on = hold(t, [0.0, 0.25, 2.6, 2.95]);
            let beat = wave(t, 1.25);
            let late = wave(t - 0.11, 1.25);
            let p = &mut a.posture;
            march(p, t, 1.25, on);
            let turn = hold(t, [1.35, 1.65, 2.2, 2.5]);
            p.yaw = 0.55 * wave(t, 0.625) * turn;
            let open = 0.22 + 0.72 * on;
            p.spread = [open; 2];
            p.wings = [(0.34 + 0.62 * beat) * on, (0.34 - 0.62 * beat) * on];
            p.tips = [0.55 * late * on, -0.55 * late * on];
            p.reaching = [(0.30 - 0.30 * late) * on, (0.30 + 0.30 * late) * on];
            p.lift = 0.035 * wave(t, 2.5).abs() * on;
            p.head_pitch = -0.10 * on;
            p.mouth = 0.5 * on;
            a.eyes = Eyes::Happy;
            a.snap = 2.8;
        }
    }
}
