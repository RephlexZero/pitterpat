use pitterpat_core::gaits;
use pitterpat_core::link::GAITS;
use std::borrow::Cow;

include!(concat!(env!("OUT_DIR"), "/page.rs"));

pub const RULES: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self'; \
    style-src 'self'; font-src 'self'; img-src 'self' data:; connect-src 'self'; base-uri 'none'; \
    form-action 'none'; frame-ancestors 'none'";
const NOT_BUILT: &str = "<!doctype html><title>Pitterpat settings</title>\
    <p>This copy of Pitterpat was built without its settings page. \
    Run <code>trunk build --config crates/web/Settings.toml</code> and build it again.";

pub fn file(name: &str) -> Option<(&'static str, Cow<'static, [u8]>)> {
    let name = if name.is_empty() { "index.html" } else { name };
    if name == GAITS {
        return Some((kind(name), gaits::pack().into()));
    }
    let known = FILES.iter().find(|(known, _)| *known == name).map(|(_, bytes)| *bytes);
    let missing = (FILES.is_empty() && name == "index.html").then_some(NOT_BUILT.as_bytes());
    Some((kind(name), known.or(missing)?.into()))
}

fn kind(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or_default() {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css",
        "js" => "text/javascript",
        "wasm" => "application/wasm",
        "png" => "image/png",
        "woff2" => "font/woff2",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOST: usize = 1_300_000;

    #[test]
    fn a_published_copy_always_carries_its_page() {
        let has_page = !FILES.is_empty();
        assert!(has_page || std::env::var_os("CI").is_none(), "build the page before the program");
        if !has_page {
            return println!("skipped: crates/web/dist-settings is missing, run trunk build");
        }
        let (_, page) = file("").unwrap();
        let page = String::from_utf8(page.into_owned()).unwrap();
        for part in page.split(['"', '?', '=', '&', ';', ' ', '>']).filter(|p| p.starts_with("./")) {
            assert!(file(&part[2..]).is_some(), "the page asks for {part}");
        }
        let named = |kind: &str| page.matches(kind).count();
        assert_eq!((named("<script"), named("style=")), (1, 0), "RULES allows only files of its own");
    }

    #[test]
    fn the_page_stays_small() {
        let size: usize = FILES.iter().map(|(_, bytes)| bytes.len()).sum();
        assert!(size < MOST, "the settings page adds {size} bytes to every download");
    }

    #[test]
    fn only_its_own_files_are_handed_out() {
        for name in ["Cargo.toml", "../Cargo.toml", "/etc/passwd", "fonts", "fonts/", ".", "index.html/"] {
            assert!(file(name).is_none(), "{name}");
        }
        assert!(file("").is_some() && file(GAITS).is_some_and(|(_, bytes)| bytes.len() > 100_000));
    }
}
