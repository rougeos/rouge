//! The recorder's decoder: the kernel's input events of a multitouch
//! touchpad made into the trace's frames (T478). It is plain code with no
//! device, so that it is tested with events made by hand; the reading of a
//! device is in `main.rs`.
//!
//! Its source is the kernel's own public documentation of the multitouch
//! protocol (type B, with slots) and of the event interface: a report is the
//! events up to `SYN_REPORT`; `ABS_MT_SLOT` says which slot the following
//! events change; a tracking id of -1 lifts the slot's contact; after
//! `SYN_DROPPED` every event up to and including the next `SYN_REPORT` is
//! ignored, and the state is read back from the device. No other reader's
//! code was used.
//!
//! The compositor builds this library too, for its own reading of a touchpad
//! (T3195; `desktop/compositor/src/pad_reader.rs`).

use rouge_touchpad_trace::{Button, Contact, Frame, Tool};

#[cfg(target_os = "linux")]
pub mod device;

/// The kernel's event types and codes used here (its public interface,
/// `linux/input-event-codes.h`).
pub mod code {
    pub const EV_SYN: u16 = 0x00;
    pub const EV_KEY: u16 = 0x01;
    pub const EV_ABS: u16 = 0x03;
    pub const EV_MSC: u16 = 0x04;
    pub const EV_FF: u16 = 0x15;
    pub const SYN_REPORT: u16 = 0;
    pub const SYN_DROPPED: u16 = 3;
    pub const MSC_TIMESTAMP: u16 = 0x05;
    pub const ABS_MT_SLOT: u16 = 0x2f;
    pub const ABS_MT_TOUCH_MAJOR: u16 = 0x30;
    pub const ABS_MT_TOUCH_MINOR: u16 = 0x31;
    pub const ABS_MT_ORIENTATION: u16 = 0x34;
    pub const ABS_MT_POSITION_X: u16 = 0x35;
    pub const ABS_MT_POSITION_Y: u16 = 0x36;
    pub const ABS_MT_TOOL_TYPE: u16 = 0x37;
    pub const ABS_MT_TRACKING_ID: u16 = 0x39;
    pub const ABS_MT_PRESSURE: u16 = 0x3a;
    pub const BTN_LEFT: u16 = 0x110;
    pub const BTN_RIGHT: u16 = 0x111;
    pub const BTN_MIDDLE: u16 = 0x112;
    pub const BTN_TOOL_FINGER: u16 = 0x145;
    pub const BTN_TOOL_QUINTTAP: u16 = 0x148;
    pub const BTN_TOOL_DOUBLETAP: u16 = 0x14d;
    pub const BTN_TOOL_TRIPLETAP: u16 = 0x14e;
    pub const BTN_TOOL_QUADTAP: u16 = 0x14f;
    /// The keys of a keyboard, first and last: `KEY_ESC` to `KEY_MICMUTE`.
    pub const KEYBOARD_KEYS: (u16, u16) = (1, 248);
    pub const MT_TOOL_FINGER: i32 = 0;
    pub const MT_TOOL_PEN: i32 = 1;
    pub const MT_TOOL_PALM: i32 = 2;
}

use code::*;

/// One input event, its time in microseconds.
#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub t: u64,
    pub kind: u16,
    pub code: u16,
    pub value: i32,
}

/// Which of the optional axes the device has.
#[derive(Clone, Copy, Debug, Default)]
pub struct Has {
    pub pressure: bool,
    pub touch_major: bool,
    pub touch_minor: bool,
    pub orientation: bool,
    pub tool_type: bool,
    pub msc: bool,
}

#[derive(Clone, Copy, Debug)]
struct Slot {
    id: i32,
    x: i32,
    y: i32,
    p: i32,
    maj: i32,
    min: i32,
    o: i32,
    tool: i32,
}

const EMPTY: Slot = Slot { id: -1, x: 0, y: 0, p: 0, maj: 0, min: 0, o: 0, tool: MT_TOOL_FINGER };

/// What a fed event made.
#[derive(Debug, PartialEq)]
pub enum Out {
    /// A report ended: the pad's state.
    Frame(Frame),
    /// The kernel dropped events: write a drop line, and wait.
    Dropped { t: u64 },
    /// The report after a drop ended: read the state back from the device
    /// (`resync`), then make its frame (`frame`).
    Resync { t: u64 },
}

