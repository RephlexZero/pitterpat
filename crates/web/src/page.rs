use crate::view::View;
use crate::words::{Animal, SIZES, STAGES, SYSTEMS, label, short_code, wear_command};
use pitterpat_core::cursor::{Colour, Cursor, Shape};
use pitterpat_core::gaits::trained;
use pitterpat_core::glam::{Vec3, vec2};
use pitterpat_core::look::Look;
use pitterpat_core::model::Model;
use pitterpat_core::moves::Mood;
use pitterpat_core::pet::{Input, Pet};
use pitterpat_core::policy::Policy;
use pitterpat_core::raster::{Outline, ground_to_screen, screen_to_ground};
use pitterpat_core::species::{Species, rgb};
use pitterpat_core::wear::Accessory;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{Document, Element, HtmlCanvasElement, HtmlElement, PointerEvent, Window};

const BIG: f32 = 560.0;
const BIG_GRAIN: f32 = 0.014;
const LANE: f32 = 82.0;

struct Actor {
    pet: Pet,
    view: View,
    due: f64,
    last: f64,
}

impl Actor {
    fn new(pet: Pet, element: HtmlCanvasElement) -> Option<Actor> {
        Some(Actor { pet, view: View::new(element)?, due: 0.0, last: 0.0 })
    }

    fn ready(&mut self, now: f64) -> Option<f32> {
        if now + 2.0 < self.due {
            return None;
        }
        let elapsed = ((now - self.last) / 1000.0).clamp(0.0, 1.0) as f32;
        self.last = now;
        self.due = now + 1000.0 / f64::from(self.pet.wanted_fps());
        Some(elapsed)
    }
}

struct Runner {
    actor: Actor,
    at: f32,
}

struct Page {
    look: Look,
    cursor: Option<Cursor>,
    small: Actor,
    big: Actor,
    runners: Vec<Runner>,
    at: (f64, f64),
    pointer: Option<(f64, f64)>,
    clicked: bool,
    still: bool,
}

type Shared = Rc<RefCell<Page>>;
type Frame = Closure<dyn FnMut(f64)>;

fn window() -> Window {
    web_sys::window().expect("runs in a browser")
}

fn document() -> Document {
    window().document().expect("has a document")
}

fn find<T: JsCast>(id: &str) -> T {
    document()
        .get_element_by_id(id)
        .and_then(|e| e.dyn_into().ok())
        .unwrap_or_else(|| panic!("#{id} is on the page"))
}

fn make<T: JsCast>(tag: &str) -> T {
    document()
        .create_element(tag)
        .ok()
        .and_then(|e| e.dyn_into().ok())
        .unwrap_or_else(|| panic!("can make a {tag}"))
}

fn on<E: wasm_bindgen::convert::FromWasmAbi + 'static>(
    target: &web_sys::EventTarget,
    name: &str,
    run: impl FnMut(E) + 'static,
) {
    let handler = Closure::<dyn FnMut(E)>::new(run);
    let _ = target.add_event_listener_with_callback(name, handler.as_ref().unchecked_ref());
    handler.forget();
}

fn size_of_view() -> (f64, f64) {
    let get = |v: Result<JsValue, JsValue>| v.ok().and_then(|v| v.as_f64()).unwrap_or(800.0);
    (get(window().inner_width()), get(window().inner_height()))
}

fn density() -> f64 {
    window().device_pixel_ratio().clamp(1.0, 3.0)
}

fn small_pet(look: Look) -> Pet {
    Pet::new(look.species, look.coat, look.accessory, 7)
}

fn big_pet(look: Look) -> Pet {
    Pet::with_grain(look.species, look.coat, look.accessory, 11, BIG_GRAIN)
}

pub fn open() {
    let hash = window().location().hash().unwrap_or_default();
    let look = Look::parse(hash.trim_start_matches('#')).unwrap_or_default();
    let (Some(small), Some(big)) =
        (Actor::new(small_pet(look), find("pet")), Actor::new(big_pet(look), find("big")))
    else {
        return;
    };
    let calm =
        window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches());
    let (w, h) = size_of_view();
    let page = Rc::new(RefCell::new(Page {
        look,
        cursor: None,
        small,
        big,
        runners: Vec::new(),
        at: (w * 0.46, h * 0.42),
        pointer: None,
        clicked: false,
        still: calm,
    }));
    listen(&page);
    offer_animals(&page);
    offer_systems();
    offer_copying();
    refresh(&page);
    race(&page);
    animate(page);
}

