use super::duck::wings;
use super::sea::*;
use super::*;
use glam::{vec2, vec3};

pub const SWIM: Swim = Swim {
    stroke: Stroke::Sweep,
    speed: 2.9,
    push: 6.0,
    turn: 4.6,
    beat: 1.7,
    reach: 0.48,
    prone: 0.0,
    fins: 0.6,
};

pub fn blueprint() -> Blueprint {
    let f = Hull {
        head: [vec3(0.185, 0.0, 0.405), vec3(0.175, 0.150, 0.155)],
        thorax: [vec3(0.040, 0.0, 0.420), vec3(0.200, 0.158, 0.192)],
        belly: [vec3(-0.110, 0.0, 0.420), vec3(0.185, 0.138, 0.172)],
        rump: [vec3(-0.235, 0.0, 0.420), vec3(0.120, 0.088, 0.110)],
        throat: 0.155,
        tail: [vec3(-0.300, 0.0, 0.422), vec3(-0.540, 0.0, 0.425)],
        curl: vec2(0.02, 0.0),
        wing: Some(Wing {
            root: vec3(0.070, 0.120, 0.320),
            bones: [0.060, 0.060, 0.050],
            folded: [vec3(-0.650, 0.800, -0.550); 3],
        }),
    }
    .frame();
    let mut p = sleek(&f);
    p.push(ball(HEAD, vec3(0.320, 0.0, 0.372), vec3(0.062, 0.072, 0.056), Paint::Fur, 0.05));
    both(&mut p, [EAR_L, EAR_R], |bone, s| {
        let ends = [vec3(0.315, 0.058 * s, 0.342), vec3(0.310, 0.104 * s, 0.262)];
        cone(bone, ends, [0.019, 0.014], Paint::Dark, 0.010)
    });
    f.tail_parts([0.082, 0.064, 0.054, 0.048, 0.044, 0.040], [Paint::Fur; 5], 0.7, &mut p);
    blade(&mut p, THORAX, [vec3(0.030, 0.0, 0.610), vec3(-0.060, 0.0, 0.640)], [0.052, 0.064], Paint::Accent);
    blade(
        &mut p,
        LUMBAR,
        [vec3(-0.060, 0.0, 0.640), vec3(-0.220, 0.0, 0.565)],
        [0.064, 0.036],
        Paint::Accent,
    );
    blade(
        &mut p,
        PELVIS,
        [vec3(-0.220, 0.0, 0.325), vec3(-0.280, 0.0, 0.265)],
        [0.056, 0.036],
        Paint::Accent,
    );
    forked(
        &mut p,
        vec3(-0.515, 0.0, 0.424),
        [vec3(-0.620, 0.0, 0.535), vec3(-0.620, 0.0, 0.310)],
        [0.066, 0.046],
    );
    wings(&f, [0.048, 0.054, 0.048, 0.034], 0.34, Paint::Accent, &mut p);
    f.finish(
        p,
        Nature {
            face: fish_face(46.0, 12.0, -26.0),
            coats: COATS,
            gait: DRIFTER,
            temperament: Temperament { sleepy: 0.6, wag: 0.4, floppy: 0.4 },
            voice_hz: 300.0,
        },
    )
    .swimming(SWIM)
}

const COATS: &[Coat] = &[
    coat("common", [0xDDB56E, 0xFFF3CF, 0xAA7E4A, 0xE2A070], Pattern::Scaled),
    coat("mirror", [0xB59C86, 0xFFEFD2, 0x85705F, 0xC98F72], Pattern::Scaled),
    coat("koi", [0xFFFBF5, 0xFFFFFF, 0xFF9468, 0xFF8A5E], Pattern::Patches),
    coat("ghost", [0xE4E7EE, 0xFFFFFF, 0x9FA6B8, 0xC9D2E2], Pattern::Scaled),
];

const ROOT: Mood = Mood::Trick(0);
const SLURP: Mood = Mood::Trick(1);
const ROLL: Mood = Mood::Trick(2);
const KISS: Mood = Mood::Trick(3);

