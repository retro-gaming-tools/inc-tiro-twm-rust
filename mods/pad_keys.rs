//! Gives the controller's free buttons keys of a mission (user, 2026-12-23):
//! X the next soldier, Y the soldier's view, LB a visible enemy, a click of
//! the right stick the magnifying glass. The other commands stay clicks, so
//! that no slip costs a turn or an item. Back (the overview map) and a click of
//! the left stick (defence) were tried and taken out again (user, 2026-12-23).
//!
//! `Incubation.exe` 0x41b6e0 is the mission's message handler,
//! `handle(message, out, wparam, lparam)`, cdecl. The runtime sends the buttons
//! as WM_KEYDOWN with Windows' gamepad key codes, which the game doesn't know,
//! so they do nothing in the menus. Here they become the WM_CHAR the keyboard
//! sends for the key. Letters count only as capitals in the original
//! (`docs/original-engine.md` in the port repo, "Keys and buttons in a
//! mission").

use crate::code::*;
use recomp_runtime::Cpu;

const WM_KEYDOWN: u32 = 0x100;
const WM_CHAR: u32 = 0x102;

/// Windows' key codes of the controller's buttons.
const VK_GAMEPAD_X: u32 = 0xc5;
const VK_GAMEPAD_Y: u32 = 0xc6;
const VK_GAMEPAD_LEFT_SHOULDER: u32 = 0xc8;
const VK_GAMEPAD_RIGHT_THUMBSTICK_BUTTON: u32 = 0xd2;

/// Not 0 while a text field is open, such as the chat's in a network game: no
/// button may type into it.
const EDITING: u32 = 0x5057f0;

/// The character of the mission key a controller button stands for.
fn mission_key(button: u32) -> Option<char> {
    match button {
        VK_GAMEPAD_X => Some('\t'),
        VK_GAMEPAD_Y => Some(' '),
        VK_GAMEPAD_LEFT_SHOULDER => Some('T'),
        VK_GAMEPAD_RIGHT_THUMBSTICK_BUTTON => Some('G'),
        _ => None,
    }
}

pub fn f_0041b6e0(cpu: &mut Cpu) {
    let message = cpu.r32(cpu.esp + 4) & 0xffff;
    if message == WM_KEYDOWN && cpu.r32(EDITING) == 0 {
        if let Some(key) = mission_key(cpu.r32(cpu.esp + 12)) {
            cpu.w32(cpu.esp + 4, WM_CHAR);
            cpu.w32(cpu.esp + 12, key as u32);
        }
    }
    o_0041b6e0(cpu);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controller_buttons_are_mission_keys() {
        let keys = [VK_GAMEPAD_X, VK_GAMEPAD_Y, VK_GAMEPAD_LEFT_SHOULDER, VK_GAMEPAD_RIGHT_THUMBSTICK_BUTTON].map(mission_key);
        assert_eq!(keys, [Some('\t'), Some(' '), Some('T'), Some('G')]);
        // Back and the left stick's click do nothing (user, 2026-12-23).
        assert!([0xd0, 0xd1].into_iter().all(|button| mission_key(button).is_none()));
        // Real keys stay as they are: Tab, Enter, Escape, T, F1.
        assert!([0x09, 0x0d, 0x1b, 0x54, 0x70].into_iter().all(|key| mission_key(key).is_none()));
    }
}
