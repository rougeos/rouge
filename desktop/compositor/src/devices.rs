//! The input devices as they are opened, for one question: is Shift held as the
//! person signs in (T426; kit/docs/proposals/restoring-apps.md, "Shift at
//! sign-in")? A key that went down before a keyboard was opened is told by nobody
//! afterwards, but the kernel can be asked which are down. (Tried on the test PC on
//! 2026-12-24: it says so, and one of its two keyboards does while the other has
//! nothing, so all are asked and any counts.)

use std::{
    cell::Cell,
    os::fd::{AsRawFd, OwnedFd},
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
}

impl LibinputInterface for Devices {
    fn open_restricted(&mut self, path: &Path, flags: i32) -> Result<OwnedFd, i32> {
        let device = self.session.open_restricted(path, flags)?;
        self.is_shift_down.set(self.is_shift_down.get() || asks_shift(&device));
        Ok(device)
    }

    fn close_restricted(&mut self, fd: OwnedFd) {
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
    fn what_is_no_keyboard_has_none_down() {
        assert!(!asks_shift(&std::fs::File::open("/dev/zero").unwrap().into()));
    }
}
