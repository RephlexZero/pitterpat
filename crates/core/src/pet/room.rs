use super::{ARRIVE, BODY_WIDE, LEAVE, Pet, State, TICK, flattened};
use crate::raster::PITCH;
use glam::{Vec2, vec2};
use std::f32::consts::FRAC_PI_2;

const PATIENCE: f32 = 0.8;
const EASE: f32 = 0.18;
const STEPS_BACK: f32 = 0.02;
const TOO_NEAR: f32 = 0.3;
const LEFT_BEHIND: f32 = 0.5;
const MOVED_ON: f32 = 0.6;
const BLOCKED: f32 = 0.004;
const COASTS_FOR: f32 = 0.35;
const LONGEST: f32 = 12.0;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Room {
    crowded: f32,
    retreat: Option<Vec2>,
    beside_a_wall: bool,
    cornered_by: Option<Vec2>,
}

impl Room {
    pub(super) fn shift(&mut self, by: Vec2) {
        self.cornered_by = self.cornered_by.map(|p| p - by);
    }

    pub(super) fn is_crowded(&self) -> bool {
        self.crowded > PATIENCE
    }
}

impl Pet {
    pub(super) fn room(&self) -> f32 {
        let wanted = self.temper.distance;
        if self.errand.is_some() || !wanted.is_finite() { 0.0 } else { wanted.max(0.0) }
    }

    fn clearance(&self, gap: Vec2) -> f32 {
        let at = flattened(gap);
        let near = at - Vec2::Y * at.y.clamp(0.0, self.stature());
        near.length() - BODY_WIDE
    }

    pub(super) fn is_left_behind(&self, gap: Vec2) -> bool {
        match self.room() {
            0.0 => gap.length() > LEAVE,
            room => self.clearance(gap) > room + LEFT_BEHIND,
        }
    }

    fn coasts(&self) -> f32 {
        if self.is_swimmer() { flattened(self.sim.velocity.truncate()).length() * COASTS_FOR } else { 0.0 }
    }

    pub(super) fn aim(&self) -> Option<Vec2> {
        let gap = self.gap()?;
        let room = self.room();
        if room <= 0.0 {
            return Some(gap);
        }
        let spare = self.clearance(gap) - room;
        let (way, left) = match self.space.retreat {
            Some(way) => (way, STEPS_BACK - spare),
            None => (gap.normalize_or(Vec2::X), spare - EASE - self.coasts()),
        };
        let along_the_ground = left / flattened(way).length();
        Some(way * (ARRIVE + along_the_ground).max(0.01))
    }

    pub(super) fn beside(&mut self) -> Vec2 {
        let near = self.leash.beside(self.pointer_way * TICK, TICK);
        let room = self.room();
        if room <= 0.0 {
            return near;
        }
        let round = self.leash.side() * FRAC_PI_2;
        let radius = room + BODY_WIDE;
        vec2(round.sin(), round.cos() / PITCH.sin()) * radius
    }

    pub(super) fn feel_crowded(&mut self) {
        let (Some(pointer), Some(gap)) = (self.pointer, self.gap()) else {
            self.space = Room::default();
            return;
        };
        if self.temper.distance > 0.0 && self.errand.is_some_and(|spot| spot.distance(pointer) > MOVED_ON) {
            self.errand = None;
        }
        let room = self.room();
        let too_near = room > 0.0 && self.clearance(gap) < room - TOO_NEAR;
        let space = &mut self.space;
        if space.cornered_by.is_some_and(|then| then.distance(pointer) > MOVED_ON) {
            space.cornered_by = None;
        }
        let busy = self.petting > 0.0 || self.press.is_some() || self.leash.taut;
        let near = too_near && !busy && space.cornered_by.is_none();
        space.crowded = if near { space.crowded + TICK } else { 0.0 };
        let over = self.state != State::Travel || self.clock > LONGEST || self.leash.taut || room <= 0.0;
        if over && space.retreat.take().is_some() && too_near {
            space.cornered_by = Some(pointer);
        }
    }

    pub(super) fn retreat(&mut self) {
        let away = self.gap().map_or(Vec2::X, |g| (-g).normalize_or(Vec2::X));
        self.space = Room { retreat: Some(away), ..Room::default() };
    }

