//! The seat's input devices, which the compositor follows itself and gives to
//! the input library one at a time, through its path backend (T3195;
//! docs/proposals/touchpad.md, 6.1): so that a device can be given to another
//! reader instead. Which devices there are is what the library's udev backend
//! takes: the event nodes of udev's `input` subsystem that udev has set up and
//! that belong to the session's seat, in udev's own order, and later what the
//! kernel adds and removes. Nothing is opened while the session is behind, and
//! all is given up at a pause.

use std::path::{Path, PathBuf};

use smithay::reexports::{
    calloop::{Interest, LoopHandle, Mode, PostAction, RegistrationToken, generic::Generic},
    input::{Device, Libinput},
    udev,
};

use crate::{backend::Backend, state::Comp};

/// One input device node that udev tells of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// Where udev keeps it: what says that two are the same device.
    pub syspath: PathBuf,
    /// `/dev/input/event5`.
    pub node: PathBuf,
}

/// The input library's part: it takes a device and gives it back.
pub trait Library {
    type Taken;
    /// None: it does not take the device, or could not open it.
    fn add(&mut self, node: &Path) -> Option<Self::Taken>;
    fn remove(&mut self, taken: Self::Taken);
}

impl Library for Libinput {
    type Taken = Device;

    fn add(&mut self, node: &Path) -> Option<Device> {
        self.path_add_device(node.to_str()?)
    }

    fn remove(&mut self, taken: Device) {
        self.path_remove_device(taken);
    }
}

/// The devices held now, and who holds them.
pub struct Held<L: Library> {
    library: L,
    list: Vec<(PathBuf, L::Taken)>,
}

impl<L: Library> Held<L> {
    pub fn new(library: L) -> Self {
        Held { library, list: Vec::new() }
    }

    /// A device udev has added. One already held is left as it is: udev tells
    /// of a device again when asked to (`udevadm trigger`).
    pub fn added(&mut self, found: &Found) {
        if self.list.iter().any(|(at, _)| *at == found.syspath) {
            return;
        }
        match self.library.add(&found.node) {
            Some(taken) => self.list.push((found.syspath.clone(), taken)),
            // Refused as a device of no use to it, or not opened (which the
            // opening says itself, devices.rs).
            None => tracing::debug!("the input library does not take {}", found.node.display()),
        }
    }

    pub fn removed(&mut self, syspath: &Path) {
        if let Some(i) = self.list.iter().position(|(at, _)| at == syspath) {
            let (_, taken) = self.list.remove(i);
            self.library.remove(taken);
        }
    }

    /// All are given up: their keys and buttons are released, as when they are
    /// unplugged.
    pub fn give_up(&mut self) {
        for (_, taken) in std::mem::take(&mut self.list) {
            self.library.remove(taken);
        }
    }
}

/// The event nodes only (a joystick's or a mouse's other node is none), of the
/// session's seat (a device with no `ID_SEAT` is the first seat's).
fn is_of(sysname: &str, id_seat: Option<&str>, seat: &str) -> bool {
    sysname.starts_with("event") && id_seat.unwrap_or("seat0") == seat
}

fn found(device: &udev::Device, seat: &str) -> Option<Found> {
    let id_seat = device.property_value("ID_SEAT").map(|s| s.to_string_lossy());
    if !is_of(&device.sysname().to_string_lossy(), id_seat.as_deref(), seat) {
        return None;
    }
    Some(Found { syspath: device.syspath().to_owned(), node: device.devnode()?.to_owned() })
}

/// The seat's devices there are now. One that udev is still setting up comes
/// as an addition once it is.
fn there_are(seat: &str) -> std::io::Result<Vec<Found>> {
    let mut look = udev::Enumerator::new()?;
    look.match_subsystem("input")?;
    Ok(look.scan_devices()?.filter(udev::Device::is_initialized).filter_map(|d| found(&d, seat)).collect())
}

/// The seat's input: what follows udev while the session is in front, and the
/// devices it has given to the input library.
pub struct SeatInput {
    seat: String,
    pub held: Held<Libinput>,
    watch: Option<RegistrationToken>,
}

impl SeatInput {
    pub fn new(library: Libinput, seat: String) -> Self {
        SeatInput { seat, held: Held::new(library), watch: None }
    }

