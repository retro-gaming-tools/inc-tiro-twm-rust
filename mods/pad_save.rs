//! Saves with the controller. In the save window, A on a slot opens its name
//! field, as a click does; the game then waits for Enter, which a controller
//! hasn't got. A pressed again on that slot is Enter here (user, 2026-12-15:
//! "just a, no y"), and a slot saved with no name typed gets "Save N"
//! ("Spielstand N" in German), N its number, instead of none ("yes: save n
//! with number"). An old save keeps its name. A second mouse click stays as
//! the original has it: nothing.
//!
//! `Incubation.exe` 0x448430 is the save and load window's message handler,
//! `handle(message, out, wparam, lparam)`, cdecl. It hands WM_CHAR to the
//! game's text input, which saves on Enter to the slot under the pointer.
//! The window's state: `SaveWindow` below, and `docs/original-engine.md` in
//! the port repo ("Save and load window").

use crate::code::*;
use recomp_runtime::{host, Cpu};
use std::sync::atomic::{AtomicU32, Ordering};

/// The save and load window's state, globals of `Incubation.exe`.
struct SaveWindow;

impl SaveWindow {
    /// Not 0 while a name field is open (the game's text input, which other
    /// windows use too).
    const EDITING: u32 = 0x5057f0;
    /// The field's text: the slot number, "_", then the name.
    const TEXT: u32 = 0x50580c;
    /// The slot under the pointer (the list's scroll plus the row), -1
    /// outside the list.
    const SLOT: u32 = 0x50c764;
    /// What the window is for: 1 saves, 3 saves in a play-by-mail game; 0, 2
    /// and 4 load.
    const MODE: u32 = 0x50c76c;
    const MODE_SAVE: u32 = 1;
    const MODE_SAVE_PBM: u32 = 3;
}

const WM_CHAR: u32 = 0x102;
const WM_LBUTTONDOWN: u32 = 0x201;
const ENTER: u32 = 13;
const NONE: u32 = u32::MAX;

/// The slot whose name field the game opened, NONE when none is open.
static EDITED: AtomicU32 = AtomicU32::new(NONE);

pub fn f_00448430(cpu: &mut Cpu) {
    let editing = cpu.r32(SaveWindow::EDITING) != 0;
    let message = cpu.r32(cpu.esp + 4) & 0xffff;
    let slot = cpu.r32(SaveWindow::SLOT);
    let mode = cpu.r32(SaveWindow::MODE);
    let saving = mode == SaveWindow::MODE_SAVE || mode == SaveWindow::MODE_SAVE_PBM;
    if saving && editing && message == WM_LBUTTONDOWN && host::click_from_controller(cpu) && EDITED.load(Ordering::Relaxed) == slot {
        if cpu.string(SaveWindow::TEXT) == format!("{slot}_") {
            let german = host::command(cpu).to_ascii_lowercase().contains("-german");
            let name = if german { "Spielstand" } else { "Save" };
            cpu.write_string(SaveWindow::TEXT, &format!("{slot}_{name} {slot}"));
        }
        // Enter, as the keyboard gives it: the game saves and closes.
        cpu.w32(cpu.esp + 4, WM_CHAR);
        cpu.w32(cpu.esp + 12, ENTER);
        cpu.w32(cpu.esp + 16, 1);
    }
    o_00448430(cpu);
    let open = cpu.r32(SaveWindow::EDITING) != 0;
    if open && !editing {
        EDITED.store(cpu.r32(SaveWindow::SLOT), Ordering::Relaxed);
    } else if !open {
        EDITED.store(NONE, Ordering::Relaxed);
    }
}
