Incubation Recompiled: Battle Isle: Incubation (Blue Byte, 1997) as a native Windows and Linux program, translated statically from the original into Rust, on a runtime built on SDL3. The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**You need Battle Isle: Incubation from GOG** (the main menu shows version 1.52e, or 1.52d with German texts). No game data is included.

## Changes in 0.7-beta

- Crackling in the sound is fixed: a little less sound was made than the sound card played, and the gaps that left could be heard.
- **F7** turns VSync off and on while you play, with a short note saying which, and the choice is kept for the next start. It's on by default, as before. `--vsync=off` or `--vsync=on` on the command line works too.
- A new launcher row, *Hotkeys...*, moves the port's own keys (fullscreen, frame counter, frame rate, VSync) to other keys or controller buttons, or turns them off.
- A new launcher row, *Skip launcher next time*, starts the game straight away from then on. `--launcher` on the command line, or Shift held during the start, brings the launcher back.
- A game folder that can't be written to, such as on a CD or DVD, is copied once and played from the copy, and a disc drive can be chosen like a disc image. This hasn't been tried with a real drive yet.
- Disc images and read-only folders are unpacked or copied into `incubation-rust-game` instead of `game`, so that several ports can share a folder. A `game` folder that already holds the files keeps being used.
- The launcher remembers a chosen disc image or read-only disc, where it used to switch to the folder it unpacked or copied it into. If the image or disc is gone later, the game runs from that copy.
- The settings and the log are named after the program: `incubation-rust.settings.ini` and `incubation-rust.log` (the run before's: `incubation-rust-previous.log`). An earlier `settings.ini` is still read until the new file exists.
- On Linux, a new row *Files kept* under *Advanced settings* chooses where the settings, the log and unpacked discs go: beside the program, as before, or in the XDG folders under your home.
- The launcher shows error messages in full, on a page of their own, where it used to cut them to one line, with a button that copies the message to the clipboard. *Start game* shows the message again.
- A long line about the game folder is shown whole in the launcher instead of losing its beginning.
- The launcher's row *3D drawn by* is gone: the graphics card draws the Glide renderer's 3D wherever it has OpenGL 3.3, and an earlier choice of *CPU* no longer counts. Without OpenGL 3.3 the CPU still draws by itself, and `incubation-rust.log` says which of the two draws.
- Where the graphics card draws, the Glide renderer's textures are filtered 16x anisotropically.
- Starting in fullscreen no longer shows the game for about a second as a window off to one side first, and the opening logo is in the middle of the screen.
- The middle and side mouse buttons and the wheel are passed on to the game, which itself uses little of them: a middle click counts on the password screen.
- `incubation-rust.log` lists the size and SHA-256 of each game file the port checks.
- The README starts with what the port adds over the original, and lists the controller layout and the full SHA-256 values.

The full history is in `CHANGELOG.md`.

## Downloads

- `incubation-rust-0.7-beta-windows-x64.zip`: unzip anywhere and start `incubation-rust.exe`. Windows may warn that the program is from an unknown publisher, because it isn't code-signed: choose "More info", then "Run anyway".
- `incubation-rust-0.7-beta-linux-x64.AppImage`: make it executable and start it.
- `incubation-rust-0.7-beta-SHA256SUMS.txt`: checksums of both.

Choose your game folder in the launcher, or drop the folder onto its window.

## Features

- The 3dfx Glide renderer, drawn by the graphics card (or the CPU), at higher resolutions than the original, with no 3dfx card or Glide wrapper. The original software renderer is still available.
- A launcher for the game folder, resolution, window or fullscreen, renderer, text language and options, which checks that the game files are the right version.
- The Wilderness Missions add-on, started from the launcher.
- English or German texts, chosen in the launcher. A fan patch adds German speech; see `incubation-rust-README.txt` in the zip.
- CD music and cutscene soundtracks, from the GOG version's Ogg files, with a working music volume button.
- A controller works as a mouse.
- Even frame pacing with vsync, an optional 60 FPS in missions, and an optional question before "Give up!".

## Status

This is a beta. The picture is 4:3. If something doesn't work, please open an issue and attach `incubation-rust.log` from beside the program.

## Checking these files

GitHub built these files from the tagged source with `./build.sh`, in the workflow run linked to this release. Each file has a provenance attestation:

    gh attestation verify incubation-rust-0.7-beta-linux-x64.AppImage --repo retro-gaming-tools/inc-tiro-twm-rust

You can also build the release yourself with `./build.sh`, and check the translated code against your own copy of the game with `./regenerate.sh /path/to/the/game`.

## Legal

This is a fan project. It isn't affiliated with or endorsed by Ubisoft or Blue Byte. The recompiler, runtime, mods and build are MIT-licensed. The translated game code isn't licensed, because it belongs to the game's rights holders.
