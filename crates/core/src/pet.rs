use crate::gaits::trained;
use crate::model::{CELL, Model};
use crate::moves::{Act, CHANNELS, Cue, Mood, Posture, perform, seconds};
use crate::policy::Policy;
use crate::raster::{Canvas, Glyph, Outline, Shot, Sprite, ground_to_screen};
use crate::rig::{Eyes, Pose};
use crate::sim::{Body, Command, POLICY_HZ, Sim};
use crate::species::*;
use crate::wear::Accessory;
use glam::{Quat, Vec2, Vec3, vec2, vec3};
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

const TICK: f32 = 1.0 / POLICY_HZ;
const MAX_CATCH_UP: f32 = 0.25;
const ARRIVE: f32 = 0.78;
const RISE: f32 = 4.0;
const LEAVE: f32 = 1.25;

#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub pointer: Option<Vec2>,
    pub clicked: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Temper {
    pub speed: f32,
    pub nap_after: f32,
}

impl Default for Temper {
    fn default() -> Self {
        Temper { speed: 1.0, nap_after: 25.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Greet,
    Play,
    Happy,
    Yawn,
}

#[derive(Clone, Copy, Debug)]
struct Puff {
    glyph: Glyph,
    at: Vec2,
    drift: Vec2,
    age: f32,
    life: f32,
    size: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Travel,
    Face(f32),
    Act(Mood),
}

struct Dice(u32);

impl Dice {
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }
}

#[derive(Clone, Copy, Default)]
struct Spring {
    at: f32,
    speed: f32,
}

impl Spring {
    fn pull(&mut self, to: f32, stiffness: f32, damping: f32) {
        self.speed +=
            ((to - self.at) * stiffness * stiffness - 2.0 * damping * stiffness * self.speed) * TICK;
        self.at += self.speed * TICK;
    }
}

pub struct Pet {
    pub model: Arc<Model>,
    pub species: Species,
    pub temper: Temper,
    body: Body,
    policy: Policy,
    sim: Sim,
    state: State,
    clock: f32,
    length: f32,
    variant: u32,
    posing: f32,
    posture: [Spring; CHANNELS],
    eyes: Eyes,
    look: [Spring; 2],
    ears: [Spring; 2],
    tail: [Spring; 2],
    blink: f32,
    still: f32,
    until_fidget: f32,
    petting: f32,
    petted: f32,
    thrill: f32,
    pointer: Option<Vec2>,
    pointer_speed: f32,
    dice: Dice,
    puffs: Vec<Puff>,
    puff_wait: f32,
    sounds: Vec<Sound>,
    lag: f32,
    before: Pose,
    after: Pose,
    anchor_before: Vec2,
    anchor_after: Vec2,
    reported: Vec2,
    mend: Option<(Pose, f32)>,
}

impl Pet {
    pub fn new(species: Species, coat: usize, accessory: Accessory, seed: u32) -> Pet {
        Pet::with_grain(species, coat, accessory, seed, CELL)
    }

    pub fn with_grain(species: Species, coat: usize, accessory: Accessory, seed: u32, grain: f32) -> Pet {
        Pet::with_model(species, Arc::new(Model::build_at(species, coat, accessory, grain)), seed)
    }

    pub fn with_model(species: Species, model: Arc<Model>, seed: u32) -> Pet {
        let body = Body::new(&model.blueprint);
        let sim = Sim::new(&body, Vec3::ZERO, -PI * 0.5);
        let mut posture = [Spring::default(); CHANNELS];
        for (s, v) in posture.iter_mut().zip(Posture::STAND.channels()) {
            s.at = v;
        }
        let rest = Pose::rest(&model.blueprint);
        let mut pet = Pet {
            species,
            temper: Temper::default(),
            policy: trained(species),
            body,
            sim,
            state: State::Act(Mood::Happy),
            clock: 0.0,
            length: seconds(species, Mood::Happy),
            variant: 0,
            posing: 1.0,
            posture,
            eyes: Eyes::Open,
            look: Default::default(),
            ears: Default::default(),
            tail: Default::default(),
            blink: 2.0,
            still: 0.0,
            until_fidget: 6.0,
            petting: 0.0,
            petted: 0.0,
            thrill: 0.0,
            pointer: None,
            pointer_speed: 0.0,
            dice: Dice(seed | 1),
            puffs: Vec::new(),
            puff_wait: 0.0,
            sounds: Vec::new(),
            lag: 0.0,
            before: rest,
            after: rest,
            anchor_before: Vec2::ZERO,
            anchor_after: Vec2::ZERO,
            reported: Vec2::ZERO,
            mend: None,
            model,
        };
        pet.after = pet.compose();
        pet.before = pet.after;
        pet
    }

