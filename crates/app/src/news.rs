use crate::menu::Order;
use crate::platform;
use crate::settings::folder;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

const RELEASES: &str = "https://github.com/RephlexZero/pitterpat/releases/latest";
const HOUR: Duration = Duration::from_secs(3600);
const SETTLE_IN: Duration = Duration::from_secs(6);
#[cfg(windows)]
const INSTALLER: &str = include_str!("../../../install.ps1");
#[cfg(not(windows))]
const INSTALLER: &str = include_str!("../../../install.sh");

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub [u32; 3]);

impl Version {
    pub fn parse(text: &str) -> Option<Version> {
        let mut parts = text.trim().trim_start_matches('v').split('.').map(|n| n.parse().ok());
        let version = [parts.next()??, parts.next()??, parts.next()??];
        parts.next().is_none().then_some(Version(version))
    }

    pub fn running() -> Version {
        Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or_default()
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [a, b, c] = self.0;
        write!(f, "{a}.{b}.{c}")
    }
}

#[derive(Clone, Debug)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub struct Question {
    pub text: String,
    pub hint: String,
    pub yes: &'static str,
    pub no: &'static str,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Update {
    #[default]
    None,
    Ready(Version),
    Working(Version),
    Failed(Version),
}

impl Update {
    pub fn version(self) -> Option<Version> {
        match self {
            Update::None => None,
            Update::Ready(v) | Update::Working(v) | Update::Failed(v) => Some(v),
        }
    }
}

pub struct News {
    pub update: Update,
    send: Sender<Order>,
    heard: Receiver<Order>,
    next_look: Instant,
}

impl News {
    pub fn new() -> News {
        let (send, heard) = channel();
        News { update: Update::None, send, heard, next_look: Instant::now() + SETTLE_IN }
    }

    pub fn orders(&self) -> impl Iterator<Item = Order> + '_ {
        self.heard.try_iter()
    }

    pub fn look(&mut self, now: Instant) {
        if now < self.next_look {
            return;
        }
        self.next_look = now + HOUR;
        self.aside(|| newest().filter(|v| *v > Version::running()).map(Order::Found));
    }

    pub fn found(&mut self, version: Version) -> bool {
        let new = self.update.version().is_none_or(|v| v < version);
        if new && !matches!(self.update, Update::Working(_)) {
            self.update = Update::Ready(version);
        }
        new
    }

    pub fn offer(&self, version: Version) {
        let question = Question {
            text: format!("Pitterpat {version} is out. Update now? It takes a few seconds."),
            hint: format!("Pitterpat {version} is out. You can update from its tray menu."),
            yes: "Update",
            no: "Later",
        };
        self.aside(move || (platform::ask(&question) == Some(true)).then_some(Order::Update));
    }

    pub fn ask_to_start_with_computer(&self) {
        let question = Question {
            text: "Shall I start with your computer? You can change this in the tray menu.".into(),
            hint: "Pitterpat can start with your computer. Turn it on in the tray menu.".into(),
            yes: "Yes please",
            no: "No thanks",
        };
        self.aside(move || Some(Order::StartWithComputer(platform::ask(&question)?)));
    }

    pub fn install(&mut self) {
        let (Update::Ready(version) | Update::Failed(version)) = self.update else {
            return;
        };
        if !installed_here() {
            open_page(RELEASES);
            return;
        }
        self.update = Update::Working(version);
        self.aside(|| {
            let done = run_installer();
            if let Err(e) = &done {
                eprintln!("pitterpat: could not update: {e}");
            }
            Some(Order::UpdateFailed)
        });
    }

    pub fn failed(&mut self) {
        if let Update::Working(version) = self.update {
            self.update = Update::Failed(version);
        }
    }

    fn aside(&self, work: impl FnOnce() -> Option<Order> + Send + 'static) {
        let send = self.send.clone();
        std::thread::spawn(move || {
            if let Some(order) = work() {
                let _ = send.send(order);
            }
        });
    }
}

