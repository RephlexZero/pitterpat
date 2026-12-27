use crate::anatomy::mirror;
use crate::animals::Species;
use crate::den::Den;
use crate::raster::Glyph;
use crate::rig::Eyes;
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mood {
    #[default]
    Idle,
    Nap,
    Play,
    Happy,
    Wake,
    Hide,
    Emerge,
    Trick(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Greet,
    Play,
    Happy,
    Yawn,
    Call,
}

#[derive(Clone, Copy, Debug)]
pub struct Move {
    pub mood: Mood,
    pub label: &'static str,
    pub seconds: f32,
    pub sound: Option<Sound>,
    pub view: f32,
}

impl Move {
    pub const fn new(mood: Mood, label: &'static str, seconds: f32) -> Move {
        Move { mood, label, seconds, sound: None, view: FACING }
    }

    pub const fn heard(mut self, sound: Sound) -> Move {
        self.sound = Some(sound);
        self
    }

    pub const fn seen(mut self, view: f32) -> Move {
        self.view = view;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grip {
    Scruff,
    Belly,
    Cling,
    Flap,
    Ball,
}

#[derive(Clone, Copy, Debug)]
pub struct Habits {
    pub name: &'static str,
    pub ground: &'static str,
    pub grip: Grip,
    pub den: Den,
    pub moves: &'static [Move],
    pub perform: fn(Mood, Cue, &mut Act),
}

impl Habits {
    pub fn known(&self, mood: Mood) -> Option<&'static Move> {
        self.moves.iter().find(|m| m.mood == mood)
    }

    pub fn tricks(&self) -> impl Iterator<Item = &'static Move> {
        self.moves.iter().filter(|m| matches!(m.mood, Mood::Trick(_)))
    }
}

pub const FACING: f32 = 0.62;
pub const HIDING: f32 = 2.2;
pub const EMERGING: f32 = 2.0;

pub fn seconds(species: Species, mood: Mood) -> f32 {
    match mood {
        Mood::Idle | Mood::Nap => f32::INFINITY,
        Mood::Wake => 1.1,
        Mood::Hide => HIDING,
        Mood::Emerge => EMERGING,
        _ => species.habits().known(mood).map_or(0.0, |m| m.seconds),
    }
}

macro_rules! posture {
    ([$($one:ident = $rest:expr),* $(,)?], [$($two:ident),* $(,)?]) => {
        #[derive(Clone, Copy, Debug)]
        pub struct Posture {
            $(pub $one: f32,)*
            $(pub $two: [f32; 2],)*
            pub feet: [Vec3; 4],
        }

        impl Posture {
            pub const STAND: Posture = Posture {
                $($one: $rest,)*
                $($two: [0.0; 2],)*
                feet: [Vec3::ZERO; 4],
            };

            pub fn channels(&self) -> [f32; CHANNELS] {
                let singles = [$(self.$one),*];
                let pairs = [$(self.$two),*];
                let mut all = [0.0; CHANNELS];
                let feet = self.feet.iter().flat_map(|f| f.to_array());
                let values = singles.into_iter().chain(pairs.into_iter().flatten()).chain(feet);
                all.iter_mut().zip(values).for_each(|(a, v)| *a = v);
                all
            }

            pub fn from_channels(c: &[f32; CHANNELS]) -> Posture {
                let mut next = c.iter().copied();
                let mut take = || next.next().unwrap_or(0.0);
                Posture {
                    $($one: take(),)*
                    $($two: [take(), take()],)*
                    feet: [(); 4].map(|_| vec3(take(), take(), take())),
                }
            }
        }

        pub const CHANNELS: usize = [$(stringify!($one)),*].len() + [$(stringify!($two)),*].len() * 2 + 12;
    };
}

posture!(
    [
        pitch = 0.0,
        roll = 0.0,
        yaw = 0.0,
        head_pitch = 0.0,
        head_yaw = 0.0,
        head_roll = 0.0,
        lift = 0.0,
        settle = 0.0,
        tuck = 0.0,
        sink = 0.0,
        den = 0.0,
        stretch = 1.0,
        bend_pitch = 0.0,
        bend_yaw = 0.0,
        twist = 0.0,
        neck = 0.0,
        reach = 0.0,
        look = 1.0,
        tail_drop = 0.0,
        tail_pitch = 0.0,
        tail_yaw = 0.0,
        tail_curl = 0.0,
        tail_sway = 0.0,
        mouth = 0.0,
        tongue = 0.0,
        throat = 0.0,
        prop = 0.0,
    ],
    [ear_pitch, ear_spread, wings, spread, flat]
);

impl Posture {
    fn mirrored(self) -> Posture {
        let swap = |[a, b]: [f32; 2]| [b, a];
        let over = |[a, b]: [f32; 2]| [-b, -a];
        let [a, b, c, d] = self.feet.map(|f| mirror(f, -1.0));
        Posture {
            roll: -self.roll,
            yaw: -self.yaw,
            head_yaw: -self.head_yaw,
            head_roll: -self.head_roll,
            bend_yaw: -self.bend_yaw,
            twist: -self.twist,
            tail_yaw: -self.tail_yaw,
            tail_sway: -self.tail_sway,
            ear_pitch: swap(self.ear_pitch),
            ear_spread: over(self.ear_spread),
            wings: swap(self.wings),
            spread: swap(self.spread),
            feet: [b, a, d, c],
            ..self
        }
    }
}

pub const TURNS: std::ops::Range<usize> = 0..5;
pub const YAW: usize = 2;

#[derive(Clone, Copy, Debug)]
pub struct Act {
    pub posture: Posture,
    pub eyes: Eyes,
    pub drift: f32,
    pub snap: f32,
    pub scatter: Option<Glyph>,
}

impl Act {
    pub const STAND: Act =
        Act { posture: Posture::STAND, eyes: Eyes::Open, drift: 0.0, snap: 1.0, scatter: None };
}

#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub t: f32,
    pub aim: Vec3,
    pub variant: u32,
    pub tall: f32,
    pub turn: f32,
    pub left: bool,
}

