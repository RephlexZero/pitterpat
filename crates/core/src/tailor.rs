use crate::anatomy::*;
use crate::model::{Mesh, blob, field, gradient, join, knit, lathe, on_head, tube};
use crate::raster::PITCH;
use crate::sdf::Shape;
use crate::wear::Accessory;
use glam::{Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};

const GAP: f32 = 0.020;
const THICK: f32 = 0.018;
const ROWS: [f32; 15] =
    [0.0, 0.0, 0.07, 0.15, 0.24, 0.33, 0.42, 0.51, 0.60, 0.69, 0.78, 0.83, 0.85, 0.94, 1.0];
const HALF: [f32; 9] = [0.12, 0.25, 0.39, 0.53, 0.66, 0.78, 0.84, 0.92, 1.0];
const COLUMNS: usize = HALF.len() * 2 + 1;
const HEM: usize = 12;
const EDGE: f32 = 0.80;
const SNUG: f32 = 1.12;
const STUB: f32 = 0.09;
const SMALL_EARS: f32 = 0.06;
const PULL: f32 = 0.03;

#[derive(Clone, Copy)]
struct Cut {
    long: f32,
    wide: f32,
    flare: f32,
    cloth: u32,
    lining: u32,
    trim: Option<u32>,
}

const HERO: Cut = Cut { long: 1.04, wide: 1.72, flare: 0.05, cloth: 0xE8574F, lining: 0xFFC76B, trim: None };
const ROYAL: Cut =
    Cut { long: 1.12, wide: 1.85, flare: 0.07, cloth: 0x8E6BD6, lining: 0xF4B8D0, trim: Some(0xFFF8EE) };

pub fn sew(what: Accessory, b: &Blueprint) -> Mesh {
    match what {
        Accessory::Cape => cape(b, &HERO),
        Accessory::RoyalCape => cape(b, &ROYAL),
        Accessory::WizardHat => wizard_hat(b),
        Accessory::StrawHat => straw_hat(b),
        Accessory::FrogHat => frog_hat(b),
        Accessory::FlowerCrown => flower_crown(b),
        Accessory::Sprout => sprout(b),
        Accessory::Glasses => glasses(b),
        Accessory::Backpack => backpack(b),
        Accessory::FairyWings => fairy_wings(b),
        _ => Mesh::default(),
    }
}

struct Back {
    parts: Vec<Part>,
    fins: Vec<Part>,
    thighs: usize,
    nape: Vec3,
    along: Vec3,
    long: f32,
    out: Vec3,
}

impl Back {
    fn of(b: &Blueprint) -> Back {
        let swims = b.swim.is_some();
        let covered = |p: &&Part| {
            let fin = (swims || p.bone == NECK) && is_fin(p);
            let thigh = p.bone >= LIMBS && (p.bone - LIMBS) % LIMB_BONES == UPPER;
            !fin && (p.bone < HEAD || (swims && p.bone == HEAD) || (thigh && !swims && !b.biped()))
        };
        let nape = b.spine.neck.lerp(b.spine.atlas, 0.15);
        let end = b.spine.sacrum;
        let along = (end - nape).normalize_or(Vec3::NEG_X);
        let long = if along.z < -0.75 { (nape.z - 0.09) / -along.z } else { (nape - b.tail[0]).dot(-along) };
        let mut parts: Vec<Part> = b.parts.iter().filter(covered).copied().collect();
        parts.sort_by_key(|p| p.bone >= LIMBS);
        let dorsal = |p: &&Part| swims && p.bone < NECK && is_fin(p);
        Back {
            fins: b.parts.iter().filter(dorsal).copied().collect(),
            thighs: parts.iter().filter(|p| p.bone < LIMBS).count(),
            parts,
            nape,
            along,
            long: long.max(0.12),
            out: if along.z < -0.999 {
                Vec3::NEG_X
            } else {
                (Vec3::Z - along * along.z).normalize_or(Vec3::NEG_X)
            },
        }
    }

