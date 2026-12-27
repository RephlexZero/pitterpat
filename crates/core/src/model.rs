use crate::sdf::{Points, smooth_min};
use crate::species::*;
use crate::wear::Accessory;
use glam::{Vec3, vec3};

#[derive(Clone, Copy, Debug, Default)]
pub struct Tone {
    pub main: u8,
    pub rival: u8,
    pub lead: f32,
}

impl Tone {
    fn of(weights: &[f32]) -> Tone {
        let [main, rival] = greatest(weights);
        Tone { main: main as u8, rival: rival as u8, lead: weights[main] - weights[rival] }
    }

    pub fn score(&self, tone: u8) -> f32 {
        if tone == self.main {
            self.lead
        } else if tone == self.rival {
            -self.lead
        } else {
            -1.0
        }
    }
}

fn greatest<const N: usize>(of: &[f32]) -> [usize; N] {
    let mut order = [usize::MAX; N];
    for place in 0..N {
        let mut best = usize::MAX;
        for i in (0..of.len()).filter(|i| !order[..place].contains(i)) {
            if best == usize::MAX || of[i] > of[best] {
                best = i;
            }
        }
        order[place] = best;
    }
    order
}

#[derive(Clone, Copy, Debug)]
struct Mix([f32; COAT_TONES]);

const COAT_TONES: usize = 5;
const FUR: usize = 0;
const LIGHT: usize = 1;
const DARK: usize = 2;
const ACCENT: usize = 3;
const HEAD_POINT: usize = 4;

impl Mix {
    fn pure(tone: usize) -> Mix {
        Mix(std::array::from_fn(|i| if i == tone { 1.0 } else { 0.0 }))
    }

