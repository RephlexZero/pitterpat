# Pitterpat

An animal that follows the cursor. One Rust workspace, no other languages apart from the two desktop scripts, the page's HTML and CSS, and the few lines of `worker.js` that start the site's workers.

| Crate | What it does |
|---|---|
| `crates/core` | Animals, animation, physics, drawing. No operating system code; runs in the app, the trainer and the browser |
| `crates/app` | The `pitterpat` program: window, tray, settings, cursor styles. One file or folder per system in `src/platform` |
| `crates/gym` | Trains the walking networks and writes `assets/gaits` |
| `crates/web` | The website, compiled to WebAssembly with trunk |

## How a frame is made

Each file in `animals/` holds one animal: rounded shapes on the 33 bones of `anatomy.rs`, its coats, its gait, and its habits with the hand-made poses for each move. `sdf.rs` and `model.rs` melt the shapes into one skinned mesh. `pet.rs` decides what the animal does; `sim.rs` and `policy.rs` walk it, `flesh.rs` swings its ears, tail and belly, `den.rs` is where it hides. `raster.rs` paints the mesh with soft light and `contour.rs` draws the smooth outline.

On the website, `page.rs` only handles taps and positions. Three workers (`hand.rs`) build, move and draw the animals, and `pace.rs` gives up smoothing first and then sharpness on slow phones. Nothing heavy belongs on the page's own thread.

## Ethos

- No comments in the code. If something needs explaining, rename it or split it.
- A rule worth having is a test. Don't write it down here as well.
- Motion depends on time, never on frames. Anything that costs work while the animal is asleep or paused is a bug.
- Shapes are round and few. If a detail can't be seen at 96 pixels, leave it out.
- It never reads the keyboard. It goes online for one thing, asking GitHub for a newer version, and only while that is switched on.
- Eyes are small flat dots without shine. Colours are pastel.

## Add an animal

1. Give it a file in `animals/` with at least two coats, its real proportions, its habits and a den, and add it to `Species`, `ALL`, `id`, `blueprint` and `habits` in `animals/mod.rs`.
2. Give it a voice in `voice.rs`.
3. Look at it: `cargo run --release -p pitterpat-core --example portrait -- out.pam newt 400`.
4. Train it: `cargo run --release -p pitterpat-gym -- newt 2600`, then add the file to `gaits.rs`.
5. Run the tests. They check that it walks, turns, reaches the cursor, naps with its eyes closed and stays inside its canvas.

Changing an animal's legs or weight means training it again.

## Checks

```sh
cargo fmt --check
cargo test --workspace
cargo clippy --workspace --all-targets
cargo clippy -p pitterpat-web --target wasm32-unknown-unknown
cargo clippy -p pitterpat --target x86_64-pc-windows-gnu --target aarch64-apple-darwin
```

Running the app with a cursor style changes your real cursor. `pitterpat cursor off` puts it back.

## Release

Pushing to `main` tests everything and publishes the site. Pushing a tag such as `v0.2.0` builds the downloads; the version in `Cargo.toml` should match it.
