//! A controller, working as a mouse. Strategy games like these have too many
//! buttons on screen to map to a controller's, so the left stick moves the
//! pointer, the right stick moves it slowly for small targets, and buttons or
//! triggers click. The game only ever sees mouse messages and keys. The buttons
//! left over arrive as the key codes Windows has for them (VK_GAMEPAD_X and so
//! on), which old games don't know: a mod gives them a meaning.

use crate::cpu::Cpu;
use crate::host::video;
use std::time::Instant;

const WM_KEYDOWN: u32 = 0x100;
const WM_KEYUP: u32 = 0x101;
const WM_MOUSEMOVE: u32 = 0x200;
const WM_LBUTTONDOWN: u32 = 0x201;
const WM_LBUTTONUP: u32 = 0x202;
const WM_RBUTTONDOWN: u32 = 0x204;
const WM_RBUTTONUP: u32 = 0x205;
const MK_LBUTTON: u32 = 1;
const MK_RBUTTON: u32 = 2;

pub const AXIS_LEFT_TRIGGER: u8 = 4;
pub const AXIS_RIGHT_TRIGGER: u8 = 5;
const TRIGGER_PRESS: f32 = 0.5;
const TRIGGER_RELEASE: f32 = 0.3;
pub const BUTTON_SOUTH: u8 = 0;
pub const BUTTON_EAST: u8 = 1;
pub const BUTTON_WEST: u8 = 2;
pub const BUTTON_NORTH: u8 = 3;
pub const BUTTON_BACK: u8 = 4;
pub const BUTTON_START: u8 = 6;
pub const BUTTON_LEFT_STICK: u8 = 7;
pub const BUTTON_RIGHT_STICK: u8 = 8;
pub const BUTTON_LEFT_SHOULDER: u8 = 9;
const BUTTON_RIGHT_SHOULDER: u8 = 10;
const BUTTON_DPAD_UP: u8 = 11;
const BUTTON_DPAD_DOWN: u8 = 12;
const BUTTON_DPAD_LEFT: u8 = 13;
const BUTTON_DPAD_RIGHT: u8 = 14;
const KEY_ESCAPE: u32 = 0x1b;
const KEY_LEFT: u32 = 0x25;
const KEY_UP: u32 = 0x26;
const KEY_RIGHT: u32 = 0x27;
const KEY_DOWN: u32 = 0x28;
const VK_GAMEPAD_X: u32 = 0xc5;
const VK_GAMEPAD_Y: u32 = 0xc6;
const VK_GAMEPAD_LEFT_SHOULDER: u32 = 0xc8;
const VK_GAMEPAD_VIEW: u32 = 0xd0;
const VK_GAMEPAD_LEFT_THUMBSTICK_BUTTON: u32 = 0xd1;
const VK_GAMEPAD_RIGHT_THUMBSTICK_BUTTON: u32 = 0xd2;

const SCREEN_RIGHT: i32 = 639;
const SCREEN_BOTTOM: i32 = 479;
/// Worn sticks don't quite centre, so small readings count as none.
const DEAD_ZONE: f32 = 0.18;
/// Pixels a second at full tilt, for the left stick and the right stick.
const SPEEDS: [f32; 2] = [420.0, 90.0];
/// Longer gaps are a stall, which shouldn't throw the pointer across the screen.
const LONGEST_STEP: f32 = 0.1;

pub struct Pad {
    /// Each stick's x and y, from -1 to 1.
    pub sticks: [[f32; 2]; 2],
    /// Whether the left and right triggers are pressed.
    triggers: [bool; 2],
    last: Instant,
    /// Fractions of a pixel carried over, so slow movement still moves.
    leftover: [f32; 2],
    held: u32,
    /// The last click the game got came from the controller, not the mouse
    /// (`host::click_from_controller`).
    pub clicked: bool,
}

impl Default for Pad {
    fn default() -> Pad {
        Pad { sticks: [[0.0; 2]; 2], triggers: [false; 2], last: Instant::now(), leftover: [0.0; 2], held: 0, clicked: false }
    }
}

impl Pad {
    /// The mouse buttons the controller holds down, as Windows' MK_ flags.
    pub fn held_buttons(&self) -> u32 {
        self.held
    }
}

/// Past the dead zone, a squared curve gives fine control near the centre.
fn curve(value: f32) -> f32 {
    let beyond = ((value.abs() - DEAD_ZONE) / (1.0 - DEAD_ZONE)).clamp(0.0, 1.0);
    value.signum() * beyond * beyond
}

/// Records an axis, numbered as SDL does: left x and y, right x and y, then the
/// left and right triggers.
pub fn set_axis(cpu: &mut Cpu, axis: u8, value: f32) {
    match axis {
        0..=3 => cpu.host.pad.sticks[(axis / 2) as usize][(axis % 2) as usize] = value,
        AXIS_LEFT_TRIGGER => set_trigger(cpu, 0, BUTTON_EAST, value),
        AXIS_RIGHT_TRIGGER => set_trigger(cpu, 1, BUTTON_SOUTH, value),
        _ => {}
    }
}

/// A trigger is a button with two thresholds, so a finger resting near one
/// doesn't click over and over.
fn set_trigger(cpu: &mut Cpu, index: usize, button: u8, value: f32) {
    let held = cpu.host.pad.triggers[index];
    let down = value >= if held { TRIGGER_RELEASE } else { TRIGGER_PRESS };
    if down != held {
        cpu.host.pad.triggers[index] = down;
        set_button(cpu, button, down);
    }
}

