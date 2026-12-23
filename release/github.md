Incubation Recompiled: Battle Isle: Incubation (Blue Byte, 1997) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need Battle Isle: Incubation from GOG** (the main menu shows version 1.52e, or 1.52d with German texts). No game data is included.

## Changes in 0.9-beta

- The controller has buttons for a mission's commands: X the next soldier, Y the soldier's view, LB a visible enemy, the right stick pressed the magnifying glass.
- The list of soldiers in the supply base shows their names; before, every row showed a number. With more than nine soldiers the list now scrolls.
- With the *Software* renderer, the third pointer setting in the option bar shows an arrow; before, the pointer disappeared.
- Error messages of the game itself are now in `incubation-rust.log`, to attach to an issue.
- A sound that starts right after loading keeps its beginning; up to a quarter of a second could be cut off.
- On a Steam Deck, the on-screen keyboard no longer opens over the game when it starts.
- With VSync off, the frame rate is exact: 60 and 30 frames a second, where it was 59.3 and 29.8.
- Disc images made with Alcohol 120% (`.mdf`) that hold the disc's subchannel data can be read; before, the launcher refused them.

The full history is in `CHANGELOG.md`.

## Downloads

- `incubation-rust-0.9-beta-windows-x64.zip`: unzip anywhere and start `incubation-rust.exe`. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `incubation-rust-0.9-beta-linux-x64.AppImage`: make it executable and start it.
- `incubation-rust-0.9-beta-SHA256SUMS.txt`: checksums of both.

Choose your game folder in the launcher, or drop the folder onto its window.

## Features

- The 3dfx Glide renderer, drawn by the graphics card (or the CPU), at higher resolutions than the original, with optional anti-aliasing, and no 3dfx card or Glide wrapper. The original software renderer is still available.
- A launcher for the game folder, resolution, anti-aliasing, window or fullscreen, renderer, text language, options and hotkeys, which checks that the game files are the right version.
- The Wilderness Missions add-on, started from the launcher.
- English or German texts, chosen in the launcher. A fan patch adds German speech; see `incubation-rust-README.txt` in the zip.
- CD music and cutscene soundtracks, from the GOG version's Ogg files, with a working music volume button.
- A controller works as a mouse, has buttons for a mission's main commands, and saves with A.
- Even frame pacing, optional VSync, an optional 60 FPS in missions, and an optional question before "Give up!".

## Status

This is a beta. The picture is 4:3. If something doesn't work, please open an issue and attach `incubation-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify incubation-rust-0.9-beta-linux-x64.AppImage --repo retro-gaming-tools/inc-tiro-twm-rust

You can also build the release yourself with `./build.sh`, and check the translated code against your own copy of the game with `./regenerate.sh /path/to/the/game`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by Ubisoft or Blue Byte. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders.
