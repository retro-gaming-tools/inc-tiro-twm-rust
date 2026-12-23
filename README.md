# Incubation, recompiled

A native Windows and Linux version of Incubation, made by translating the game's original Windows program statically into Rust, on a new runtime built on SDL3. The version is in `VERSION`, and releases are at https://github.com/retro-gaming-tools/inc-tiro-twm-rust/releases. On macOS there are no releases, but you can [build it yourself](#building-on-macos).

The coding was done by AI (Claude, by Anthropic). The testing was done by a human.

**No game data is included.** You need the GOG release of Battle Isle: Incubation, version 1.52e. The program reads the game's files from your copy when it starts, and checks every program file by SHA-256 before it runs.

## Enhancements

- **Native on Windows and Linux** (AppImage): no Wine, compatibility settings or wrappers.
- **Higher 3D resolution**: the Glide renderer's 3D view from 640 x 480 up to 3840 x 2880, drawn on the graphics card, with no 3dfx card or Glide wrapper.
- **Controller support**: play the menus and missions with a gamepad as the mouse, with buttons for a mission's main commands ([controls](#controller)).
- **Smooth frame rate**: an even 30 frames a second in step with the display, or 60 (animations then run twice as fast).
- **Fullscreen or window**, switched with F11 at any time.
- **English or German texts**, chosen in the launcher.
- **No accidental give-ups**: the game asks before *Give up!* ends a mission.
- **A launcher** in the look of the game's menus, which finds and checks your game files and takes a folder or a disc image.
- **VSync on or off**, in the launcher's Graphics tab or with F7 while you play.
- **Anti-aliasing** (MSAA, 2x to 8x) for smoother edges of the Glide renderer's 3D, in the launcher's Graphics tab or with F6 while you play.

## The launcher

![The launcher](release/launcher.png)

The launcher opens before the game. Your choices are saved in `incubation-rust.settings.ini` beside the program (beside the `.AppImage` file on Linux; see *Files kept* under the *Advanced* tab), and `--play` on the command line skips the launcher.

The settings are on tabs along the top: **Main**, **Graphics**, **Hotkeys** and **Advanced**. Change tab with LB and RB on a controller, Q and E, Page Up and Page Down, Ctrl+Tab (with Shift to go back), or a click on the tab. Escape or B goes back to *Main*, and leaves the launcher from there. *Start game* and *Quit* stay at the bottom of every tab.

**Main**