    pub fn dress(&mut self, coat: usize, accessory: Accessory) {
        self.wear(Arc::new(Model::build(self.species, coat, accessory)));
    }

    pub fn wear(&mut self, model: Arc<Model>) {
        self.model = model;
    }

    pub fn set_policy(&mut self, policy: Policy) {
        self.policy = policy;
    }

    pub fn mood(&self) -> Option<Mood> {
        match self.state {
            State::Act(m) => Some(m),
            _ => None,
        }
    }

    pub fn start(&mut self, mood: Mood) {
        self.begin(mood);
    }

    pub fn set_off(&mut self) {
        self.state = State::Travel;
        self.clock = 0.0;
    }

    pub fn heading(&self) -> f32 {
        self.sim.heading()
    }

    pub fn wanted_fps(&self) -> f32 {
        match self.state {
            _ if !self.puffs.is_empty() && self.mood() != Some(Mood::Nap) => 60.0,
            State::Travel | State::Face(_) => 60.0,
            State::Act(Mood::Nap) if self.clock > 2.0 => 12.0,
            State::Act(Mood::Idle) if self.clock > 1.5 => 24.0,
            State::Act(_) => 60.0,
        }
    }

    pub fn sounds(&mut self) -> std::vec::Drain<'_, Sound> {
        self.sounds.drain(..)
    }

    pub fn update(&mut self, seconds: f32, input: Input) -> Vec2 {
        let pointer = input.pointer.map(|p| self.reported + p);
        let dt = seconds.clamp(0.0, MAX_CATCH_UP);
        if let (Some(a), Some(b)) = (self.pointer, pointer) {
            let speed = (b - a).length() / seconds.max(1e-3);
            self.pointer_speed += (speed.min(40.0) - self.pointer_speed) * (dt * 10.0).min(1.0);
            if (b - a).length() > 0.02 {
                self.still = 0.0;
            }
        }
        self.pointer = pointer;
        if input.clicked {
            self.clicked();
        }
        self.lag += dt;
        while self.lag >= TICK {
            self.lag -= TICK;
            self.tick();
        }
        let at = self.anchor_before.lerp(self.anchor_after, self.lag / TICK);
        let travel = at - self.reported;
        self.reported = at;
        if at.length() > 64.0 {
            self.recentre(at);
        }
        travel
    }

    pub fn pose(&self) -> Pose {
        self.before.lerp(&self.after, self.lag / TICK)
    }

    pub fn has_puffs(&self) -> bool {
        !self.puffs.is_empty()
    }

    pub fn draw(&self, canvas: &mut Canvas, scale: f32, outline: Outline) {
        let pose = self.pose();
        canvas.draw(&self.model, &pose, &Shot { scale, outline, shadow: true });
        for p in &self.puffs {
            let t = p.age / p.life;
            canvas.sprite(
                &Sprite {
                    glyph: p.glyph,
                    at: p.at,
                    size: p.size * (t * 6.0).min(1.0),
                    alpha: ((1.0 - t) * 3.0).min(1.0),
                },
                scale,
            );
        }
    }

    pub fn draw_portrait(&self, canvas: &mut Canvas, scale: f32, outline: Outline) {
        let mut pose = Pose::rest(&self.model.blueprint);
        let turn = Quat::from_rotation_z(-PI * 0.42);
        pose.position = turn * pose.position;
        pose.rotation = turn;
        pose.head = turn * Quat::from_rotation_y(-0.25);
        pose.feet = pose.feet.map(|f| turn * f);
        let shot = Shot { scale, outline, shadow: false };
        canvas.draw(&self.model, &pose, &shot);
    }

    fn recentre(&mut self, by: Vec2) {
        let shift = by.extend(0.0);
        self.sim.position -= shift;
        for f in &mut self.sim.feet {
            *f -= shift;
        }
        self.anchor_before -= by;
        self.anchor_after -= by;
        self.reported -= by;
        self.pointer = self.pointer.map(|p| p - by);
    }

