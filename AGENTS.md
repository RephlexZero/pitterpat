# Pitterpat

An animal that follows the cursor. One Rust workspace, no other languages apart from the two desktop scripts, the page's HTML and CSS, and the few lines of `worker.js` that start the site's workers.

| Crate | What it does |
|---|---|
| `crates/core` | Animals, animation, physics, drawing. No operating system code; runs in the app, the trainer and the browser |
| `crates/app` | The `pitterpat` program: window, tray, settings, cursor styles. One file or folder per system in `src/platform` |
| `crates/gym` | Trains the walking networks and writes `assets/gaits` |
| `crates/web` | The website, compiled to WebAssembly with trunk |

## How a frame is made

`species.rs` describes an animal as rounded shapes on 19 bones. `sdf.rs` and `model.rs` melt them into one skinned mesh. `pet.rs` decides what the animal does; `sim.rs` and `policy.rs` walk it, `moves.rs` holds the hand-made poses. `raster.rs` fills the mesh in two tones and `contour.rs` draws the smooth outline.

On the website, `page.rs` only handles taps and positions. Three workers (`hand.rs`) build, move and draw the animals, and `pace.rs` lowers the sharpness on slow phones. Nothing heavy belongs on the page's own thread.

## Ethos

- No comments in the code. If something needs explaining, rename it or split it.
- A rule worth having is a test. Don't write it down here as well.
- Motion depends on time, never on frames. Anything that costs work while the animal is asleep or paused is a bug.
- Shapes are round and few. If a detail can't be seen at 96 pixels, leave it out.
- It never goes online and never reads the keyboard.

## Add an animal

1. Add it to `Species`, `ALL`, `id` and `blueprint` in `species.rs`, with at least two coats.
2. Give it moves in `moves.rs` and a voice in `voice.rs`.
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
