use super::{mouse, relay};
use std::io::{Error, ErrorKind};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

const RULE_FILE: &str = "/etc/udev/rules.d/70-pitterpat.rules";
const RULE: &str = r#"SUBSYSTEM=="input", KERNEL=="event*", ENV{ID_INPUT_KEYBOARD}!="1", ENV{ID_INPUT_MOUSE}=="1", TAG+="uaccess"
SUBSYSTEM=="input", KERNEL=="event*", ENV{ID_INPUT_KEYBOARD}!="1", ENV{ID_INPUT_TOUCHPAD}=="1", TAG+="uaccess"
"#;
const TELL_UDEV: &str =
    "udevadm control --reload && udevadm trigger --action=change --subsystem-match=input --settle";
const ADD: &str = r#"mkdir -p "${1%/*}" && printf %s "$2" > "$1" && chmod 644 "$1""#;
const REMOVE: &str = r#"rm -f "$1""#;
const CLOSE: &str = r#"for d in /dev/input/event*; do
  if udevadm info --query=property "$d" | grep -qE '^ID_INPUT_(MOUSE|TOUCHPAD)=1$'; then setfacl -b "$d"; fi
done"#;

const PKEXEC_WAS_CLOSED: i32 = 126;

pub fn state() -> Option<bool> {
    static HAD_ACCESS: OnceLock<bool> = OnceLock::new();
    let on = Path::new(RULE_FILE).exists();
    let hidden = std::env::var_os("WAYLAND_DISPLAY").is_none_or(|v| v.is_empty()) || relay::desktop("GNOME");
    let needless = *HAD_ACCESS.get_or_init(|| !on && mouse::any_readable());
    (!hidden && (on || !needless)).then_some(on)
}

pub fn set(on: bool) -> std::io::Result<()> {
    let done = Command::new("pkexec")
        .args(["sh", "-c", &script(on), "pitterpat", RULE_FILE, RULE])
        .stdin(Stdio::null())
        .status()
        .map_err(|e| Error::new(e.kind(), format!("pkexec did not start: {e}")))?;
    if done.success() {
        Ok(())
    } else if done.code() == Some(PKEXEC_WAS_CLOSED) {
        Err(Error::new(ErrorKind::Interrupted, "the password window was closed"))
    } else {
        Err(Error::new(ErrorKind::PermissionDenied, "the change was not allowed or did not work"))
    }
}

fn script(on: bool) -> String {
    if on { format!("{ADD} && {TELL_UDEV}") } else { format!("{REMOVE} && {TELL_UDEV} && {CLOSE}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_rule_ever_opens_a_keyboard() {
        assert_eq!(RULE.lines().count(), 2);
        for line in RULE.lines() {
            assert!(line.contains(r#"ENV{ID_INPUT_KEYBOARD}!="1""#) && line.ends_with(r#"TAG+="uaccess""#));
        }
    }

    #[test]
    fn the_rule_comes_before_the_one_that_hands_out_access() {
        let name = Path::new(RULE_FILE).file_name().unwrap().to_str().unwrap();
        assert!(name < "73-seat-late.rules" && name > "60-input-id.rules");
    }

    #[test]
    fn the_rule_is_written_as_it_is_and_taken_away_again() {
        let folder = std::env::temp_dir().join(format!("pitterpat-rule-{}", std::process::id()));
        let file = folder.join("70-pitterpat.rules");
        let run = |step: &str| {
            let mut sh = Command::new("sh");
            assert!(sh.args(["-c", step, "pitterpat"]).arg(&file).arg(RULE).status().unwrap().success());
        };
        run(ADD);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), RULE);
        run(REMOVE);
        assert!(!file.exists());
        let _ = std::fs::remove_dir(folder);
    }
}
