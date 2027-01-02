use super::{relay, wheel};
use crate::need::Need;

const TRAYS: &str = "org.kde.StatusNotifierWatcher";

const MOUSE: Need = Need {
    id: "mouse",
    text: "To let your pet feel clicks and scrolling, tick \"Feel clicks and scrolling\" in its tray menu. Your desktop asks for your password once.",
};
const TRAY: Need = Need {
    id: "tray",
    text: "This desktop shows no tray icons, so your pet has no menu. Run \"pitterpat settings\" in a terminal to change it, or add a tray to your desktop.",
};
const GNOME_TRAY: Need = Need {
    id: "tray",
    text: "GNOME shows no tray icons by itself, so your pet has no menu. Add the extension \"AppIndicator and KStatusNotifierItem Support\", or run \"pitterpat settings\" in a terminal to change it.",
};
const POINTER: Need = Need {
    id: "pointer",
    text: "This desktop hides the cursor from other programs, so your pet can't follow it properly. Choose an X11 session when you log in, if there is one.",
};

pub fn find(sees_pointer: bool) -> Vec<Need> {
    let tray = if relay::desktop("GNOME") { GNOME_TRAY } else { TRAY };
    [(!sees_pointer, POINTER), (!has_tray(), tray), (wheel::state() == Some(false), MOUSE)]
        .into_iter()
        .filter_map(|(missing, need)| missing.then_some(need))
        .collect()
}

fn has_tray() -> bool {
    let asked = zruntime::block_on(async {
        let bus = zbus::Connection::session().await?;
        let bus_itself = Some("org.freedesktop.DBus");
        let answer = bus
            .call_method(bus_itself, "/org/freedesktop/DBus", bus_itself, "NameHasOwner", &(TRAYS,))
            .await?;
        answer.body().deserialize::<bool>()
    });
    asked.unwrap_or(true)
}
