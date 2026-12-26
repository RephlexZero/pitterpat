use crate::menu::{self, Order};
use crate::settings::{Settings, folder};
use crate::stage::{Failure, Frame, Stage};
use crate::{autostart, pointer};
use pitterpat_core::cursor::Cursor;
use pitterpat_core::glam::{Vec2, vec2};
use pitterpat_core::look::Look;
use pitterpat_core::pet::{Input, Pet, Temper};
use pitterpat_core::raster::{Canvas, ground_to_screen, screen_to_ground};
use pitterpat_core::rig::Pose;
use pitterpat_core::voice;
use std::time::{Duration, Instant};

const ICON: usize = 32;
const VISIBLE_PIXELS: f32 = 0.3;
const PAUSED_POLL: Duration = Duration::from_millis(500);

pub fn quit_file() -> std::path::PathBuf {
    folder().join("quit")
}

pub fn run(stage: &mut dyn Stage) -> Result<(), Failure> {
    let mut settings = Settings::load();
    let _guard = Borrowed;
    if settings.cursor.is_some() {
        point(settings.cursor);
    }
    let mut seen = Settings::changed_at();
    let _ = std::fs::remove_file(quit_file());
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.subsec_nanos() | 1);
    let mut pet = hatch(&settings, seed);
    let mut canvas = Canvas::default();
    let mut desk = stage.desk();
    let mut at = start(&desk, stage.pointer());
    refresh_tray(stage, &settings);
    let mut last = Instant::now();
    let mut next = last;
    let mut chores = last;
    let mut shown: Option<Picture> = None;

    loop {
        let now = Instant::now();
        if next > now {
            stage.wait(next - now)?;
        } else {
            stage.wait(Duration::ZERO)?;
        }

        let mut fresh = settings.clone();
        for order in stage.orders() {
            match order {
                Order::Wear(look) => fresh.look = look,
                Order::Point(cursor) => fresh.cursor = cursor,
                Order::Sound(on) => fresh.sound = on,
                Order::Pause(on) => fresh.paused = on,
                Order::StartWithComputer(on) => {
                    if let Err(e) = autostart::set(on) {
                        eprintln!("pitterpat: could not change start with computer: {e}");
                    }
                    refresh_tray(stage, &fresh);
                }
                Order::Quit => return Ok(()),
            }
        }
        if fresh != settings {
            if let Err(e) = fresh.save() {
                eprintln!("pitterpat: could not save settings: {e}");
            }
            seen = Settings::changed_at();
        }

        let now = Instant::now();
        if now >= chores {
            chores = now + Duration::from_secs(1);
            if quit_file().exists() {
                let _ = std::fs::remove_file(quit_file());
                return Ok(());
            }
            let stamp = Settings::changed_at();
            if stamp != seen {
                seen = stamp;
                fresh = Settings::load();
            }
            desk = stage.desk();
        }
        if fresh != settings {
            adopt(&mut pet, &settings, &fresh, seed);
            if settings.cursor != fresh.cursor {
                point(fresh.cursor);
            }
            settings = fresh;
            refresh_tray(stage, &settings);
            if settings.paused {
                stage.hide();
            }
        }
        if settings.paused {
            shown = None;
            last = Instant::now();
            next = last + PAUSED_POLL;
            continue;
        }

        let elapsed = (now - last).as_secs_f32();
        last = now;
        at = desk.settle(at.0, at.1);
        let Some(screen) = desk.at(at.0, at.1).map(|i| desk.screens[i]) else {
            next = now + PAUSED_POLL;
            continue;
        };
        let reach = settings.look.pixels_per_unit() as f64 * screen.scale;
        let pointer = stage.pointer();
        let toward = pointer
            .map(|p| screen_to_ground(vec2(((p.0 - at.0) / reach) as f32, ((p.1 - at.1) / reach) as f32)));
        let travel = pet.update(elapsed, Input { pointer: toward, clicked: stage.clicked() });
        let step: Vec2 = ground_to_screen(travel.extend(0.0));
        if travel != Vec2::ZERO {
            at = desk.walk(at, (step.x as f64 * reach, step.y as f64 * reach), pointer);
        }
        if settings.sound {
            let heard = pet.sounds().next();
            if let Some(s) = heard {
                stage.sound(voice::wav(&voice::speak(pet.species, s)));
            }
        } else {
            pet.sounds();
        }

        let scale = (reach * screen.density) as f32;
        canvas.fit(scale);
        let left = at.0 - canvas.anchor.x as f64 / screen.density;
        let top = at.1 - canvas.anchor.y as f64 / screen.density;
        canvas.nudge = vec2(
            ((left - left.floor()) * screen.density) as f32,
            ((top - top.floor()) * screen.density) as f32,
        );
        let picture = Picture {
            pose: pet.pose(),
            look: settings.look,
            left,
            top,
            scale,
            puffs: pet.has_puffs(),
            second: chores,
        };
        if shown.as_ref().is_none_or(|s| picture.differs(s)) {
            pet.draw(&mut canvas, scale, settings.look.outline);
            stage.show(&Frame {
                canvas: &canvas,
                left: left.floor() as i32,
                top: top.floor() as i32,
                screen,
            })?;
            shown = Some(picture);
        }
        let pace = Duration::from_secs_f32(1.0 / pet.wanted_fps().min(settings.max_fps));
        next = (next + pace).max(now);
    }
}

struct Borrowed;

impl Drop for Borrowed {
    fn drop(&mut self) {
        let _ = pointer::take_off();
    }
}

fn point(cursor: Option<Cursor>) {
    if let Err(e) = cursor.map_or_else(pointer::forget, pointer::put_on) {
        eprintln!("pitterpat: {e}");
    }
}

struct Picture {
    pose: Pose,
    look: Look,
    left: f64,
    top: f64,
    scale: f32,
    puffs: bool,
    second: Instant,
}

impl Picture {
    fn differs(&self, from: &Picture) -> bool {
        self.puffs
            || from.puffs
            || (self.look, self.scale, self.second) != (from.look, from.scale, from.second)
            || (self.left - from.left).abs() + (self.top - from.top).abs() > 0.1
            || self.pose.apart(&from.pose) * self.scale > VISIBLE_PIXELS
    }
}

fn hatch(s: &Settings, seed: u32) -> Pet {
    let mut pet = Pet::new(s.look.species, s.look.coat, s.look.accessory, seed);
    pet.temper = temper(s);
    pet
}

fn temper(s: &Settings) -> Temper {
    Temper { speed: s.speed, nap_after: s.nap_after }
}

fn adopt(pet: &mut Pet, old: &Settings, new: &Settings, seed: u32) {
    if old.look.species != new.look.species {
        *pet = hatch(new, seed);
    } else if (old.look.coat, old.look.accessory) != (new.look.coat, new.look.accessory) {
        pet.dress(new.look.coat, new.look.accessory);
    }
    pet.temper = temper(new);
}

fn start(desk: &crate::desk::Desk, pointer: Option<(f64, f64)>) -> (f64, f64) {
    let home = desk.screens.first().map_or((400.0, 400.0), |s| (s.x + s.w * 0.5, s.y + s.h * 0.6));
    match pointer {
        Some(p) => desk.settle(p.0 + 160.0, p.1 + 80.0),
        None => home,
    }
}

fn refresh_tray(stage: &mut dyn Stage, s: &Settings) {
    stage.tray(menu::build(s), menu::icon(s.look, ICON), ICON);
}