    fn middle(&self, down: f32) -> Vec3 {
        self.nape + self.along * self.long * down
    }

    fn way(&self, turn: f32) -> Vec3 {
        self.out * turn.cos() + Vec3::Y * turn.sin()
    }

    fn reach(&self, down: f32, turn: f32) -> f32 {
        let bare = self.touch(&self.parts[..self.thighs], down, turn);
        let over = if self.fins.is_empty() { bare } else { self.touch(&self.fins, down, turn) };
        let covers = if over - bare < STUB { over } else { bare };
        self.touch(&self.parts, down, turn).clamp(bare, bare * SNUG).max(covers)
    }

    fn touch(&self, parts: &[Part], down: f32, turn: f32) -> f32 {
        let (from, way) = (self.middle(down), self.way(turn));
        let mut r = 0.6;
        for _ in 0..40 {
            let d = field(parts, from + way * r);
            if d < 0.002 {
                break;
            }
            r -= d * 0.85;
        }
        r.max(0.03)
    }

    fn skin(&self, down: f32, turn: f32) -> Vec3 {
        self.middle(down) + self.way(turn) * self.reach(down, turn)
    }

    fn size(&self, down: f32) -> f32 {
        let least = if self.along.z < -0.75 { 0.9 } else { 1.2 };
        (self.reach(down, PI * 0.5) / 0.165).clamp(least, 1.35)
    }

    fn held(&self, p: Vec3) -> ([u8; 3], [f32; 3]) {
        let far: Vec<(usize, f32)> = self
            .parts
            .iter()
            .map(|part| {
                let bone = match part.bone {
                    bone if bone < LIMBS => bone,
                    bone if bone < limb(2, GIRDLE) => THORAX,
                    _ => PELVIS,
                };
                (bone, part.shape.distance(p))
            })
            .collect();
        let least = far.iter().fold(f32::MAX, |a, f| a.min(f.1));
        let mut pull = [0.0f32; HEAD + 1];
        for (bone, d) in far {
            pull[bone] += (-(d - least) / PULL).exp();
        }
        let mut order = [PELVIS, LUMBAR, THORAX, NECK, HEAD];
        order.sort_by(|a, b| pull[*b].total_cmp(&pull[*a]));
        let sum: f32 = order[..3].iter().map(|b| pull[*b]).sum();
        let bone = |b: usize| (if b <= THORAX { CLOAK + b } else { b }) as u8;
        (std::array::from_fn(|i| bone(order[i])), std::array::from_fn(|i| pull[order[i]] / sum))
    }
}

