//! Windows' own mouse pointer, for a game that shows it with `SetCursor` instead
//! of drawing one: Incubation does at pointer level 3 with the software renderer.
//! The window holds the mouse and hides the system's pointer (`video.rs`), so it's
//! drawn into the picture the window gets, at the game's pointer.

/// What `LoadCursorA` gives for any pointer but the cross.
pub const ARROW: u32 = 0x10;
/// What `LoadCursorA` gives for `IDC_CROSS`.
pub const CROSS: u32 = 0x11;
/// The name of Windows' cross in `LoadCursorA`.
const IDC_CROSS: u32 = 0x7f03;

/// The arrow as Windows draws it at 640x480: `#` black, `o` white. Its tip, the
/// first character, is where it points.
const ARROW_ROWS: [&str; 19] = [
    "#",
    "##",
    "#o#",
    "#oo#",
    "#ooo#",
    "#oooo#",
    "#ooooo#",
    "#oooooo#",
    "#ooooooo#",
    "#oooooooo#",
    "#ooooooooo#",
    "#oooooo#####",
    "#ooo#oo#",
    "#oo##oo#",
    "#o#  #oo#",
    "##   #oo#",
    "#     #oo#",
    "      #oo#",
    "       ##",
];
/// How far the cross's white lines reach from its middle.
const CROSS_REACH: i32 = 8;

/// The handle for a pointer's name.
pub fn load(name: u32) -> u32 {
    if name == IDC_CROSS { CROSS } else { ARROW }
}

/// The pixels of a pointer at `x`, `y` on a picture: each one's index and
/// whether it's white (else black). None for handle 0, no pointer. What would
/// lie outside the picture is left out.
pub fn pixels(handle: u32, (x, y): (u32, u32), (width, height): (u32, u32)) -> Vec<(usize, bool)> {
    let mut found = Vec::new();
    let mut put = |dx: i32, dy: i32, white: bool| {
        let (across, down) = (x as i32 + dx, y as i32 + dy);
        if (0..width as i32).contains(&across) && (0..height as i32).contains(&down) {
            found.push((down as usize * width as usize + across as usize, white));
        }
    };
    match handle {
        0 => {}
        CROSS => {
            for dy in -CROSS_REACH - 1..=CROSS_REACH + 1 {
                for dx in -CROSS_REACH - 1..=CROSS_REACH + 1 {
                    let (near, far) = (dx.abs().min(dy.abs()), dx.abs().max(dy.abs()));
                    if near <= 1 {
                        put(dx, dy, near == 0 && far <= CROSS_REACH);
                    }
                }
            }
        }
        _ => {
            for (dy, row) in ARROW_ROWS.iter().enumerate() {
                for (dx, dot) in row.bytes().enumerate().filter(|&(_, dot)| dot != b' ') {
                    put(dx as i32, dy as i32, dot == b'o');
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrow_points_with_its_tip_and_the_cross_with_its_middle() {
        let arrow = pixels(ARROW, (100, 50), (640, 480));
        assert_eq!(arrow.first(), Some(&(50 * 640 + 100, false)));
        assert!(arrow.contains(&(52 * 640 + 101, true)));
        assert!(pixels(CROSS, (100, 50), (640, 480)).contains(&(50 * 640 + 100, true)));
        assert!(pixels(0, (100, 50), (640, 480)).is_empty());
        assert_eq!((load(IDC_CROSS), load(0x7f00)), (CROSS, ARROW));
    }

    #[test]
    fn a_pointer_at_the_edge_is_cut_and_doesnt_wrap() {
        for handle in [ARROW, CROSS] {
            for (index, _) in pixels(handle, (639, 479), (640, 480)) {
                assert!(index < 640 * 480 && index % 640 >= 630, "{index}");
            }
            for (index, _) in pixels(handle, (0, 0), (640, 480)) {
                assert!(index % 640 < 12 && index / 640 < 19, "{index}");
            }
        }
    }
}