pub fn perform(species: Species, mood: Mood, cue: Cue) -> Act {
    let mut act = Act::STAND;
    let side = if cue.left { -1.0 } else { 1.0 };
    let cue = Cue { aim: mirror(cue.aim, side), ..cue };
    match mood {
        Mood::Wake => wake(species.is_bird(), cue.t, &mut act),
        _ => (species.habits().perform)(mood, cue, &mut act),
    }
    if cue.left {
        act.posture = act.posture.mirrored();
    }
    act.posture.yaw += cue.turn * ramp(cue.t, 0.0, 0.32);
    if mood == Mood::Nap {
        act.eyes = Eyes::Asleep;
        act.posture.look = 0.0;
        act.posture.stretch *= 1.0 + 0.035 * (cue.t * 1.7).sin();
    }
    act
}

pub(crate) fn wave(t: f32, hz: f32) -> f32 {
    (t * hz * TAU).sin()
}

pub(crate) fn bump(t: f32, from: f32, to: f32) -> f32 {
    if t <= from || t >= to { 0.0 } else { ((t - from) / (to - from) * PI).sin() }
}

pub(crate) fn ramp(t: f32, from: f32, to: f32) -> f32 {
    let x = ((t - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub(crate) fn hold(t: f32, [from, on, off, to]: [f32; 4]) -> f32 {
    ramp(t, from, on) * (1.0 - ramp(t, off, to))
}

pub(crate) fn flick(t: f32, every: f32, shift: f32) -> f32 {
    let p = (t + shift).rem_euclid(every);
    if p < 0.28 { (p / 0.28 * TAU).sin() } else { 0.0 }
}

pub(crate) fn sometimes(t: f32, hz: f32, above: f32) -> f32 {
    ramp(wave(t, hz), above - 0.12, above + 0.12)
}

pub(crate) fn flap(p: &mut Posture, open: f32, beat: f32) {
    p.spread = [open; 2];
    p.wings = [beat; 2];
}

pub(crate) fn sit() -> Posture {
    Posture {
        settle: 1.0,
        pitch: -0.66,
        bend_pitch: 0.16,
        neck: 0.1,
        flat: [0.0, 1.0],
        feet: [
            vec3(-0.02, -0.02, 0.0),
            vec3(-0.02, 0.02, 0.0),
            vec3(0.13, 0.035, 0.0),
            vec3(0.13, -0.035, 0.0),
        ],
        ..Posture::STAND
    }
}

pub(crate) fn loaf() -> Posture {
    Posture {
        settle: 1.0,
        flat: [1.0, 1.0],
        feet: [vec3(0.0, -0.035, 0.0), vec3(0.0, 0.035, 0.0), vec3(0.08, 0.02, 0.0), vec3(0.08, -0.02, 0.0)],
        ..Posture::STAND
    }
}

pub(crate) fn curl() -> Posture {
    Posture {
        bend_yaw: -1.25,
        bend_pitch: 0.12,
        head_yaw: 0.30,
        head_pitch: 0.18,
        head_roll: -0.26,
        ear_pitch: [-0.25; 2],
        tail_drop: 1.0,
        tail_yaw: 0.85,
        tail_sway: 0.46,
        look: 0.0,
        ..loaf()
    }
}

pub(crate) fn on_back() -> Posture {
    Posture {
        settle: 1.0,
        tuck: 1.0,
        roll: PI,
        head_pitch: 0.55,
        look: 0.0,
        bend_pitch: 0.25,
        tail_drop: 1.0,
        feet: [
            vec3(-0.02, -0.01, 0.10),
            vec3(-0.02, 0.01, 0.10),
            vec3(0.02, 0.05, 0.08),
            vec3(0.02, -0.05, 0.08),
        ],
        ..Posture::STAND
    }
}

pub(crate) fn on_side() -> Posture {
    Posture {
        settle: 1.0,
        tuck: 1.0,
        roll: -1.35,
        head_roll: 0.25,
        head_pitch: 0.05,
        look: 0.1,
        tail_drop: 1.0,
        feet: [vec3(0.10, 0.0, 0.05), vec3(0.06, 0.0, 0.05), vec3(-0.10, 0.0, 0.03), vec3(-0.06, 0.0, 0.03)],
        ..Posture::STAND
    }
}

pub(crate) fn withdraw(p: &mut Posture, much: f32) {
    p.reach = -2.35 * much;
    p.throat = ramp(much, 0.45, 0.85);
    p.tuck = much;
    p.settle = much;
    p.look *= 1.0 - much;
    p.feet =
        [vec3(-0.08, -0.07, 0.08), vec3(-0.08, 0.07, 0.08), vec3(0.08, -0.07, 0.08), vec3(0.08, 0.07, 0.08)]
            .map(|f| f * much);
    p.tail_yaw = 2.8 * much;
}

pub(crate) fn paddle(p: &mut Posture, t: f32, hz: f32, far: f32) {
    for (i, f) in p.feet.iter_mut().enumerate() {
        f.x += far * wave(t + i as f32 * 0.21 / hz, hz);
    }
}

pub(crate) fn dig(p: &mut Posture, t: f32, much: f32) {
    let scrape = wave(t, 5.0);
    p.pitch += 0.26 * much;
    p.head_pitch += 0.42 * much;
    p.look *= 1.0 - much;
    p.feet[0] += vec3(0.07 + 0.08 * scrape, 0.0, 0.08 * wave(t + 0.05, 5.0).max(0.0)) * much;
    p.feet[1] += vec3(0.07 - 0.08 * scrape, 0.0, 0.08 * (-wave(t + 0.05, 5.0)).max(0.0)) * much;
    p.bend_yaw += 0.10 * scrape * much;
    p.tail_yaw += 0.35 * wave(t, 4.0) * much;
}

fn vanish(t: f32, tall: f32, from: f32, to: f32) -> f32 {
    (tall + 0.75) * ramp(t, from, to)
}

pub(crate) fn burrow(c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    let busy = hold(t, [0.02, 0.18, 1.0, 1.12]);
    dig(p, t, busy);
    p.den = hold(t, [0.10, 0.95, 1.80, 2.10]);
    let dive = ramp(t, 1.10, 1.45);
    p.lift = 0.30 * bump(t, 1.08, 1.62);
    p.pitch += 1.25 * dive;
    p.head_pitch += 1.0 * dive;
    p.look *= 1.0 - dive;
    p.tuck = ramp(t, 1.08, 1.18);
    p.sink = vanish(t, c.tall, 1.35, 1.80);
    p.feet[2].x -= 0.12 * dive;
    p.feet[3].x -= 0.12 * dive;
    a.scatter = (busy > 0.4 || (1.45..1.6).contains(&t)).then_some(Glyph::Dust);
    a.snap = 3.0;
}

pub(crate) fn plunge(c: Cue, a: &mut Act, hop: f32) {
    let t = c.t;
    let p = &mut a.posture;
    let crouch = hold(t, [0.25, 0.50, 0.58, 0.68]);
    let dive = ramp(t, 0.72, 1.12);
    p.den = hold(t, [0.0, 0.40, 1.65, 2.05]);
    p.lift = hop * bump(t, 0.60, 1.20) - 0.05 * crouch;
    p.pitch = 0.10 * crouch - 0.5 * bump(t, 0.60, 0.88) + 1.2 * dive;
    p.head_pitch = 0.9 * dive;
    p.look = 1.0 - ramp(t, 0.5, 0.7);
    p.tuck = ramp(t, 0.60, 0.70);
    p.sink = vanish(t, c.tall, 0.98, 1.38);
    p.feet[2].x = -0.14 * dive;
    p.feet[3].x = -0.14 * dive;
    a.scatter = (1.02..1.45).contains(&t).then_some(Glyph::Bubble);
    a.snap = 3.2;
}

pub(crate) fn pop_up(c: Cue, a: &mut Act) {
    let t = c.t;
    let p = &mut a.posture;
    let out = ramp(t, 1.12, 1.36);
    let level = c.tall - 0.02;
    p.den = hold(t, [0.0, 0.22, 1.60, 1.92]);
    p.pitch = -1.05 * (1.0 - ramp(t, 1.20, 1.50));
    p.sink = (c.tall + 0.75 + (level - c.tall - 0.75) * ramp(t, 0.18, 0.48)) * (1.0 - out)
        + 0.06 * bump(t, 0.98, 1.16);
    p.lift = 0.34 * bump(t, 1.12, 1.62);
    p.tuck = 1.0 - ramp(t, 1.42, 1.58);
    p.head_yaw = 0.7 * wave(t - 0.5, 1.6) * hold(t, [0.5, 0.58, 0.98, 1.08]);
    p.look = ramp(t, 1.3, 1.6);
    p.settle = 0.0;
    a.drift = 0.0;
    a.snap = 3.2;
}

fn wake(bird: bool, t: f32, a: &mut Act) {
    let s = bump(t, 0.05, 1.05);
    let p = &mut a.posture;
    a.eyes = if t < 0.55 { Eyes::Asleep } else { Eyes::Open };
    p.mouth = bump(t, 0.1, 0.8);
    p.look = 1.0 - s;
    if bird {
        p.stretch = 1.0 + 0.10 * s;
        flap(p, s, 0.5 * s);
        p.head_pitch = -0.4 * s;
    } else {
        stretch_out(p, s);
    }
}

pub(crate) fn stretch_out(p: &mut Posture, s: f32) {
    p.pitch = 0.36 * s;
    p.lift = -0.03 * s;
    p.head_pitch = -0.30 * s;
    p.feet[0].x = 0.16 * s;
    p.feet[1].x = 0.16 * s;
    p.flat[0] = s;
    p.tail_pitch = 0.5 * s;
    p.ear_pitch = [-0.4 * s; 2];
    p.bend_pitch = -0.28 * s;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cue(t: f32) -> Cue {
        Cue { t, aim: Vec3::X * 0.24, variant: 0, tall: 0.6, turn: 0.0, left: false }
    }

    #[test]
    fn channels_round_trip() {
        let c: [f32; CHANNELS] = std::array::from_fn(|i| i as f32 + 0.5);
        assert_eq!(Posture::from_channels(&c).channels(), c);
        let named = Posture { yaw: 7.0, ..Posture::STAND };
        assert_eq!(named.channels()[YAW], 7.0);
    }

    #[test]
    fn every_animal_has_its_own_take_on_every_shared_mood() {
        for mood in [Mood::Idle, Mood::Nap, Mood::Play, Mood::Happy, Mood::Hide] {
            for (i, a) in Species::ALL.into_iter().enumerate() {
                for b in &Species::ALL[i + 1..] {
                    let differs = a.habits().den.kind != b.habits().den.kind && mood == Mood::Hide
                        || (0..40).any(|k| {
                            let c = cue(k as f32 * 0.09);
                            perform(a, mood, c).posture.channels() != perform(*b, mood, c).posture.channels()
                        });
                    assert!(differs, "{} and {} share {mood:?}", a.id(), b.id());
                }
            }
        }
    }

    #[test]
    fn every_animal_knows_enough_tricks_and_names_each_one() {
        for s in Species::ALL {
            let h = s.habits();
            assert!(h.tricks().count() >= 4, "{} knows too few tricks", s.id());
            for m in [Mood::Nap, Mood::Play, Mood::Happy] {
                assert!(h.known(m).is_some(), "{} has no {m:?}", s.id());
            }
            for (i, m) in h.moves.iter().enumerate() {
                assert!(!h.moves[..i].iter().any(|n| n.mood == m.mood || n.label == m.label), "{}", m.label);
                let still = (0..40).all(|k| {
                    let t = k as f32 * 0.1;
                    perform(s, m.mood, cue(t)).posture.channels() == Posture::STAND.channels()
                });
                assert!(!still, "{} does nothing for {}", s.id(), m.label);
            }
        }
    }

    #[test]
    fn hiding_ends_out_of_sight_and_emerging_ends_above_ground() {
        for s in Species::ALL {
            let tall = s.blueprint().head_centre.z;
            let end = |mood, t| perform(s, mood, Cue { tall, ..cue(t) }).posture;
            let gone = end(Mood::Hide, HIDING);
            assert!(gone.sink > tall + 0.4 && gone.den < 0.01, "{} is still in view", s.id());
            let back = end(Mood::Emerge, EMERGING);
            assert!(back.sink.abs() < 0.01 && back.den < 0.01, "{} is stuck", s.id());
        }
    }

    #[test]
    fn facing_the_other_way_mirrors_a_move() {
        for m in Species::Cat.habits().moves {
            let there = perform(Species::Cat, m.mood, cue(0.8)).posture;
            let back = perform(Species::Cat, m.mood, Cue { left: true, ..cue(0.8) }).posture;
            assert_eq!(back.mirrored().channels(), there.channels(), "{}", m.label);
        }
    }

    #[test]
    fn naps_are_taken_with_closed_eyes() {
        for s in Species::ALL {
            assert_eq!(perform(s, Mood::Nap, cue(1.0)).eyes, Eyes::Asleep);
        }
    }
}
