use super::relay;
use std::io::{Error, Result, Write};
use std::path::Path;
use std::process::Command;

const ID: &str = "pitterpat@rephlexzero.github.io";
const SCRIPT: &str = include_str!("gnome.js");
const SHELL: &str = "org.gnome.shell";
const SWITCHED_ON: &str = "enabled-extensions";
const EXTENSIONS: &str = "org.gnome.Shell.Extensions";
const PLACE: &str = "/org/gnome/Shell/Extensions";
const LOG_IN_AGAIN: &str =
    "To let your pet see the cursor on GNOME, log out and back in once. Until then it can't follow you.";
const FINISH_UPDATE: &str = "To finish updating your pet on GNOME, log out and back in once.";
const SWITCHED_OFF: &str = "GNOME has its extensions switched off, and your pet needs one to see the cursor. Switch them on in the Extensions app, then log out and back in once.";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Shell {
    allows_extensions: bool,
    knows_ours: bool,
}

pub fn follow(data: &Path) {
    let renewed = match install(&data.join("gnome-shell/extensions").join(ID)) {
        Ok(renewed) => renewed,
        Err(e) => {
            crate::news::tell(format!("I could not add the GNOME extension that sees the cursor: {e}."));
            return;
        }
    };
    std::thread::spawn(move || match zruntime::block_on(enable()) {
        Ok(shell) => {
            if !shell.knows_ours
                && let Err(e) = enable_from_next_login()
            {
                eprintln!("pitterpat: could not switch on the GNOME extension: {e}");
            }
            if let Some(text) = message(shell, renewed).filter(|_| relay::on_wayland()) {
                crate::news::tell(text.into());
            }
        }
        Err(e) => eprintln!("pitterpat: could not ask GNOME for its extensions: {e}"),
    });
}

fn message(shell: Shell, renewed: bool) -> Option<&'static str> {
    if !shell.allows_extensions {
        Some(SWITCHED_OFF)
    } else if !shell.knows_ours {
        Some(LOG_IN_AGAIN)
    } else {
        renewed.then_some(FINISH_UPDATE)
    }
}

async fn enable() -> zbus::Result<Shell> {
    let bus = zbus::Connection::session().await?;
    let service = Some(EXTENSIONS);
    let known = bus.call_method(service, PLACE, service, "EnableExtension", &(ID,)).await?;
    let asked = (EXTENSIONS, "UserExtensionsEnabled");
    let allowed =
        bus.call_method(service, PLACE, Some("org.freedesktop.DBus.Properties"), "Get", &asked).await?;
    let allowed: zbus::OwnedVariant = allowed.body().deserialize()?;
    Ok(Shell { allows_extensions: bool::try_from(allowed)?, knows_ours: known.body().deserialize()? })
}

fn enable_from_next_login() -> Result<()> {
    let list = Command::new("gsettings").args(["get", SHELL, SWITCHED_ON]).output()?;
    let list = String::from_utf8_lossy(&list.stdout).into_owned();
    let Some(longer) = with_ours(&list) else { return Ok(()) };
    let done = Command::new("gsettings").args(["set", SHELL, SWITCHED_ON, &longer]).status()?;
    if done.success() { Ok(()) } else { Err(Error::other("gsettings refused the change")) }
}

fn with_ours(list: &str) -> Option<String> {
    let inside = list.trim().trim_start_matches("@as").trim().strip_prefix('[')?.strip_suffix(']')?.trim();
    let ours = format!("'{ID}'");
    if inside.split(',').any(|id| id.trim() == ours) {
        return None;
    }
    Some(if inside.is_empty() { format!("[{ours}]") } else { format!("[{inside}, {ours}]") })
}

fn install(folder: &Path) -> Result<bool> {
    if std::fs::read_to_string(folder.join("extension.js")).is_ok_and(|t| t == SCRIPT) {
        return Ok(false);
    }
    std::fs::create_dir_all(folder)?;
    std::fs::write(folder.join("extension.js"), SCRIPT)?;
    let mut meta = std::fs::File::create(folder.join("metadata.json"))?;
    let versions: Vec<String> = (45..=60).map(|v| format!("\"{v}\"")).collect();
    writeln!(
        meta,
        "{{\"uuid\":\"{ID}\",\"name\":\"Pitterpat pointer\",\"description\":\"Tells Pitterpat where the pointer is\",\"shell-version\":[{}],\"url\":\"https://github.com/RephlexZero/pitterpat\"}}",
        versions.join(",")
    )?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gnome_users_hear_what_to_do_until_it_works() {
        let shell = |allows_extensions, knows_ours| Shell { allows_extensions, knows_ours };
        assert_eq!(message(shell(true, true), false), None);
        assert_eq!(message(shell(true, true), true), Some(FINISH_UPDATE));
        assert_eq!(message(shell(true, false), false), Some(LOG_IN_AGAIN));
        assert_eq!(message(shell(false, true), false), Some(SWITCHED_OFF));
        assert_eq!(message(shell(false, false), true), Some(SWITCHED_OFF));
    }

    #[test]
    fn switching_ours_on_keeps_every_other_extension() {
        let ours = format!("['{ID}']");
        assert_eq!(with_ours("@as []\n"), Some(ours.clone()));
        assert_eq!(with_ours("['a@b', 'c@d']\n"), Some(format!("['a@b', 'c@d', '{ID}']")));
        for left_alone in [ours.as_str(), "", "nonsense"] {
            assert_eq!(with_ours(left_alone), None, "{left_alone}");
        }
    }
}