/// How far the sticks move the pointer in `elapsed` seconds, in pixels, x
/// and y: the left stick fast, the right one for small targets. The
/// runtime's question box (`video::dialog`) moves its drawn pointer by it too.
pub(crate) fn pointer_motion(sticks: [[f32; 2]; 2], elapsed: f32) -> [f32; 2] {
    let elapsed = elapsed.min(LONGEST_STEP);
    [0, 1].map(|axis| (0..2).map(|stick| curve(sticks[stick][axis]) * SPEEDS[stick] * elapsed).sum())
}

/// Moves the pointer for the time since the last call.
pub fn advance(cpu: &mut Cpu) {
    let pad = &mut cpu.host.pad;
    let now = Instant::now();
    let elapsed = (now - pad.last).as_secs_f32();
    pad.last = now;
    let mut whole = [0i32; 2];
    let wanted = pointer_motion(pad.sticks, elapsed);
    for axis in 0..2 {
        let total = pad.leftover[axis] + wanted[axis];
        whole[axis] = total.trunc() as i32;
        pad.leftover[axis] = total.fract();
    }
    if whole == [0, 0] {
        return;
    }
    let (x, y) = cpu.host.pointer;
    let x = (x as i32 + whole[0]).clamp(0, SCREEN_RIGHT) as u32;
    let y = (y as i32 + whole[1]).clamp(0, SCREEN_BOTTOM) as u32;
    cpu.host.pointer = (x, y);
    let held = video::held_keys(cpu);
    cpu.host.post((WM_MOUSEMOVE, held, x | (y << 16)));
}

/// Handles a controller button going down or up.
pub fn set_button(cpu: &mut Cpu, button: u8, down: bool) {
    if button == BUTTON_RIGHT_SHOULDER {
        if down {
            video::toggle_stats(cpu);
        }
        return;
    }
    let (x, y) = cpu.host.pointer;
    let position = x | (y << 16);
    let mouse = |pressed, released, flag| (if down { pressed } else { released }, flag);
    let click = match button {
        BUTTON_SOUTH => Some(mouse(WM_LBUTTONDOWN, WM_LBUTTONUP, MK_LBUTTON)),
        BUTTON_EAST => Some(mouse(WM_RBUTTONDOWN, WM_RBUTTONUP, MK_RBUTTON)),
        _ => None,
    };
    if let Some((message, flag)) = click {
        let pad = &mut cpu.host.pad;
        pad.held = if down { pad.held | flag } else { pad.held & !flag };
        pad.clicked = true;
        let held = video::held_keys(cpu);
        cpu.host.post((message, held, position));
        return;
    }
    let Some(key) = button_key(button) else { return };
    cpu.host.post((if down { WM_KEYDOWN } else { WM_KEYUP }, key, 0));
}

/// The key a controller button presses, as a Windows virtual key.
fn button_key(button: u8) -> Option<u32> {
    match button {
        BUTTON_START => Some(KEY_ESCAPE),
        BUTTON_DPAD_UP => Some(KEY_UP),
        BUTTON_DPAD_DOWN => Some(KEY_DOWN),
        BUTTON_DPAD_LEFT => Some(KEY_LEFT),
        BUTTON_DPAD_RIGHT => Some(KEY_RIGHT),
        BUTTON_WEST => Some(VK_GAMEPAD_X),
        BUTTON_NORTH => Some(VK_GAMEPAD_Y),
        BUTTON_LEFT_SHOULDER => Some(VK_GAMEPAD_LEFT_SHOULDER),
        BUTTON_BACK => Some(VK_GAMEPAD_VIEW),
        BUTTON_LEFT_STICK => Some(VK_GAMEPAD_LEFT_THUMBSTICK_BUTTON),
        BUTTON_RIGHT_STICK => Some(VK_GAMEPAD_RIGHT_THUMBSTICK_BUTTON),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_free_buttons_are_windows_gamepad_keys() {
        let buttons = [BUTTON_WEST, BUTTON_NORTH, BUTTON_LEFT_SHOULDER, BUTTON_BACK, BUTTON_LEFT_STICK, BUTTON_RIGHT_STICK];
        assert_eq!(buttons.map(button_key), [0xc5, 0xc6, 0xc8, 0xd0, 0xd1, 0xd2].map(Some));
        assert_eq!(button_key(BUTTON_START), Some(KEY_ESCAPE));
        // The guide button stays the system's.
        assert_eq!(button_key(5), None);
    }

    #[test]
    fn the_sticks_move_the_pointer_by_their_tilt_and_the_time() {
        // At rest, or within the dead zone, nothing moves.
        assert_eq!(pointer_motion([[0.1, -0.1], [0.0, 0.0]], 0.05), [0.0, 0.0]);
        // The left stick fully right and down for 50 ms: 21 pixels each way.
        let [dx, dy] = pointer_motion([[1.0, 1.0], [0.0, 0.0]], 0.05);
        assert!((dx - 21.0).abs() < 0.01 && (dy - 21.0).abs() < 0.01);
        // A stall doesn't throw the pointer across the screen.
        assert_eq!(pointer_motion([[-1.0, 0.0], [0.0, 0.0]], 5.0), pointer_motion([[-1.0, 0.0], [0.0, 0.0]], 0.1));
    }
}