fn cape(b: &Blueprint, cut: &Cut) -> Mesh {
    let back = Back::of(b);
    let across = |i: usize| match i.cmp(&HALF.len()) {
        std::cmp::Ordering::Less => -HALF[HALF.len() - 1 - i],
        std::cmp::Ordering::Equal => 0.0,
        std::cmp::Ordering::Greater => HALF[i - HALF.len() - 1],
    };
    let wide = if b.biped() { cut.wide * 0.9 } else { cut.wide };
    let spot = |row: usize, i: usize| {
        let u = across(i);
        let round = 1.0 - 0.13 * u.abs().powi(4);
        (ROWS[row] * cut.long * round, u * wide * (0.82 + 0.18 * ROWS[row]))
    };
    let mut reach = [[0.0f32; COLUMNS]; ROWS.len()];
    for row in 0..ROWS.len() {
        let bare: [f32; COLUMNS] = std::array::from_fn(|i| {
            let (down, turn) = spot(row, i);
            back.reach(down, turn)
        });
        for i in 0..COLUMNS {
            let (l, r) = (bare[i.saturating_sub(1)], bare[(i + 1).min(COLUMNS - 1)]);
            let own = bare[i].max(l * 0.3 + bare[i] * 0.4 + r * 0.3);
            reach[row][i] = if row == 0 { own } else { own.max(reach[row - 1][i] - 0.004) };
        }
    }
    let place = |row: usize, i: usize| {
        let (down, turn) = spot(row, i);
        let way = back.way(turn);
        let v = ROWS[row];
        let fold = 0.010 * v * (across(i) * 11.0).cos();
        let at = back.middle(down)
            + way * (reach[row][i] + GAP * (0.3 + 0.7 * (v * 8.0).min(1.0)) + fold + cut.flare * v * v);
        (at.with_z(at.z.max(0.03)), way)
    };
    let last = ROWS.len() - 1;
    let around = COLUMNS * 2;
    let column = |k: usize| if k < COLUMNS { (COLUMNS - 1 - k, true) } else { (k - COLUMNS, false) };
    let trimmed = |row: usize, i: usize| cut.trim.filter(|_| row >= HEM || across(i).abs() > EDGE);
    let mut mesh = knit(ROWS.len() + 1, around, |ring, k| {
        let (i, outer) = column(k);
        let row = ring.min(last);
        let (at, way) = place(row, i);
        let seam = ring == 0 || ring > last;
        let puffy = if trimmed(row, i).is_some() { 0.012 } else { 0.0 };
        at + way
            * if seam {
                THICK * 0.5
            } else if outer {
                THICK + puffy
            } else {
                0.0
            }
    });
    for (n, v) in mesh.vertices.iter_mut().enumerate() {
        let (row, (i, outer)) = ((n / around).min(last), column(n % around));
        let (down, turn) = spot(row, i);
        let under = back.middle(down) + back.way(turn) * reach[row][i];
        (v.bones, v.weights) = back.held(under);
        let cloth = if outer { cut.cloth } else { cut.lining };
        v.colour = rgb(trimmed(row, i).unwrap_or(cloth));
        v.ao = if outer { 0.80 + 0.20 * ROWS[row] } else { 0.7 };
    }
    mesh
}

fn is_fin(part: &Part) -> bool {
    matches!(part.shape, Shape::Cone { squash, .. } if squash < 0.6)
}

fn on_scalp(b: &Blueprint, az: f32, el: f32) -> (Vec3, Vec3) {
    let skull = |p: &&Part| p.bone == HEAD || (b.swim.is_some() && p.bone <= NECK);
    let parts: Vec<Part> = b.parts.iter().filter(skull).filter(|p| !is_fin(p)).copied().collect();
    let (az, el) = (az.to_radians(), el.to_radians());
    let way = vec3(el.cos() * az.cos(), el.cos() * az.sin(), el.sin());
    let mut r = 0.7;
    for _ in 0..40 {
        let d = field(&parts, b.head_centre + way * r);
        if d < 0.001 {
            break;
        }
        r -= d * 0.85;
    }
    let p = b.head_centre + way * r.max(0.03);
    (p, gradient(&parts, p))
}

struct Perch {
    at: Vec3,
    up: Vec3,
    ahead: Vec3,
    side: Vec3,
    wide: f32,
}

impl Perch {
    fn over_ears(b: &Blueprint) -> Perch {
        let perch = Perch::of(b);
        let ears = b.parts.iter().filter(|p| matches!(p.bone, EAR_L | EAR_R));
        let above = ears.fold(0.0f32, |a, p| a.max(p.shape.bounds().1.z - perch.at.z));
        let lift = if above < SMALL_EARS { above } else { 0.0 };
        Perch { at: perch.at + perch.up * lift, ..perch }
    }

    fn of(b: &Blueprint) -> Perch {
        let level =
            b.swim.is_some() && b.spine.atlas.x - b.spine.neck.x > (b.spine.atlas.z - b.spine.neck.z).abs();
        let (el, tilt, share) = if level { (70.0, 1.6, 0.84) } else { (88.0, 0.25, 1.0) };
        let (at, n) = on_scalp(b, 0.0, el);
        let up = (Vec3::Z + n * tilt).with_y(0.0).normalize();
        let side = Vec3::Y;
        Perch {
            at,
            up,
            ahead: side.cross(up),
            side,
            wide: b.head_radius.x.min(b.head_radius.y).min(0.23) * share,
        }
    }

