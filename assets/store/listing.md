# Microsoft Store listing

Text to paste into Partner Center. It is a draft until the app is live.

## Properties

| Field | Value |
|---|---|
| Category | Personalization |
| Price | Free |
| Privacy policy | https://github.com/RephlexZero/pitterpat/blob/main/PRIVACY.md |
| Website | https://rephlexzero.github.io/pitterpat/ |
| Support | https://github.com/RephlexZero/pitterpat/issues |
| Licence terms | https://github.com/RephlexZero/pitterpat/blob/main/LICENSE |

## Short description

A small animal that trots after your cursor. Pick a bunny, a cat, an otter or one of dozens more.

## Description

Pitterpat is a small animal that lives on your desktop and trots after your cursor.

Choose from fifty animals, each with its own coats and habits. Cats make biscuits, bunnies binky, penguins slide on their bellies and sea otters crack clams on their chests. Dress yours up, stroke it, play with it, or let it nap when you are busy.

It stays out of your way. Clicks go straight through it, and when something goes full screen it hides in a den of its own.

- Fifty animals, with coats and accessories
- Sizes from tiny to huge, and a speed from a dawdle to instant
- Optional cursor styles and sounds
- OBS mode, to film your animal for a stream or a video
- Starts with your computer only if you say yes

Try it in your browser first: https://rephlexzero.github.io/pitterpat/

Pitterpat is free software under the GNU GPL, version 3. It has no adverts and no accounts, and collects nothing about you. The source is at https://github.com/RephlexZero/pitterpat

To stop it, choose Quit from its menu in the tray, next to the clock.

## Search terms

desktop pet, cursor, cute, animal, bunny, cat, OBS

## Why it needs runFullTrust

Pitterpat is a classic desktop program written in Rust. It draws a transparent window that lets clicks through, follows the pointer across the whole desktop, shows a tray icon and can change the cursor's style when the user picks one. These need the ordinary Windows desktop interfaces. It runs as the user and never asks for administrator rights.

## Notes for the reviewer

Pitterpat has no main window. After it starts, an animal appears near the cursor and an icon appears in the tray, perhaps behind the arrow. Right-click that icon for the menu. "Settings…" opens a web page that talks to the program on the same computer over 127.0.0.1. The cursor changes only if the user picks a style under "Cursor", and "Normal" puts it back. It asks once whether to start with the computer.

## Still needed

- At least one screenshot of a real desktop, as a PNG of 1366 by 768 or larger.
- The age rating form. There is no violence, no chat, no purchase and no sharing of data.
