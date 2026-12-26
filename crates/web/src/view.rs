use pitterpat_core::pet::Pet;
use pitterpat_core::raster::{Canvas, Outline};
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

pub struct View {
    pub element: HtmlCanvasElement,
    context: CanvasRenderingContext2d,
    pub canvas: Canvas,
    bytes: Vec<u8>,
}

impl View {
    pub fn new(element: HtmlCanvasElement) -> Option<View> {
        let context = element.get_context("2d").ok()??.dyn_into().ok()?;
        Some(View { element, context, canvas: Canvas::default(), bytes: Vec::new() })
    }

    pub fn pet(&mut self, pet: &Pet, scale: f32, density: f64, outline: Outline) {
        pet.draw(&mut self.canvas, scale * density as f32, outline);
        self.present();
        let style = self.element.style();
        let _ = style.set_property("width", &format!("{}px", self.canvas.width as f64 / density));
        let _ = style.set_property("height", &format!("{}px", self.canvas.height as f64 / density));
    }

    pub fn portrait(&mut self, pet: &Pet, side: u32) {
        pet.draw_portrait(&mut self.canvas, side as f32 * 0.84, Outline::Sticker);
        let [x0, y0, x1, y1] = self.canvas.solid_bounds();
        let (wide, tall) = (self.canvas.width, side as usize);
        let left = ((x0 + x1) / 2) as i64 - i64::from(side) / 2;
        let top = (y0 + y1) as i64 / 2 - i64::from(side) / 2;
        self.bytes.clear();
        for y in 0..tall as i64 {
            for x in 0..i64::from(side) {
                let (sx, sy) = (left + x, top + y);
                let inside = sx >= 0 && sy >= 0 && sx < wide as i64 && sy < self.canvas.height as i64;
                let p = if inside { self.canvas.pixels[sy as usize * wide + sx as usize] } else { 0 };
                self.bytes.extend(straight(p));
            }
        }
        self.put(side, side);
    }

    pub fn still(&mut self, pixels: &[u32], side: usize) {
        self.bytes.clear();
        self.bytes.extend(pixels.iter().flat_map(|p| straight(*p)));
        self.put(side as u32, side as u32);
    }

    pub fn fluid(&mut self) {
        self.present();
    }

    fn present(&mut self) {
        self.bytes.clear();
        self.bytes.extend(self.canvas.pixels.iter().flat_map(|p| straight(*p)));
        self.put(self.canvas.width as u32, self.canvas.height as u32);
    }

    fn put(&self, width: u32, height: u32) {
        if self.element.width() != width || self.element.height() != height {
            self.element.set_width(width);
            self.element.set_height(height);
        }
        if let Ok(image) = ImageData::new_with_u8_clamped_array_and_sh(Clamped(&self.bytes), width, height) {
            let _ = self.context.put_image_data(&image, 0.0, 0.0);
        }
    }
}

fn straight(p: u32) -> [u8; 4] {
    let [r, g, b, a] = p.to_le_bytes();
    if a == 0 || a == 255 {
        return [r, g, b, a];
    }
    let whole = |v: u8| (u32::from(v) * 255 / u32::from(a)).min(255) as u8;
    [whole(r), whole(g), whole(b), a]
}