fn listen(page: &Shared) {
    for name in ["pointermove", "pointerdown"] {
        let p = page.clone();
        on(&window(), name, move |e: PointerEvent| {
            let mut p = p.borrow_mut();
            p.pointer = Some((e.client_x().into(), e.client_y().into()));
            p.clicked |= e.type_() == "pointerdown";
        });
    }
    let still: HtmlElement = find("still");
    let p = page.clone();
    let show = move |on: bool| {
        let b: HtmlElement = find("still");
        b.set_text_content(Some(if on { "Let it follow" } else { "Keep it still" }));
        let _ = b.set_attribute("aria-pressed", if on { "true" } else { "false" });
    };
    show(page.borrow().still);
    on(&still, "click", move |_: web_sys::Event| {
        let mut p = p.borrow_mut();
        p.still = !p.still;
        show(p.still);
    });
    let p = page.clone();
    on(&find::<HtmlElement>("again"), "click", move |_: web_sys::Event| race(&p));
    let p = page.clone();
    on(&find::<HtmlElement>("stl"), "click", move |_: web_sys::Event| {
        let look = p.borrow().look;
        let data = Model::build_at(look.species, look.coat, look.accessory, 0.012).stl(60.0);
        save(&format!("{}.stl", look.species.id()), &data);
    });
}

fn save(name: &str, data: &[u8]) {
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(data));
    let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence(&parts) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    let link: web_sys::HtmlAnchorElement = make("a");
    link.set_href(&url);
    link.set_download(name);
    link.click();
    let _ = web_sys::Url::revoke_object_url(&url);
}

fn offer_animals(page: &Shared) {
    let sheet: Element = find("animals");
    for (i, species) in Species::ALL.into_iter().enumerate() {
        let canvas: HtmlCanvasElement = make("canvas");
        let _ = canvas.set_attribute("aria-hidden", "true");
        let button = choice(page, Animal::of(species).name, move |l| {
            if l.species != species {
                *l = Look { species, coat: 0, ..*l };
            }
        });
        let _ = button.set_attribute("data-id", species.id());
        let _ = button.prepend_with_node_1(&canvas);
        let _ = sheet.append_child(&button);
        let draw = Closure::once_into_js(move || {
            let side = (120.0 * density()).round() as u32;
            if let Some(mut v) = View::new(canvas) {
                v.portrait(&Pet::new(species, 0, Accessory::None, 3), side);
            }
        });
        let _ = window()
            .set_timeout_with_callback_and_timeout_and_arguments_0(draw.unchecked_ref(), 60 + 40 * i as i32);
    }
}

fn choice(page: &Shared, text: &str, change: impl Fn(&mut Look) + 'static) -> HtmlElement {
    let button: HtmlElement = make("button");
    let _ = button.set_attribute("type", "button");
    let _ = button.append_with_str_1(text);
    let page = page.clone();
    on(&button, "click", move |_: web_sys::Event| {
        change(&mut page.borrow_mut().look);
        dress(&page);
        refresh(&page);
    });
    button
}

fn dress(page: &Shared) {
    let mut guard = page.borrow_mut();
    let p = &mut *guard;
    let look = p.look;
    for (actor, make) in [(&mut p.small, small_pet as fn(Look) -> Pet), (&mut p.big, big_pet)] {
        if actor.pet.species == look.species {
            actor.pet.dress(look.coat, look.accessory);
        } else {
            actor.pet = make(look);
        }
    }
    let new_race = p.runners.first().is_some_and(|r| r.actor.pet.species != look.species);
    drop(guard);
    if new_race {
        race(page);
    }
}

