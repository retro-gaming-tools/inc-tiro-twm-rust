# Changelog

Newest first. Each version has a tag `v<version>`, and `./changes.sh <old> <new>` shows the full diff between two of them, such as `./changes.sh 0.4-beta 0.5-beta`.

## 0.9-beta (2026-12-23)

- The controller has buttons for a mission's commands: X the next soldier, Y the soldier's view, LB a visible enemy, the right stick pressed the magnifying glass.
- The list of soldiers in the supply base shows their names; before, every row showed a number. With more than nine soldiers the list now scrolls.
- With the *Software* renderer, the third pointer setting in the option bar shows an arrow; before, the pointer disappeared.
- Error messages of the game itself are now in `incubation-rust.log`, to attach to an issue.
- A sound that starts right after loading keeps its beginning; up to a quarter of a second could be cut off.
- On a Steam Deck, the on-screen keyboard no longer opens over the game when it starts.
- With VSync off, the frame rate is exact: 60 and 30 frames a second, where it was 59.3 and 29.8.
- Disc images made with Alcohol 120% (`.mdf`) that hold the disc's subchannel data can be read; before, the launcher refused them.

## 0.8-beta (2026-12-15)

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
- The port can be built from source on macOS, based on abaranoff's pull request [#1](https://github.com/retro-gaming-tools/inc-tiro-twm-rust/pull/1) (thank you); see *Building on macOS* in the README. Releases are still Windows and Linux only.

## 0.7-beta (2026-12-05)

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

## 0.61-beta (2026-11-22)

- A folder that holds only a disc image can be chosen as the game.
- `recomp.log` beside the program records the launcher's steps and any crash, to attach to an issue. The run before's is kept as `recomp-previous.log`.
- Fixed memory bugs that could cut data short when the game resized a block of memory, or reuse freed memory too soon.
- The game's window messages and mouse settings behave more like Windows'.
- The README lists the supported version, how to start and the known limits in the same form as the other ports.
- The licence's exclusion of the translated game code is worded the same as in the other ports.

## 0.6-beta (2026-11-21)

- The Glide renderer is drawn by the graphics card, through OpenGL 3.3, instead of by the CPU. The launcher's new row *3D drawn by* chooses between *GPU (OpenGL)* and *CPU*, and the program falls back to the CPU by itself where OpenGL 3.3 is missing or is only software.
- The launcher has a second page, *Advanced settings*, for what the defaults get right for nearly everyone: *3D drawn by* and *Renderer*. The first page keeps the folder, resolution, display, language and game options.
- The launcher has a new look, in the dark leather and metal of the game's own menus.
- A *Frame rate* row in the launcher: *30* (the default, evenly paced), *60* in missions (experimental: animations run twice as fast) or *Original*. It replaces *Smooth frame pacing*; old settings read as 30.
- **F9** in missions and on the map steps the frame rate through 30, 60 and Original, with a short note saying which.
- The question before "Give up!" is drawn in the game's own fonts and load-and-save window.
- The launcher warns when the English texts are German, as the German fan patch leaves them.
- The mouse stays inside the window while playing, and the game starts in fullscreen unless the launcher's Display row says Window.
- The README lists the keys in the game: **F11** for fullscreen or a window, **F10** (or RB) for the frame counter, **F9** for the frame rate.
- The program shows its version in its Windows file properties.

## 0.5-beta (2026-11-09)

The first public release.

- Battle Isle: Incubation (GOG, version 1.52e) as a native 64-bit Windows and Linux program, translated statically from the original into Rust.
- The 3dfx Glide renderer, drawn on the CPU, at higher resolutions than the original. The original software renderer is still available.
- A launcher for the game folder, resolution, window or fullscreen, renderer, text language and options, which checks that the game files are the right version, and shows the version.
- The Wilderness Missions add-on, started from the launcher.
- English or German texts, both in the GOG version. The program fills gaps in the German texts, such as the add-on's briefings, from the English ones. A fan patch adds German speech.
- CD music and cutscene soundtracks from the GOG version's Ogg files, with a working music volume button.
- A controller works as a mouse.
- Even frame pacing with vsync, also in the software renderer's credits.
- An optional question before "Give up!", which the original runs at once on Escape.
- A frame-time display on F10 or RB.
- The source, the recompiler and the Docker build are published with it: `./build.sh` builds the release, and `./regenerate.sh` checks the code against your copy of the game.