    fn lerp(self, tone: usize, t: f32) -> Mix {
        Mix(std::array::from_fn(|i| self.0[i] * (1.0 - t) + if i == tone { t } else { 0.0 }))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub pos: Vec3,
    pub normal: Vec3,
    pub colour: Vec3,
    pub ao: f32,
    pub tone: Tone,
    pub bones: [u8; 3],
    pub weights: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerKind {
    Eye,
    EyeHappy,
    EyeAsleep,
    Fixed,
    MouthOpen,
    Tongue,
    Prop,
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub kind: LayerKind,
    pub centre: Vec3,
    pub up: Vec3,
    pub out: Vec3,
    pub mesh: Mesh,
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub triangles: Vec<[u32; 3]>,
}

#[derive(Clone, Debug)]
pub struct Model {
    pub blueprint: Blueprint,
    pub body: Mesh,
    pub palette: Vec<Vec3>,
    pub layers: Vec<Layer>,
}

pub const CELL: f32 = 0.027;
const BLOCK: usize = 4;
const ROW: usize = 8;
const STEEP: f32 = 1.6;
const MOST_TONES: usize = 16;

impl Model {
    pub fn build(species: Species, coat: usize, accessory: Accessory) -> Model {
        Model::build_at(species, coat, accessory, CELL)
    }

    pub fn build_at(species: Species, coat: usize, accessory: Accessory, cell: f32) -> Model {
        let blueprint = species.blueprint();
        let coat = blueprint.coats[coat % blueprint.coats.len()];
        let painter = Painter::new(&blueprint, coat);
        let mut parts = blueprint.parts.clone();
        parts.extend(accessory.parts(&blueprint));
        let mut body = surface(&parts, cell);
        let mut layers = face_layers(&blueprint, &coat);
        layers.extend(prop_layers(species, &blueprint));
        let mut palette = vec![
            rgb(coat.fur),
            rgb(coat.light),
            rgb(coat.dark),
            rgb(coat.accent),
            painter.head_point(rgb(coat.dark)),
        ];
        for p in &parts {
            if let Paint::Fixed(c) = p.paint
                && !palette[COAT_TONES..].contains(&c)
            {
                palette.push(c);
            }
        }
        let mut near = Vec::with_capacity(parts.len());
        let spread = |vertices: &[Vertex]| -> Vec<[f32; ROW]> {
            let points = Points::<ROW>::new(|i| vertices[i.min(vertices.len() - 1)].pos);
            parts.iter().map(|p| p.shape.distances(&points)).collect()
        };
        for vertices in body.vertices.chunks_mut(ROW) {
            let far = spread(vertices);
            for (i, v) in vertices.iter_mut().enumerate() {
                close(&parts, |part| far[part][i], 0.02 * STEEP, &mut near);
                v.normal = gradient(&near, v.pos);
                v.pos -= v.normal * field(&near, v.pos).clamp(-0.01, 0.01);
            }
            let far = spread(vertices);
            for (i, v) in vertices.iter_mut().enumerate() {
                close(&parts, |part| far[part][i], 0.14 * STEEP, &mut near);
                finish_vertex(&parts, |part| far[part][i], &near, &painter, &palette, v);
            }
        }
        Model { blueprint, body, palette, layers }
    }

    pub fn stl(&self, millimetres_tall: f32) -> Vec<u8> {
        let meshes: Vec<&Mesh> = std::iter::once(&self.body)
            .chain(
                self.layers
                    .iter()
                    .filter(|l| matches!(l.kind, LayerKind::Eye | LayerKind::Fixed))
                    .map(|l| &l.mesh),
            )
            .collect();
        let top = meshes.iter().flat_map(|m| m.vertices.iter()).fold(0.0f32, |a, v| a.max(v.pos.z));
        let scale = millimetres_tall / top.max(1e-3);
        let count: usize = meshes.iter().map(|m| m.triangles.len()).sum();
        let mut out = vec![0u8; 80];
        out.extend((count as u32).to_le_bytes());
        for m in meshes {
            for t in &m.triangles {
                let [a, b, c] = t.map(|i| m.vertices[i as usize].pos * scale);
                let n = (b - a).cross(c - a).normalize_or_zero();
                for v in [n, a, b, c] {
                    for f in v.to_array() {
                        out.extend(f.to_le_bytes());
                    }
                }
                out.extend([0, 0]);
            }
        }
        out
    }
}

pub fn field(parts: &[Part], p: Vec3) -> f32 {
    fields(parts, &Points::<1>::new(|_| p))[0]
}

fn fields<const N: usize>(parts: &[Part], p: &Points<N>) -> [f32; N] {
    let mut d = [f32::MAX; N];
    for part in parts {
        let to = part.shape.distances(p);
        for i in 0..N {
            d[i] = smooth_min(d[i], to[i], part.k);
        }
    }
    d
}

fn close(parts: &[Part], far: impl Fn(usize) -> f32, within: f32, near: &mut Vec<Part>) -> f32 {
    let least = (0..parts.len()).fold(f32::MAX, |a, i| a.min(far(i)));
    let blend = parts.iter().fold(0.0f32, |a, q| a.max(q.k));
    let reach = least + blend * 1.25 + within * 2.0;
    near.clear();
    near.extend(parts.iter().enumerate().filter(|(i, _)| far(*i) < reach).map(|(_, q)| *q));
    least - blend * 0.5
}

fn gradient(parts: &[Part], p: Vec3) -> Vec3 {
    const E: f32 = 0.014;
    const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
    let d = fields(parts, &Points::<8>::new(|i| p + AXES[i / 2 % 3] * if i % 2 == 0 { E } else { -E }));
    vec3(d[0] - d[1], d[2] - d[3], d[4] - d[5]).normalize_or(Vec3::Z)
}

fn surface(parts: &[Part], cell: f32) -> Mesh {
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for part in parts {
        let (a, b) = part.shape.bounds();
        lo = lo.min(a);
        hi = hi.max(b);
    }
    lo -= Vec3::splat(cell * 2.5);
    hi += Vec3::splat(cell * 2.5);
    let n = ((hi - lo) / cell).ceil();
    let (nx, ny, nz) = (n.x as usize + 1, n.y as usize + 1, n.z as usize + 1);
    let at = |x: usize, y: usize, z: usize| lo + vec3(x as f32, y as f32, z as f32) * cell;
    let id = |x: usize, y: usize, z: usize| x + nx * (y + ny * z);

    let mut dist = vec![0.0f32; nx * ny * nz];
    let half = vec3((ROW - 1) as f32, (BLOCK - 1) as f32, (BLOCK - 1) as f32) * 0.5 * cell;
    let reach = half.length() * STEEP;
    let mut near = Vec::with_capacity(parts.len());
    for z in (0..nz).step_by(BLOCK) {
        for y in (0..ny).step_by(BLOCK) {
            for x in (0..nx).step_by(ROW) {
                let middle = at(x, y, z) + half;
                let d = close(parts, |i| parts[i].shape.distance(middle), reach, &mut near);
                for z in z..(z + BLOCK).min(nz) {
                    for y in y..(y + BLOCK).min(ny) {
                        let row = if d > reach + cell * 2.0 {
                            [d; ROW]
                        } else {
                            fields(&near, &Points::<ROW>::new(|i| at(x + i, y, z)))
                        };
                        let from = id(x, y, z);
                        let n = ROW.min(nx - x);
                        dist[from..from + n].copy_from_slice(&row[..n]);
                    }
                }
            }
        }
    }

    const CORNERS: [(usize, usize, usize); 8] =
        [(0, 0, 0), (1, 0, 0), (0, 1, 0), (1, 1, 0), (0, 0, 1), (1, 0, 1), (0, 1, 1), (1, 1, 1)];
    const EDGES: [(usize, usize); 12] =
        [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)];

    let mut mesh = Mesh::default();
    let mut index = vec![u32::MAX; nx * ny * nz];
    for z in 0..nz - 1 {
        for y in 0..ny - 1 {
            for x in 0..nx - 1 {
                let d = CORNERS.map(|(a, b, c)| dist[id(x + a, y + b, z + c)]);
                let inside = d.iter().filter(|v| **v < 0.0).count();
                if inside == 0 || inside == 8 {
                    continue;
                }
                let mut sum = Vec3::ZERO;
                let mut hits = 0.0;
                for (a, b) in EDGES {
                    if (d[a] < 0.0) != (d[b] < 0.0) {
                        let (pa, pb) = (CORNERS[a], CORNERS[b]);
                        let pa = at(x + pa.0, y + pa.1, z + pa.2);
                        let pb = at(x + pb.0, y + pb.1, z + pb.2);
                        sum += pa.lerp(pb, d[a] / (d[a] - d[b]));
                        hits += 1.0;
                    }
                }
                index[id(x, y, z)] = mesh.vertices.len() as u32;
                mesh.vertices.push(Vertex {
                    pos: sum / hits,
                    normal: Vec3::Z,
                    colour: Vec3::ONE,
                    ao: 1.0,
                    tone: Tone::default(),
                    bones: [0; 3],
                    weights: [1.0, 0.0, 0.0],
                });
            }
        }
    }

    let mut quad = |a: u32, b: u32, c: u32, d: u32, flip: bool| {
        if [a, b, c, d].contains(&u32::MAX) {
            return;
        }
        if flip {
            mesh.triangles.extend([[a, c, b], [a, d, c]]);
        } else {
            mesh.triangles.extend([[a, b, c], [a, c, d]]);
        }
    };
    for z in 1..nz - 1 {
        for y in 1..ny - 1 {
            for x in 1..nx - 1 {
                let here = dist[id(x, y, z)] < 0.0;
                if here != (dist[id(x + 1, y, z)] < 0.0) {
                    quad(
                        index[id(x, y - 1, z - 1)],
                        index[id(x, y, z - 1)],
                        index[id(x, y, z)],
                        index[id(x, y - 1, z)],
                        !here,
                    );
                }
                if here != (dist[id(x, y + 1, z)] < 0.0) {
                    quad(
                        index[id(x - 1, y, z - 1)],
                        index[id(x - 1, y, z)],
                        index[id(x, y, z)],
                        index[id(x, y, z - 1)],
                        !here,
                    );
                }
                if here != (dist[id(x, y, z + 1)] < 0.0) {
                    quad(
                        index[id(x - 1, y - 1, z)],
                        index[id(x, y - 1, z)],
                        index[id(x, y, z)],
                        index[id(x - 1, y, z)],
                        !here,
                    );
                }
            }
        }
    }
    mesh
}

fn finish_vertex(
    parts: &[Part],
    far: impl Fn(usize) -> f32,
    near: &[Part],
    painter: &Painter,
    palette: &[Vec3],
    v: &mut Vertex,
) {
    let n = v.normal;
    let mut nearest = 0;
    let mut pull = [0.0f32; BONES];
    for (i, part) in parts.iter().enumerate() {
        let d = far(i);
        if d < far(nearest) {
            nearest = i;
        }
        if d < 0.4 {
            pull[part.bone] += (-d.max(-0.02) / 0.022).exp();
        }
    }
    let best = far(nearest);
    let mut shares = [0.0; MOST_TONES];
    let shares = &mut shares[..palette.len()];
    let mut total = 0.0;
    for (i, part) in parts.iter().enumerate() {
        let d = far(i) - best;
        if d < 0.05 {
            let w = (-d / 0.010).exp();
            match part.paint {
                Paint::Fixed(c) => {
                    let own = palette[COAT_TONES..].iter().position(|p| *p == c).unwrap_or(0);
                    shares[COAT_TONES + own] += w;
                }
                _ => {
                    for (s, m) in shares.iter_mut().zip(painter.mix(part, v.pos, n).0) {
                        *s += m * w;
                    }
                }
            }
            total += w;
        }
    }
    shares.iter_mut().for_each(|s| *s /= total);
    v.tone = Tone::of(shares);
    v.colour = palette[usize::from(v.tone.main)];

    let rigid = matches!(parts[nearest].bone, HEAD | EAR_L | EAR_R)
        && matches!(parts[nearest].paint, Paint::Fixed(_));
    if rigid {
        v.bones = [parts[nearest].bone as u8; 3];
        v.weights = [1.0, 0.0, 0.0];
    } else {
        let order: [usize; 3] = greatest(&pull);
        let sum: f32 = order.iter().map(|b| pull[*b]).sum();
        for i in 0..3 {
            v.bones[i] = order[i] as u8;
            v.weights[i] = pull[order[i]] / sum;
        }
    }

    const STEP: f32 = 0.028;
    let out = fields(near, &Points::<8>::new(|i| v.pos + n * STEP * (i + 1) as f32));
    let mut occlusion = 0.0;
    let mut weight = 1.0;
    for (i, d) in out.iter().take(5).enumerate() {
        occlusion += (STEP * (i + 1) as f32 - d).max(0.0) * weight;
        weight *= 0.72;
    }
    v.ao = (1.0 - occlusion * 3.2).clamp(0.25, 1.0);
}

struct Painter {
    pattern: Pattern,
    centre: Vec3,
    head: Vec3,
    head_r: Vec3,
    neck_z: f32,
    eyes: [Vec3; 2],
    tail_root: Vec3,
    tail_tip: Vec3,
    biped: bool,
}

fn step(edge: f32, soft: f32, x: f32) -> f32 {
    let t = ((x - edge) / soft * 0.5 + 0.5).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Painter {
    fn new(b: &Blueprint, coat: Coat) -> Painter {
        Painter {
            pattern: coat.pattern,
            centre: b.centre,
            head: b.head_centre,
            head_r: b.head_radius,
            neck_z: b.joints[HEAD].z,
            eyes: [1.0, -1.0].map(|s| on_head(b, b.face.eye_az * s, b.face.eye_el).0),
            tail_root: b.joints[TAIL],
            tail_tip: b
                .parts
                .iter()
                .filter(|p| p.bone == TAIL + TAIL_LINKS - 1 || p.bone == TAIL)
                .map(|p| p.shape.bounds())
                .fold(b.joints[TAIL], |a, (lo, _)| if lo.x < a.x { lo } else { a }),
            biped: b.biped,
        }
    }

    fn mix(&self, part: &Part, p: Vec3, n: Vec3) -> Mix {
        match part.paint {
            Paint::Light => Mix::pure(LIGHT),
            Paint::Dark => Mix::pure(DARK),
            Paint::Accent => Mix::pure(ACCENT),
            _ => self.fur_at(part.bone, p, n),
        }
    }

    fn head_point(&self, dark: Vec3) -> Vec3 {
        if self.biped && self.pattern == Pattern::Points { rgb(0x2F7A5B) } else { dark }
    }

    fn fur_at(&self, bone: usize, p: Vec3, n: Vec3) -> Mix {
        let fur = Mix::pure(FUR);
        let head = matches!(bone, HEAD);
        let ear = matches!(bone, EAR_L | EAR_R);
        let tail = (TAIL..TAIL + TAIL_LINKS).contains(&bone);
        let leg = (LEGS..WING_L).contains(&bone);
        let torso = matches!(bone, HIPS | CHEST);
        let local = (p - self.head) / self.head_r;
        let along_tail = ((self.tail_root - p).length()
            / (self.tail_root - self.tail_tip).length().max(0.05))
        .clamp(0.0, 1.2);
        let belly = if torso { step(0.58, 0.2, n.x) * step(0.0, 0.05, self.neck_z - p.z) } else { 0.0 };
        let sock = if leg { 1.0 - step(0.075, 0.03, p.z) } else { 0.0 };

        match self.pattern {
            Pattern::Plain => fur,
            Pattern::Countershade => fur.lerp(LIGHT, belly),
            Pattern::Tabby => {
                let stripe = if head {
                    step(0.15, 0.8, (p.y * 40.0).cos())
                        * step(0.62, 0.12, local.z)
                        * step(0.0, 0.035, 0.20 - p.y.abs())
                        * step(-0.1, 0.2, local.x)
                } else if tail {
                    step(0.62, 0.1, along_tail)
                } else {
                    0.0
                };
                fur.lerp(DARK, stripe)
            }
            Pattern::Patches => {
                let round = |c: Vec3, r: f32| 1.0 - step(r, 0.03, c.distance(p));
                let brow = self.head + self.head_r * vec3(0.35, 0.62, 0.72);
                let saddle = self.centre + vec3(-0.12, -0.10, 0.17);
                let a = if head || (ear && p.y > 0.0) { round(brow, 0.24) } else { 0.0 };
                let b = if torso { round(saddle, 0.17) } else { 0.0 };
                fur.lerp(ACCENT, a).lerp(DARK, b.max(if tail { 1.0 } else { 0.0 }))
            }
            Pattern::Tuxedo => {
                let bib = if torso {
                    step(0.35, 0.15, n.x) * step(0.0, 0.04, self.neck_z + 0.04 - p.z)
                } else {
                    0.0
                };
                let blaze = if head {
                    step(0.0, 0.05, 0.13 + 0.34 * (-local.z + 0.15).max(0.0) - local.y.abs())
                        * step(0.0, 0.2, local.x)
                } else {
                    0.0
                };
                fur.lerp(LIGHT, belly.max(bib).max(sock).max(blaze))
            }
            Pattern::Points => {
                let mask = if self.biped {
                    if head { 1.0 } else { 0.0 }
                } else if head {
                    1.0 - step(0.52, 0.16, ((local - vec3(0.95, 0.0, -0.18)) * vec3(0.6, 1.0, 1.0)).length())
                } else if ear {
                    1.0
                } else if tail {
                    step(0.15, 0.15, along_tail)
                } else if leg {
                    1.0 - step(0.10, 0.03, p.z)
                } else {
                    0.0
                };
                fur.lerp(LIGHT, belly).lerp(HEAD_POINT, mask)
            }
            Pattern::Socks => fur.lerp(LIGHT, belly),
            Pattern::Panda => {
                let patch = if head {
                    let d = self.eyes[0].distance(p).min(self.eyes[1].distance(p));
                    1.0 - step(0.108, 0.03, d)
                } else if torso {
                    step(0.03, 0.03, p.x - self.centre.x) * step(-0.16, 0.03, self.centre.x - p.x + 0.02)
                } else {
                    0.0
                };
                fur.lerp(DARK, patch.max(if leg { 1.0 } else { 0.0 }))
            }
            Pattern::Spots => {
                let dots = [(-0.08, 0.11, 0.050), (-0.13, -0.09, 0.060), (-0.23, 0.05, 0.050)]
                    .map(|(x, y, r)| (p - self.centre - vec3(x, y, 0.0)).truncate().length() - r)
                    .into_iter()
                    .fold(f32::MAX, f32::min);
                let top = if torso && n.z > 0.0 { 1.0 - step(0.0, 0.025, dots) } else { 0.0 };
                fur.lerp(LIGHT, belly).lerp(DARK, top)
            }
            Pattern::Mask if self.biped => {
                let face = if head {
                    let d = self.eyes[0].distance(p).min(self.eyes[1].distance(p));
                    (1.0 - step(0.150, 0.03, d)).max(step(0.25, 0.1, -local.z) * step(0.1, 0.1, local.x))
                } else {
                    0.0
                };
                let front = if torso { step(0.28, 0.08, n.x) } else { 0.0 };
                fur.lerp(LIGHT, face.max(front))
            }
            Pattern::Mask => {
                let brow = if head {
                    let d = self
                        .eyes
                        .iter()
                        .map(|e| (*e + vec3(-0.015, -0.020 * e.y.signum(), 0.105)).distance(p))
                        .fold(f32::MAX, f32::min);
                    1.0 - step(0.034, 0.025, d)
                } else {
                    0.0
                };
                let cheek = if head { step(0.16, 0.12, -local.z) * step(-0.1, 0.2, local.x) } else { 0.0 };
                fur.lerp(LIGHT, belly.max(sock).max(brow).max(cheek))
            }
        }
    }
}

pub fn on_head(b: &Blueprint, az: f32, el: f32) -> (Vec3, Vec3) {
    let parts: Vec<Part> = b.parts.iter().filter(|p| p.bone == HEAD).copied().collect();
    let (az, el) = (az.to_radians(), el.to_radians());
    let dir = vec3(el.cos() * az.cos(), el.cos() * az.sin(), el.sin());
    let mut t = 0.9;
    for _ in 0..60 {
        let d = field(&parts, b.head_centre + dir * t);
        if d < 0.0008 {
            break;
        }
        t -= d * 0.8;
    }
    let p = b.head_centre + dir * t;
    (p, gradient(&parts, p))
}

const AROUND: usize = 24;

fn lathe(rings: usize, colour: Vec3, place: impl Fn(usize, f32) -> Vec3) -> Mesh {
    let mut mesh = Mesh::default();
    for v in 0..rings {
        for u in 0..AROUND {
            let at = place(v, std::f32::consts::TAU * u as f32 / AROUND as f32);
            mesh.vertices.push(head_vertex(at, Vec3::Z, colour));
        }
    }
    for v in 0..rings - 1 {
        for u in 0..AROUND {
            let a = (v * AROUND + u) as u32;
            let b = (v * AROUND + (u + 1) % AROUND) as u32;
            let (c, d) = (a + AROUND as u32, b + AROUND as u32);
            mesh.triangles.extend([[a, c, b], [b, c, d]]);
        }
    }
    mesh
}

fn blob(centre: Vec3, axes: [Vec3; 3], colour: Vec3) -> Mesh {
    const RINGS: usize = 11;
    lathe(RINGS, colour, |v, phi| {
        let (s, c) = (std::f32::consts::PI * v as f32 / (RINGS - 1) as f32).sin_cos();
        centre + axes[0] * c + axes[1] * (s * phi.cos()) + axes[2] * (s * phi.sin())
    })
}

struct Skin<'a> {
    parts: &'a [Part],
    at: Vec3,
    out: Vec3,
}

impl Skin<'_> {
    fn touch(&self, offset: Vec3) -> Vec3 {
        let mut p = self.at + offset + self.out * 0.08;
        for _ in 0..24 {
            let d = field(self.parts, p);
            if d < 0.0004 || (p - self.at).dot(self.out) < -0.12 {
                break;
            }
            p -= self.out * d * 0.85;
        }
        p
    }

