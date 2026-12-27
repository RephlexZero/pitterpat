use pitterpat_core::raster::Canvas;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

const BROWSERS: [&str; 7] = [
    "google-chrome",
    "google-chrome-stable",
    "google-chrome-beta",
    "chromium",
    "chromium-browser",
    "chrome-headless-shell",
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
];
const HELD_OPEN: &str = "/held-open";
const COMING_BACK: &str = "<script>
setTimeout(() => {
  document.getElementById('big').from_before = true;
  document.dispatchEvent(new Event('visibilitychange'));
}, 1000);
setInterval(() => {
  document.body.dataset.returned = !document.getElementById('big').from_before;
}, 1100);
</script>";
const RETURNED: &str = "data-returned=\"true\"";
const PATIENCE: [u64; 3] = [2, 8, 25];

struct Screen {
    name: &'static str,
    size: &'static str,
    density: &'static str,
    race_in_view: bool,
}

const SCREENS: [Screen; 2] = [
    Screen { name: "phone", size: "412,915", density: "2.625", race_in_view: false },
    Screen { name: "desktop", size: "1440,5000", density: "1", race_in_view: true },
];

struct Visit {
    page: String,
    log: String,
}

#[test]
fn the_built_page_draws_every_animal_in_its_true_shape() {
    let (site, browser) = match (built_site(), browser()) {
        (Ok(site), Ok(browser)) => (site, browser),
        (site, browser) => {
            let missing = [site.err(), browser.err()].into_iter().flatten().collect::<Vec<_>>().join(", ");
            assert!(std::env::var_os("CI").is_none(), "CI has to open the page, but {missing}");
            return println!("skipped: {missing}");
        }
    };
    std::thread::scope(|s| {
        for screen in &SCREENS {
            s.spawn(|| check(&site, &browser, screen));
        }
    });
}

#[test]
fn live_animals_never_get_a_black_box_on_phones() {
    let web = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |file: &str| std::fs::read_to_string(web.join(file)).expect("a source file");
    assert!(!read("src/view.rs").contains("bitmaprenderer"), "some phones show such a canvas as solid");
    let blended = "#pet, #big, .lanes canvas { opacity: var(--always-blended); }";
    assert!(read("style.css").contains(blended), "a canvas at full opacity can lose its transparency");
}

fn check(site: &Path, browser: &Path, screen: &Screen) {
    let name = screen.name;
    let mut visit = None;
    for seconds in PATIENCE {
        let latest = visit.insert(open(site, browser, screen, seconds));
        let broken: Vec<&str> = latest.log.lines().filter(|l| is_failure(l)).collect();
        assert!(broken.is_empty(), "{name}: the page or a worker failed:\n{}", broken.join("\n"));
        let drawn = canvases(&latest.page, screen).iter().all(|(_, tag)| drawn_size(tag).is_some());
        if drawn && latest.page.contains(RETURNED) {
            break;
        }
    }
    let visit = visit.expect("the page was opened");
    assert!(visit.page.contains(RETURNED), "{name}: the animals never came back after leaving the page");
    let truth = picture_ratio();
    for (which, tag) in canvases(&visit.page, screen) {
        let (wide, tall) = drawn_size(&tag).unwrap_or_else(|| {
            panic!("{name}: {which} never took the size of a frame from its worker: {tag}\n{}", visit.log)
        });
        let ratio = wide / tall;
        assert!(
            (ratio / truth - 1.0).abs() < 0.01,
            "{name}: {which} is {wide} by {tall}, a ratio of {ratio:.3}, but its picture is {truth:.3}"
        );
    }
}

fn picture_ratio() -> f64 {
    let mut canvas = Canvas::default();
    canvas.fit(1000.0);
    canvas.width as f64 / canvas.height as f64
}

fn canvases(page: &str, screen: &Screen) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> =
        ["pet", "big"].map(|id| (format!("#{id}"), tag_with(page, &format!("id=\"{id}\"")))).into();
    if screen.race_in_view {
        let lanes = page.split_once("id=\"lanes\"").and_then(|(_, rest)| rest.split_once("</ol>"));
        let lanes = lanes.map_or("", |(inside, _)| inside);
        let runners = lanes.split("<canvas").skip(1).filter_map(|c| c.split_once('>'));
        let runners: Vec<_> = runners.map(|(tag, _)| ("a runner in #lanes".into(), tag.into())).collect();
        assert!(!runners.is_empty(), "{}: nobody is in the race: {lanes}", screen.name);
        found.extend(runners);
    }
    found
}

fn tag_with(page: &str, mark: &str) -> String {
    let at = page.find(mark).unwrap_or_else(|| panic!("the page has an element with {mark}"));
    let from = page[..at].rfind('<').unwrap_or(0);
    page[from..].split_inclusive('>').next().unwrap_or_default().into()
}

