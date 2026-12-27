---
summary: How the app learns where the pointer is and when it is clicked on each desktop, and which source wins when there are several
tags: app, wayland, x11, windows, macos
related: Hiding-From-Full-Screen.md
updated: 2026-12-27
---

# Finding the pointer

Every system implements `Stage` in `crates/app/src/stage.rs`; `pointer` and `clicked` are the two methods that matter here.

| System | Position | Click |
|---|---|---|
| Windows | `GetCursorPos` | `GetAsyncKeyState`, left and right swapped if the user swapped them |
| macOS | `NSEvent::mouseLocation`, flipped so y grows downwards | `NSEvent::pressedMouseButtons` |
| X11 | `query_pointer` on the root window | the same reply |
| Wayland | see below | `mouse.rs` reads `/dev/input`, which works only if the user may read it |

`linux/mod.rs` picks Wayland when `WAYLAND_DISPLAY` is set and falls back to XWayland when the compositor offers no overlay layers, as GNOME doesn't. `PITTERPAT_BACKEND=x11` or `wayland` forces one.

On Wayland the first source with an answer wins:

1. Hyprland's own socket, asked for `cursorpos`.
2. `relay.rs`, a D-Bus service that `kwin.js` or `gnome.js` reports to. GNOME needs one logout before it loads its extension.
3. The pointer seen by `wayland.rs` itself: cursor capture sessions where the compositor has them.

The X11 stage also listens to the relay and prefers it, because XWayland only sees the pointer over X11 windows. GNOME's reports carry the size of its stage, which `x11.rs` uses to convert to X11 pixels.
