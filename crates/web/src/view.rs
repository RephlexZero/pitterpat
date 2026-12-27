use js_sys::Array;
use wasm_bindgen::{JsCast, JsValue, prelude::Closure};
use web_sys::{
    HtmlCanvasElement, HtmlElement, ImageBitmap, ImageBitmapRenderingContext, MessageEvent, Worker,
    WorkerOptions, WorkerType,
};

pub struct View {
    pub element: HtmlCanvasElement,
    context: ImageBitmapRenderingContext,
    size: (f64, f64),
}

impl View {
    pub fn new(element: HtmlCanvasElement) -> Option<View> {
        let context = element.get_context("bitmaprenderer").ok()??.dyn_into().ok()?;
        Some(View { element, context, size: (0.0, 0.0) })
    }

    pub fn show(&self, picture: &ImageBitmap) {
        self.context.transfer_from_image_bitmap(picture);
    }

    pub fn settle(&self) {
        let Some(area) = self.element.parent_element().map(|e| e.get_bounding_client_rect()) else {
            return;
        };
        move_to(&self.element, snap(area.left()) - area.left(), snap(area.top()) - area.top());
    }

    pub fn fit(&mut self, wide: f64, tall: f64) {
        if (self.size.0 - wide).abs() > 0.01 || (self.size.1 - tall).abs() > 0.01 {
            self.size = (wide, tall);
            let style = self.element.style();
            let _ = style.set_property("width", &format!("{wide}px"));
            let _ = style.set_property("height", &format!("{tall}px"));
        }
    }
}

pub struct Helper {
    worker: Worker,
    pub ready: bool,
}

impl Helper {
    pub fn hire(hear: impl FnMut(MessageEvent) + 'static) -> Option<Helper> {
        let document = web_sys::window()?.document()?;
        let link = |which: &str| document.query_selector(which).ok()??.get_attribute("href");
        let at = format!(
            "worker.js?js={}&wasm={}",
            link("link[rel=modulepreload]")?,
            link("link[rel=preload][as=fetch]")?
        );
        let options = WorkerOptions::new();
        options.set_type(WorkerType::Module);
        let worker = Worker::new_with_options(&at, &options).ok()?;
        let hear = Closure::<dyn FnMut(MessageEvent)>::new(hear);
        worker.set_onmessage(Some(hear.as_ref().unchecked_ref()));
        hear.forget();
        Some(Helper { worker, ready: false })
    }

    pub fn tell(&self, parts: &[JsValue]) {
        let _ = self.worker.post_message(&parts.iter().collect::<Array>());
    }
}

fn snap(v: f64) -> f64 {
    let density = web_sys::window().map_or(1.0, |w| w.device_pixel_ratio());
    (v * density).round() / density
}

pub fn move_to(element: &HtmlElement, x: f64, y: f64) {
    let _ = element.style().set_property("transform", &format!("translate({x:.4}px,{y:.4}px)"));
}
