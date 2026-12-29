---
summary: How the app learns that a window covers a screen on each desktop, and what the animal does then
tags: app, wayland, x11, windows, macos
related: Finding-The-Pointer.md
updated: 2026-12-29
---

# Hiding from full screen

Each `Screen` in `crates/app/src/desk.rs` has a `covered` flag. While the animal's screen is covered it hides in its den and the app stops drawing. A pointer on a covered screen is ignored; if it moves to a free screen the animal comes up there.

| System | Source |
|---|---|
| Windows | the topmost real window fills the monitor, or Direct3D reports exclusive full screen |
| macOS | an invisible window that refuses full screen was sent away, a window reaches over the menu bar, or one fills the rest while the menu bar is missing from the window list |
| X11 | `_NET_CLIENT_LIST_STACKING` and `_NET_WM_STATE_FULLSCREEN` |
| COSMIC | its own toplevel info protocol, version 2, from the trimmed `cosmic-toplevel-info.xml` |
| Hyprland, Sway and other wlroots desktops | the foreign toplevel protocol |
| KDE, GNOME | `kwin.js` and `gnome.js` report covered screens through `relay.rs` |

The window list alone is not enough on macOS: 27.3 keeps dropping the menu bar in and out of it during full screen, and may list only the window's desktop version. So each screen has a lookout: a clear window of one point that joins every space except full-screen ones (`FullScreenNone`). When it is neither on the active space nor visible, the screen is covered. `currentSystemPresentationOptions` looks made for this, but stays 0 in an app without a Dock icon.

`linux/fronts.rs` keeps the list of windows for both Wayland protocols. The `cosmic-protocols` crate is GPL, which is why the XML is used instead.