    fn sight(&self, b: &Blueprint, edge: f32) -> f32 {
        let (eye, _) = on_head(b, b.face.eye_az, b.face.eye_el);
        let from = eye - self.at;
        let high = from.dot(self.up);
        let out = (from - self.up * high).length();
        high + b.face.eye_size.y + 0.012 + (edge - out).max(0.0) * PITCH.tan()
    }

    fn point(&self, up: f32, out: f32, turn: f32) -> Vec3 {
        self.at + self.up * up + (self.ahead * turn.cos() + self.side * turn.sin()) * out
    }

    fn turned(&self, outline: &[Vec2], colour: u32) -> Mesh {
        lathe(outline.len(), rgb(colour), |v, phi| self.point(outline[v].y, outline[v].x, phi))
    }

    fn brim(&self, wide: f32, up: f32, droop: f32, colour: u32) -> Mesh {
        const TURNS: usize = 13;
        lathe(TURNS, rgb(colour), |v, phi| {
            let (s, c) = (PI * v as f32 / (TURNS - 1) as f32).sin_cos();
            let sag = droop * s * s * (1.0 + 0.35 * (phi * 2.0).cos());
            self.point(up + 0.016 * c - sag, wide * s, phi)
        })
    }
}

fn round(centre: Vec3, r: f32, colour: u32) -> Mesh {
    blob(centre, [Vec3::Z * r, Vec3::X * r, Vec3::Y * r], rgb(colour))
}

fn oval(centre: Vec3, [a, b, c]: [Vec3; 3], colour: u32) -> Mesh {
    let axes = if a.cross(b).dot(c) > 0.0 { [a, b, c] } else { [a, c, b] };
    blob(centre, axes, rgb(colour))
}

fn all(pieces: impl IntoIterator<Item = Mesh>) -> Mesh {
    pieces.into_iter().fold(Mesh::default(), |mut whole, piece| {
        join(&mut whole, piece);
        whole
    })
}

fn wizard_hat(b: &Blueprint) -> Mesh {
    const FELT: u32 = 0x6F7FD6;
    const GOLD: u32 = 0xFFD66B;
    let p = Perch::over_ears(b);
    let wide = p.wide * 0.68;
    let tall = 0.29;
    let bend = |t: f32| p.at - p.ahead * 0.085 * t * t * t + p.up * (tall * t - 0.02);
    let ring = |t: f32, r: f32, phi: f32| bend(t) + (p.ahead * phi.cos() + p.side * phi.sin()) * r;
    let slim = |t: f32| wide * (1.0 - t).max(0.0).powf(0.85) * (1.0 - 0.10 * (t * PI).sin()) + 0.014;
    let cone = lathe(14, rgb(FELT), |v, phi| match v {
        0 => ring(1.03, 0.0, phi),
        13 => ring(0.0, 0.0, phi),
        _ => {
            let t = 1.0 - (v - 1) as f32 / 11.0;
            ring(t, slim(t), phi)
        }
    });
    let band = lathe(8, rgb(GOLD), |v, phi| {
        let (s, c) = (PI * v as f32 / 7.0).sin_cos();
        let t = 0.13 + 0.055 * c;
        ring(t, (slim(t) + 0.012) * s.max(0.0).powf(0.3), phi)
    });
    let dots = [
        (0.42f32, 0.35f32, 0.024f32),
        (0.36, 2.1, 0.022),
        (0.42, -1.6, 0.024),
        (0.36, 3.9, 0.022),
        (0.64, 1.1, 0.018),
        (0.64, -0.8, 0.018),
    ];
    let stars = dots.map(|(t, phi, r)| round(ring(t, slim(t) - 0.002, phi), r, GOLD));
    all([p.brim(p.wide * 1.12, 0.012, 0.030, FELT), cone, band].into_iter().chain(stars))
}