/// The pad's state as the events change it.
#[derive(Debug)]
pub struct Decoder {
    has: Has,
    slots: Vec<Slot>,
    cur: usize,
    /// Left, right, middle.
    buttons: [bool; 3],
    /// One to five fingers (`BTN_TOOL_FINGER` to `BTN_TOOL_QUINTTAP`).
    tools: [bool; 5],
    msc: Option<u64>,
    dropping: bool,
}

/// The key codes that count fingers, for one to five.
pub const TOOLS: [u16; 5] = [BTN_TOOL_FINGER, BTN_TOOL_DOUBLETAP, BTN_TOOL_TRIPLETAP, BTN_TOOL_QUADTAP, BTN_TOOL_QUINTTAP];
/// The buttons, in the trace's order.
pub const BUTTONS: [(u16, Button); 3] = [(BTN_LEFT, Button::Left), (BTN_RIGHT, Button::Right), (BTN_MIDDLE, Button::Middle)];

impl Decoder {
    pub fn new(slots: usize, has: Has) -> Decoder {
        Decoder { has, slots: vec![EMPTY; slots], cur: 0, buttons: [false; 3], tools: [false; 5], msc: None, dropping: false }
    }

    /// One event; a frame when it ends a report.
    pub fn feed(&mut self, e: &Event) -> Option<Out> {
        if self.dropping {
            if e.kind == EV_SYN && e.code == SYN_REPORT {
                self.dropping = false;
                return Some(Out::Resync { t: e.t });
            }
            return None;
        }
        match (e.kind, e.code) {
            (EV_SYN, SYN_REPORT) => return Some(Out::Frame(self.frame(e.t))),
            (EV_SYN, SYN_DROPPED) => {
                self.dropping = true;
                self.msc = None;
                return Some(Out::Dropped { t: e.t });
            }
            (EV_MSC, MSC_TIMESTAMP) => self.msc = Some(u64::from(e.value as u32)),
            (EV_ABS, ABS_MT_SLOT) => self.cur = usize::try_from(e.value).unwrap_or(usize::MAX),
            (EV_ABS, c) => {
                // A slot out of range (a device that reports more than it
                // said) changes nothing.
                let s = self.slots.get_mut(self.cur)?;
                match c {
                    ABS_MT_TRACKING_ID => s.id = e.value,
                    ABS_MT_POSITION_X => s.x = e.value,
                    ABS_MT_POSITION_Y => s.y = e.value,
                    ABS_MT_PRESSURE => s.p = e.value,
                    ABS_MT_TOUCH_MAJOR => s.maj = e.value,
                    ABS_MT_TOUCH_MINOR => s.min = e.value,
                    ABS_MT_ORIENTATION => s.o = e.value,
                    ABS_MT_TOOL_TYPE => s.tool = e.value,
                    _ => {}
                }
            }
            (EV_KEY, c) => {
                if let Some(i) = BUTTONS.iter().position(|b| b.0 == c) {
                    self.buttons[i] = e.value != 0;
                } else if let Some(i) = TOOLS.iter().position(|t| *t == c) {
                    self.tools[i] = e.value != 0;
                }
            }
            _ => {}
        }
        None
    }

    /// The state read back from the device after a drop: each slot's value
    /// of each code it gave (`EVIOCGMTSLOTS`), the slot in use, and whether
    /// each key is down (`EVIOCGKEY`).
    pub fn resync(&mut self, values: &[(u16, Vec<i32>)], cur: i32, key: impl Fn(u16) -> bool) {
        for (code, vals) in values {
            for (s, v) in self.slots.iter_mut().zip(vals) {
                let v = *v;
                match *code {
                    ABS_MT_TRACKING_ID => s.id = v,
                    ABS_MT_POSITION_X => s.x = v,
                    ABS_MT_POSITION_Y => s.y = v,
                    ABS_MT_PRESSURE => s.p = v,
                    ABS_MT_TOUCH_MAJOR => s.maj = v,
                    ABS_MT_TOUCH_MINOR => s.min = v,
                    ABS_MT_ORIENTATION => s.o = v,
                    ABS_MT_TOOL_TYPE => s.tool = v,
                    _ => {}
                }
            }
        }
        self.cur = usize::try_from(cur).unwrap_or(usize::MAX);
        for (i, b) in BUTTONS.iter().enumerate() {
            self.buttons[i] = key(b.0);
        }
        for (i, t) in TOOLS.iter().enumerate() {
            self.tools[i] = key(*t);
        }
    }

