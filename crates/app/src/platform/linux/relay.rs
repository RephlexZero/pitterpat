use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const NAME: &str = "io.github.rephlexzero.Pitterpat";
const GNOME_ID: &str = "pitterpat@rephlexzero.github.io";
const KWIN_SCRIPT: &str = include_str!("kwin.js");
const GNOME_SCRIPT: &str = include_str!("gnome.js");
const KWIN_FORGETS_ITS_LIST: Duration = Duration::from_secs(25);
const KWIN_EFFECT: &str = "pitterpat";
const KWIN_EFFECT_SCRIPT: &str = include_str!("kwin-button.js");
const KWIN_EFFECT_DETAILS: &str = r#"{
  "KPackageStructure": "KWin/Effect",
  "KPlugin": {
    "Id": "pitterpat",
    "Name": "Pitterpat button",
    "Description": "Tells Pitterpat when the main mouse button is down",
    "EnabledByDefault": false
  },
  "X-Plasma-API": "javascript"
}
"#;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Report {
    pub x: f64,
    pub y: f64,
    pub pressed: Option<bool>,
    pub stage: Option<(f64, f64)>,
}

#[derive(Clone, Debug, Default)]
pub struct Heard {
    pub pointer: Option<Report>,
    pub clicked: bool,
    pub turned: Option<f32>,
    pub full: Vec<(f64, f64)>,
}

impl Heard {
    fn hear(&mut self, now: Report) {
        let was_down = self.held() == Some(true);
        self.clicked |= now.pressed == Some(true) && !was_down;
        self.pointer = Some(now);
    }

    pub fn held(&self) -> Option<bool> {
        self.pointer.and_then(|r| r.pressed)
    }
}

pub type Shared = Arc<Mutex<Heard>>;

pub fn take_click(shared: &Shared) -> bool {
    shared.lock().is_ok_and(|mut h| std::mem::take(&mut h.clicked))
}

pub fn take_turns(shared: &Shared) -> Option<f32> {
    shared.lock().ok()?.turned.as_mut().map(std::mem::take)
}

struct Sink(Shared);

#[zbus::interface(name = "io.github.rephlexzero.Pitterpat")]
impl Sink {
    fn moved(&self, report: &str) {
        if let Some(r) = parse(report)
            && let Ok(mut slot) = self.0.lock()
        {
            slot.hear(r);
        }
    }

    fn turned(&self, notches: &str) {
        if let Some(by) = notches.trim().parse::<f32>().ok().filter(|n| n.is_finite())
            && let Ok(mut slot) = self.0.lock()
        {
            slot.turned = Some(slot.turned.unwrap_or_default() + by);
        }
    }

    fn covered(&self, middles: &str) {
        if let Ok(mut slot) = self.0.lock() {
            slot.full = middles.split(';').filter_map(parse).map(|r| (r.x, r.y)).collect();
        }
    }
}

pub fn parse(text: &str) -> Option<Report> {
    let v: Vec<f64> = text.split(',').map(|n| n.trim().parse().ok()).collect::<Option<_>>()?;
    if v.iter().any(|n| !n.is_finite()) {
        return None;
    }
    match v[..] {
        [x, y] => Some(Report { x, y, pressed: None, stage: None }),
        [x, y, pressed] if pressed == 0.0 || pressed == 1.0 => {
            Some(Report { x, y, pressed: Some(pressed == 1.0), stage: None })
        }
        [x, y, pressed, w, h] if w > 0.0 && h > 0.0 => {
            Some(Report { x, y, pressed: Some(pressed != 0.0), stage: Some((w, h)) })
        }
        _ => None,
    }
}

pub fn desktop(name: &str) -> bool {
    std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().split(':').any(|d| d.eq_ignore_ascii_case(name))
}

pub fn listen() -> Option<Shared> {
    let kde = desktop("KDE");
    let gnome = desktop("GNOME");
    if !kde && !gnome {
        return None;
    }
    let shared = Shared::default();
    let sink = Sink(shared.clone());
    std::thread::spawn(move || {
        let served = zruntime::block_on(async move {
            let bus =
                zbus::connection::Builder::session().name(NAME).serve_at("/Pointer", sink).build().await?;
            if kde {
                load_kwin_script(&bus).await?;
                if load_kwin_effect(&bus).await.is_err() {
                    zruntime::SharedRuntime::current()?.sleep(KWIN_FORGETS_ITS_LIST).await;
                    if let Err(e) = load_kwin_effect(&bus).await {
                        eprintln!("pitterpat: cannot feel clicks through KWin: {e}");
                    }
                }
            }
            std::future::pending::<()>().await;
            Ok::<(), zbus::Error>(())
        });
        if let Err(e) = served {
            eprintln!("pitterpat: cannot follow the pointer on this desktop: {e}");
        }
    });
    if gnome {
        match install_gnome_extension() {
            Ok(true) => eprintln!(
                "pitterpat: added a small GNOME extension so the pet can see your pointer.\n\
                 Log out and back in once to switch it on."
            ),
            Ok(false) => {
                let _ = std::process::Command::new("gnome-extensions")
                    .args(["enable", GNOME_ID])
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .spawn()
                    .map(|mut c| std::thread::spawn(move || c.wait()));
            }
            Err(e) => eprintln!("pitterpat: could not add the GNOME extension: {e}"),
        }
    }
    Some(shared)
}