fn straw_hat(b: &Blueprint) -> Mesh {
    const STRAW: u32 = 0xF6D98B;
    let p = Perch::over_ears(b);
    let wide = p.wide * 0.66;
    let dome = [
        vec2(0.0, 0.125),
        vec2(wide * 0.45, 0.120),
        vec2(wide * 0.78, 0.100),
        vec2(wide * 0.95, 0.068),
        vec2(wide, 0.03),
        vec2(wide, -0.02),
        vec2(0.0, -0.02),
    ];
    let ribbon = [
        vec2(wide * 0.8, 0.062),
        vec2(wide + 0.010, 0.060),
        vec2(wide + 0.016, 0.036),
        vec2(wide + 0.012, 0.012),
        vec2(wide * 0.8, 0.010),
    ];
    all([p.brim(p.wide * 1.28, 0.012, 0.034, STRAW), p.turned(&dome, STRAW), p.turned(&ribbon, 0xEF7F7A)])
}

fn frog_hat(b: &Blueprint) -> Mesh {
    const GREEN: u32 = 0x9AD48A;
    const SEAM: u32 = 0x74B56C;
    const DROOP: f32 = 0.066;
    let mut p = Perch::over_ears(b);
    let wide = p.wide;
    let edge = wide * 1.10;
    let blind = (p.sight(b, edge) + DROOP).max(0.0);
    let flat = blind.min(DROOP * 0.75);
    let lift = (blind - flat).min(0.035);
    p.at += p.up * lift - p.ahead * ((blind - flat - lift) * 1.6).min(0.075);
    let hang = |out: f32, down: f32| vec2(wide * out, -down * (1.0 - flat / DROOP));
    let bucket = [
        vec2(0.0, 0.128),
        vec2(wide * 0.40, 0.128),
        vec2(wide * 0.58, 0.122),
        vec2(wide * 0.64, 0.106),
        vec2(wide * 0.71, 0.060),
        vec2(wide * 0.78, 0.018),
        hang(0.94, 0.014),
        hang(1.08, 0.054),
        hang(1.10, 0.066),
        hang(1.06, 0.074) - Vec2::Y * 0.006,
        hang(0.90, 0.036) - Vec2::Y * 0.006,
        vec2(wide * 0.74, -0.010),
        vec2(0.0, -0.010),
    ];
    let seam = [
        vec2(wide * 0.70, 0.034),
        vec2(wide * 0.76 + 0.006, 0.034),
        vec2(wide * 0.80 + 0.006, 0.014),
        vec2(wide * 0.70, 0.010),
    ];
    let eyes = [1.0f32, -1.0].map(|s| {
        let c = p.point(0.138, wide * 0.52, 0.72 * s);
        let look = (p.ahead * 0.86 + p.side * 0.36 * s + p.up * 0.30).normalize();
        all([
            round(c, 0.054, GREEN),
            round(c + look * 0.020, 0.042, 0xFFFDF4),
            round(c + look * 0.048, 0.019, 0x4A3B52),
        ])
    });
    let blush = [1.0f32, -1.0].map(|s| round(p.point(0.066, wide * 0.68, 0.62 * s), 0.020, 0xFFB3BE));
    all([p.turned(&bucket, GREEN), p.turned(&seam, SEAM)].into_iter().chain(eyes).chain(blush))
}

fn blossom(centre: Vec3, n: Vec3, wide: f32, petals: u32, heart: u32) -> Mesh {
    let side = Vec3::Z.cross(n).normalize_or(Vec3::Y);
    let up = n.cross(side);
    const OUTLINE: [(f32, f32); 6] =
        [(0.0, 0.016), (0.55, 0.020), (0.92, 0.012), (1.0, 0.0), (0.8, -0.010), (0.0, -0.012)];
    let flower = lathe(OUTLINE.len(), rgb(petals), |v, phi| {
        let (out, high) = OUTLINE[v];
        let lobed = wide * out * (0.80 + 0.24 * (phi * 5.0).cos());
        centre + (side * phi.cos() + up * phi.sin()) * lobed + n * high
    });
    all([flower, round(centre + n * 0.012, wide * 0.36, heart)])
}

