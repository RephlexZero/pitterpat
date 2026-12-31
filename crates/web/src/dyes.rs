use crate::page::{Shared, document, find, make, on, refresh};
use pitterpat_core::dye::{Tone, parse};
use pitterpat_core::look::Look;
use web_sys::{Element, HtmlElement, HtmlInputElement};

const ROWS: [(&str, &[Tone]); 2] = [("coat-dyes", &Tone::COAT), ("wear-dyes", &Tone::ACCESSORY)];

fn name(tone: Tone) -> &'static str {
    match tone {
        Tone::Main | Tone::Wear => "Main colour",
        Tone::Pale => "Pale parts",
        Tone::Marks => "Markings",
        Tone::Detail => "Details",
        Tone::Trim => "Trim",
    }
}

fn input_id(tone: Tone) -> String {
    format!("dye-{}", tone.id())
}

fn wash_id(row: &str) -> String {
    format!("{row}-wash")
}

pub fn offer(page: &Shared) {
    for (row, tones) in ROWS {
        let place: Element = find(row);
        for &tone in tones {
            let input: HtmlInputElement = make("input");
            input.set_type("color");
            input.set_id(&input_id(tone));
            let (p, picked) = (page.clone(), input.clone());
            on(&input, "input", move |_: web_sys::Event| {
                if let Some(hex) = parse(&picked.value()) {
                    p.borrow_mut().look.dyes.put(tone, hex);
                }
            });
            let p = page.clone();
            on(&input, "change", move |_: web_sys::Event| refresh(&p));
            let label: HtmlElement = make("label");
            let _ = label.append_child(&input);
            let _ = label.append_with_str_1(name(tone));
            let _ = place.append_child(&label);
        }
        let wash: HtmlElement = make("button");
        let _ = wash.set_attribute("type", "button");
        wash.set_id(&wash_id(row));
        wash.set_class_name("quiet");
        wash.set_text_content(Some("Original colours"));
        let p = page.clone();
        on(&wash, "click", move |_: web_sys::Event| {
            p.borrow_mut().look.dyes.wash(tones);
            refresh(&p);
        });
        let _ = place.append_child(&wash);
    }
}

pub fn show(look: Look, colours: [Option<u32>; Tone::ALL.len()]) {
    for (row, tones) in ROWS {
        for &tone in tones {
            let input: HtmlInputElement = find(&input_id(tone));
            let colour = colours[tone as usize];
            if let Some(label) = input.parent_element() {
                hide(&label, colour.is_none());
            }
            if let Some(hex) = colour {
                input.set_value(&format!("#{hex:06x}"));
            }
        }
        let wash: Element = find(&wash_id(row));
        let had_focus = document().active_element().is_some_and(|a| a == wash);
        hide(&wash, !look.dyes.has_any(tones));
        if had_focus {
            let _ = find::<HtmlElement>(&input_id(tones[0])).focus();
        }
    }
}

fn hide(element: &Element, hidden: bool) {
    let _ = element.toggle_attribute_with_force("hidden", hidden);
}