    fn sticker(&self, middle: Vec3, [wide, tall]: [Vec3; 2], lift: f32, colour: Vec3) -> Mesh {
        const RINGS: usize = 11;
        const SUNK: f32 = -0.012;
        lathe(RINGS, colour, |v, phi| {
            let (s, c) = (std::f32::consts::PI * v as f32 / (RINGS - 1) as f32).sin_cos();
            let on = self.touch(middle + wide * (s * phi.cos()) + tall * (s * phi.sin()));
            on + self.out * if c < -0.01 { SUNK } else { lift * (0.6 + 0.4 * c) }
        })
    }
}

fn head_vertex(pos: Vec3, normal: Vec3, colour: Vec3) -> Vertex {
    Vertex {
        pos,
        normal,
        colour,
        ao: 1.0,
        tone: Tone::default(),
        bones: [HEAD as u8; 3],
        weights: [1.0, 0.0, 0.0],
    }
}

fn tube(points: &[Vec3], radius: f32, colour: Vec3) -> Mesh {
    const CAP: usize = 4;
    let last = points.len() - 1;
    let whole = (points[last] - points[0]).normalize_or(Vec3::X);
    let across = if whole.x.abs() > 0.8 { Vec3::Z } else { Vec3::X };
    lathe(points.len() + CAP * 2, colour, |v, phi| {
        let from_end = (v.max(CAP) - CAP).min(last);
        let i = last - from_end;
        let along = (points[(i + 1).min(last)] - points[i.saturating_sub(1)]).normalize_or(whole);
        let bend = std::f32::consts::FRAC_PI_2 / CAP as f32;
        let tilt =
            if v < CAP { (CAP - v) as f32 * bend } else { -(v.saturating_sub(CAP + last) as f32) * bend };
        let side = across.cross(along).normalize_or(Vec3::Y);
        let up = along.cross(side);
        points[i] + along * radius * tilt.sin() + (side * phi.cos() + up * phi.sin()) * radius * tilt.cos()
    })
}

