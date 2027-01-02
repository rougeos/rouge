//! The input devices as they are opened, for one question: is Shift held as the
//! person signs in (T426; kit/docs/proposals/restoring-apps.md, "Shift at
//! sign-in")? A key that went down before a keyboard was opened is told by nobody
//! afterwards, but the kernel can be asked which are down. (Tried on the test PC on
//! 2026-12-24: it says so, and one of its two keyboards does while the other has
//! nothing, so all are asked and any counts.)

use std::{
    cell::{Cell, RefCell},
    os::fd::{AsRawFd, OwnedFd, RawFd},
    path::{Path, PathBuf},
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
/// What the session is asked to open a device with (it opens its own way).
const OPEN: i32 = libc::O_RDWR | libc::O_NONBLOCK | libc::O_CLOEXEC;

/// Where devices come from: the session.
pub trait Opener {
    fn open(&mut self, node: &Path, flags: i32) -> Result<OwnedFd, i32>;
    fn close(&mut self, device: OwnedFd);
}

impl Opener for LibinputSessionInterface<LibSeatSession> {
    fn open(&mut self, node: &Path, flags: i32) -> Result<OwnedFd, i32> {
        self.open_restricted(node, flags)
    }

    fn close(&mut self, device: OwnedFd) {
        self.close_restricted(device);
    }
}

/// Who reads a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    /// The input library.
    Library,
    /// Our own reader (pad_reader.rs).
    Reader,
}

/// One device taken from the session.
struct Taken {
    node: PathBuf,
    /// The session's descriptor. Its owner reads a copy of it, which shares its
    /// one queue of events with it: so nobody else reads it meanwhile.
    device: OwnedFd,
    owner: Owner,
    /// The number of the copy the input library has, until it closes it.
    lent: Option<RawFd>,
}

/// The devices taken from the session, each once (the session manager gives a
/// device to a session once): the input library and our reader get copies, and
/// a device changes hands without the session being asked again (T3195;
/// docs/proposals/touchpad.md, 6.1).
pub struct Registry<O: Opener> {
    session: O,
    taken: Vec<Taken>,
    /// Shift was down on one of them as it was taken.
    pub is_shift_down: Rc<Cell<bool>>,
}

/// A registry that the library's callbacks and the compositor share.
pub type Shared = Rc<RefCell<Registry<LibinputSessionInterface<LibSeatSession>>>>;

impl<O: Opener> Registry<O> {
    pub fn new(session: O, is_shift_down: Rc<Cell<bool>>) -> Self {
        Registry { session, taken: Vec::new(), is_shift_down }
    }

    fn at(&self, node: &Path) -> Option<usize> {
        self.taken.iter().position(|t| t.node == node)
    }

    /// A copy of the device for `owner`, taken from the session if it is not yet.
    fn copy_for(&mut self, node: &Path, flags: i32, owner: Owner) -> Result<OwnedFd, i32> {
        let i = match self.at(node) {
            Some(i) => i,
            None => {
                let device = match self.session.open(node, flags) {
                    Ok(device) => device,
                    // Gone by now, or not given: its reader goes on without it,
                    // and it is tried again when udev tells of it again, or
                    // after a pause.
                    Err(errno) => {
                        tracing::warn!("an input device is not opened: {} ({})", node.display(), std::io::Error::from_raw_os_error(errno.abs()));
                        return Err(errno);
                    }
                };
                self.is_shift_down.set(self.is_shift_down.get() || asks_shift(&device));
                self.taken.push(Taken { node: node.to_owned(), device, owner, lent: None });
                self.taken.len() - 1
            }
        };
        let copy = self.taken[i].device.try_clone().map_err(|e| e.raw_os_error().unwrap_or(libc::EIO));
        match copy {
            Ok(copy) => {
                self.taken[i].owner = owner;
                if owner == Owner::Library {
                    self.taken[i].lent = Some(copy.as_raw_fd());
                }
                Ok(copy)
            }
            Err(errno) => {
                self.release(node);
                Err(errno)
            }
        }
    }

    /// The input library gives its copy back. The device goes back to the
    /// session with it, unless it is our reader's by now.
    fn returned(&mut self, copy: OwnedFd) {
        let number = copy.as_raw_fd();
        drop(copy);
        let Some(i) = self.taken.iter().position(|t| t.lent == Some(number)) else { return };
        self.taken[i].lent = None;
        if self.taken[i].owner == Owner::Library {
            let node = self.taken[i].node.clone();
            self.release(&node);
        }
    }

    /// A copy for our reader. From now on the library's giving it back leaves
    /// the device taken.
    pub fn for_reader(&mut self, node: &Path) -> Result<OwnedFd, i32> {
        self.copy_for(node, OPEN, Owner::Reader)
    }