fn refresh(page: &Shared) {
    let look = page.borrow().look;
    let animal = Animal::of(look.species);
    if let Some(body) = document().body() {
        let _ = body.style().set_property("--ground", animal.ground);
    }
    let code = short_code(look);
    let cursor = page.borrow().cursor;
    find::<Element>("wear").set_text_content(Some(&wear_command(look, cursor)));
    point(cursor);
    if let Ok(history) = window().history() {
        let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&format!("#{code}")));
    }
    let _ = find::<Element>("big")
        .set_attribute("aria-label", &format!("A {} {}", look.coat_name(), look.species.id()));

    let buttons = document().query_selector_all("#animals button").ok();
    for i in 0..buttons.as_ref().map_or(0, |b| b.length()) {
        if let Some(b) = buttons.as_ref().and_then(|b| b.item(i)).and_then(|b| b.dyn_into::<Element>().ok()) {
            press(&b, b.get_attribute("data-id").as_deref() == Some(look.species.id()));
        }
    }

    let fill = |id: &str, options: Vec<(HtmlElement, bool)>| {
        let row: Element = find(id);
        let had_focus =
            document().active_element().filter(|a| row.contains(Some(a))).and_then(|a| a.text_content());
        row.set_text_content(None);
        for (button, on) in options {
            press(&button, on);
            let _ = row.append_child(&button);
            if had_focus.is_some() && had_focus == button.text_content() {
                let _ = button.focus();
            }
        }
    };
    let coats = look.species.blueprint().coats;
    fill(
        "coats",
        coats
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let button = choice(page, &label(c.name), move |l| l.coat = i);
                let _ = button.prepend_with_node_1(&swatch(rgb(c.fur)));
                (button, i == look.coat % coats.len())
            })
            .collect(),
    );
    fill(
        "wears",
        Accessory::ALL
            .into_iter()
            .map(|a| {
                let name = if a == Accessory::None { "Nothing".into() } else { label(a.id()) };
                (choice(page, &name, move |l| l.accessory = a), a == look.accessory)
            })
            .collect(),
    );
    fill(
        "sizes",
        SIZES
            .into_iter()
            .map(|(name, px)| (choice(page, name, move |l| l.size = px), px == look.size))
            .collect(),
    );
    fill(
        "outlines",
        Outline::ALL
            .into_iter()
            .map(|o| (choice(page, &label(o.id()), move |l| l.outline = o), o == look.outline))
            .collect(),
    );
    let aim = |to: Option<Cursor>, text: &str| {
        let button: HtmlElement = make("button");
        let _ = button.set_attribute("type", "button");
        button.set_text_content(Some(text));
        let page = page.clone();
        on(&button, "click", move |_: web_sys::Event| {
            page.borrow_mut().cursor = to;
            refresh(&page);
        });
        button
    };
    let colour = cursor.map_or(Colour::Coral, |c| c.colour);
    let mut shapes = vec![(aim(None, "Normal"), cursor.is_none())];
    shapes.extend(Shape::ALL.into_iter().map(|shape| {
        let to = Cursor { shape, colour };
        (aim(Some(to), &label(shape.id())), cursor == Some(to))
    }));
    fill("cursors", shapes);
    let shape = cursor.map_or(Shape::Chevron, |c| c.shape);
    fill(
        "colours",
        Colour::ALL
            .into_iter()
            .filter(|_| cursor.is_some())
            .map(|colour| {
                let to = Cursor { shape, colour };
                let button = aim(Some(to), &label(colour.id()));
                let _ = button.prepend_with_node_1(&swatch(rgb(colour.hex())));
                (button, cursor == Some(to))
            })
            .collect(),
    );
    let row: Element = find("moods");
    row.set_text_content(None);
    for (mood, name) in animal.moods() {
        let button: HtmlElement = make("button");
        let _ = button.set_attribute("type", "button");
        button.set_text_content(Some(name));
        let page = page.clone();
        on(&button, "click", move |_: web_sys::Event| perform(&page, mood));
        let _ = row.append_child(&button);
    }
}

fn swatch(colour: Vec3) -> HtmlElement {
    let dot: HtmlElement = make("span");
    dot.set_class_name("swatch");
    let v = (colour * 255.0).as_uvec3();
    let _ = dot.style().set_property("background", &format!("rgb({} {} {})", v.x, v.y, v.z));
    dot
}