fn join(a: &mut Mesh, b: Mesh) {
    let base = a.vertices.len() as u32;
    a.vertices.extend(b.vertices);
    a.triangles.extend(b.triangles.into_iter().map(|t| t.map(|i| i + base)));
}

fn face_layers(b: &Blueprint, coat: &Coat) -> Vec<Layer> {
    let f = b.face;
    let ink = rgb(0x2B1D22);
    let mut layers = Vec::new();
    let light_fur = {
        let c = rgb(if coat.pattern == Pattern::Panda { coat.dark } else { coat.fur });
        c.x * 0.3 + c.y * 0.6 + c.z * 0.1 > 0.36
    };
    let lid = if light_fur { ink } else { rgb(0xF6ECE6) };

    let head: Vec<Part> = b.parts.iter().filter(|p| p.bone == HEAD).copied().collect();
    for side in [1.0f32, -1.0] {
        let (p, n) = on_head(b, f.eye_az * side, f.eye_el);
        let t = Vec3::Z.cross(n).normalize();
        let u = n.cross(t);
        let skin = Skin { parts: &head, at: p, out: n };
        let (wide, tall) = (f.eye_size.x, f.eye_size.y);
        let dark_eye = rgb(coat.eye).element_sum() < 0.9;
        let disc = |dt: f32, du: f32, wt: f32, wu: f32, lift: f32, colour: Vec3| {
            skin.sticker(t * wide * dt + u * tall * du, [t * wide * wt, u * tall * wu], lift, colour)
        };
        let mut eye = disc(0.0, 0.0, 1.0, 1.0, 0.007, rgb(coat.eye));
        if !dark_eye {
            join(&mut eye, disc(0.0, 0.0, 0.62, 0.74, 0.011, rgb(0x241A20)));
        }
        join(&mut eye, disc(-0.24, 0.36, 0.42, 0.36, 0.016, Vec3::ONE));
        join(&mut eye, disc(0.30, -0.44, 0.20, 0.17, 0.016, Vec3::ONE));
        if f.blush {
            let (p, n) = on_head(b, (f.eye_az + 14.0) * side, f.eye_el.min(4.0) - 15.0);
            let t = Vec3::Z.cross(n).normalize();
            let cheek = Skin { parts: &head, at: p, out: n };
            layers.push(Layer {
                kind: LayerKind::EyeHappy,
                centre: p,
                up: Vec3::Z,
                out: n,
                mesh: cheek.sticker(Vec3::ZERO, [t * 0.056, n.cross(t) * 0.034], 0.005, rgb(0xFF9AA2)),
            });
        }
        layers.push(Layer { kind: LayerKind::Eye, centre: p, up: u, out: n, mesh: eye });
        for (kind, sign) in [(LayerKind::EyeHappy, 1.0), (LayerKind::EyeAsleep, -1.0)] {
            let points: Vec<Vec3> = (0..=12)
                .map(|i| {
                    let x = i as f32 / 6.0 - 1.0;
                    let lift = (0.5 - x * x) * sign;
                    skin.touch(t * x * wide * 0.95 + u * lift * tall * 0.6) + n * 0.004
                })
                .collect();
            layers.push(Layer { kind, centre: p, up: u, out: n, mesh: tube(&points, 0.019, lid) });
        }
    }

    if f.nose_size.x > 0.0 {
        let (p, n) = on_head(b, 0.0, f.nose_el);
        let u = n.cross(Vec3::Y).normalize();
        let pink = matches!(f.mouth, Mouth::Whisker) && f.nose_size.y < 0.028;
        layers.push(fixed(blob(
            p,
            [n * f.nose_size.x, Vec3::Y * f.nose_size.y * 1.4, u * f.nose_size.z * 1.4],
            if pink { rgb(0xE8838D) } else { rgb(0x33242A) },
        )));
    }

    let trace = |points: &[(f32, f32)]| -> Vec<Vec3> {
        points
            .iter()
            .map(|(az, el)| {
                let (p, n) = on_head(b, *az, *el);
                p + n * 0.002
            })
            .collect()
    };
    let lip = if light_fur || coat.light > 0xC00000 { rgb(0x5A3A3E) } else { rgb(0xF6ECE6) };
    match f.mouth {
        Mouth::Whisker => {
            for side in [1.0f32, -1.0] {
                let arc: Vec<(f32, f32)> = (0..=6)
                    .map(|i| {
                        let x = i as f32 / 6.0;
                        (side * x * 8.5, f.mouth_el - 2.8 * (x * std::f32::consts::PI).sin())
                    })
                    .collect();
                layers.push(fixed(tube(&trace(&arc), 0.014, lip)));
            }
        }
        Mouth::Smile => {
            let arc: Vec<(f32, f32)> = (0..=12)
                .map(|i| {
                    let x = i as f32 / 6.0 - 1.0;
                    (x * 21.0, f.mouth_el - 5.5 * (1.0 - x * x))
                })
                .collect();
            layers.push(fixed(tube(&trace(&arc), 0.016, lip)));
        }
        Mouth::Beak => {}
    }
    let (p, n) = on_head(b, 0.0, f.mouth_el - 3.5);
    if f.mouth != Mouth::Beak {
        let u = Vec3::Y.cross(n) * -1.0;
        let mut open = blob(p, [n * 0.012, Vec3::Y * 0.036, u * 0.040], rgb(0x6E2B35));
        join(
            &mut open,
            blob(p + n * 0.006 - u * 0.016, [n * 0.010, Vec3::Y * 0.024, u * 0.018], rgb(0xF28C98)),
        );
        layers.push(Layer { kind: LayerKind::MouthOpen, centre: p, up: u, out: n, mesh: open });
        let (dir, long, wide) = if f.mouth == Mouth::Smile {
            (vec3(1.0, 0.0, 0.10).normalize(), 0.62, 0.030)
        } else {
            (vec3(0.45, 0.0, -1.0).normalize(), 0.085, 0.032)
        };
        let mut tongue = tube(&[p, p + dir * long], wide, rgb(0xF28C98));
        if f.mouth == Mouth::Smile {
            join(
                &mut tongue,
                blob(p + dir * long, [dir * 0.055, Vec3::Y * 0.055, Vec3::Z * 0.050], rgb(0xF28C98)),
            );
        }
        layers.push(Layer { kind: LayerKind::Tongue, centre: p, up: dir, out: n, mesh: tongue });
    }
    layers
}