    fn clicked(&mut self) {
        let near = self.gap().is_some_and(|g| g.length() < LEAVE);
        self.still = 0.0;
        match self.state {
            State::Act(Mood::Play) => {}
            State::Act(Mood::Nap) => self.begin(Mood::Wake),
            _ if near => self.begin(Mood::Play),
            _ => {
                self.thrill = 2.5;
                self.puff(Glyph::Bang, 0.13);
            }
        }
    }

    fn gap(&self) -> Option<Vec2> {
        self.pointer.map(|p| p - self.sim.position.truncate())
    }

    fn begin(&mut self, mood: Mood) {
        let was = self.state;
        self.state = State::Act(mood);
        self.clock = 0.0;
        self.length = seconds(self.species, mood);
        self.variant = (self.dice.unit() * 12.0) as u32;
        self.puff_wait = 0.25;
        match mood {
            Mood::Play => {
                self.sounds.push(Sound::Play);
                self.puff(Glyph::Spark, 0.15);
            }
            Mood::Happy => self.sounds.push(Sound::Happy),
            Mood::Wake => self.sounds.push(Sound::Yawn),
            Mood::Idle if !matches!(was, State::Act(_)) => {
                self.until_fidget = self.dice.range(4.0, 10.0);
                self.sounds.push(Sound::Greet);
            }
            _ => {}
        }
    }

    fn puff(&mut self, glyph: Glyph, size: f32) {
        let b = &self.model.blueprint;
        let ahead = Quat::from_rotation_z(self.sim.heading()) * (b.head_centre - b.centre).with_z(0.0);
        let top = ahead + Vec3::Z * (b.head_centre.z + b.head_radius.z * 0.9);
        let side = self.dice.range(-0.22, 0.22);
        let at = ground_to_screen(top) + vec2(side + 0.12, -0.10);
        let drift = vec2(self.dice.range(-0.08, 0.16), self.dice.range(-0.42, -0.26));
        if self.puffs.len() < 8 {
            self.puffs.push(Puff { glyph, at, drift, age: 0.0, life: 1.25, size });
        }
    }

    fn tick(&mut self) {
        self.clock += TICK;
        self.still += TICK;
        self.thrill -= TICK;
        self.petted -= TICK;
        self.puff_wait -= TICK;
        for p in &mut self.puffs {
            p.age += TICK;
            p.at += p.drift * TICK;
        }
        self.puffs.retain(|p| p.age < p.life);
        self.blink -= TICK;
        if self.blink < -0.13 {
            self.blink = self.dice.range(1.6, 5.5);
        }

        self.think();
        let act = self.act();
        self.move_body(&act);
        self.settle_springs(&act);

        self.before = self.after;
        self.anchor_before = self.anchor_after;
        self.anchor_after = self.sim.position.truncate();
        self.after = self.compose();
    }