- **Game files** (information only): where your copy of the game is, and which version was found (GOG, 1.52e), or what's missing.
- **Choose folder...**: pick a folder in a dialog. You can also drop a folder or disc image onto the window.
- **Choose a disc image or game file**: pick any file of the game, or a disc image that holds the supported version.
- **Text language**: *English* or *German*. It picks only the texts (menus, briefings, info screens); speech and cutscene voices don't change. The GOG version has both. The fan-made German patch adds German speech, which then plays with either setting, but it also writes German texts into the game's *English* text folder (`DATA/TXT/English`: the menus, the main campaign's briefings and the unit data), so a patched copy shows German there with either setting. For English texts with German speech, copy GOG's `DATA/TXT/English` back over the patched one. With English chosen on such a copy, the launcher says so at the bottom.
- **Wilderness Missions**: *Off* starts the main campaign, with its intro. *On* starts the Wilderness Missions add-on.
- **Ask before giving up**: *On* asks Yes or No before *Give up!*, which ends the mission as lost. The original gives up at once on Escape, a key players tend to press expecting a menu. *Off* is the original behaviour.

**Graphics**

- **3D resolution**: the size the 3D view is drawn at with the Glide renderer, from the original 640 x 480 to several higher resolutions. Menus and the interface stay at the game's 640 x 480 and are scaled to fit. With the Software renderer this row is greyed out, because that renderer always draws at 640 x 480.
- **Anti-aliasing**: *Off* (the default), *2x*, *4x* or *8x* samples per pixel, which smooth the edges of the 3D view's polygons, such as walls and units against the floor. Higher costs more of the graphics card's speed and memory; a card that offers fewer uses the most it has. It smooths the edges of polygons only: the edges of see-through parts of textures stay as they are. The same as F6 in the game. Greyed out with the Software renderer, or when the CPU draws the 3D.
- **Display**: *Window* or *Fullscreen*.
- **Renderer**: *Glide* (the default) is the game's 3dfx renderer, drawn by this program without a 3dfx card or a Glide wrapper, at the 3D resolution above. The graphics card draws it, with OpenGL 3.3; on a machine with no OpenGL 3.3, or only a software one, the CPU draws it by itself, where higher resolutions need a faster CPU. *Software* is the game's original software renderer, at 640 x 480.
- **VSync**: *Off* by default; *On* shows each picture at the screen's refresh, so none is torn. The same as F7 in the game.
- **Frame rate**: *30* (the default) shows missions at the 30 frames a second the game asks for, at even intervals in step with the display. *60* shows them at 60: smoother, but the game moves its animations a fixed step each frame, so units and markers move twice as fast (the original does the same when it runs fast). *Original* runs the game's own frame limiter, which lets frames alternate between 16 and 33 ms. **F9** in the game steps on from this choice: 30, 60, Original, 30 again, and says which for three seconds. The map (25) and briefings (20) keep their rates. F9 does nothing to see in the main menus, which don't use the game's frame limiter: a press there still counts, and its note shows when the next mission or the map starts.

**Hotkeys**

- Change the port's own keys (anti-aliasing, VSync, frame rate, frame counter, fullscreen, listed in the order of their keys): choose a row, press the new key or controller button (B or Escape cancels); Delete, Backspace or X turns a hotkey off, and *Reset to defaults* brings back the keys below. While a row waits for its key, every key and button is taken for it, so the tab keys can be chosen as hotkeys too.

**Advanced**

- **Skip launcher next time**: *On* starts the game straight away from then on. `--launcher` on the command line, or Shift held while the port starts, brings the launcher back.
- **Files kept** (Linux only): *Beside program* (the default: `incubation-rust.settings.ini`, `incubation-rust.log` and unpacked or copied discs beside the `.AppImage`) or *Home (XDG)* (`~/.config/incubation-rust` for the settings, `~/.local/share/incubation-rust` for the log and the discs, or under `$XDG_CONFIG_HOME` and `$XDG_DATA_HOME`; for AppImage managers that keep all AppImages in one folder). `--xdg` on the command line does the same. The choice is remembered. A change counts at once and saves the settings; files already there aren't moved, and the running program's log stays where it was opened.

When something is wrong with the game files, or unpacking or copying a disc fails, the whole message is shown on a page of its own (Up and Down or the wheel scroll a long one); *Start game* shows it again. *Copy to clipboard* on that page (or C, or X on a controller) copies the message with the version number, to paste into a report; on Linux, paste it before closing the launcher unless your desktop keeps a clipboard history.

The two lines at the bottom give hints, such as dropping the game folder on the window. In yellow, they warn about files whose names differ only in case, which on Linux usually means a patch was copied beside the files it should have replaced instead of over them. The game still starts.

The launcher works with the mouse, the keyboard (arrow keys to choose and change, Enter to confirm, Escape to go back or quit) and a controller (d-pad to choose and change, A to confirm, Start to start the game, B to go back or quit, LB and RB to change tab).

In the game, **F11** switches between fullscreen and a window, **F10** (or RB) shows or hides a frame counter, and **F9** steps the frame rate through 30, 60 and Original, with a short note saying which (the launcher's Frame rate row, 30 by default, sets where it starts; it works in missions and on the map, not in the main menus). The port starts in fullscreen unless the launcher's Display row says Window. **F7** turns VSync off and on, with a short note saying which: on shows each picture at the screen's refresh, so none is torn; off (the default since this version) shows it at once, for a little less input delay, and it can tear (turn it on if you see tearing). The choice is kept for the next start, and `--vsync=off` or `--vsync=on` on the command line sets it too. **F6** steps the anti-aliasing through Off, 2x, 4x and 8x (as far as the graphics card goes), with a short note saying which; the choice is kept as the launcher's *Anti-aliasing* row, and `--msaa=2`, `4` or `8` on the command line sets it too. **The hotkeys belong to the port**: the game never sees them, so they can't be used for anything in the game. Move or turn them off on the launcher's *Hotkeys* tab if you need those keys.

## Supported versions

The port carries the GOG release's program and checks it, and the DLLs it was recompiled with, by SHA-256:

| Version | Program | Where it comes from |
|---|---|---|
| GOG release, 1.52e, with *The Wilderness Missions* | `Incubation.exe` | Battle Isle: Incubation from GOG |

Their SHA-256 values:

- `Incubation.exe`: `b07aa2478fbfaf252a585cff180d03b468d5141e0fdb5606bd09f0891024fcc9`
- `NewToolsR.dll`: `8b0b27626bc26e54742ab41deef740772fc935286f83c3cfbd960d1a8035432d`
- `MSVCRT.DLL`: `3a4cb4631f9ecd6f3f6013bc0459fca2e305a0ad00dbf34cb46e6f52d96d9d62`
- `msvcirt.dll`: `e95f8644a520dd35808a0f3b08de270bf18f82d9f60327314d23c0c2acb27c54`
- `ENGWLIB.DLL`: `df3849404142510b050f0b458300300ec108cadeae865ef3fd8e66de559cd120`
- `ENG3DFX.DLL`: `e0109d27e034c3e617c6322e19e8fa3665c2bc0e9914732833dceb308d20f016`
- `Eng3d.dll`: `0bd5bd242a4a22fde5b61da55b5ba373cf5ab5fe9079a3c36804dc1b9a722b83`

To see your files' values, open a terminal in the game's folder and run `sha256sum Incubation.exe` (Linux), `Get-FileHash Incubation.exe` (Windows PowerShell) or `certutil -hashfile Incubation.exe SHA256` (Windows Command Prompt). `incubation-rust.log`, beside the port's program, also lists the value of each file the port checked.

A file that isn't on this list is still accepted when its program code, and every place in its data that points into that code, are the same as the listed release's, which is what a translated release looks like. The launcher then shows a warning that the release isn't one it knows, and `incubation-rust.log` says which file it was. Please report how such a release goes on GitHub. A file with other code is refused as a different version.

Other releases and patch levels, such as 1.02d, aren't supported: their programs differ, and the launcher says when the files are from another version. English and German texts are both in the GOG release (see *Text language* above). The main menu shows its version as 1.52e with English texts and 1.52d with German ones: the letter is the language, and it's the same version.

## Starting

Install the GOG release, then pick its folder or any file in that folder in the launcher, or drop the folder on the window. The port reads the game from there. For the add-on, set *Wilderness Missions* to *On*.

A disc image with the same program files, or a game folder that's read-only, is unpacked or copied once into `incubation-rust-game` beside the program (or in `~/.local/share/incubation-rust` with *Files kept* set to *Home (XDG)*), so that several ports can share a folder. A `game` folder there that already holds the files keeps being used. The launcher remembers the image or disc you chose. If it's gone later, such as a deleted image or a disc taken out, the launcher says so and the game runs from the copy, with its saves.

## What works

- The campaign and *The Wilderness Missions*: the menus, the map, briefings and missions.
- Saving and loading.
- The Glide and software renderers.
- CD music and the cutscenes' sound.
- English and German texts.

### Keyboard

The letter keys in a mission need **Shift** or Caps Lock, as in the original; a small letter does nothing:

| Key | Does |
|---|---|
| D | Defence mode |
| H | Heal |
| W | The weapon's second mode |
| S | Stimulant |
| R | Rest |
| U | Use |
| T | Shows a visible enemy |
| G | Magnifying glass: then click an alien for its information page |
| B | The mission's briefing |

### Controller

The controller works as the mouse, in the menus and in missions:

| Control | Does |
|---|---|
| Left stick | Moves the pointer |
| Right stick | Moves the pointer slowly, for small targets |
| A or RT | Left click |
| B or LT | Right click |
| Start | Escape; in a mission, asks whether to give up |
| D-pad | Arrow keys; in a mission, left and right turn the camera |
| RB | Frame counter on and off |

In a mission it also has buttons for the commands you need most:

| Control | Does | Key |
|---|---|---|
| X | The next soldier with action points left | Tab |
| Y | Switches between the soldier's eyes and the camera on the soldier | Space |
| LB | Shows a visible enemy | T |
| Right stick pressed | Magnifying glass on and off; with it on, A on an alien opens its information page | G |

Everything else in a mission is a click on its button on the screen, such as ending the turn. Back and the left stick pressed do nothing. A button you make a hotkey on the launcher's *Hotkeys* tab does that instead.

The port's *Give up?* question has a pointer the sticks move, as in the game.

To save with the controller, press A on a slot in the save window, then A on it again. A new save gets the name *Save* and its number (*Spielstand* in German); an old one keeps its name. A name of your own needs the keyboard (Enter saves it, as in the original).

VSync (**F7** on the keyboard) and anti-aliasing (**F6**) have no button of their own; give them one on the launcher's *Hotkeys* tab.

## Known limits

- No multiplayer.
- The picture is 4:3. Menus and the interface stay at 640 x 480, scaled to the window.
- *60* in the Frame rate row makes animations run twice as fast.
- Disc images are accepted only with the same program files as the GOG release.

If something doesn't work, please open an issue and attach `incubation-rust.log`, which is beside the program (beside the `.AppImage` file on Linux, or in `~/.local/share/incubation-rust` with *Files kept* set to *Home (XDG)*). After starting again, it's `incubation-rust-previous.log`. On Linux, a crash writes its report into that log too.

## Why the source is here

So you don't have to trust a download. Everything that makes the release is in this repository:

- `src/`: the game's code, translated to Rust by the recompiler. Don't edit it by hand: it's regenerated.
- `mods/`: hand-written Rust that replaces some of the game's functions (see below).
- `runtime/`: the hand-written runtime: the CPU state, the Windows functions the game calls, video, sound and input on SDL3, and the launcher.
- `recompiler/`: the static recompiler that wrote `src/`.
- `build/`, `build.sh`, `regenerate.sh`: the Docker build for the release, and the check that the code matches your game.
- `.github/workflows/build.yml`: GitHub builds the release from a tagged commit, with build provenance.
- `CHANGELOG.md`: what changed in each version, and `changes.sh`, which shows the full diff between two versions.

## Building

You need Docker, and nothing else.

    ./build.sh

This builds an image with pinned tools (Rust, MinGW, SDL3, appimagetool), then the Windows zip and the Linux AppImage, into `dist/`.

### Building on macOS

The releases are for Windows and Linux only. Thank you to [abaranoff](https://github.com/abaranoff), who contributed the macOS build.

You don't need Docker here. You need:

- the Xcode Command Line Tools: `xcode-select --install`
- Rust, from [rustup.rs](https://rustup.rs/) (1.88 was used)
- SDL3, such as from [Homebrew](https://brew.sh/)
- your copy of the game, as above

Then, in a terminal:

```sh
brew install sdl3
git clone https://github.com/retro-gaming-tools/inc-tiro-twm-rust.git incubation-source
cd incubation-source
cargo build --release --locked
./target/release/incubation-rust
```

The program finds SDL3 beside itself (`libSDL3.0.dylib`), where macOS looks for libraries, or in Homebrew's or MacPorts' folder.

## Checking the code against your game

    ./regenerate.sh /path/to/your/game

This builds the recompiler, runs it on your copy of the game with the settings in `recomp.json`, and compares the result with `src/` and the rest of this repository. No difference means the published code is exactly what the recompiler makes from the game.

## Checking a release

Release files built by GitHub carry a provenance attestation. With the GitHub CLI:

    gh attestation verify <file> --repo retro-gaming-tools/inc-tiro-twm-rust

It tells you which workflow run and which commit built the file.

## Comparing versions

Each version has a tag `v<version>`, such as `v0.5-beta`.

    ./changes.sh 0.5-beta 0.6-beta > changes.diff

This lists the changelog entries, the commits and the files that changed, then the diff of everything written by hand: the runtime, the mods, the recompiler and the build. The translated code in `src/code/` is only summarised, because a regeneration rewrites much of it. Add `--code` for its full diff.

## Mods

Each `.rs` file in `mods/` is hand-written Rust, and a `pub fn f_XXXXXXXX(cpu: &mut Cpu)` in one replaces the game's function at that address everywhere. The translated original stays callable as `o_XXXXXXXX`. Start a mod file with `use crate::code::*;` and `use recomp_runtime::Cpu;`. A line `//! launcher: LABEL` gives the mod an On/Off row in the launcher (`launcher-off:` for one that starts off, `launcher-advanced:` for one on the Advanced tab; a label that starts `graphics:`, `sound:` or `advanced:` puts the row on that tab, whatever its kind), and its functions then begin with `if !host::mod_enabled(cpu, "FILE") { return o_XXXXXXXX(cpu); }`. `//! launcher-choice: LABEL = A | *B | C` gives a row with several values (`*` marks the default), read with `host::mod_choice(cpu, "FILE")`.

## Licence

The recompiler, the runtime, the mods and the build scripts are under the MIT licence in `LICENSE`.

The launcher's text is drawn in two bitmap fonts that are built into the program: Unscii-16 by Viznut (https://github.com/viznut/unscii, public domain; see `host/assets/Unscii-LICENSE.txt`) and Spleen by Frederic Cambus (https://github.com/fcambus/spleen, BSD 2-Clause; its licence is in `host/assets/Spleen-LICENSE.txt`).

The code in `src/code/` is translated from the program files of the original game, including the Microsoft C runtime it comes with. That code belongs to its rights holders, so no licence is granted for it here. This project isn't affiliated with or endorsed by them. Please buy the game.

Generated for `incubation` by the recompiler in `recompiler/`.