fn drawn_size(tag: &str) -> Option<(f64, f64)> {
    let style = tag.split_once("style=\"")?.1.split_once('"')?.0;
    let read = |name: &str| {
        let value =
            style.split(';').filter_map(|rule| rule.split_once(':')).find(|(k, _)| k.trim() == name)?;
        value.1.trim().strip_suffix("px")?.parse::<f64>().ok()
    };
    Some((read("width")?, read("height")?)).filter(|(w, h)| *w > 0.0 && *h > 0.0)
}

fn is_failure(line: &str) -> bool {
    line.contains("CONSOLE") && ["Uncaught", "RuntimeError", "panicked"].iter().any(|w| line.contains(w))
}

fn built_site() -> Result<PathBuf, String> {
    let web = Path::new(env!("CARGO_MANIFEST_DIR"));
    let site = web.join("dist");
    let built = site
        .join("index.html")
        .metadata()
        .and_then(|m| m.modified())
        .map_err(|_| "crates/web/dist is missing, run trunk build".to_string())?;
    let sources = ["src", "index.html", "style.css", "worker.js", "../core/src", "../../assets/gaits"];
    match sources.iter().any(|s| newest(&web.join(s)) > built) {
        true => Err("crates/web/dist is older than its sources, run trunk build".into()),
        false => Ok(site),
    }
}

fn newest(path: &Path) -> SystemTime {
    let inside = std::fs::read_dir(path).into_iter().flatten().flatten().map(|e| newest(&e.path()));
    let own = path.metadata().and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
    inside.fold(own, SystemTime::max)
}

fn browser() -> Result<PathBuf, String> {
    let folders: Vec<PathBuf> =
        std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    std::env::var_os("CHROME")
        .map(PathBuf::from)
        .into_iter()
        .chain(BROWSERS.iter().flat_map(|name| folders.iter().map(move |f| f.join(name))))
        .find(|p| p.is_file())
        .ok_or_else(|| "there is no Chrome or Chromium on PATH or in CHROME".into())
}

fn open(site: &Path, browser: &Path, screen: &Screen, seconds: u64) -> Visit {
    let server = TcpListener::bind("127.0.0.1:0").expect("a free port");
    let address = server.local_addr().expect("an address");
    let site = site.to_path_buf();
    std::thread::spawn(move || {
        for stream in server.incoming().flatten() {
            let site = site.clone();
            std::thread::spawn(move || serve(stream, &site, Duration::from_secs(seconds)));
        }
    });
    let profile = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{}-{}", screen.name, address.port()));
    let out = Command::new(browser)
        .args(["--headless=new", "--no-sandbox", "--disable-gpu", "--no-first-run", "--mute-audio"])
        .args(["--enable-logging=stderr", "--dump-dom"])
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg(format!("--window-size={}", screen.size))
        .arg(format!("--force-device-scale-factor={}", screen.density))
        .arg(format!("http://{address}/"))
        .env("DBUS_SESSION_BUS_ADDRESS", "disabled:")
        .stdin(Stdio::null())
        .output()
        .expect("the browser starts");
    let _ = std::fs::remove_dir_all(profile);
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    let visit = Visit { page: text(&out.stdout), log: text(&out.stderr) };
    assert!(visit.page.contains("</html>"), "the browser returned no page:\n{}", visit.log);
    visit
}

fn serve(mut stream: TcpStream, site: &Path, hold: Duration) -> Option<()> {
    let mut lines = BufReader::new(stream.try_clone().ok()?).lines();
    let request = lines.next()?.ok()?;
    lines.map_while(Result::ok).find(String::is_empty);
    let path = request.split(' ').nth(1)?.split('?').next()?;
    if path == HELD_OPEN {
        std::thread::sleep(hold);
    }
    let name = if path == "/" { "index.html" } else { path.trim_start_matches('/') };
    let body = std::fs::read(site.join(name)).ok().filter(|_| !name.contains(".."));
    let (status, body) = body.map_or(("404 Not Found", Vec::new()), |b| ("200 OK", b));
    let body = match name {
        "index.html" => {
            let hold_load_open = format!("<img src=\"{HELD_OPEN}\" alt=\"\" hidden>{COMING_BACK}</body>");
            String::from_utf8(body).ok()?.replacen("</body>", &hold_load_open, 1).into_bytes()
        }
        _ => body,
    };
    let kind = match name.rsplit('.').next()? {
        "html" => "text/html",
        "css" => "text/css",
        "js" => "text/javascript",
        "wasm" => "application/wasm",
        _ => "application/octet-stream",
    };
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).ok()?;
    stream.write_all(&body).ok()
}