fn flower_crown(b: &Blueprint) -> Mesh {
    const BLOOMS: [(u32, u32); 4] =
        [(0xFFB1C8, 0xFFE08A), (0xFFFBF2, 0xFFCF5E), (0xCDBBFF, 0xFFF0A8), (0xFFD88F, 0xF79A7B)];
    let round_head = |turn: f32| on_scalp(b, turn, 48.0 - 4.0 * turn.to_radians().cos());
    let vine: Vec<Vec3> = (0..=24)
        .map(|i| {
            let (p, n) = round_head(i as f32 * 15.0);
            p + n * 0.010
        })
        .collect();
    let blooms = (0..8).map(|i| {
        let (p, n) = round_head(i as f32 * 45.0);
        let (petals, heart) = BLOOMS[i % 4];
        blossom(p + n * 0.020, n, 0.066, petals, heart)
    });
    all([tube(&vine, 0.018, rgb(0x8CCB8E))].into_iter().chain(blooms))
}

fn sprout(b: &Blueprint) -> Mesh {
    const LEAF: u32 = 0x8FD07F;
    let p = Perch::of(b);
    let top = p.at + p.up * 0.085 + p.ahead * 0.008;
    let stem = tube(&[p.at - p.up * 0.02, p.at + p.up * 0.035 - p.ahead * 0.006, top], 0.015, rgb(0x7DBE74));
    let leaves = [1.0f32, -1.0].map(|s| {
        let out = (p.side * s + p.up * 0.42 + p.ahead * 0.10).normalize();
        let flat = (p.up - out * p.up.dot(out)).normalize();
        let mut leaf = oval(top + out * 0.074, [flat * 0.017, out * 0.082, flat.cross(out) * 0.050], LEAF);
        for v in &mut leaf.vertices {
            let far = (v.pos - top).dot(out);
            v.pos -= p.up * far * far * 1.6;
        }
        leaf
    });
    all([stem].into_iter().chain(leaves))
}

fn glasses(b: &Blueprint) -> Mesh {
    const FRAME: u32 = 0xF2A65A;
    const WIRE: f32 = 0.0105;
    let f = &b.face;
    let wide = (f.eye_size.max_element() * 1.95).clamp(0.060, 0.088);
    let lens = |s: f32| {
        let (p, n) = on_head(b, f.eye_az * s, f.eye_el);
        let side = Vec3::Z.cross(n).normalize();
        let up = n.cross(side);
        let at = move |turn: f32| p + n * 0.022 + (side * turn.cos() + up * turn.sin()) * wide;
        let rim: Vec<Vec3> = (0..=20).map(|i| at(i as f32 / 20.0 * TAU)).collect();
        (tube(&rim, WIRE, rgb(FRAME)), at)
    };
    let (left, on_left) = lens(1.0);
    let (right, on_right) = lens(-1.0);
    let inner = [on_left(PI - 0.35), on_right(0.35)];
    let bow: Vec<Vec3> = (0..=8)
        .map(|i| {
            let t = i as f32 / 8.0;
            let (on, n) = on_head(b, f.eye_az * 0.5 * (1.0 - 2.0 * t), f.eye_el + 9.0);
            let w = (t * PI).sin();
            inner[0].lerp(inner[1], t).lerp(on + n * 0.022, w * 0.7)
        })
        .collect();
    let arms = [(1.0f32, on_left(0.2)), (-1.0, on_right(PI - 0.2))].map(|(s, from)| {
        let line: Vec<Vec3> = (0..=5)
            .map(|i| {
                let t = i as f32 / 5.0;
                let (on, n) = on_head(b, (f.eye_az + 18.0 + 45.0 * t) * s, f.eye_el + 8.0 + 6.0 * t);
                if i == 0 { from } else { on + n * 0.012 }
            })
            .collect();
        tube(&line, WIRE, rgb(FRAME))
    });
    all([left, right, tube(&bow, WIRE, rgb(FRAME))].into_iter().chain(arms))
}

