#[cfg(target_arch = "wasm32")]
mod page;
#[cfg(target_arch = "wasm32")]
mod view;
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
mod words;

#[cfg(target_arch = "wasm32")]
fn main() {
    page::open();
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    println!("the website is built with `trunk serve` from crates/web");
    println!("{} animals, {} systems", words::ANIMALS.len(), words::SYSTEMS.len());
}
