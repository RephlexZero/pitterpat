use super::ask;
use std::io::{Error, Result, Write};
use std::path::Path;
use std::process::Command;

const ID: &str = "pitterpat@rephlexzero.github.io";
const SCRIPT: &str = include_str!("gnome.js");
const SHELL: &str = "org.gnome.shell";
const SWITCHED_ON: &str = "enabled-extensions";
const LOG_IN_AGAIN: &str =
    "To let your pet see the cursor on GNOME, log out and back in once. Until then it can't follow you.";

pub fn follow(data: &Path) {
    if let Err(e) = install(&data.join("gnome-shell/extensions").join(ID)) {
        eprintln!("pitterpat: could not add the GNOME extension: {e}");
        return;
    }
    std::thread::spawn(|| match zruntime::block_on(enable()) {
        Ok(true) => {}
        Ok(false) => {
            if let Err(e) = enable_from_next_login() {
                eprintln!("pitterpat: could not switch on the GNOME extension: {e}");
            }
            eprintln!("pitterpat: {LOG_IN_AGAIN}");
            ask::tell(LOG_IN_AGAIN);
        }
        Err(e) => eprintln!("pitterpat: could not ask GNOME for its extensions: {e}"),
    });
}

async fn enable() -> zbus::Result<bool> {
    let bus = zbus::Connection::session().await?;
    let extensions = Some("org.gnome.Shell.Extensions");
    let answer = bus
        .call_method(extensions, "/org/gnome/Shell/Extensions", extensions, "EnableExtension", &(ID,))
        .await?;
    answer.body().deserialize()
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

fn install(folder: &Path) -> Result<()> {
    if std::fs::read_to_string(folder.join("extension.js")).is_ok_and(|t| t == SCRIPT) {
        return Ok(());
    }
    std::fs::create_dir_all(folder)?;
    std::fs::write(folder.join("extension.js"), SCRIPT)?;
    let mut meta = std::fs::File::create(folder.join("metadata.json"))?;
    let versions: Vec<String> = (45..=60).map(|v| format!("\"{v}\"")).collect();
    writeln!(
        meta,
        "{{\"uuid\":\"{ID}\",\"name\":\"Pitterpat pointer\",\"description\":\"Tells Pitterpat where the pointer is\",\"shell-version\":[{}],\"url\":\"https://github.com/RephlexZero/pitterpat\"}}",
        versions.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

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