fn on_bone(mut mesh: Mesh, bone: usize) -> Mesh {
    mesh.vertices.iter_mut().for_each(|v| v.bones = [bone as u8; 3]);
    mesh
}

fn pillow(centre: Vec3, axes: [Vec3; 3], colour: u32) -> Mesh {
    let [a, b, c] = axes;
    let boxy = |x: f32| x.abs().powf(0.62) * x.signum();
    lathe(13, rgb(colour), |v, phi| {
        let (s, k) = (PI * v as f32 / 12.0).sin_cos();
        centre + a * boxy(k) + (b * boxy(phi.cos()) + c * boxy(phi.sin())) * boxy(s)
    })
}

fn backpack(b: &Blueprint) -> Mesh {
    const BAG: u32 = 0xF7B267;
    const UNDER_A_BELL: f32 = 0.13;
    const LEATHER: u32 = 0xC98264;
    let back = Back::of(b);
    let down = if back.along.z < -0.75 { 0.42 } else { 0.46 };
    let above = down - UNDER_A_BELL / back.long;
    let covered = back.reach(above, 0.0) > back.reach(down, 0.0) + UNDER_A_BELL * 0.5;
    let (down, bone) = if covered { (above, HEAD) } else { (down, THORAX) };
    let (out, along) = (back.out, back.along);
    let size = back.size(down);
    let c = back.skin(down, 0.0) + out * 0.066 * size;
    let strap: Vec<Vec3> = (0..=28)
        .map(|i| {
            let turn = i as f32 / 28.0 * TAU;
            back.skin(down, turn) + back.way(turn) * 0.006
        })
        .collect();
    let (u, w, side) = (out * size, along * size, out.cross(along) * size);
    let bag = pillow(c, [u * 0.085, w * 0.105, side * 0.105], BAG);
    let flap = pillow(c + u * 0.030 - w * 0.040, [u * 0.068, w * 0.078, side * 0.114], 0xEF8E6B);
    let pocket = pillow(c + u * 0.066 + w * 0.062, [u * 0.030, w * 0.036, side * 0.066], 0xFFD79A);
    let clasp = round(c + u * 0.098 + w * 0.034, 0.020 * size, 0xFFF3D6);
    let rolled = [c - w * 0.125 + u * 0.035 - side * 0.095, c - w * 0.125 + u * 0.035 + side * 0.095];
    let blanket = tube(&rolled, 0.036 * size, rgb(0x8CC5D8));
    on_bone(all([tube(&strap, 0.016, rgb(LEATHER)), bag, flap, pocket, clasp, blanket]), bone)
}

fn fairy_wings(b: &Blueprint) -> Mesh {
    let back = Back::of(b);
    let down = if back.along.z < -0.75 { 0.24 } else { 0.42 };
    let root = back.skin(down, 0.0);
    let size = back.size(down) * 1.2;
    let (out, along) = (back.out, back.along);
    let wings = [1.0f32, -1.0].into_iter().flat_map(|s| {
        let lobe = move |spread: f32, trail: f32, long: f32, wide: f32, colours: [u32; 2]| {
            let way = (out * 0.80 + Vec3::Y * s * spread + along * trail).normalize();
            let face = (out.cross(Vec3::Y) * 0.55 + Vec3::Y * s * -0.85 + out * 0.45).normalize();
            let thin = (face - way * face.dot(way)).normalize();
            let broad = way.cross(thin);
            let (long, wide) = (long * size, wide * size);
            let c = root + way * long * 0.90;
            [
                oval(c, [thin * 0.018, way * long, broad * wide], colours[0]),
                oval(
                    c + way * long * 0.12,
                    [thin * 0.026, way * long * 0.58, broad * wide * 0.55],
                    colours[1],
                ),
            ]
        };
        let upper = lobe(0.85, -0.10, 0.155, 0.098, [0xC6B7FF, 0xEFE8FF]);
        let lower = lobe(1.20, 0.95, 0.105, 0.072, [0xFFB9D6, 0xFFE6F0]);
        upper.into_iter().chain(lower)
    });
    on_bone(all(wings), THORAX)
}

