Incubation Recompiled: Battle Isle: Incubation (Blue Byte, 1997) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need Battle Isle: Incubation from GOG** (the main menu shows version 1.52e, or 1.52d with German texts). No game data is included.

## Changes in 0.8-beta

- **Anti-aliasing** (MSAA 2x, 4x or 8x) smooths the edges of the Glide renderer's 3D: a new launcher row *Anti-aliasing*, **F6** in the game, or `--msaa=2`, `4` or `8` on the command line. Off by default.
- The launcher's settings are on tabs: *Main*, *Graphics*, *Hotkeys* and *Advanced* (LB and RB, Q and E, Page Up and Page Down, Ctrl+Tab, or a click). *Skip launcher next time* is on the *Advanced* tab, and the hotkeys are listed in the order of their keys.
- VSync has a row on the *Graphics* tab and is now off by default, for a little less input delay; turn it on there or with **F7** if you see tearing.
- The launcher keeps your settings when you press *Quit* too, not only *Start game*.
- A new frame counter (**F10** or RB): frames a second, the average frame time and a graph, on a see-through card.
- Saving with the controller: press A on a slot in the save window, then A on it again. A new save gets the name *Save* and its number (*Spielstand* in German); an old one keeps its name.
- The *Give up?* question has a pointer that the mouse and the controller's sticks move, as in the game; the controller couldn't move the cursor there before.
- Typed save names keep capitals, spaces, "-", "." and umlauts such as ä and ß, as your keyboard types them; before, they came out in lower case and lost most punctuation.
- Most of the game's sounds are recorded at 22 or 11 kHz; they now sound cleaner, without the faint high whistle and grit they had.
- Memory is handled more robustly over long sessions: freed memory is reused better, sound buffers are released once the game is done with them, and a request too large for the game's memory is refused and logged instead of overwriting other data.
- On Linux, a crash writes its report into `incubation-rust.log`, to attach to an issue.
- A save that can't be written, such as on a full disk, is reported to the game and in the log instead of leaving a file cut short.
- Another release of the game whose program code is the same as the GOG release's, such as a translated one, is accepted with a warning in the launcher instead of being refused.
- The port can be built from source on macOS, based on abaranoff's pull request #1 (thank you); see *Building on macOS* in the README. Releases are still Windows and Linux only.

The full history is in `CHANGELOG.md`.

## Downloads

- `incubation-rust-0.8-beta-windows-x64.zip`: unzip anywhere and start `incubation-rust.exe`. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `incubation-rust-0.8-beta-linux-x64.AppImage`: make it executable and start it.
- `incubation-rust-0.8-beta-SHA256SUMS.txt`: checksums of both.

Choose your game folder in the launcher, or drop the folder onto its window.

## Features

- The 3dfx Glide renderer, drawn by the graphics card (or the CPU), at higher resolutions than the original, with optional anti-aliasing, and no 3dfx card or Glide wrapper. The original software renderer is still available.
- A launcher for the game folder, resolution, anti-aliasing, window or fullscreen, renderer, text language, options and hotkeys, which checks that the game files are the right version.
- The Wilderness Missions add-on, started from the launcher.
- English or German texts, chosen in the launcher. A fan patch adds German speech; see `incubation-rust-README.txt` in the zip.
- CD music and cutscene soundtracks, from the GOG version's Ogg files, with a working music volume button.
- A controller works as a mouse, and saves with A.
- Even frame pacing, optional VSync, an optional 60 FPS in missions, and an optional question before "Give up!".

## Status

This is a beta. The picture is 4:3. If something doesn't work, please open an issue and attach `incubation-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify incubation-rust-0.8-beta-linux-x64.AppImage --repo retro-gaming-tools/inc-tiro-twm-rust

You can also build the release yourself with `./build.sh`, and check the translated code against your own copy of the game with `./regenerate.sh /path/to/the/game`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by Ubisoft or Blue Byte. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders.