fn quiet(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut command = Command::new(program);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

fn newest() -> Option<Version> {
    let nowhere = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let asked = quiet("curl")
        .args(["-fsI", "--max-time", "20", "-A", "pitterpat", "-o", nowhere, "-w", "%{redirect_url}"])
        .arg(RELEASES)
        .stdout(Stdio::piped())
        .output()
        .ok()?;
    tagged(&String::from_utf8_lossy(&asked.stdout))
}

fn tagged(page: &str) -> Option<Version> {
    Version::parse(page.trim().rsplit_once("/releases/tag/")?.1)
}

fn home() -> PathBuf {
    std::env::var_os(if cfg!(windows) { "LOCALAPPDATA" } else { "HOME" })
        .map(PathBuf::from)
        .unwrap_or_default()
}

fn installed_here() -> bool {
    let real = |p: &Path| p.canonicalize().ok();
    let place = if cfg!(windows) {
        r"Programs\Pitterpat\pitterpat.exe"
    } else if cfg!(target_os = "macos") {
        "Applications/Pitterpat.app/Contents/MacOS/pitterpat"
    } else {
        ".local/bin/pitterpat"
    };
    let here = std::env::current_exe().ok().and_then(|p| real(&p));
    here.is_some() && here == real(&home().join(place))
}

fn open_page(page: &str) {
    let opener = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let _ = quiet(opener).arg(page).status();
}

fn run_installer() -> std::io::Result<()> {
    let script = folder().join(if cfg!(windows) { "update.ps1" } else { "update.sh" });
    std::fs::write(&script, INSTALLER)?;
    let mut command = if cfg!(windows) {
        let mut shell = quiet("powershell");
        shell.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"]);
        shell
    } else {
        quiet("sh")
    };
    let status = command.arg(&script).status()?;
    if status.success() { Ok(()) } else { Err(std::io::Error::other(format!("the installer said {status}"))) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_versions_are_recognised() {
        let v = |t: &str| Version::parse(t).unwrap();
        assert!(v("v0.10.0") > v("0.9.9"));
        assert!(v("1.0.0") > v("0.99.99"));
        assert_eq!(v("v0.2.0").to_string(), "0.2.0");
        for junk in ["", "v1", "1.2", "1.2.3.4", "1.2.x", "nightly"] {
            assert_eq!(Version::parse(junk), None, "{junk}");
        }
    }

    #[test]
    fn the_newest_version_is_read_from_where_github_sends_us() {
        let page = "https://github.com/RephlexZero/pitterpat/releases/tag/v0.2.1\n";
        assert_eq!(tagged(page), Some(Version([0, 2, 1])));
        assert_eq!(tagged("https://github.com/login"), None);
        assert_eq!(tagged(""), None);
    }

    #[test]
    fn one_version_is_offered_once() {
        let mut news = News::new();
        let v = Version([9, 0, 0]);
        assert!(news.found(v));
        assert!(!news.found(v));
        assert_eq!(news.update, Update::Ready(v));
        assert!(news.found(Version([9, 0, 1])));
    }

    #[test]
    fn a_failed_update_can_be_tried_again() {
        let mut news = News::new();
        news.failed();
        assert_eq!(news.update, Update::None);
        let v = Version([9, 0, 0]);
        news.update = Update::Working(v);
        news.failed();
        assert_eq!(news.update, Update::Failed(v));
    }

    #[test]
    fn installers_fetch_the_files_that_a_release_publishes() {
        let release = include_str!("../../../.github/workflows/release.yml");
        let scripts = [include_str!("../../../install.sh"), include_str!("../../../install.ps1")].concat();
        for name in ["linux-x64", "linux-arm64", "macos-universal", "windows-x64"] {
            assert!(release.contains(&format!("name: {name},")), "{name} is not built");
            assert!(scripts.contains(&format!("pitterpat-{name}.")), "{name} is not installed by anyone");
        }
    }
}
