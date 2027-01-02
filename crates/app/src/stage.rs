use crate::desk::{Desk, Screen};
use crate::menu::{Item, Order};
use crate::need::Need;
use pitterpat_core::raster::Canvas;
use std::time::Duration;

pub type Failure = Box<dyn std::error::Error>;

pub const FILMS: bool = cfg!(windows);

pub struct Frame<'a> {
    pub canvas: &'a Canvas,
    pub left: i32,
    pub top: i32,
    pub screen: Screen,
}

pub fn bgra(p: u32) -> u32 {
    (p & 0xFF00_FF00) | ((p & 0xFF) << 16) | ((p >> 16) & 0xFF)
}

#[cfg(not(windows))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Patch {
    pub left: usize,
    pub top: usize,
    pub right: usize,
    pub bottom: usize,
}

#[cfg(not(windows))]
impl Patch {
    pub fn whole(canvas: &Canvas) -> Patch {
        Patch { left: 0, top: 0, right: canvas.width, bottom: canvas.height }
    }

    pub fn drawn(canvas: &Canvas) -> Patch {
        let [left, top, right, bottom] = canvas.bounds();
        Patch { left, top, right: right.max(left), bottom: bottom.max(top) }
    }

    pub fn since(before: Option<Patch>, canvas: &Canvas) -> Patch {
        let Some(before) = before else { return Patch::whole(canvas) };
        let now = Patch::drawn(canvas);
        Patch {
            left: before.left.min(now.left),
            top: before.top.min(now.top),
            right: before.right.max(now.right),
            bottom: before.bottom.max(now.bottom),
        }
    }

    #[cfg(any(target_os = "linux", test))]
    pub fn wide(self) -> usize {
        self.right - self.left
    }

    #[cfg(any(target_os = "linux", test))]
    pub fn tall(self) -> usize {
        self.bottom - self.top
    }

    pub fn rows(self, canvas: &Canvas) -> impl Iterator<Item = &[u32]> {
        (self.top..self.bottom).map(move |y| &canvas.pixels[y * canvas.width..][self.left..self.right])
    }

    #[cfg(target_os = "linux")]
    pub fn bytes(self, canvas: &Canvas, into: &mut Vec<u8>) {
        into.resize(self.wide() * self.tall() * 4, 0);
        for (to, from) in into.as_chunks_mut::<4>().0.iter_mut().zip(self.rows(canvas).flatten()) {
            *to = bgra(*from).to_le_bytes();
        }
    }
}

pub trait Stage {
    fn desk(&mut self) -> Desk;
    fn pointer(&mut self) -> Option<(f64, f64)>;
    fn clicked(&mut self) -> bool;
    fn held(&self) -> bool;
    fn scrolled(&mut self) -> f32;
    fn show(&mut self, frame: &Frame) -> Result<(), Failure>;
    fn hide(&mut self);
    fn film(&mut self, _on: bool) {}
    fn needs(&self) -> Vec<Need> {
        Vec::new()
    }
    fn tray(&mut self, items: Vec<Item>, icon: Vec<u32>, side: usize);
    fn orders(&mut self) -> Vec<Order>;
    fn wait(&mut self, time: Duration) -> Result<(), Failure>;
    fn sound(&mut self, wav: Vec<u8>);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(not(windows))]
    use pitterpat_core::{
        animals::Species,
        glam::vec2,
        pet::{Input, Pet},
        raster::Outline,
        wear::Accessory,
    };

    #[test]
    fn colours_swap_red_and_blue_and_keep_alpha() {
        assert_eq!(bgra(0x80_11_22_33), 0x80_33_22_11);
    }

    #[test]
    #[cfg(not(windows))]
    fn sending_only_what_changed_leaves_the_same_picture() {
        let mut canvas = Canvas::default();
        let mut pet = Pet::new(Species::Fox, 0, Accessory::None, 3);
        let mut pages = [const { (Vec::new(), None) }; 2];
        let mut spared = 0;
        for frame in 0..240 {
            if frame == 120 {
                pet.hide();
            }
            let pointer = Some(vec2(4.0, if frame < 60 { 3.0 } else { -3.0 }));
            pet.update(1.0 / 60.0, Input { pointer, ..Input::default() });
            pet.draw(&mut canvas, 64.0, Outline::Sticker, true);
            let (page, before) = &mut pages[frame % 2];
            page.resize(canvas.pixels.len(), 0);
            let patch = Patch::since(*before, &canvas);
            for (y, row) in (patch.top..).zip(patch.rows(&canvas)) {
                page[y * canvas.width + patch.left..][..patch.wide()].copy_from_slice(row);
            }
            *before = Some(Patch::drawn(&canvas));
            assert!(*page == canvas.pixels, "picture {frame}");
            spared += canvas.pixels.len() - patch.wide() * patch.tall();
        }
        assert!(spared > canvas.pixels.len() * 240 / 3, "only {spared} pixels were spared");
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn bytes_are_in_the_order_that_linux_desktops_read() {
        let mut canvas = Canvas::for_scale(1.0);
        canvas.pixels.fill(0x80_11_22_33);
        let mut bytes = vec![9; 100];
        Patch { left: 1, top: 1, right: 3, bottom: 2 }.bytes(&canvas, &mut bytes);
        assert_eq!(bytes, [0x11, 0x22, 0x33, 0x80].repeat(2));
    }
}