fn prop_layers(species: Species, b: &Blueprint) -> Vec<Layer> {
    let prop =
        |centre: Vec3, out: Vec3, mesh: Mesh| Layer { kind: LayerKind::Prop, centre, up: Vec3::Z, out, mesh };
    match species {
        Species::Panda => {
            let (p, n) = on_head(b, 0.0, b.face.mouth_el - 6.0);
            let c = p + n * 0.05;
            let mut cane = tube(
                &[c - Vec3::Y * 0.17, c - Vec3::Y * 0.03, c + Vec3::Y * 0.11, c + Vec3::Y * 0.22],
                0.026,
                rgb(0x7DB957),
            );
            for s in [0.06f32, 0.12] {
                join(
                    &mut cane,
                    blob(
                        c + vec3(0.0, 0.15 + s, 0.05),
                        [Vec3::X * 0.012, vec3(0.0, 0.050, 0.030), vec3(0.0, -0.012, 0.020)],
                        rgb(0x4F9A4B),
                    ),
                );
            }
            vec![prop(c, n, cane)]
        }
        Species::Capybara => {
            let c = b.head_centre + vec3(-0.03, 0.0, b.head_radius.z + 0.075);
            let mut yuzu = blob(c, [Vec3::X * 0.092, Vec3::Y * 0.092, Vec3::Z * 0.082], rgb(0xF9A63A));
            join(
                &mut yuzu,
                blob(
                    c + vec3(0.02, -0.02, 0.092),
                    [vec3(0.040, -0.030, 0.012), vec3(0.012, 0.018, 0.0), Vec3::Z * 0.010],
                    rgb(0x5DA84E),
                ),
            );
            vec![prop(c, Vec3::Z, yuzu)]
        }
        _ => Vec::new(),
    }
}