pub fn unfurl(b: &Blueprint, thorax: glam::Affine3A, fore: Quat, cloak: Vec3) -> [glam::Affine3A; 3] {
    let pin = thorax.transform_point3(b.spine.neck);
    [1.0, 0.7, 0.4].map(|far: f32| {
        let lift = cloak.x * (1.0 - far) + cloak.y * far;
        let turn = Quat::from_axis_angle(fore * Vec3::Z, cloak.z * far)
            * Quat::from_axis_angle(fore * Vec3::Y, lift);
        glam::Affine3A::from_translation(pin)
            * glam::Affine3A::from_quat(turn)
            * glam::Affine3A::from_translation(-pin)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animals::Species;
    use crate::model::Model;
    use crate::raster::{Canvas, Outline, Shot};
    use crate::rig::Pose;

    #[test]
    fn capes_lie_on_the_back_and_not_in_it() {
        for s in Species::ALL {
            let b = s.blueprint();
            let body: Vec<Part> = b.parts.iter().filter(|p| p.bone < NECK && !is_fin(p)).copied().collect();
            for cut in [HERO, ROYAL] {
                let cloth = cape(&b, &cut);
                let buried = |v: &&crate::model::Vertex| field(&body, v.pos) < -0.004;
                let sunk = cloth.vertices.iter().filter(buried).count();
                assert!(sunk * 100 < cloth.vertices.len(), "{sunk} knots of {}'s cape are buried", s.id());
            }
        }
    }

    #[test]
    fn everything_sewn_hangs_on_bones_and_faces_out() {
        for s in Species::ALL {
            let b = s.blueprint();
            for what in Accessory::ALL {
                let mesh = sew(what, &b);
                for v in &mesh.vertices {
                    let held: f32 = v.weights.iter().sum();
                    assert!(v.pos.is_finite() && (held - 1.0).abs() < 1e-3, "{} on {}", what.id(), s.id());
                }
                let at = |i: u32| mesh.vertices[i as usize].pos;
                let volume: f32 = mesh.triangles.iter().map(|t| at(t[0]).dot(at(t[1]).cross(at(t[2])))).sum();
                assert!(mesh.triangles.is_empty() || volume > 0.0, "{} is inside out", what.id());
            }
        }
    }

    #[test]
    fn nothing_worn_is_cut_off_by_the_canvas() {
        let shot = Shot { scale: 60.0, outline: Outline::Ink, shadow: false, fine: true };
        for s in Species::ALL {
            for what in Accessory::ALL {
                let model = Model::build_at(s, 0, what, 0.05);
                let mut c = Canvas::default();
                c.draw(&model, &Pose::rest(&model.blueprint), &shot);
                let [x0, y0, x1, y1] = c.solid_bounds();
                let whole = x0 > 0 && y0 > 0 && x1 < c.width && y1 < c.height;
                assert!(whole, "{} on {} is cut off", what.id(), s.id());
            }
        }
    }

    #[test]
    fn a_backpack_can_be_seen_from_behind() {
        let shot = Shot { scale: 60.0, outline: Outline::None, shadow: false, fine: false };
        for s in Species::ALL {
            let seen = |what: Accessory| {
                let model = Model::build_at(s, 0, what, 0.05);
                let mut c = Canvas::default();
                let behind =
                    Pose::rest(&model.blueprint).turned(&model.blueprint, Quat::from_rotation_z(2.2));
                c.draw(&model, &behind, &shot);
                c.pixels
            };
            let (bare, packed) = (seen(Accessory::None), seen(Accessory::Backpack));
            let shown = bare.iter().zip(&packed).filter(|(a, b)| a != b).count();
            assert!(shown > 150, "{} hides its backpack: {shown} pixels", s.id());
        }
    }
}