pub const HABITS: Habits = Habits {
    name: "Carp",
    ground: "#b7cf9a",
    grip: Grip::Wriggle,
    den: Den { kind: Kind::Mud, wide: 0.38 },
    moves: &[
        Move::new(ROOT, "Root in the mud", 3.4).seen(1.0),
        Move::new(SLURP, "Slurp at the surface", 3.0).heard(Sound::Happy).seen(0.7),
        Move::new(ROLL, "Roll over the top", 2.8).heard(Sound::Play).seen(1.0),
        Move::new(KISS, "Blow kisses", 3.0).heard(Sound::Greet).seen(0.3),
        Move::new(Mood::Play, "Jump the lily pads", 2.6).heard(Sound::Play).seen(0.9),
        Move::new(Mood::Nap, "Snooze on the bottom", f32::INFINITY).seen(0.9),
        Move::new(Mood::Happy, "Waggle its belly", 2.8).heard(Sound::Happy).seen(0.6),
    ],
    perform,
};

fn perform(mood: Mood, c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    match mood {
        Mood::Idle => {
            wiggle(p, t, 0.42, 0.38);
            p.mouth = 0.34 * wave(t, 0.7).max(0.0);
            feel(p, 0.20 * wave(t, 0.5));
            flap(p, 0.15, 0.22 * wave(t, 0.9));
        }
        Mood::Nap => {
            lie_down(p, t, 0.0);
            feel(p, -0.25);
        }
        ROOT => {
            let down = hold(t, [0.1, 0.7, 2.7, 3.3]);
            let dig = wave(t, 2.2);
            p.pitch = 0.62 * down;
            p.lift = 0.10 * down;
            p.head_yaw = 0.16 * wave(t, 1.1) * down;
            p.mouth = (0.40 + 0.35 * dig) * down;
            p.tail_sway = 0.14 * wave(t, 1.1) * down;
            p.look = 1.0 - down;
            feel(p, 0.45 * dig * down);
            a.scatter = (down > 0.8 && t.rem_euclid(0.35) < 0.04).then_some(Glyph::Dust);
            a.snap = 2.0;
        }
        SLURP => {
            let up = hold(t, [0.1, 0.7, 2.3, 2.9]);
            p.pitch = -0.55 * up;
            p.lift = 0.20 * up;
            p.mouth = (0.55 + 0.45 * wave(t, 2.4)) * up;
            p.look = 1.0 - 0.6 * up;
            p.tail_sway = 0.12 * wave(t, 1.2) * up;
            feel(p, 0.35 * up);
            flap(p, 0.7 * up, 0.35 * wave(t, 2.4) * up);
            a.scatter = (up > 0.8 && t.rem_euclid(0.4) < 0.04).then_some(Glyph::Bubble);
        }
        ROLL => {
            breach(p, t, [0.2, 1.9], 0.26);
            p.roll = 0.95 * bump(t, 0.4, 1.7);
            p.look = 1.0 - bump(t, 0.2, 1.9);
            a.scatter = splash(t, &[0.3, 1.8]);
            a.eyes = if t > 0.8 { Eyes::Happy } else { Eyes::Open };
        }
        KISS => {
            let near = hold(t, [0.1, 0.6, 2.4, 2.9]);
            let smack = wave(t, 1.25).max(0.0);
            p.mouth = 0.85 * smack * near;
            p.reach = 0.08 * near;
            p.head_roll = 0.22 * near;
            p.stretch = 1.0 + 0.03 * smack * near;
            a.scatter = (near > 0.6 && t.rem_euclid(0.8) < 0.04).then_some(Glyph::Heart);
            a.eyes = if near > 0.5 { Eyes::Happy } else { Eyes::Open };
        }
        Mood::Play => {
            breach(p, t, [0.1, 0.8], 0.20);
            breach(p, t, [0.8, 1.5], 0.26);
            breach(p, t, [1.5, 2.3], 0.32);
            a.scatter = splash(t, &[0.8, 1.5, 2.25]);
            a.eyes = Eyes::Happy;
            a.snap = 2.6;
        }
        Mood::Hide => dive(c, a, 0.22, -0.6),
        Mood::Emerge => rise(c, a, 0.3),
        _ => {
            wiggle(p, t, 1.6, 1.15);
            p.twist = 0.12 * wave(t, 1.6);
            feel(p, 0.4 * wave(t, 3.2));
            a.eyes = Eyes::Happy;
            a.snap = 2.4;
        }
    }
}