    /// The pad's state now, as a frame at `t`.
    pub fn frame(&mut self, t: u64) -> Frame {
        let has = self.has;
        let c: Vec<Contact> = self
            .slots
            .iter()
            .enumerate()
            .filter(|(_, s)| s.id >= 0)
            .map(|(i, s)| Contact {
                s: i as u32,
                id: s.id,
                x: s.x,
                y: s.y,
                p: has.pressure.then_some(s.p),
                maj: has.touch_major.then_some(s.maj),
                min: has.touch_minor.then_some(s.min),
                o: has.orientation.then_some(s.o),
                tool: match s.tool {
                    MT_TOOL_FINGER => Tool::Finger,
                    MT_TOOL_PEN => Tool::Pen,
                    MT_TOOL_PALM => Tool::Palm,
                    _ => Tool::Other,
                },
            })
            .collect();
        let btn = BUTTONS.iter().zip(self.buttons).filter(|(_, down)| *down).map(|(b, _)| b.1).collect();
        let counted = self.tools.iter().rposition(|d| *d).map_or(0, |i| i as u32 + 1);
        let n = if self.tools.contains(&true) { counted } else { c.len() as u32 };
        Frame { t, msc: self.msc.take(), c, btn, n }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(t: u64, kind: u16, code: u16, value: i32) -> Event {
        Event { t, kind, code, value }
    }

    fn frames(d: &mut Decoder, evs: &[Event]) -> Vec<Out> {
        evs.iter().filter_map(|e| d.feed(e)).collect()
    }

    fn has() -> Has {
        Has { pressure: true, msc: true, ..Has::default() }
    }

    #[test]
    fn two_fingers_down_moved_and_lifted() {
        let mut d = Decoder::new(4, has());
        let out = frames(
            &mut d,
            &[
                ev(1, EV_ABS, ABS_MT_SLOT, 0),
                ev(1, EV_ABS, ABS_MT_TRACKING_ID, 10),
                ev(1, EV_ABS, ABS_MT_POSITION_X, 100),
                ev(1, EV_ABS, ABS_MT_POSITION_Y, 200),
                ev(1, EV_ABS, ABS_MT_PRESSURE, 30),
                ev(1, EV_ABS, ABS_MT_SLOT, 1),
                ev(1, EV_ABS, ABS_MT_TRACKING_ID, 11),
                ev(1, EV_ABS, ABS_MT_POSITION_X, 300),
                ev(1, EV_ABS, ABS_MT_POSITION_Y, 200),
                ev(1, EV_KEY, BTN_TOOL_DOUBLETAP, 1),
                ev(1, EV_MSC, MSC_TIMESTAMP, 5000),
                ev(1, EV_SYN, SYN_REPORT, 0),
                // Only what changed: slot 1's y; the slot in use stays 1.
                ev(2, EV_ABS, ABS_MT_POSITION_Y, 190),
                ev(2, EV_SYN, SYN_REPORT, 0),
                ev(3, EV_ABS, ABS_MT_SLOT, 0),
                ev(3, EV_ABS, ABS_MT_TRACKING_ID, -1),
                ev(3, EV_ABS, ABS_MT_SLOT, 1),
                ev(3, EV_ABS, ABS_MT_TRACKING_ID, -1),
                ev(3, EV_KEY, BTN_TOOL_DOUBLETAP, 0),
                ev(3, EV_SYN, SYN_REPORT, 0),
            ],
        );
        let [Out::Frame(a), Out::Frame(b), Out::Frame(c)] = out.as_slice() else { panic!("{out:?}") };
        assert_eq!((a.t, a.n, a.msc, a.c.len()), (1, 2, Some(5000), 2));
        assert_eq!((a.c[0].s, a.c[0].id, a.c[0].x, a.c[0].y, a.c[0].p), (0, 10, 100, 200, Some(30)));
        assert_eq!((a.c[1].s, a.c[1].id, a.c[1].x, a.c[1].p), (1, 11, 300, Some(0)));
        assert_eq!((b.msc, b.c[1].y, b.c[0].y), (None, 190, 200));
        assert_eq!((c.n, c.c.len()), (0, 0));
    }

    #[test]
    fn a_palm_and_the_button_are_said() {
        let mut d = Decoder::new(2, Has { tool_type: true, ..has() });
        let out = frames(
            &mut d,
            &[
                ev(1, EV_ABS, ABS_MT_TRACKING_ID, 1),
                ev(1, EV_ABS, ABS_MT_TOOL_TYPE, MT_TOOL_PALM),
                ev(1, EV_KEY, BTN_LEFT, 1),
                ev(1, EV_SYN, SYN_REPORT, 0),
            ],
        );
        let [Out::Frame(f)] = out.as_slice() else { panic!("{out:?}") };
        assert_eq!((f.c[0].tool, f.btn.clone(), f.n), (Tool::Palm, vec![Button::Left], 1));
    }

    #[test]
    fn after_a_drop_everything_up_to_the_report_is_ignored_and_the_state_read_back() {
        let mut d = Decoder::new(2, has());
        let out = frames(
            &mut d,
            &[
                ev(1, EV_ABS, ABS_MT_TRACKING_ID, 1),
                ev(1, EV_SYN, SYN_REPORT, 0),
                ev(2, EV_SYN, SYN_DROPPED, 0),
                ev(2, EV_ABS, ABS_MT_POSITION_X, 999),
                ev(3, EV_SYN, SYN_REPORT, 0),
            ],
        );
        assert!(matches!(out.as_slice(), [Out::Frame(_), Out::Dropped { t: 2 }, Out::Resync { t: 3 }]), "{out:?}");
        // Read back: slot 0 lifted, slot 1 down at (5, 6), one finger.
        d.resync(&[(ABS_MT_TRACKING_ID, vec![-1, 4]), (ABS_MT_POSITION_X, vec![0, 5]), (ABS_MT_POSITION_Y, vec![0, 6])], 1, |k| k == BTN_TOOL_FINGER);
        let f = d.frame(3);
        assert_eq!((f.c.len(), f.c[0].s, f.c[0].id, f.c[0].x, f.c[0].y, f.n), (1, 1, 4, 5, 6, 1));
        // The 999 was ignored, and events go on as before.
        assert!(f.c.iter().all(|c| c.x != 999));
        let out = frames(&mut d, &[ev(4, EV_ABS, ABS_MT_POSITION_X, 7), ev(4, EV_SYN, SYN_REPORT, 0)]);
        let [Out::Frame(f)] = out.as_slice() else { panic!("{out:?}") };
        assert_eq!(f.c[0].x, 7);
    }

    #[test]
    fn a_slot_the_device_did_not_announce_changes_nothing() {
        let mut d = Decoder::new(1, has());
        let out = frames(&mut d, &[ev(1, EV_ABS, ABS_MT_SLOT, 3), ev(1, EV_ABS, ABS_MT_TRACKING_ID, 9), ev(1, EV_SYN, SYN_REPORT, 0)]);
        let [Out::Frame(f)] = out.as_slice() else { panic!("{out:?}") };
        assert!(f.c.is_empty());
    }

    #[test]
    fn without_finger_count_keys_the_contacts_are_counted() {
        let mut d = Decoder::new(3, has());
        let out = frames(&mut d, &[ev(1, EV_ABS, ABS_MT_TRACKING_ID, 1), ev(1, EV_ABS, ABS_MT_SLOT, 2), ev(1, EV_ABS, ABS_MT_TRACKING_ID, 2), ev(1, EV_SYN, SYN_REPORT, 0)]);
        let [Out::Frame(f)] = out.as_slice() else { panic!("{out:?}") };
        assert_eq!((f.n, f.c.iter().map(|c| c.s).collect::<Vec<_>>()), (2, vec![0, 2]));
    }
}
