# Hot: what's in progress

As of 2026-12-29 (log.md to 2026-12-29).

## In progress

A user reported that Windows Defender calls the 0.6.0 download a trojan. The exact name it gave is not known yet. Version 0.6.1 answered with what is in our hands: the program now says who it is, and it updates itself on Windows without PowerShell. It also adds a bear and a monkey, which makes forty-nine animals.

Version 0.6.2 adds a sea otter from an outside pull request, which makes fifty animals, and stops the chicken's egg from jumping to its front when it looks round.

Version 0.7.0 adds OBS mode for Windows, from an outside pull request. It was filmed with OBS 33 on GitHub's Windows machine, not yet with a game on somebody's PC.

Version 0.7.1 adds a switch to ignore dragging and scrolling (issue 7) and a new way to notice full screen on a Mac (issue 8), which the reporter still has to confirm on macOS 27.3.

The Microsoft Store version was sent in for review by hand on 2026-12-29, because Smart App Control blocks programs without a signature and the Store signs what it delivers. The zip stays.

## Next, in order

1. Once the Store version is live, set `STORE_PRODUCT_ID` as `AGENTS.md` says, so that releases go there by themselves.
2. Send the program to Microsoft as a false positive, through the form on their website. It has no command line.
3. Look at the website on a real phone, above all for the black box around the live animal.
4. Try the settings page in Safari.

## Not tried on a real machine yet

Windows, macOS, KDE, Hyprland, Sway and a plain X11 session. The README lists what has been tested.

## Questions for the owner

Which name did Defender give the file, and where did it come from?