    fn think(&mut self) {
        let gap = self.gap();
        let far = gap.is_some_and(|g| g.length() > LEAVE);
        let stroked = gap.is_some_and(|g| {
            let up = self.model.blueprint.head_centre.z * 0.55;
            let on = vec2(g.x, (g.y - up / crate::raster::PITCH.tan()) * 0.5);
            on.length() < 0.5
        }) && (0.4..9.0).contains(&self.pointer_speed);
        self.petting = (self.petting + if stroked { TICK } else { -TICK * 0.6 }).clamp(0.0, 1.5);

        match self.state {
            State::Travel => {
                let Some(g) = gap else {
                    self.state = State::Face(self.camera_side());
                    return;
                };
                if g.length() < ARRIVE {
                    self.state = State::Face(self.camera_side());
                    self.clock = 0.0;
                }
            }
            State::Face(to) => {
                if far {
                    self.state = State::Travel;
                } else if wrap(to - self.sim.heading()).abs() < 0.22 || self.clock > 1.6 {
                    self.begin(Mood::Idle);
                }
            }
            State::Act(mood) => {
                let resting = matches!(mood, Mood::Idle | Mood::Nap);
                if self.petting > 0.55 && self.petted < 0.0 && resting {
                    self.petting = 0.0;
                    self.petted = 4.0;
                    self.begin(Mood::Happy);
                    return;
                }
                if self.clock > self.length {
                    self.finish(mood);
                    self.begin(Mood::Idle);
                    self.until_fidget = self.dice.range(4.0, 10.0);
                    return;
                }
                match mood {
                    Mood::Nap if far && self.still < 0.5 => self.begin(Mood::Wake),
                    Mood::Idle | Mood::Fidget | Mood::Happy if far => {
                        self.finish(mood);
                        self.state = State::Travel;
                        self.clock = 0.0;
                    }
                    Mood::Idle if self.still > self.nap_delay() => self.begin(Mood::Nap),
                    Mood::Idle => {
                        self.until_fidget -= TICK;
                        if self.until_fidget < 0.0 {
                            self.until_fidget = self.dice.range(5.0, 12.0);
                            self.begin(Mood::Fidget);
                        }
                    }
                    _ => {}
                }
                if self.puff_wait < 0.0 {
                    match mood {
                        Mood::Nap => {
                            self.puff_wait = 1.5;
                            self.puff(Glyph::Zed, 0.085);
                        }
                        Mood::Happy => {
                            self.puff_wait = 0.5;
                            self.puff(Glyph::Heart, 0.10);
                        }
                        Mood::Fidget if self.species == Species::Duck => {
                            self.puff_wait = 1.0;
                            self.puff(Glyph::Note, 0.10);
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    fn nap_delay(&self) -> f32 {
        self.temper.nap_after * (1.5 - self.model.blueprint.temperament.sleepy)
    }

    fn camera_side(&self) -> f32 {
        let toward = self.gap().map_or(0.0, |g| g.x.signum());
        -PI * 0.5 + 0.62 * toward
    }

    fn finish(&mut self, mood: Mood) {
        let act = perform(self.species, mood, self.cue());
        let turned = act.posture.yaw;
        let whole = (turned / TAU).round() * TAU;
        let extra = turned - whole;
        self.posture[5].at -= turned;
        if extra.abs() > 0.05 {
            let heading = self.sim.heading() + extra;
            self.sim = Sim::new(&self.body, self.sim.position, heading);
        }
    }

    fn cue(&self) -> Cue {
        let b = &self.model.blueprint;
        let aim =
            self.gap().map(|g| Quat::from_rotation_z(-self.sim.heading()) * g.extend(0.0)).unwrap_or(Vec3::X);
        let reach = vec3(aim.x.max(0.1), aim.y, 0.0).normalize_or(Vec3::X) * 0.24;
        Cue { t: self.clock, aim: reach + Vec3::Z * b.joints[HEAD].z * 0.55, variant: self.variant }
    }

    fn act(&self) -> Act {
        match self.state {
            State::Act(mood) => perform(self.species, mood, self.cue()),
            _ => Act { posture: Posture::STAND, eyes: Eyes::Open, drift: 0.0, snap: 1.0 },
        }
    }

    fn move_body(&mut self, act: &Act) {
        let posing = matches!(self.state, State::Act(_));
        self.posing = (self.posing + if posing { TICK * 7.0 } else { -TICK * RISE }).clamp(0.0, 1.0);
        if posing {
            let heading = self.sim.heading();
            let step = Quat::from_rotation_z(heading) * Vec3::X * act.drift * TICK;
            if self.posing >= 1.0 || act.drift > 0.0 {
                let at = self.sim.position + step;
                self.sim = Sim::new(&self.body, at, heading);
            } else {
                self.sim.command = Command::default();
                self.sim.step(&self.body, &self.policy);
            }
        } else {
            let g = self.body.gait;
            self.sim.command = match self.state {
                State::Face(to) => Command {
                    forward: 0.0,
                    turn: (wrap(to - self.sim.heading()) * 4.0).clamp(-g.max_turn * 0.8, g.max_turn * 0.8),
                    reach: None,
                },
                _ => self.chase(),
            };
            self.sim.step(&self.body, &self.policy);
        }
        if self.sim.fallen(&self.body) {
            let heading = if self.sim.rotation.is_finite() { self.sim.heading() } else { 0.0 };
            let at =
                if self.sim.position.is_finite() { self.sim.position } else { self.anchor_after.extend(0.0) };
            if self.after.is_finite() {
                self.mend = Some((self.after, 0.0));
            }
            self.sim = Sim::new(&self.body, at, heading);
        }
    }

    fn chase(&self) -> Command {
        let g = self.body.gait;
        let Some(gap) = self.gap() else {
            return Command::default();
        };
        let off = wrap(gap.y.atan2(gap.x) - self.sim.heading());
        let hurry = if self.thrill > 0.0 { 1.0 } else { 0.92 } * self.temper.speed.clamp(0.3, 1.0);
        let ease = (self.clock * 3.0).min(1.0);
        let speed = ((gap.length() - ARRIVE * 0.75) * 2.4).clamp(0.35, g.max_speed * hurry);
        let ahead = off.cos().max(0.0).powf(1.4);
        let turn = (off * 4.5).clamp(-g.max_turn, g.max_turn);
        Command {
            forward: speed * ahead * ease,
            turn: turn * (1.0 - 0.35 * speed / g.max_speed * ahead),
            reach: None,
        }
    }

    fn settle_springs(&mut self, act: &Act) {
        let want = act.posture.channels();
        for (i, (s, to)) in self.posture.iter_mut().zip(want).enumerate() {
            if matches!(i, 3..=5 | 9) {
                s.at -= ((s.at - to) / TAU).round() * TAU;
            }
            s.pull(to, (13.0 * act.snap).min(45.0), 0.85);
        }
        self.eyes = act.eyes;

        let heading = self.sim.heading();
        let (mut yaw, mut pitch) = (0.0, 0.0);
        if let Some(g) = self.gap() {
            let off = wrap(g.y.atan2(g.x) - heading);
            yaw = off.clamp(-1.0, 1.0) * if off.abs() > 2.4 { 0.3 } else { 1.0 };
            let b = &self.model.blueprint;
            pitch = ((b.head_centre.z - 0.35) / g.length().max(0.4)).atan().clamp(-0.4, 0.38) * 0.45 - 0.20;
        }
        self.look[0].pull(yaw, 11.0, 1.0);
        self.look[1].pull(pitch, 11.0, 1.0);

        let pace = self.sim.velocity.truncate().length() / self.body.gait.max_speed;
        let bounce = self.sim.velocity.z;
        self.ears[0].pull(-0.45 * pace - 0.16 * bounce, 22.0, 0.35);
        self.ears[1].pull(-0.05 * self.sim.spin.z, 20.0, 0.4);
        let wag = self.model.blueprint.temperament.wag;
        let sway = (self.sim.phase * TAU).sin();
        let trot = if self.posing < 0.5 { sway * (0.10 + 0.30 * wag) } else { 0.0 };
        self.tail[0].pull(0.25 * pace - 0.12 * bounce, 16.0, 0.4);
        self.tail[1].pull(trot - 0.13 * self.sim.spin.z, 16.0, 0.45);
        if let Some((_, age)) = &mut self.mend {
            *age += TICK * 4.0;
            if *age >= 1.0 {
                self.mend = None;
            }
        }
    }

    fn compose(&self) -> Pose {
        let w = self.posing * self.posing * (3.0 - 2.0 * self.posing);
        let mut pose = if w <= 0.0 {
            self.running_pose()
        } else if w >= 1.0 {
            self.resting_pose()
        } else {
            self.running_pose().lerp(&self.resting_pose(), w)
        };
        for ear in &mut pose.ears {
            ear.x += self.ears[0].at.clamp(-1.1, 0.6);
            ear.y += self.ears[1].at.clamp(-0.4, 0.4);
        }
        for (i, t) in pose.tail.iter_mut().enumerate() {
            t.x += self.tail[0].at.clamp(-0.5, 0.5) * 0.4;
            t.y += self.tail[1].at.clamp(-0.8, 0.8) * (0.35 + 0.2 * i as f32);
        }
        pose.eyes = self.eyes;
        pose.eye_open = if self.blink < 0.0 { 0.0 } else { 1.0 };
        if let Some((from, t)) = &self.mend {
            let eyes = pose.eyes;
            pose = from.lerp(&pose, t * t * (3.0 - 2.0 * t));
            pose.eyes = eyes;
        }
        pose
    }

    fn running_pose(&self) -> Pose {
        let b = &self.model.blueprint;
        let s = &self.sim;
        let at = s.position.truncate().extend(0.0);
        let heading = s.heading();
        let inv = Quat::from_rotation_z(-heading);
        let mut pose = Pose::rest(b);
        pose.position = s.position - at;
        pose.rotation = s.rotation;
        pose.feet = s.feet.map(|f| {
            let f = f - at;
            f.with_z(f.z.max(0.0))
        });
        if !b.biped {
            let x = |i: usize| (inv * (s.feet[i] - at)).x;
            let rest = b.feet[0].x - b.feet[2].x;
            let gather = (x(0) + x(1) - x(2) - x(3)) * 0.5 - rest;
            pose.bend = vec2((-gather * 1.1).clamp(-0.35, 0.35), (s.spin.z * 0.07).clamp(-0.4, 0.4));
        } else {
            pose.wings = [0.25 + 0.12 * s.velocity.length(); 2];
        }
        pose.stretch = (1.0 + s.velocity.z * 0.045).clamp(0.88, 1.14);
        let nod = -s.velocity.z * 0.05;
        pose.head = Quat::from_rotation_z(heading + self.look[0].at * 0.7)
            * Quat::from_rotation_y((self.look[1].at * 0.6 + nod).clamp(-0.5, 0.5));
        pose
    }

    fn resting_pose(&self) -> Pose {
        let b = &self.model.blueprint;
        let p = Posture::from_channels(&self.posture.map(|s| s.at));
        let heading = Quat::from_rotation_z(self.sim.heading() + p.yaw);
        let rotation = heading * Quat::from_rotation_y(p.pitch) * Quat::from_rotation_x(p.roll);
        let mut pose = Pose::rest(b);
        pose.rotation = rotation;
        pose.position = Vec3::Z * (b.centre.z + p.lift);
        pose.bend = vec2(p.bend_pitch, p.bend_yaw);
        pose.stretch = p.stretch;
        pose.head = heading
            * Quat::from_rotation_z(p.head_yaw + p.bend_yaw * 0.5 + self.look[0].at * p.look)
            * Quat::from_rotation_x(p.roll)
            * Quat::from_rotation_y(p.head_pitch + self.look[1].at * p.look)
            * Quat::from_rotation_x(p.head_roll);
        pose.ears = [0, 1].map(|i| vec2(p.ear_pitch[i], p.ear_spread[i]));
        for (i, t) in pose.tail.iter_mut().enumerate() {
            *t = if i == 0 { vec2(p.tail_pitch, p.tail_yaw) } else { vec2(p.tail_curl, p.tail_sway) };
        }
        pose.wings = p.wings;
        pose.mouth = p.mouth;
        pose.tongue = p.tongue;
        pose.prop = p.prop;

        let floor = self.lowest(&pose);
        let drop = -floor + p.lift.max(0.0);
        pose.position.z += drop * p.settle.clamp(0.0, 1.0);
        let still_under = self.lowest(&pose).min(0.0);
        pose.position.z -= still_under;

        let centre = b.centre.with_z(0.0);
        for leg in 0..4 {
            let planted = heading * (b.feet[leg] - centre + p.feet[leg]);
            let carried = pose.position + rotation * (b.feet[leg] - b.centre + p.feet[leg]);
            pose.feet[leg] = planted.lerp(carried, p.tuck.clamp(0.0, 1.0));
            pose.feet[leg].z = pose.feet[leg].z.max(0.0);
        }
        pose
    }

    fn lowest(&self, pose: &Pose) -> f32 {
        let b = &self.model.blueprint;
        let bones = pose.bones(b);
        [
            (HIPS, b.joints[HIPS], b.rump_radius),
            (CHEST, b.joints[CHEST], b.chest_radius),
            (HEAD, b.head_centre, b.head_radius),
        ]
        .into_iter()
        .map(|(bone, c, r)| {
            let m = bones[bone];
            let x = m.matrix3;
            let reach = vec3(x.x_axis.z * r.x, x.y_axis.z * r.y, x.z_axis.z * r.z).length();
            m.transform_point3(c).z - reach
        })
        .fold(f32::MAX, f32::min)
    }
}

fn wrap(a: f32) -> f32 {
    a - (a / TAU).round() * TAU
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chase_for(pet: &mut Pet, seconds: f32, fps: f32, target: Vec2) -> Vec2 {
        let mut at = Vec2::ZERO;
        for _ in 0..(seconds * fps) as usize {
            at += pet.update(1.0 / fps, Input { pointer: Some(target - at), clicked: false });
        }
        at
    }

    #[test]
    fn every_animal_reaches_the_pointer() {
        for s in Species::ALL {
            let mut pet = Pet::new(s, 0, Accessory::None, 7);
            let target = vec2(6.0, 3.0);
            let at = chase_for(&mut pet, 11.0, 60.0, target);
            assert!(at.distance(target) < 1.6, "{} stopped at {at}", s.id());
        }
    }

    #[test]
    fn frame_rate_does_not_change_where_the_pet_goes() {
        let run = |fps: f32| {
            let mut pet = Pet::new(Species::Cat, 0, Accessory::None, 7);
            chase_for(&mut pet, 4.5, fps, vec2(30.0, 0.0))
        };
        let reference = run(60.0);
        for fps in [10.0, 24.0, 144.0, 240.0] {
            assert!(run(fps).distance(reference) < 0.5, "{fps} fps drifted to {}", run(fps));
        }
    }

    #[test]
    fn a_long_stall_does_not_teleport_the_pet() {
        let mut pet = Pet::new(Species::Fox, 0, Accessory::None, 7);
        chase_for(&mut pet, 4.0, 60.0, vec2(50.0, 0.0));
        let jump = pet.update(30.0, Input { pointer: Some(vec2(50.0, 0.0)), clicked: false });
        assert!(jump.length() < 2.0);
    }

    #[test]
    fn a_still_pointer_leads_to_a_nap_and_a_moving_one_ends_it() {
        let mut pet = Pet::new(Species::Capybara, 0, Accessory::None, 7);
        chase_for(&mut pet, 40.0, 60.0, vec2(0.3, 0.0));
        assert_eq!(pet.mood(), Some(Mood::Nap));
        chase_for(&mut pet, 3.0, 60.0, vec2(9.0, 0.0));
        assert_ne!(pet.mood(), Some(Mood::Nap));
    }

    #[test]
    fn clicking_nearby_starts_play() {
        let mut pet = Pet::new(Species::Frog, 0, Accessory::None, 7);
        pet.update(0.05, Input { pointer: Some(vec2(0.5, 0.0)), clicked: true });
        assert_eq!(pet.mood(), Some(Mood::Play));
    }

    #[test]
    fn a_new_target_is_followed_at_once_and_without_a_jolt() {
        for s in Species::ALL {
            for mood in [Mood::Idle, Mood::Fidget, Mood::Happy] {
                for wait in [12, 40, 75, 110, 150] {
                    let mut pet = Pet::new(s, 0, Accessory::None, 7);
                    let jolt = |p: &Pet| {
                        let eyes = (p.before.eyes, p.before.eye_open);
                        Pose { eyes: eyes.0, eye_open: eyes.1, ..p.after }.apart(&p.before)
                    };
                    let mut worst = 0.0f32;
                    pet.begin(mood);
                    for _ in 0..wait {
                        pet.update(TICK, Input { pointer: Some(vec2(0.3, -0.3)), clicked: false });
                    }
                    let mut left = vec2(2.5, 1.5);
                    for i in 0..54 {
                        left -= pet.update(TICK, Input { pointer: Some(left), clicked: i == 0 });
                        worst = worst.max(jolt(&pet));
                    }
                    let name = format!("{} {mood:?} {wait}", s.id());
                    assert!(left.length() < 2.65, "{name} is still {} away", left.length());
                    assert!(worst < 0.2, "{name} jumps by {worst}");
                }
            }
        }
    }

    #[test]
    fn no_mood_pushes_a_body_through_the_floor() {
        for s in Species::ALL {
            for mood in Mood::ALL {
                let mut pet = Pet::new(s, 0, Accessory::None, 7);
                pet.begin(mood);
                for _ in 0..150 {
                    pet.update(TICK, Input { pointer: Some(vec2(0.6, 0.1)), clicked: false });
                    assert!(pet.after.is_finite());
                    assert!(pet.lowest(&pet.after) > -0.12, "{} {}", s.id(), mood.id());
                }
            }
        }
    }
}
