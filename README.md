# Pitterpat

![Ten small cartoon animals under the word Pitterpat](assets/card.png)

A small animal that trots after your cursor. It naps when you stop, plays when you wander off, and lives in your tray. Free and open source, for Windows, Mac and Linux.

**[Try it in your browser](https://rephlexzero.github.io/pitterpat/)**

## Install

Windows, in PowerShell:

```powershell
irm https://rephlexzero.github.io/pitterpat/install.ps1 | iex
```

Mac and Linux, in a terminal:

```sh
curl -fsSL https://rephlexzero.github.io/pitterpat/install.sh | sh
```

Both need no administrator rights, check the download against its checksum, and put one small program in your own folder. You can also take a file from the [latest release](https://github.com/RephlexZero/pitterpat/releases/latest). The builds are not signed, so Windows and macOS warn about a file downloaded with a browser; the commands above avoid that.

To remove it:

```sh
curl -fsSL https://rephlexzero.github.io/pitterpat/install.sh | sh -s uninstall
```

```powershell
$env:PITTERPAT_ACTION = 'uninstall'; irm https://rephlexzero.github.io/pitterpat/install.ps1 | iex
```

## Use

Everything is in the tray menu: animal, coat, accessory, size, outline, cursor, sounds, pause. The same from a terminal:

```sh
pitterpat wear fox.arctic.scarf.120   # animal, coat, accessory, size
pitterpat cursor chevron.sky          # or dot.coral, or off
pitterpat list                        # everything it can wear
pitterpat pause
pitterpat stl fox.stl                 # a 3D-printable model
pitterpat help
```

There are ten animals (cat, shiba, fox, bunny, panda, capybara, axolotl, frog, duck, penguin), each with its own coats, naps, tricks and habits. Stroke one with the cursor, or click near it to play.

Speed, nap delay and frame rate are in `settings.conf`, which is reloaded as soon as you save it: `~/.config/pitterpat` on Linux, `~/Library/Application Support/pitterpat` on Mac, `%APPDATA%\pitterpat` on Windows.

## Where it works

| | Pet | Cursor styles |
|---|---|---|
| Windows 10 and 11 | yes | yes |
| macOS 11 and later | yes | no, macOS doesn't let apps change the cursor |
| GNOME | yes, after logging out and in once | yes |
| COSMIC | yes | after logging out and in |
| KDE, Hyprland, Sway | yes | yes |
| Xfce, Cinnamon, MATE | yes | yes |

Wayland hides the cursor from other programs. On GNOME, Pitterpat adds a small shell extension that tells it where the cursor is; on KDE it loads a KWin script. On other desktops it uses a transparent layer that passes clicks through.

Tested so far: COSMIC, GNOME and the Windows build under Wine. The Mac build and the other desktops compile but nobody has reported back yet, so [please do](https://github.com/RephlexZero/pitterpat/issues).

## How it moves

Nobody animated the walk. Each animal has a neural network with 2,673 weights that drives its legs in a small physics simulation at 60 decisions a second. Evolution strategies trained it: try thousands of slightly different networks, keep the direction that walked better, repeat 2,600 times. The training runs on a CPU, in about two minutes an animal:

```sh
cargo run --release -p pitterpat-gym -- fox 2600
```

Naps, tricks and stretches are posed by hand and blended in with springs.

The models are not meshes in files. Each is a few dozen rounded shapes in [`species.rs`](crates/core/src/species.rs), melted together, skinned to 19 bones and drawn in two tones with an ink outline by a small software renderer. The app and the website share all of it.

It uses about 9 MB of memory on Linux and, on a Ryzen 5800X, about 5% of one core while running, 1% while napping and nothing while paused. It never goes online and never reads your keyboard.

## Build

```sh
cargo run --release -p pitterpat
cd crates/web && trunk serve
```

[AGENTS.md](AGENTS.md) explains the layout and how to add an animal.

## Thanks

To Neko, who has chased cursors since the 1980s. The website's typeface is [Grandstander](https://github.com/Etcetera-Type-Co/Grandstander), under the [Open Font License](crates/web/fonts/OFL.txt).

[MIT](LICENSE)
