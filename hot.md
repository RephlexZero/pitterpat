# Hot: what's in progress

As of 2026-12-31 (log.md to 2026-12-31).

## In progress

Version 0.9.0 makes sixty-three animals: six fish, six birds, and a teddy bear that walks on two feet (issue 18). It redraws the eel and the jellyfish, lets squid, octopus and jellyfish thrust, adds a leopard coat for the cat, two kitsune coats for the fox and ten accessories, and lets every animal do all of its moves by itself.

Version 0.8.0 moves the settings page from the website into the app, keeps a damaged settings file, and shows one tray icon after Explorer restarts. Versions up to 0.7.2 still open the website, which now asks them to update.

Animals and accessories can take colours of your own, picked on the settings page. Not tried yet in Firefox, in Safari, or on Windows and macOS.

A user reported that Windows Defender calls the 0.6.0 download a trojan. The exact name it gave is not known yet. Version 0.6.1 answered with what is in our hands: the program now says who it is, and it updates itself on Windows without PowerShell. It also adds a bear and a monkey, which makes forty-nine animals.

Version 0.6.2 adds a sea otter from an outside pull request, which makes fifty animals, and stops the chicken's egg from jumping to its front when it looks round.

Version 0.7.0 adds OBS mode for Windows, from an outside pull request. It was filmed with OBS 33 on GitHub's Windows machine, not yet with a game on somebody's PC.

Version 0.7.1 adds a switch to ignore dragging and scrolling (issue 7) and a new way to notice full screen on a Mac (issue 8), which the reporter still has to confirm on macOS 27.3.

The Microsoft Store version went live on 2026-12-30, because Smart App Control blocks programs without a signature and the Store signs what it delivers. The website and the README offer it first on Windows. The zip stays.

Version 0.7.2 fixes KDE under Wayland: clicks and the cursor setting did nothing there (issues 13 and 14). Both work in KWin 6.6, still to be tried on somebody's real KDE desktop.

## Next, in order

1. Watch the first release that goes to the Store by itself, because only that tests the values `AGENTS.md` lists.
2. Send the program to Microsoft as a false positive, through the form on their website. It has no command line.
3. Look at the website on a real phone, above all for the black box around the live animal.
4. Try the settings page in Safari itself, and on real Windows and macOS.

## Not tried on a real machine yet

Windows, macOS, KDE on real hardware, Hyprland, Sway and a plain X11 session. The README lists what has been tested.

## Questions for the owner

Which name did Defender give the file, and where did it come from?
