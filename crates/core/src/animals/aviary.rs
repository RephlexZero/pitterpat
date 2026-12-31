use super::*;
use glam::vec3;

pub const FAMILIAR: Temperament = Temperament { sleepy: 0.4, wag: 0.3, floppy: 0.3 };

pub fn beaked(eye_az: f32, eye_el: f32, eye_size: [f32; 2]) -> Face {
    Face {
        eye_az,
        eye_el,
        eye_size: eye_size.into(),
        nose_el: 0.0,
        nose_size: Vec3::ZERO,
        mouth: Mouth::Beak,
        mouth_el: -14.0,
        cheek: glam::vec2(eye_az + 15.0, eye_el - 21.0),
    }
}

pub fn quills(f: &Frame, radii: [f32; TAIL_LINKS + 1], squash: f32, paint: Paint, parts: &mut Vec<Part>) {
    let at = f.tail();
    let flat = (at[TAIL_LINKS] - at[0]).cross(Vec3::Y);
    for i in 0..TAIL_LINKS {
        parts.push(fin(TAIL + i, [at[i], at[i + 1]], [radii[i], radii[i + 1]], flat, squash, paint, 0.03));
    }
}

pub fn talons(parts: &mut Vec<Part>, foot: Vec3, r: f32, paint: Paint) {
    for (out, ahead, turn) in [(-0.026, 0.026, -0.008), (0.028, 0.022, 0.008)] {
        both(parts, [limb(2, TOES), limb(3, TOES)], |bone, s| {
            let toe = mirror(foot + vec3(ahead, out, r), s);
            cone(bone, [toe, toe + vec3(0.040, turn * s, -0.002)], [r, r * 0.85], paint, 0.012)
        });
    }
}

pub fn swanlike(parts: &mut Vec<Part>, along: &[(Vec3, f32)]) {
    parts.retain(|p| p.bone != NECK);
    for pair in along.windows(2) {
        let [(from, thick), (to, thin)] = [pair[0], pair[1]];
        parts.push(cone(NECK, [from, to], [thick, thin], Paint::Fur, 0.05));
    }
}

pub fn flutter_up(t: f32, high: f32, hz: f32, a: &mut Act) {
    let p = &mut a.posture;
    let fly = hold(t, [0.15, 0.55, 1.15, 1.65]);
    let open = (fly * 4.0).min(1.0);
    p.lift = (high + 0.05 * wave(t, hz * 0.4)) * fly;
    p.tuck = (fly * 5.0).min(1.0);
    p.stretch = 1.0 - 0.10 * bump(t, 0.0, 0.18) - 0.08 * bump(t, 1.60, 1.80);
    flap(p, open, (0.15 + 0.80 * wave(t, hz)) * open);
    p.pitch = -0.20 * fly;
    p.mouth = 0.6 * open;
    a.eyes = if open > 0.5 { Eyes::Happy } else { Eyes::Open };
    a.snap = 3.6;
}

pub fn fly_in(c: Cue, a: &mut Act, hz: f32) {
    plunge(c, a, 0.32);
    let up = hold(c.t, [0.56, 0.66, 0.98, 1.12]);
    flap(&mut a.posture, 0.95 * up, 0.8 * wave(c.t, hz) * up);
}

pub fn fly_out(c: Cue, a: &mut Act, hz: f32) {
    pop_up(c, a);
    let p = &mut a.posture;
    p.pitch *= 0.4;
    let (out, shake) = (bump(c.t, 1.08, 1.55), bump(c.t, 1.45, 1.98));
    p.twist = 0.30 * wave(c.t, 6.0) * shake;
    flap(p, 0.95 * out + 0.25 * shake, 0.7 * wave(c.t, hz) * out);
}

pub fn dance(t: f32, hz: f32, spread: f32, a: &mut Act) {
    let p = &mut a.posture;
    let hop = wave(t, hz).abs();
    let side = if ((t * 2.0 * hz) as u32).is_multiple_of(2) { 1.0 } else { -1.0 };
    p.lift = 0.10 * hop;
    p.tuck = (hop * 2.0).min(0.7);
    p.stretch = 0.95 + 0.08 * hop;
    p.roll = 0.10 * side * hop;
    p.head_roll = -0.16 * side * hop;
    p.tail_yaw = 0.30 * wave(t, hz * 2.0);
    flap(p, spread * hop, 0.5 * wave(t, hz * 4.0) * hop);
    a.eyes = Eyes::Happy;
    a.snap = 3.0;
}
