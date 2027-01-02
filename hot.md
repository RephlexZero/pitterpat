# Hot: what's in progress

As of 2027-01-02 (log.md to 2027-01-01).

## In progress

Version 0.9.0 makes sixty-three animals: six fish, six birds, and a teddy bear that walks on two feet (issue 18). It redraws the eel and the jellyfish, lets squid, octopus and jellyfish thrust, adds a leopard coat for the cat, two kitsune coats for the fox and ten accessories, and lets every animal do all of its moves by itself.

Version 0.8.0 moves the settings page from the website into the app, keeps a damaged settings file, and shows one tray icon after Explorer restarts. Versions up to 0.7.2 still open the website, which now asks them to update.

Animals and accessories can take colours of your own, picked on the settings page. Not tried yet in Firefox, in Safari, or on Windows and macOS.

A user reported that Windows Defender calls the 0.6.0 download a trojan. The exact name it gave is not known yet. Version 0.6.1 answered with what is in our hands: the program now says who it is, and it updates itself on Windows without PowerShell. It also adds a bear and a monkey, which makes forty-nine animals.

Version 0.7.1 adds a switch to ignore dragging and scrolling (issue 7) and a new way to notice full screen on a Mac (issue 8), which the reporter still has to confirm on macOS 27.3.

The Microsoft Store version went live on 2026-12-30, because Smart App Control blocks programs without a signature and the Store signs what it delivers. The website and the README offer it first on Windows. The zip stays.

Version 0.7.2 fixes KDE under Wayland: clicks and the cursor setting did nothing there (issues 13 and 14). Both work in KWin 6.6, still to be tried on somebody's real KDE desktop.

Version 0.10.0 adds a distance from the cursor in millimetres (issue 31), puts the animals in seven groups in the tray menu (issue 30), feels scrolling on GNOME, KDE and COSMIC (issue 29) and shows the jellyfish's backpack. Scrolling still has to be tried with a real touchpad and on somebody's real KDE and COSMIC.

Version 0.11.0 draws the animal faster and sends only what changed to the screen (pull request 33 and our work on it), says on screen whatever the animal needs from you first, and keeps the GNOME tray menu open after a choice. Most of the new messages, and more than one screen, still have to be seen on a real desktop.

## Next, in order

1. Watch the first release that goes to the Store by itself, because only that tests the values `AGENTS.md` lists.
2. Send the program to Microsoft as a false positive, through the form on their website. It has no command line.
3. Look at the website on a real phone, above all for the black box around the live animal.
4. Try the settings page in Safari itself, and on real Windows and macOS.

## Not tried on a real machine yet

Windows, an Intel Mac, KDE on real hardware, Hyprland, Sway and a plain X11 session. The README lists what has been tested.

## Questions for the owner

Which name did Defender give the file, and where did it come from?
