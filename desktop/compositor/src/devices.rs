//! The input devices as they are opened, for one question: is Shift held as the
//! person signs in (T426; kit/docs/proposals/restoring-apps.md, "Shift at
//! sign-in")? A key that went down before a keyboard was opened is told by nobody
//! afterwards, but the kernel can be asked which are down. (Tried on the test PC on
//! 2026-12-24: it says so, and one of its two keyboards does while the other has
//! nothing, so all are asked and any counts.)

use std::{
    cell::{Cell, RefCell},
    os::fd::{AsRawFd, OwnedFd, RawFd},
    path::Path,
    rc::Rc,
};

use smithay::{
    backend::{libinput::LibinputSessionInterface, session::libseat::LibSeatSession},
    reexports::input::LibinputInterface,
};

/// The kernel's numbers of the two (linux/input-event-codes.h).
const SHIFTS: [usize; 2] = [42, 54];
/// A bit for each key there can be (`KEY_CNT`, 0x300).
const BYTES: usize = 0x300 / 8;

pub struct Devices {
    pub session: LibinputSessionInterface<LibSeatSession>,
    /// Shift was down on one of them as it was opened.
    pub is_shift_down: Rc<Cell<bool>>,
    /// The ones that are open now, for where their fingers are (edge_swipe.rs).
    pub open: Open,
}

/// Each open device's name (`event5`) and the number of its file, which is the
/// input library's until it is closed here.
pub type Open = Rc<RefCell<Vec<(String, RawFd)>>>;

impl LibinputInterface for Devices {
    fn open_restricted(&mut self, path: &Path, flags: i32) -> Result<OwnedFd, i32> {
        let device = match self.session.open_restricted(path, flags) {
            Ok(device) => device,
            // Gone by now, or not given: the library goes on without it, and
            // it is tried again when udev tells of it again, or after a pause.
            Err(errno) => {
                tracing::warn!("an input device is not opened: {} ({})", path.display(), std::io::Error::from_raw_os_error(errno.abs()));
                return Err(errno);
            }
        };
        self.is_shift_down.set(self.is_shift_down.get() || asks_shift(&device));
        if let Some(name) = path.file_name() {
            self.open.borrow_mut().push((name.to_string_lossy().into_owned(), device.as_raw_fd()));
        }
        Ok(device)
    }

    fn close_restricted(&mut self, fd: OwnedFd) {
        self.open.borrow_mut().retain(|(_, open)| *open != fd.as_raw_fd());
        self.session.close_restricted(fd);
    }
}

/// `EVIOCGKEY`: which keys are down. A device that has none says that none is, and
/// what is no input device refuses.
fn asks_shift(device: &OwnedFd) -> bool {
    let mut down = [0u8; BYTES];
    let request = libc::_IOR::<[u8; BYTES]>(b'E'.into(), 0x18);
    // SAFETY: the kernel writes at most the size that is in the request, which is
    // that of `down`.
    let said = unsafe { libc::ioctl(device.as_raw_fd(), request, down.as_mut_ptr()) };
    said >= 0 && is_any(&down)
}

fn is_any(down: &[u8; BYTES]) -> bool {
    SHIFTS.iter().any(|key| down[key / 8] & 1 << (key % 8) != 0)
}

/// The kernel's numbers of a touch's position across and of its identity
/// (linux/input-event-codes.h), and the most touches asked about.
const ABS_MT_POSITION_X: u32 = 0x35;
const ABS_MT_TRACKING_ID: u32 = 0x39;
const SLOTS: usize = 16;

/// `struct input_absinfo` (linux/input.h).
#[repr(C)]
#[derive(Default)]
struct AbsInfo {
    value: i32,
    minimum: i32,
    maximum: i32,
    fuzz: i32,
    flat: i32,
    resolution: i32,
}

/// Where the rightmost of the two fingers on a touchpad is, in millimeters from
/// its right edge: the kernel's state now (`EVIOCGABS`, `EVIOCGMTSLOTS`), which
/// is read without taking an event from anyone. None: the device does not say
/// its range or resolution, or other than two touch it.
pub fn finger_from_right(device: RawFd) -> Option<f64> {
    let mut across = AbsInfo::default();
    let request = libc::_IOR::<AbsInfo>(b'E'.into(), 0x40 + ABS_MT_POSITION_X);
    // SAFETY: the kernel writes at most the size that is in the request.
    if unsafe { libc::ioctl(device, request, &mut across as *mut AbsInfo) } < 0 {
        return None;
    }
    // The first word says which value, the rest are one a slot: -1 stays where there is none.
    let slots = |code: u32| {
        let mut said = [-1i32; 1 + SLOTS];
        said[0] = code as i32;
        let request = libc::_IOR::<[i32; 1 + SLOTS]>(b'E'.into(), 0x0a);
        // SAFETY: as above.
        (unsafe { libc::ioctl(device, request, said.as_mut_ptr()) } >= 0).then_some(said)
    };
    rightmost(&slots(ABS_MT_TRACKING_ID)?[1..], &slots(ABS_MT_POSITION_X)?[1..], &across)
}

fn rightmost(ids: &[i32], xs: &[i32], across: &AbsInfo) -> Option<f64> {
    if across.resolution <= 0 || across.maximum <= across.minimum {
        return None;
    }
    // (A third touch is a thumb or a palm that rests, and which is which is not known here.)
    let touching: Vec<i32> = ids.iter().zip(xs).filter(|(id, _)| **id >= 0).map(|(_, x)| *x).collect();
    let [a, b] = touching[..] else { return None };
    Some(f64::from(across.maximum - a.max(b)).max(0.0) / f64::from(across.resolution))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn either_shift_is_one_and_no_other_key_is() {
        for key in 0..BYTES * 8 {
            let mut down = [0; BYTES];
            down[key / 8] = 1 << (key % 8);
            assert_eq!(is_any(&down), SHIFTS.contains(&key), "{key}");
        }
        assert!(!is_any(&[0; BYTES]) && is_any(&[0xff; BYTES]));
    }

    #[test]
    fn the_rightmost_of_two_fingers_on_a_known_touchpad() {
        let pad = |maximum, resolution| AbsInfo { maximum, resolution, ..Default::default() };
        let (ids, xs) = ([3, -1, 4], [1000, 1999, 1900]);
        assert_eq!(rightmost(&ids, &xs, &pad(2000, 20)), Some(5.0));
        assert_eq!(rightmost(&ids, &xs, &pad(2000, 0)), None, "no resolution");
        assert_eq!(rightmost(&ids, &xs, &pad(0, 20)), None, "no range");
        assert_eq!(rightmost(&[3, -1, -1], &xs, &pad(2000, 20)), None, "one finger");
        assert_eq!(rightmost(&[3, 5, 4], &xs, &pad(2000, 20)), None, "three");
        assert_eq!(finger_from_right(-1), None);
    }

    #[test]
    fn what_is_no_keyboard_has_none_down() {
        assert!(!asks_shift(&std::fs::File::open("/dev/zero").unwrap().into()));
    }
}