fn point(cursor: Option<Cursor>) {
    let Some(root) = document().document_element().and_then(|e| e.dyn_into::<HtmlElement>().ok()) else {
        return;
    };
    let picture = cursor.and_then(|c| {
        let art = c.art(32);
        let mut view = View::new(make("canvas"))?;
        view.still(&art.pixels, art.side);
        let url = view.element.to_data_url().ok()?;
        Some(format!("url({url}) {} {}, auto", art.hot.0, art.hot.1))
    });
    let _ = match picture {
        Some(p) => root.style().set_property("--cursor", &p),
        None => root.style().remove_property("--cursor").map(|_| ()),
    };
}

fn perform(page: &Shared, mood: Mood) {
    let mut p = page.borrow_mut();
    p.clicked = false;
    p.small.pet.start(mood);
    p.big.pet.start(mood);
}

fn press(button: &Element, on: bool) {
    let _ = button.set_attribute("aria-pressed", if on { "true" } else { "false" });
}

fn offer_systems() {
    let agent = window().navigator().user_agent().unwrap_or_default();
    let here = if agent.contains("Windows") {
        "windows"
    } else if agent.contains("Mac") {
        "mac"
    } else {
        "linux"
    };
    let choose = |id: &str| {
        let system = SYSTEMS.iter().find(|s| s.id == id).unwrap_or(&SYSTEMS[2]);
        find::<Element>("how").set_text_content(Some(system.how));
        find::<Element>("command").set_text_content(Some(system.command));
        let link =
            format!("https://github.com/RephlexZero/pitterpat/releases/latest/download/{}", system.file);
        let file: Element = find("file");
        let _ = file.set_attribute("href", &link);
        file.set_text_content(Some(&format!("Download {}", system.file)));
        for s in &SYSTEMS {
            if let Ok(Some(b)) = document().query_selector(&format!("[data-os={}]", s.id)) {
                press(&b, s.id == system.id);
            }
        }
    };
    choose(here);
    for s in &SYSTEMS {
        if let Ok(Some(b)) = document().query_selector(&format!("[data-os={}]", s.id)) {
            on(&b, "click", move |_: web_sys::Event| choose(s.id));
        }
    }
}

fn offer_copying() {
    let buttons = document().query_selector_all("[data-copy]").ok();
    for i in 0..buttons.as_ref().map_or(0, |b| b.length()) {
        let Some(button) =
            buttons.as_ref().and_then(|b| b.item(i)).and_then(|b| b.dyn_into::<Element>().ok())
        else {
            continue;
        };
        let target = button.clone();
        on(&target, "click", move |_: web_sys::Event| {
            let button = button.clone();
            spawn_local(async move {
                let source = button.get_attribute("data-copy").unwrap_or_default();
                let text = find::<Element>(&source).text_content().unwrap_or_default();
                let done = JsFuture::from(window().navigator().clipboard().write_text(&text)).await;
                button.set_text_content(Some(if done.is_ok() { "Copied" } else { "Select it" }));
                let reset = Closure::once_into_js(move || button.set_text_content(Some("Copy")));
                let _ = window()
                    .set_timeout_with_callback_and_timeout_and_arguments_0(reset.unchecked_ref(), 1600);
            });
        });
    }
}

async fn stage(species: Species, index: usize) -> Option<Policy> {
    if index + 1 == STAGES.len() {
        return Some(trained(species));
    }
    let url = format!("gaits/{}.stage{index}.gait", species.id());
    let reply: web_sys::Response =
        JsFuture::from(window().fetch_with_str(&url)).await.ok()?.dyn_into().ok()?;
    let body = JsFuture::from(reply.array_buffer().ok()?).await.ok()?;
    Policy::decode(&js_sys::Uint8Array::new(&body).to_vec())
}

fn race(page: &Shared) {
    let page = page.clone();
    spawn_local(async move {
        let look = page.borrow().look;
        let mut policies = Vec::new();
        for i in 0..STAGES.len() {
            policies.extend(stage(look.species, i).await.map(|p| (i, p)));
        }
        if page.borrow().look.species != look.species {
            return;
        }
        let lanes: Element = find("lanes");
        lanes.set_text_content(None);
        let mut runners = Vec::new();
        for (i, policy) in policies {
            let lane: Element = make("li");
            let name: Element = make("span");
            name.set_text_content(Some(STAGES[i]));
            let canvas: HtmlCanvasElement = make("canvas");
            let _ = canvas.set_attribute("aria-hidden", "true");
            let _ = lane.append_child(&name);
            let _ = lane.append_child(&canvas);
            let _ = lanes.append_child(&lane);
            let mut pet = Pet::new(look.species, look.coat, look.accessory, 21 + i as u32);
            pet.set_policy(policy);
            pet.set_off();
            if let Some(actor) = Actor::new(pet, canvas) {
                runners.push(Runner { actor, at: 0.0 });
            }
        }
        page.borrow_mut().runners = runners;
    });
}