    pub(super) fn turn_at_wall(&mut self, pushed: Vec2) {
        let Some(way) = self.space.retreat else {
            return;
        };
        let inwards = pushed.normalize_or_zero();
        if pushed.length() < BLOCKED || way.dot(inwards) > -0.1 {
            return;
        }
        if self.space.beside_a_wall {
            self.space.cornered_by = self.pointer;
            self.space.retreat = None;
            return;
        }
        let along = vec2(-inwards.y, inwards.x);
        self.space.retreat = Some(if along.dot(way) < 0.0 { -along } else { along });
        self.space.beside_a_wall = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animals::Species;
    use crate::moves::Mood;
    use crate::pet::{INSTANT, Input};
    use crate::wear::Accessory;
    use std::f32::consts::TAU;

    const ROOMS: [f32; 4] = [0.4, 1.0, 2.0, 4.0];

    struct Scene {
        pet: Pet,
        at: Vec2,
        floor: f32,
    }

    impl Scene {
        fn new(species: Species, distance: f32) -> Scene {
            let mut pet = Pet::with_grain(species, 0, Accessory::None, 7, 0.06);
            pet.temper.distance = distance;
            pet.until_whim = f32::INFINITY;
            Scene { pet, at: Vec2::ZERO, floor: f32::NEG_INFINITY }
        }

        fn watch(&mut self, seconds: f32, pointer: Vec2, clicks: bool, mut see: impl FnMut(&Pet)) {
            for i in 0..(seconds * 60.0) as usize {
                let input =
                    Input { pointer: Some(pointer - self.at), clicked: clicks && i == 0, ..Input::default() };
                self.at += self.pet.update(1.0 / 60.0, input);
                let short = (self.floor - self.at.y).max(0.0);
                self.at.y += short;
                self.pet.nudge(vec2(0.0, short));
                see(&self.pet);
            }
        }

        fn play(&mut self, seconds: f32, pointer: Vec2) -> f32 {
            self.watch(seconds, pointer, false, |_| {});
            self.clear(pointer)
        }

        fn clear(&self, pointer: Vec2) -> f32 {
            self.pet.clearance(pointer - self.at)
        }
    }

    fn assert_kept(clear: f32, room: f32, what: &str) {
        assert!((room - TOO_NEAR - 0.02..room + 0.5).contains(&clear), "{what} is {clear} away, not {room}");
    }

    #[test]
    fn every_animal_stops_as_far_away_on_the_screen_from_any_side() {
        for (i, s) in Species::ALL.into_iter().enumerate() {
            for room in ROOMS {
                let way = Vec2::from_angle((i as f32 * 0.37 + room * 0.13) * TAU);
                let mut scene = Scene::new(s, room);
                scene.watch(12.0, way * 11.0, false, |p| {
                    assert!(p.space.retreat.is_none(), "{} comes too close and backs off", p.species.id());
                });
                assert_kept(scene.clear(way * 11.0), room, s.id());
            }
        }
    }

    #[test]
    fn every_animal_makes_room_when_the_pointer_comes_to_it() {
        for s in Species::ALL {
            for room in ROOMS {
                let mut scene = Scene::new(s, room);
                scene.play(2.0, vec2(room + 0.7, 0.0));
                let clear = scene.play(13.0, scene.at + vec2(0.7, 0.3));
                assert_kept(clear, room, s.id());
            }
        }
    }

    #[test]
    fn an_animal_at_the_edge_of_the_screen_steps_aside() {
        for s in [Species::Cat, Species::Penguin, Species::Parrot, Species::Dolphin] {
            let mut scene = Scene::new(s, 1.5);
            scene.floor = -0.1;
            assert_kept(scene.play(10.0, vec2(0.0, 1.6)), 1.5, s.id());
        }
    }

    #[test]
    fn a_nap_ends_when_the_pointer_comes_too_close() {
        let mut scene = Scene::new(Species::Cat, 2.0);
        scene.pet.temper.nap_after = 3.0;
        scene.play(12.0, vec2(2.7, 0.0));
        assert_eq!(scene.pet.mood(), Some(Mood::Nap));
        let beside = scene.at + vec2(0.8, 0.0);
        assert!(scene.play(8.0, beside) > 1.8);
    }

    #[test]
    fn a_click_still_brings_it_over_and_then_it_goes_back() {
        for speed in [1.0, INSTANT] {
            for s in [Species::Cat, Species::Duck, Species::Shark] {
                let mut scene = Scene::new(s, 2.0);
                scene.pet.temper.speed = speed;
                let spot = vec2(4.0, 1.0);
                scene.play(6.0, spot);
                let mut taps = 0;
                scene.watch(12.0, spot, true, |p| taps += usize::from(p.mood() == Some(Mood::Tap)));
                assert!(taps > 0, "{} ignores a click at speed {speed}", s.id());
                assert!(scene.clear(spot) > 1.8, "{} stays after a click at speed {speed}", s.id());
            }
        }
    }

    #[test]
    fn instant_keeps_the_distance_too_also_while_it_changes_sides() {
        for room in ROOMS {
            let mut scene = Scene::new(Species::Fox, room);
            scene.pet.temper.speed = INSTANT;
            assert_kept(scene.play(6.0, vec2(8.0, 0.0)), room, "a fox");
            for i in 0..240 {
                let pointer = vec2(8.0 - (i as f32 * 0.02).min(3.0), 0.0);
                scene.play(1.01 / 60.0, pointer);
                let clear = scene.clear(pointer);
                assert!(clear > room - 0.35, "it comes within {clear} of the pointer, not {room}");
            }
        }
    }
}