    /// Our reader is done with it, and the library is next (or nobody, if it
    /// is released right after).
    pub fn for_library_next(&mut self, node: &Path) {
        if let Some(i) = self.at(node) {
            self.taken[i].owner = Owner::Library;
        }
    }

    /// Back to the session, if no copy of the library's is out.
    pub fn release(&mut self, node: &Path) {
        if let Some(i) = self.at(node)
            && self.taken[i].lent.is_none()
        {
            let taken = self.taken.remove(i);
            self.session.close(taken.device);
        }
    }

    /// The taken device whose node is named so (`event5`), for a look at its
    /// state (edge_swipe.rs).
    pub fn number_of(&self, name: &str) -> Option<RawFd> {
        self.taken.iter().find(|t| t.node.file_name().is_some_and(|n| n == name)).map(|t| t.device.as_raw_fd())
    }
}

/// The input library's way to the registry.
pub struct Devices(pub Shared);

impl LibinputInterface for Devices {
    fn open_restricted(&mut self, path: &Path, flags: i32) -> Result<OwnedFd, i32> {
        self.0.borrow_mut().copy_for(path, flags, Owner::Library)
    }

    fn close_restricted(&mut self, fd: OwnedFd) {
        self.0.borrow_mut().returned(fd);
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

    /// A session that opens what it is told of as a plain file, and counts.
    #[derive(Default)]
    struct Fake {
        opened: Vec<PathBuf>,
        closed: Vec<RawFd>,
        given: Vec<RawFd>,
        refuses: bool,
    }

    impl Opener for Rc<RefCell<Fake>> {
        fn open(&mut self, node: &Path, _flags: i32) -> Result<OwnedFd, i32> {
            if self.borrow().refuses {
                return Err(libc::ENOENT);
            }
            let device: OwnedFd = std::fs::File::open("/dev/null").unwrap().into();
            let mut fake = self.borrow_mut();
            fake.opened.push(node.to_owned());
            fake.given.push(device.as_raw_fd());
            Ok(device)
        }

        fn close(&mut self, device: OwnedFd) {
            self.borrow_mut().closed.push(device.as_raw_fd());
        }
    }

    fn registry() -> (Rc<RefCell<Fake>>, Registry<Rc<RefCell<Fake>>>) {
        let session = Rc::new(RefCell::new(Fake::default()));
        (session.clone(), Registry::new(session, Default::default()))
    }

    #[test]
    fn a_device_is_taken_once_and_changes_hands_without_the_session() {
        let (session, mut devices) = registry();
        let node = Path::new("/dev/input/event3");
        let library = devices.copy_for(node, OPEN, Owner::Library).unwrap();
        assert!(devices.number_of("event3").is_some() && devices.number_of("event4").is_none());
        // To our reader: the library gives its copy back, and it stays taken.
        let ours = devices.for_reader(node).unwrap();
        devices.returned(library);
        assert!(session.borrow().closed.is_empty());
        // And back.
        drop(ours);
        devices.for_library_next(node);
        let library = devices.copy_for(node, OPEN, Owner::Library).unwrap();
        assert_eq!(session.borrow().opened.len(), 1);
        devices.returned(library);
        assert_eq!(session.borrow().closed, session.borrow().given);
        assert!(devices.number_of("event3").is_none());
    }

    #[test]
    fn what_our_reader_releases_goes_back_to_the_session() {
        let (session, mut devices) = registry();
        let node = Path::new("/dev/input/event3");
        let ours = devices.for_reader(node).unwrap();
        drop(ours);
        devices.release(node);
        devices.release(node);
        assert_eq!(session.borrow().closed, session.borrow().given);
        // A copy that is still out keeps it taken.
        let library = devices.copy_for(node, OPEN, Owner::Library).unwrap();
        devices.release(node);
        assert_eq!(session.borrow().closed.len(), 1);
        devices.returned(library);
        assert_eq!(session.borrow().closed.len(), 2);
    }

    #[test]
    fn what_cannot_be_opened_is_not_taken_and_is_asked_for_again() {
        let (session, mut devices) = registry();
        let node = Path::new("/dev/input/event3");
        session.borrow_mut().refuses = true;
        assert_eq!(devices.for_reader(node).err(), Some(libc::ENOENT));
        assert!(devices.number_of("event3").is_none());
        session.borrow_mut().refuses = false;
        assert!(devices.for_reader(node).is_ok());
    }

    #[test]
    fn what_is_no_keyboard_has_none_down() {
        assert!(!asks_shift(&std::fs::File::open("/dev/zero").unwrap().into()));
    }
}