fn animate(page: Shared) {
    let next: Rc<RefCell<Option<Frame>>> = Rc::default();
    let again = next.clone();
    *next.borrow_mut() = Some(Closure::new(move |now: f64| {
        tick(&mut page.borrow_mut(), now);
        if let Some(f) = again.borrow().as_ref() {
            let _ = window().request_animation_frame(f.as_ref().unchecked_ref());
        }
    }));
    if let Some(f) = next.borrow().as_ref() {
        let _ = window().request_animation_frame(f.as_ref().unchecked_ref());
    }
}

fn move_to(element: &HtmlElement, x: f64, y: f64) {
    let _ = element.style().set_property("transform", &format!("translate({x:.2}px,{y:.2}px)"));
}

fn tick(p: &mut Page, now: f64) {
    let (w, h) = size_of_view();
    let density = density();
    let outline = p.look.outline;
    let clicked = std::mem::take(&mut p.clicked);

    if let Some(elapsed) = p.small.ready(now) {
        let scale = p.look.pixels_per_unit();
        let pointer = p
            .pointer
            .filter(|_| !p.still)
            .map(|q| screen_to_ground(vec2((q.0 - p.at.0) as f32, (q.1 - p.at.1) as f32) / scale));
        let travel = p.small.pet.update(elapsed, Input { pointer, clicked });
        p.small.pet.sounds();
        let step = ground_to_screen(travel.extend(0.0)) * scale;
        p.at.0 = (p.at.0 + f64::from(step.x)).clamp(8.0, w - 8.0);
        p.at.1 = (p.at.1 + f64::from(step.y)).clamp(8.0, h - 8.0);
        p.small.view.pet(&p.small.pet, scale, density, outline);
        let anchor = p.small.view.canvas.anchor.as_dvec2() / density;
        move_to(&p.small.view.element, p.at.0 - anchor.x, p.at.1 - anchor.y);
    } else {
        p.clicked |= clicked;
    }

    let area = p.big.view.element.get_bounding_client_rect();
    if area.bottom() > 0.0
        && let Some(elapsed) = p.big.ready(now)
    {
        let from = (area.left() + area.width() * 0.5, area.top() + area.height() * 0.74);
        let pointer = p.pointer.map(|q| {
            let toward = screen_to_ground(vec2((q.0 - from.0) as f32, (q.1 - from.1) as f32) / BIG);
            toward.clamp_length_max(0.55)
        });
        let pointer = pointer.or(Some(vec2(-0.35, -0.45)));
        p.big.pet.update(elapsed, Input { pointer, clicked: false });
        p.big.pet.sounds();
        p.big.pet.draw(&mut p.big.view.canvas, BIG, outline);
        p.big.view.fluid();
    }

    for r in &mut p.runners {
        let Some(lane) = r.actor.view.element.parent_element() else {
            continue;
        };
        let area = lane.get_bounding_client_rect();
        if area.bottom() < 0.0 || area.top() > h {
            r.actor.last = now;
            continue;
        }
        let Some(elapsed) = r.actor.ready(now) else {
            continue;
        };
        let finish = (area.width() as f32 * 0.93 - LANE) / LANE;
        let left = finish - r.at;
        let pointer = Some(if left > 0.0 { vec2(left + 0.45, 0.0) } else { vec2(0.3, -0.4) });
        r.at += r.actor.pet.update(elapsed, Input { pointer, clicked: false }).x;
        r.at = r.at.clamp(-0.3, finish + 0.2);
        r.actor.pet.sounds();
        r.actor.view.pet(&r.actor.pet, LANE, density, outline);
        let anchor = r.actor.view.canvas.anchor.as_dvec2() / density;
        let x = f64::from((r.at + 0.75) * LANE) - anchor.x;
        move_to(&r.actor.view.element, x, area.height() * 0.84 - anchor.y);
    }
}
