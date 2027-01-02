---
summary: How the app learns where the pointer is, when it is clicked or held and when the wheel turns on each desktop, and which source wins when there are several
tags: app, wayland, x11, windows, macos
related: Hiding-From-Full-Screen.md
updated: 2027-01-01
---

# Finding the pointer

Every system implements `Stage` in `crates/app/src/stage.rs`; `pointer`, `clicked`, `held` and `scrolled` are the methods that matter here.

| System | Position | Click and hold |
|---|---|---|
| Windows | `GetCursorPos` | `GetAsyncKeyState`, left and right swapped if the user swapped them |
| macOS | `NSEvent::mouseLocation`, flipped so y grows downwards | `NSEvent::pressedMouseButtons` |
| X11 | `query_pointer` on the root window | the same reply |
| Wayland | see below | `mouse.rs` reads `/dev/input`, which works only if the user may read it; KDE and GNOME have other ways, below |

Scrolling is counted in notches, positive when the page moves down.

| System | Scroll |
|---|---|
| Windows | Raw input for the mouse only, read once a frame with `GetRawInputBuffer`. The wait leaves raw input out, so a moving mouse never wakes the program |
| macOS | A global monitor for scroll events, which needs no permission. It follows natural scrolling; 40 points of a touchpad make a notch |
| X11 | XInput 2 raw presses of buttons 4 and 5, which touchpads and fine wheels also send, one per notch |
| GNOME | The extension listens to `captured-event` on the stage, which sees scrolling over every window and takes nothing away. It adds up the smooth part, because each notch also sends a copy |
| Other Wayland | The wheel in `/dev/input`, or two fingers on a touchpad, where 8 mm make a notch. The kernel is asked to send nothing else but the left button |

Windows, macOS and X11 listen to the wheel only while the animal can be seen: `show` starts it and `hide` stops it. A nap keeps it on, but reads it at the slow pace of a nap.

What can't be felt outside GNOME: tapping a touchpad, and natural scrolling, which happens after `/dev/input`. KWin tells neither scripts nor effects about scrolling; its only hook, a wheel shortcut, would take the scroll away from the window.

`linux/mod.rs` picks Wayland when `WAYLAND_DISPLAY` is set and falls back to XWayland when the compositor offers no overlay layers, as GNOME doesn't. `PITTERPAT_BACKEND=x11` or `wayland` forces one.

On Wayland the first source with an answer wins:

1. Hyprland's own socket, asked for `cursorpos`.
2. `relay.rs`, a D-Bus service that `kwin.js` or `gnome.js` reports to. GNOME needs one logout before it loads its extension. Until then `gnome.rs` shows a notification at every start and puts the extension in GNOME's own list, so the next login switches it on. It also says when GNOME has all extensions switched off, and when an update of ours waits for a login.
3. The pointer seen by `wayland.rs` itself: cursor capture sessions where the compositor has them.

Most accounts may not read `/dev/input`. `wheel.rs` offers to change that with a `udev` rule that gives whoever sits at the computer the mice and touchpads, and never a device that is also a keyboard. `mouse.rs` watches the folder, so a mouse that is plugged in, wakes up or becomes readable is heard within half a second.

Without it, two desktops have another source for the button:

- KDE: `kwin-button.js` is a KWin effect, because only effects are told about buttons. An effect can't use D-Bus and a script can't see buttons, but both see the same virtual desktop objects. The effect writes `pitterpat-down` or `pitterpat-up` into the first desktop's `objectName`, and `kwin.js` hears that and adds it to its report. KWin lists its effects once in its first 20 seconds, so a first start right after login tries again after 25. Plasma 5 has no such objects there and still needs `/dev/input`.
- GNOME: the extension's report.

A click that the relay hears is kept until it is asked for, so a quick one isn't lost while the animal naps.

The X11 stage also listens to the relay and prefers it, because XWayland only sees the pointer over X11 windows. GNOME's reports carry the size of its stage, which `x11.rs` uses to convert to X11 pixels.