    /// Follow udev and take every device there is. Failed, nothing is held and
    /// it may be tried again; a device that cannot be opened is no failure.
    /// What the library then says of each (added, and later its events) comes
    /// at the loop's next turn.
    pub fn start(&mut self, handle: &LoopHandle<'static, Comp>) -> Result<(), String> {
        if self.watch.is_some() {
            return Ok(());
        }
        // Watching before looking, so that none comes unseen.
        let socket = udev::MonitorBuilder::new()
            .and_then(|m| m.match_subsystem("input"))
            .and_then(udev::MonitorBuilder::listen)
            .map_err(|e| format!("udev: {e}"))?;
        let there = there_are(&self.seat).map_err(|e| format!("udev: {e}"))?;
        let watch = handle
            .insert_source(Generic::new(socket, Interest::READ, Mode::Level), |_, socket, comp: &mut Comp| {
                if let Backend::Udev(u) = &mut comp.backend {
                    let input = &mut u.seat_input;
                    for event in socket.iter() {
                        match event.event_type() {
                            udev::EventType::Add => {
                                if let Some(f) = found(&event, &input.seat) {
                                    input.held.added(&f);
                                }
                            }
                            udev::EventType::Remove => input.held.removed(event.syspath()),
                            _ => {}
                        }
                    }
                }
                Ok(PostAction::Continue)
            })
            .map_err(|e| format!("udev events: {e}"))?;
        self.watch = Some(watch);
        for f in &there {
            self.held.added(f);
        }
        Ok(())
    }

    /// The session pauses: nothing is followed or held until `start`.
    pub fn stop(&mut self, handle: &LoopHandle<'static, Comp>) {
        if let Some(watch) = self.watch.take() {
            handle.remove(watch);
        }
        self.held.give_up();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Takes every node but the ones it is told to refuse, and records.
    #[derive(Default)]
    struct Fake {
        refused: Vec<PathBuf>,
        open: Vec<PathBuf>,
        asked: usize,
    }

    impl Library for Fake {
        type Taken = PathBuf;

        fn add(&mut self, node: &Path) -> Option<PathBuf> {
            self.asked += 1;
            if self.refused.contains(&node.to_owned()) {
                return None;
            }
            self.open.push(node.to_owned());
            Some(node.to_owned())
        }

        fn remove(&mut self, taken: PathBuf) {
            self.open.retain(|n| *n != taken);
        }
    }

    fn device(n: u32) -> Found {
        Found { syspath: format!("/sys/devices/input{n}/event{n}").into(), node: format!("/dev/input/event{n}").into() }
    }

    fn open(held: &Held<Fake>) -> Vec<&str> {
        held.library.open.iter().map(|n| n.to_str().unwrap().trim_start_matches("/dev/input/")).collect()
    }

    #[test]
    fn every_device_is_taken_once_and_given_back_when_it_goes() {
        let mut held = Held::new(Fake::default());
        for n in [0, 1, 2, 1] {
            held.added(&device(n));
        }
        assert_eq!(open(&held), ["event0", "event1", "event2"]);
        assert_eq!(held.library.asked, 3, "told of again, not opened again");
        held.removed(&device(1).syspath);
        held.removed(&device(7).syspath);
        assert_eq!(open(&held), ["event0", "event2"]);
        // Plugged in again.
        held.added(&device(1));
        assert_eq!(open(&held), ["event0", "event2", "event1"]);
    }

    #[test]
    fn a_device_that_cannot_be_opened_leaves_the_rest_and_is_tried_when_it_comes_again() {
        let mut held = Held::new(Fake { refused: vec![device(1).node], ..Default::default() });
        for n in 0..3 {
            held.added(&device(n));
        }
        assert_eq!(open(&held), ["event0", "event2"]);
        held.removed(&device(1).syspath);
        held.library.refused.clear();
        held.added(&device(1));
        assert_eq!(open(&held), ["event0", "event2", "event1"]);
    }

    #[test]
    fn at_a_pause_all_are_given_up_and_after_it_all_are_taken_anew() {
        let mut held = Held::new(Fake::default());
        for n in 0..3 {
            held.added(&device(n));
        }
        held.give_up();
        assert!(held.library.open.is_empty() && held.list.is_empty());
        for n in 0..4 {
            held.added(&device(n));
        }
        assert_eq!(open(&held), ["event0", "event1", "event2", "event3"]);
    }

    #[test]
    fn only_the_event_nodes_of_the_sessions_seat() {
        assert!(is_of("event3", None, "seat0"));
        assert!(is_of("event3", Some("seat0"), "seat0"));
        assert!(!is_of("event3", Some("seat1"), "seat0"));
        assert!(!is_of("event3", None, "seat1"));
        for name in ["mouse0", "js0", "input3", "mice"] {
            assert!(!is_of(name, None, "seat0"), "{name}");
        }
    }
}
