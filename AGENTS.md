# Pitterpat

An animal that follows the cursor. One Rust workspace, no other languages apart from the two desktop scripts, the page's HTML and CSS, and the few lines of `worker.js` that start the site's workers.

| Crate | What it does |
|---|---|
| `crates/core` | Animals, animation, physics, drawing. No operating system code; runs in the app, the trainer and the browser |
| `crates/app` | The `pitterpat` program: window, tray, settings, cursor styles. One file or folder per system in `src/platform` |
| `crates/gym` | Trains the walking networks and writes `assets/gaits` |
| `crates/web` | The website, and the settings page inside the app, compiled to WebAssembly with trunk |

Read `hot.md` first: it says what is in progress. Then grep `index.md` and open only the `wiki/` page it points to.

## How a frame is made

Each file in `animals/` holds one animal: rounded shapes on the 33 bones of `anatomy.rs`, its coats, its gait, and its habits with the hand-made poses for each move. `sdf.rs` and `model.rs` melt the shapes into one skinned mesh. `pet.rs` decides what the animal does; `sim.rs` and `policy.rs` walk it, `flesh.rs` swings its ears, tail and belly, `den.rs` is where it hides. `glide.rs` flies the birds and slides the penguin. `swim.rs` and `pet/paddle.rs` swim the sea animals, which have no legs and no network; `animals/sea.rs` holds their shared shapes. `swat.rs` puts a paw or beak on a click, `loft.rs` swings and drops it when it is picked up, `daze.rs` makes it dizzy, and `leash.rs` keeps it at the pointer in the instant mode. `--example film` draws any of these as a strip. `wear.rs` lists the accessories and `tailor.rs` fits capes, hats and glasses to each body. `dye.rs` puts the colours somebody picked over a coat or an accessory: the colour that covers most of an accessory is its main one, the next that is no shade of it is the trim. `raster.rs` paints the mesh with soft light and `contour.rs` draws the smooth outline.

On the website, `page.rs` only handles taps and positions. Three workers (`hand.rs`) build, move and draw the animals, and `pace.rs` gives up smoothing first and then sharpness on slow phones. Nothing heavy belongs on the page's own thread.

## The settings page

Settings… in the tray opens a page that the app itself hands out, on this computer only. `settings.html` and `Settings.toml` build it from the same code and style as the website, without the `site` feature, into `crates/web/dist-settings`. The app's `build.rs` puts that folder in the program and `crates/app/src/page.rs` holds its content policy. Build the page before the app; without it Settings… only says that it is missing. The app hands out the trained gaits too, so the page carries no copy of them.

`crates/app/src/link.rs` answers, `crates/web/src/panel.rs` is the page's side, and what both must agree on is in `crates/core/src/link.rs`. The address that opens the page holds a ticket, which works once and gets the page the key to the settings.

Up to 0.7.2 the app opened the website for this, with its own address in the `#` part. The website now only asks those copies to update, and never talks to them. Unknown keys are ignored on both sides, so a new setting needs no new `PROTOCOL`.

## Ethos

- No comments in the code. If something needs explaining, rename it or split it.
- A rule worth having is a test. Don't write it down here as well.
- When something breaks, add the test or lint that would have caught it, not a note. Rules about the repo itself are in `crates/core/tests/repo.rs`, and the built website is opened in a browser by `crates/web/tests/page.rs`.
- Motion depends on time, never on frames. Anything that costs work while the animal is asleep or paused is a bug.
- Shapes are round and few. If a detail can't be seen at 96 pixels, leave it out.
- It never reads the keyboard. It goes online for one thing, asking GitHub for a newer version, and only while that is switched on.
- Eyes are small flat dots without shine. Colours are pastel.

## Add an animal

1. Give it a file in `animals/` with at least two coats, its real proportions, its habits and a den, and add it to `Species`, `ALL`, `id`, `blueprint` and `habits` in `animals/mod.rs`.
2. Give it a voice in `voice.rs`.
3. Look at it: `cargo run --release -p pitterpat-core --example portrait -- out.pam newt 400`.
4. If it walks, train it: `cargo run --release -p pitterpat-gym -- newt 2600`, then add the file to `gaits.rs`. If it swims, give it a `Swim` instead.
5. Run the tests. They check that it walks, turns, reaches the cursor, naps with its eyes closed and stays inside its canvas.

Changing an animal's legs or weight means training it again.

## Checks

```sh
cargo fmt --check
trunk build --config crates/web/Trunk.toml
trunk build --config crates/web/Settings.toml
cargo test --workspace
cargo clippy --workspace --all-targets
cargo clippy -p pitterpat-web --target wasm32-unknown-unknown
cargo clippy -p pitterpat-web --no-default-features --target wasm32-unknown-unknown
cargo clippy -p pitterpat --target x86_64-pc-windows-gnu --target aarch64-apple-darwin
```

CI runs the same list with the Rust version in `rust-toolchain.toml`. `scan.yml` runs CodeQL and `cargo deny check` beside it, on every push to `main` and once a week, and never holds back the site. If the `site` workflow fails on `main`, fix that before anything else. The page test needs Chrome or Chromium on `PATH`, or its path in `CHROME`, and skips itself without one. `site.yml` and `release.yml` build with trunk offline and name each tool's version, so a new `wasm-bindgen` in `Cargo.lock` needs the same version in both; a test says so.

Running the app with a cursor style changes your real cursor. `pitterpat cursor off` puts it back.

## Memory

- `hot.md`: what is in progress, what is next, and questions for the owner. Refresh it, and its `As of` date, when the focus moves.
- `log.md`: what git can't record, such as choices, dead ends and results from real machines. Most commits need no entry. Add new ones at the bottom.
- `wiki/`: one idea per page, each with a row in `index.md`.

## The Microsoft Store

`release.yml` also packs the Windows program as `Pitterpat.msix` from `assets/store`, installs it and tries it, also for a pull request that changes either. The package's first number is one higher than ours, because the Store refuses a 0. The `store` job sends it for review after a release, and only runs once the repository has the values below. Set the variable last, and only after the first version is live, because it switches the job on:

| Kind | Name | Where it is in Partner Center |
|---|---|---|
| Variable | `STORE_PRODUCT_ID` | Product identity, Store ID: 9PDSW1P0888D |
| Secret | `SELLER_ID` | Account settings |
| Secret | `AZURE_AD_TENANT_ID` | Microsoft Entra |
| Secret | `AZURE_AD_APPLICATION_CLIENT_ID` | Microsoft Entra |
| Secret | `AZURE_AD_APPLICATION_SECRET` | Microsoft Entra |

The first version goes in by hand. `listing.md` in the same folder has the text for it.

## Release

Pushing to `main` tests everything and publishes the site. Pushing a tag such as `v0.2.0` builds the downloads; the version in `Cargo.toml` has to match it. Run the `release` workflow by hand first to build and test on every system without publishing. If the app starts to write, read or fetch something new, `SECURITY.md` has to say so.