fn fixed(mesh: Mesh) -> Layer {
    Layer { kind: LayerKind::Fixed, centre: Vec3::ZERO, up: Vec3::Z, out: Vec3::X, mesh }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meshes_are_closed() {
        for s in Species::ALL {
            let m = Model::build_at(s, 0, Accessory::None, 0.03);
            let mut edges = std::collections::HashMap::new();
            for t in &m.body.triangles {
                for i in 0..3 {
                    let (a, b) = (t[i], t[(i + 1) % 3]);
                    *edges.entry((a.min(b), a.max(b))).or_insert(0i32) += if a < b { 1 } else { -1 };
                }
            }
            assert!(edges.values().all(|n| *n == 0), "{} leaks", s.id());
        }
    }

    #[test]
    fn leaving_out_far_parts_changes_nothing() {
        for s in Species::ALL {
            let parts = s.blueprint().parts;
            let mut near = Vec::new();
            for i in 0..400 {
                let at = |k: usize| (i * k % 101) as f32 / 101.0;
                let p = vec3(at(37) * 1.4 - 0.7, at(53) - 0.5, at(71) * 1.2);
                let off = vec3(at(17), at(29), at(43)) * 0.05;
                close(&parts, |i| parts[i].shape.distance(p), 0.05 * 3.0f32.sqrt() * STEEP, &mut near);
                let (some, all) = (field(&near, p + off), field(&parts, p + off));
                assert!((some - all).abs() < 1e-5, "{} at {p}: {some} is not {all}", s.id());
            }
        }
    }

    #[test]
    fn triangles_face_outwards() {
        let m = Model::build_at(Species::Cat, 0, Accessory::None, 0.03);
        let agree = m
            .body
            .triangles
            .iter()
            .filter(|t| {
                let [a, b, c] = t.map(|i| m.body.vertices[i as usize]);
                (b.pos - a.pos).cross(c.pos - a.pos).dot(a.normal) > 0.0
            })
            .count();
        assert!(agree * 100 > m.body.triangles.len() * 98);
    }

    #[test]
    fn skin_weights_sum_to_one() {
        let m = Model::build_at(Species::Fox, 0, Accessory::Scarf, 0.03);
        for v in &m.body.vertices {
            assert!((v.weights.iter().sum::<f32>() - 1.0).abs() < 1e-3);
        }
    }

    #[test]
    fn stl_length_matches_its_triangle_count() {
        let data = Model::build_at(Species::Duck, 0, Accessory::None, 0.04).stl(60.0);
        let n = u32::from_le_bytes(data[80..84].try_into().unwrap()) as usize;
        assert_eq!(data.len(), 84 + n * 50);
    }
}
