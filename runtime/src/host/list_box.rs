//! Windows' list box, for a game that keeps lists in one without showing it:
//! Incubation has the names of the squad's soldiers in one and draws them itself.
//! Only what such a game asks for is here: adding, emptying, reading, counting.

use crate::cpu::Cpu;

const LB_ADDSTRING: u32 = 0x180;
const LB_RESETCONTENT: u32 = 0x184;
const LB_GETTEXT: u32 = 0x189;
const LB_GETCOUNT: u32 = 0x18b;
/// The answer to an entry that isn't there.
const LB_ERR: u32 = u32::MAX;
const LBS_SORT: u32 = 2;

#[derive(Default)]
pub struct ListBox {
    sorted: bool,
    entries: Vec<String>,
}

impl ListBox {
    pub fn new(style: u32) -> ListBox {
        ListBox { sorted: style & LBS_SORT != 0, entries: Vec::new() }
    }

    /// Adds an entry, at the end or in its place in the alphabet, and returns where.
    fn add(&mut self, text: String) -> u32 {
        let place = match self.sorted {
            true => self.entries.partition_point(|entry| entry.to_lowercase() <= text.to_lowercase()),
            false => self.entries.len(),
        };
        self.entries.insert(place, text);
        place as u32
    }
}

/// Whether `class`, as `CreateWindowExA` names it, is Windows' list box.
pub fn is_list_box(class: &str) -> bool {
    class.eq_ignore_ascii_case("LISTBOX")
}

/// Answers a message to the list box `window`. None if it isn't one.
pub fn send(cpu: &mut Cpu, window: u32, message: u32, wparam: u32, lparam: u32) -> Option<u32> {
    let text = if message == LB_ADDSTRING { cpu.string(lparam) } else { String::new() };
    let list = cpu.host.list_boxes.get_mut(&window)?;
    Some(match message {
        LB_ADDSTRING => list.add(text),
        LB_RESETCONTENT => {
            list.entries.clear();
            0
        }
        LB_GETTEXT => match list.entries.get(wparam as usize).cloned() {
            Some(entry) => {
                cpu.write_string(lparam, &entry);
                entry.chars().count() as u32
            }
            None => LB_ERR,
        },
        LB_GETCOUNT => list.entries.len() as u32,
        _ => 0,
    })
}