async fn load_kwin_script(bus: &zbus::Connection) -> zbus::Result<()> {
    let path = crate::settings::folder().join("pointer.kwin.js");
    std::fs::write(&path, KWIN_SCRIPT).map_err(|e| zbus::Error::Failure(e.to_string()))?;
    let path = path.to_string_lossy().into_owned();
    let kwin = Some("org.kde.KWin");
    let scripting = Some("org.kde.kwin.Scripting");
    let _ = bus.call_method(kwin, "/Scripting", scripting, "unloadScript", &("pitterpat",)).await;
    bus.call_method(kwin, "/Scripting", scripting, "loadScript", &(path.as_str(), "pitterpat")).await?;
    bus.call_method(kwin, "/Scripting", scripting, "start", &()).await?;
    Ok(())
}

async fn load_kwin_effect(bus: &zbus::Connection) -> zbus::Result<()> {
    let folder = data().join("kwin/effects").join(KWIN_EFFECT);
    let code = folder.join("contents/code");
    std::fs::create_dir_all(&code)
        .and_then(|()| std::fs::write(folder.join("metadata.json"), KWIN_EFFECT_DETAILS))
        .and_then(|()| std::fs::write(code.join("main.js"), KWIN_EFFECT_SCRIPT))
        .map_err(|e| zbus::Error::Failure(e.to_string()))?;
    let kwin = Some("org.kde.KWin");
    let effects = Some("org.kde.kwin.Effects");
    let _ = bus.call_method(kwin, "/Effects", effects, "unloadEffect", &(KWIN_EFFECT,)).await;
    let answer = bus.call_method(kwin, "/Effects", effects, "loadEffect", &(KWIN_EFFECT,)).await?;
    if answer.body().deserialize()? {
        Ok(())
    } else {
        Err(zbus::Error::Failure("KWin did not load the effect".into()))
    }
}

fn data() -> std::path::PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/share")))
        .unwrap_or_default()
}

fn install_gnome_extension() -> std::io::Result<bool> {
    let folder = data().join("gnome-shell/extensions").join(GNOME_ID);
    if std::fs::read_to_string(folder.join("extension.js")).is_ok_and(|t| t == GNOME_SCRIPT) {
        return Ok(false);
    }
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join("extension.js"), GNOME_SCRIPT)?;
    let mut meta = std::fs::File::create(folder.join("metadata.json"))?;
    let versions: Vec<String> = (45..=60).map(|v| format!("\"{v}\"")).collect();
    writeln!(
        meta,
        "{{\"uuid\":\"{GNOME_ID}\",\"name\":\"Pitterpat pointer\",\"description\":\"Tells Pitterpat where the pointer is\",\"shell-version\":[{}],\"url\":\"https://github.com/RephlexZero/pitterpat\"}}",
        versions.join(",")
    )?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_from_both_desktops_are_understood() {
        assert_eq!(parse("12,-5.5").map(|r| (r.x, r.y)), Some((12.0, -5.5)));
        let r = parse("10,20,1,1920,1080").unwrap();
        assert_eq!(r.pressed, Some(true));
        assert_eq!(r.stage, Some((1920.0, 1080.0)));
    }

    #[test]
    fn a_button_is_only_known_once_the_desktop_mentions_it() {
        assert_eq!(parse("12,5").unwrap().pressed, None);
        assert_eq!(parse("12,5,0").unwrap().pressed, Some(false));
        assert_eq!(parse("12,5,1").unwrap().pressed, Some(true));
    }

    #[test]
    fn a_click_that_ends_before_anyone_looks_is_still_felt() {
        let mut heard = Heard::default();
        for report in ["9,9", "9,9,0", "9,9,1", "9,9,0"] {
            heard.hear(parse(report).unwrap());
        }
        assert_eq!((heard.clicked, heard.held()), (true, Some(false)));
        heard.clicked = false;
        for report in ["9,9,1", "8,9,1"] {
            heard.hear(parse(report).unwrap());
            assert_eq!(std::mem::take(&mut heard.clicked), report == "9,9,1", "dragging clicks again");
        }
    }

    #[test]
    fn turns_of_the_wheel_add_up_until_they_are_taken() {
        let shared = Shared::default();
        let sink = Sink(shared.clone());
        assert_eq!(take_turns(&shared), None);
        for report in ["0", "1", "0.5", "NaN", "far", "-0.25"] {
            sink.turned(report);
        }
        assert_eq!((take_turns(&shared), take_turns(&shared)), (Some(1.25), Some(0.0)));
    }

    #[test]
    fn junk_reports_are_ignored() {
        for junk in ["", "1", "a,b", "NaN,1", "1,2,3", "1,2,0,0,0"] {
            assert_eq!(parse(junk), None, "{junk}");
        }
    }
}
