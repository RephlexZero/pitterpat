# Log

What git can't record: choices and their reasons, things tried and dropped, results that settle a question, and what happened on real machines. What changed belongs in the commit message.

New entries go at the bottom:

    - **YYYY-MM-DD [area] [kind]** text

The kind is `decision`, `dropped`, `verdict`, `field` or `ratchet` (a mistake turned into a test or lint). When the file gets too big for its test, move the oldest whole months, unchanged, to `docs/log-archive/`.

- **2026-12-27 [memory] [decision]** The memory files are checked by a Rust test, not a script or a git hook, so `cargo test` is the only thing to run and nothing needs installing after a clone.
- **2026-12-27 [ci] [decision]** Rust is pinned in `rust-toolchain.toml`, so a new clippy lint arrives when the pin is raised and not on an unrelated push.
- **2026-12-27 [site] [dropped]** Chrome's `--virtual-time-budget` and `--timeout` for the page test: both print the page before the workers have drawn a frame. The test's server holds one image back instead, which keeps the page loading while real time passes.
- **2026-12-27 [gym] [dropped]** A gallop for the wolf. It fell in a third of the exams and ran at half the speed asked for; a trot trains well, and wolves mostly trot anyway.
- **2026-12-27 [app] [field]** Hiding and coming back worked in nested COSMIC and GNOME sessions, and so did updating from a made-up 0.1.0 to the real 0.1.1 and the question about starting with the computer. The Windows release ran under Wine and showed its question, but hiding was not tried there. KDE and macOS only compile.
- **2026-12-27 [site] [ratchet]** Phones throw away canvases and workers in the background, which left the page without animals. The page test now leaves and returns.
- **2026-12-27 [design] [decision]** Eyes are flat dots. Shine made them look pasted on.
- **2026-12-27 [site] [field]** Chrome on an Android phone drew the small animal in a black box: its canvas was put on screen as if it were solid. Live canvases now use an ordinary 2D context and are a hair under full opacity, which keeps them blended with the page. No desktop browser shows the fault.
- **2026-12-27 [app] [field]** Holding and scrolling were felt correctly by the Windows build under Wine, on Xvfb, and by `mouse.rs` with a USB mouse in a virtual machine. On Windows about 750 moves a second left the wake-ups at 60 a second awake and 12 asleep. macOS only compiles, and no real Windows touchpad has been tried.
- **2026-12-27 [design] [decision]** Fur is matte: shadows only, no highlights or rim light. Highlights made dark coats look wet and gave away how simple the shapes are. Black cats are truly black, with amber eyes.
- **2026-12-27 [design] [decision]** Accessories have their own meshes, one per colour, and an ink line where they meet the fur. Sharing the body's surface melted them into it. Collars and scarves are fitted to each neck.
- **2026-12-27 [site] [decision]** The settings page is the public website talking to the app over 127.0.0.1, so nothing of it ships with the app. When a browser blocks that (Safari always, Chrome if the visitor says no), the page opens an address on the app that answers 204: the change arrives and the page stays, but it can't hear back.
- **2026-12-27 [site] [field]** The settings page worked with the real app in a nested GNOME session, in Chrome 161 with its local network permission granted and denied, and in Firefox 161 over https. An update started from the page went from a made-up 0.1.9 to 0.2.0 and the page reconnected by itself. The Windows build answered and opened a browser under Wine. Safari, real Windows and macOS have not been tried.
- **2026-12-27 [design] [decision]** Flying and belly-sliding are equations in `glide.rs`, not a trained network: a glide has no footfall to learn. Wings grow by two thirds in the air, because wings that fold neatly on a round bird can't be seen when it flies side on.
- **2026-12-27 [gym] [decision]** Training scores natural footfall ahead of speed. Each gait names the order of the feet and how long each stays down, which stopped the rabbit's legs from whirring.
- **2026-12-27 [app] [decision]** Instant mode pins the picture to the pointer when the frame is drawn, and the walking body is carried along underneath. Making the simulation itself fast enough broke every gait.
- **2026-12-27 [app] [field]** The published 0.2.0 offered 0.3.0 and updated itself to it in a nested GNOME session, a fresh install fetched 0.3.0, and all four downloads passed `gh attestation verify`. A parrot flew after the pointer there. Nothing in 0.3.0 has been tried on real Windows, macOS, KDE or a real phone.
- **2026-12-27 [repo] [decision]** From 0.3.1 the licence is the GPL, version 3 only, so nobody can sell a closed copy. Selling an open one is allowed. Copies of 0.3.0 and earlier stay under MIT, which can't be taken back.
- **2026-12-27 [site] [ratchet]** Chat apps kept showing the old card after the site had the new one, because its address was the same. The address of the card and the icon now ends in a checksum of the picture, and a test compares the two.
- **2026-12-27 [core] [ratchet]** The rabbit's hind legs seemed to teleport. The feet moved smoothly, but the leg solver let the knee flip to the other side whenever the ankle passed the hip, up to 0.30 units in one frame. On the long-footed animals (rabbit, mouse, rat) the hind knee now bends one way only, the ankle keeps clear of the hip, and the foot trails behind in the air. The rabbit's worst step is now 0.12, close to the cat's. Every other animal is unchanged. A test limits how far any knee or ankle moves in a frame, for every animal at four paces.
