//! The seat's input devices, which the compositor follows itself (T3195;
//! docs/proposals/touchpad.md, 6.1): each has one reader, the input library,
//! to which they are given one at a time through its path backend, or, for a
//! touchpad switched over to it, our own (pad_reader.rs). Every pad is on its
//! own: its switch, its state and its fault. Which devices there are is what
//! the library's udev backend
//! takes: the event nodes of udev's `input` subsystem that udev has set up and
//! that belong to the session's seat, in udev's own order, and later what the
//! kernel adds and removes. Nothing is opened while the session is behind, and
//! all is given up at a pause.

use std::{
    collections::{HashMap, HashSet},
    os::fd::{AsRawFd, OwnedFd},
    path::{Path, PathBuf},
};

use smithay::reexports::{
    calloop::{Interest, LoopHandle, Mode, PostAction, RegistrationToken, generic::Generic},
    input::{Device, Libinput},
    udev,
};

use crate::{
    backend::Backend,
    devices,
    pad_reader::{self, Fault, Reading, Stop},
    state::Comp,
};

/// One input device node that udev tells of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// Where udev keeps it: what says that two are the same device.
    pub syspath: PathBuf,
    /// `/dev/input/event5`.
    pub node: PathBuf,
    /// udev marks it a touchpad, which is built in (true) or not.
    pub pad: Option<bool>,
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
        if self.has(&found.syspath) {
            return;
        }
        match self.library.add(&found.node) {
            Some(taken) => self.list.push((found.syspath.clone(), taken)),
            // Refused as a device of no use to it, or not opened (which the
            // opening says itself, devices.rs).
            None => tracing::debug!("the input library does not take {}", found.node.display()),
        }
    }

    pub fn has(&self, syspath: &Path) -> bool {
        self.list.iter().any(|(at, _)| at == syspath)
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
    let property = |name| device.property_value(name).map(|s| s.to_string_lossy().into_owned());
    if !is_of(&device.sysname().to_string_lossy(), property("ID_SEAT").as_deref(), seat) {
        return None;
    }
    let pad = (property("ID_INPUT_TOUCHPAD").as_deref() == Some("1"))
        .then(|| pad_reader::is_built_in(property("ID_INPUT_TOUCHPAD_INTEGRATION").as_deref(), property("ID_BUS").as_deref()));
    Some(Found { syspath: device.syspath().to_owned(), node: device.devnode()?.to_owned(), pad })
}

/// The seat's devices there are now. One that udev is still setting up comes
/// as an addition once it is.
fn there_are(seat: &str) -> std::io::Result<Vec<Found>> {
    let mut look = udev::Enumerator::new()?;
    look.match_subsystem("input")?;
    Ok(look.scan_devices()?.filter(udev::Device::is_initialized).filter_map(|d| found(&d, seat)).collect())
}

/// Which pads are ours: all or none, but where one pad was said apart. A pad
/// that did what it cannot is the library's until it is switched on again or
/// plugged in again. A person's word and a pad's fault outlast a pause.
#[derive(Default)]
pub struct Switch {
    all: bool,
    one: HashMap<PathBuf, bool>,
    faults: HashMap<PathBuf, Fault>,
    /// Pads that turned out not to be of our class (pad_reader::class), why.
    refused: HashMap<PathBuf, String>,
}

impl Switch {
    pub fn is_all(&self) -> bool {
        self.all
    }

    fn is_wanted(&self, syspath: &Path) -> bool {
        *self.one.get(syspath).unwrap_or(&self.all) && !self.faults.contains_key(syspath)
    }

    /// For all pads, which forgets what was said of one, or for one.
    fn set(&mut self, one: Option<&Path>, on: bool) {
        match one {
            None => {
                self.all = on;
                self.one.clear();
                if on {
                    self.faults.clear();
                }
            }
            Some(syspath) => {
                self.one.insert(syspath.to_owned(), on);
                if on {
                    self.faults.remove(syspath);
                }
            }
        }
    }

    fn forget(&mut self, syspath: &Path) {
        self.one.remove(syspath);
        self.faults.remove(syspath);
        self.refused.remove(syspath);
    }
}

/// A pad we read now.
struct Ours {
    syspath: PathBuf,
    reading: Reading,
    /// The loop's source on its copy of the device; none once it removes itself.
    watch: Option<RegistrationToken>,
}

/// What a pad is to the control socket: its node's name, whether it is built
/// in, who reads it, why it cannot be ours or is not, and the frames we read.
pub struct PadReport {
    pub device: String,
    pub is_built_in: bool,
    pub reader: &'static str,
    pub why_not: Option<String>,
    pub fault: Option<&'static str>,
    pub frames: u64,
}

/// The seat's input: what follows udev while the session is in front, and who
/// has each device.
pub struct SeatInput {
    seat: String,
    devices: devices::Shared,
    pub held: Held<Libinput>,
    /// While we follow udev: its source, and the loop.
    watch: Option<(RegistrationToken, LoopHandle<'static, Comp>)>,
    /// The touchpads there are, as udev tells of them.
    pads: Vec<Found>,
    ours: Vec<Ours>,
    switch: Switch,
    /// The ones a pad's device node could not be opened or read as ours.
    said_no: HashSet<PathBuf>,
    /// The buttons the library says are down on a touchpad, by its node's name.
    down: HashMap<String, Vec<u32>>,
    /// Pads the library is giving up to us, until it says they are gone.
    handed_over: HashSet<String>,
}

impl SeatInput {
    pub fn new(library: Libinput, devices: devices::Shared, seat: String) -> Self {
        SeatInput { seat, devices, held: Held::new(library), watch: None, pads: Vec::new(), ours: Vec::new(), switch: Switch::default(), said_no: HashSet::new(), down: HashMap::new(), handed_over: HashSet::new() }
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
                                    input.added(f);
                                }
                            }
                            udev::EventType::Remove => input.removed(event.syspath()),
                            _ => {}
                        }
                    }
                }
                Ok(PostAction::Continue)
            })
            .map_err(|e| format!("udev events: {e}"))?;
        self.watch = Some((watch, handle.clone()));
        for f in there {
            self.added(f);
        }
        Ok(())
    }

    /// The session pauses: nothing is followed, held or read until `start`.
    pub fn stop(&mut self) {
        let Some((watch, handle)) = self.watch.take() else { return };
        handle.remove(watch);
        let ours: Vec<PathBuf> = self.ours.iter().map(|o| o.syspath.clone()).collect();
        for syspath in ours {
            self.unread(&handle, &syspath);
        }
        self.held.give_up();
        let mut devices = self.devices.borrow_mut();
        for pad in self.pads.drain(..) {
            devices.release(&pad.node);
        }
        self.said_no.clear();
    }

    fn added(&mut self, found: Found) {
        if found.pad.is_some() && !self.pads.iter().any(|p| p.syspath == found.syspath) {
            self.pads.push(found.clone());
        }
        self.place(&found);
    }

    fn removed(&mut self, syspath: &Path) {
        if let Some((_, handle)) = &self.watch {
            let handle = handle.clone();
            self.unread(&handle, syspath);
        }
        self.held.removed(syspath);
        if let Some(i) = self.pads.iter().position(|p| p.syspath == syspath) {
            let pad = self.pads.remove(i);
            self.devices.borrow_mut().release(&pad.node);
        }
        self.switch.forget(syspath);
        self.said_no.remove(syspath);
    }

    /// Give the device to who is to read it.
    fn place(&mut self, found: &Found) {
        let Some((_, handle)) = &self.watch else { return };
        let handle = handle.clone();
        let ours = self.ours.iter().any(|o| o.syspath == found.syspath);
        let wanted = found.pad.is_some() && self.switch.is_wanted(&found.syspath) && !self.said_no.contains(&found.syspath);
        if wanted {
            if !ours {
                self.read(&handle, found);
            }
            return;
        }
        if ours {
            self.unread(&handle, &found.syspath);
        }
        self.give_library(found);
    }

    fn give_library(&mut self, found: &Found) {
        self.devices.borrow_mut().for_library_next(&found.node);
        self.held.added(found);
        // What the library would not take goes back to the session.
        if !self.held.has(&found.syspath) {
            self.devices.borrow_mut().release(&found.node);
        }
    }

    /// Take a pad for our own reader, if it is of our class; to the library if
    /// not.
    fn read(&mut self, handle: &LoopHandle<'static, Comp>, found: &Found) {
        let Ok(copy) = self.devices.borrow_mut().for_reader(&found.node) else {
            // Not opened, which the registry has said; whoever asks again
            // (udev, a return) tries again.
            return;
        };
        let described = Reading::describe(copy.as_raw_fd()).and_then(|(pad, has, slots)| {
            pad_reader::class(&pad).map_err(str::to_owned)?;
            Ok((pad, has, slots))
        });
        let (pad, has, slots) = match described {
            Ok(described) => described,
            Err(why) => {
                self.switch.refused.insert(found.syspath.clone(), why);
                self.said_no.insert(found.syspath.clone());
                drop(copy);
                return self.give_library(found);
            }
        };
        // The library's hold on it ends first: its gestures end, and its buttons
        // (`gone`).
        if self.held.has(&found.syspath) {
            self.handed_over.insert(name(&found.node));
        }
        self.held.removed(&found.syspath);
        match self.watched(handle, &found.syspath, copy, &pad, has, slots) {
            Ok((reading, watch)) => {
                tracing::info!("a touchpad is read by us: {}", found.node.display());
                self.ours.push(Ours { syspath: found.syspath.clone(), reading, watch: Some(watch) });
            }
            Err(e) => {
                tracing::warn!("a touchpad stays the input library's: {}: {e}", found.node.display());
                self.said_no.insert(found.syspath.clone());
                self.give_library(found);
            }
        }
    }

    fn watched(
        &self,
        handle: &LoopHandle<'static, Comp>,
        syspath: &Path,
        copy: OwnedFd,
        pad: &rouge_touchpad_trace::Header,
        has: rouge_touchpad_record::Has,
        slots: usize,
    ) -> Result<(Reading, RegistrationToken), String> {
        let reading = Reading::begin(copy.as_raw_fd(), pad, has, slots).map_err(|e| e.to_string())?;
        let at = syspath.to_owned();
        let watch = handle
            .insert_source(Generic::new(copy, Interest::READ, Mode::Level), move |_, copy, comp: &mut Comp| {
                let Backend::Udev(u) = &mut comp.backend else { return Ok(PostAction::Remove) };
                Ok(u.seat_input.comes(&at, copy.as_raw_fd()))
            })
            .map_err(|e| e.to_string())?;
        Ok((reading, watch))
    }

    /// A pad of ours has something to say.
    fn comes(&mut self, syspath: &Path, fd: i32) -> PostAction {
        let Some(i) = self.ours.iter().position(|o| o.syspath == syspath) else { return PostAction::Remove };
        let Err(stop) = self.ours[i].reading.read(fd) else { return PostAction::Continue };
        // The source removes itself, and its copy with it.
        let mut ours = self.ours.remove(i);
        ours.watch = None;
        ours.reading.end();
        let Some(found) = self.pads.iter().find(|p| p.syspath == syspath).cloned() else { return PostAction::Remove };
        match stop {
            // Unplugged or revoked: udev or the session says the rest.
            Stop::Gone => {}
            Stop::Fault(fault) => {
                tracing::warn!("a touchpad goes back to the input library: {}: {}", found.node.display(), fault.words());
                self.switch.faults.insert(syspath.to_owned(), fault);
                pad_reader::drain(fd);
                self.give_library(&found);
            }
        }
        PostAction::Remove
    }

    /// Our reading of a pad ends, if we read it: what is in progress ends, and
    /// nothing waits in its queue for who reads next.
    fn unread(&mut self, handle: &LoopHandle<'static, Comp>, syspath: &Path) {
        let Some(i) = self.ours.iter().position(|o| o.syspath == syspath) else { return };
        let mut ours = self.ours.remove(i);
        ours.reading.end();
        if let Some(watch) = ours.watch.take() {
            handle.remove(watch);
        }
        if let Some(pad) = self.pads.iter().find(|p| p.syspath == syspath)
            && let Some(number) = self.devices.borrow().number_of(&name(&pad.node))
        {
            pad_reader::drain(number);
        }
    }

    /// The library says a button of `device` (`event5`) went down or up.
    pub fn button(&mut self, device: &str, button: u32, is_down: bool) {
        if !self.pads.iter().any(|p| name(&p.node) == device) {
            return;
        }
        let down = self.down.entry(device.to_owned()).or_default();
        down.retain(|b| *b != button);
        if is_down {
            down.push(button);
        }
    }

    /// The library says `device` is gone. The buttons to release for it: of a
    /// pad handed over to us, those still down. The library releases none
    /// itself, and nobody else would: we do not tell of a button before its next
    /// press.
    pub fn gone(&mut self, device: &str) -> Vec<u32> {
        let down = self.down.remove(device).unwrap_or_default();
        if self.handed_over.remove(device) { down } else { Vec::new() }
    }

    /// The switch, for all pads or the one named (`event5`), now.
    pub fn switch(&mut self, device: Option<&str>, on: bool) -> Result<(), String> {
        let one = match device {
            None => None,
            Some(device) => Some(self.pads.iter().find(|p| name(&p.node) == device).ok_or(format!("no touchpad {device}"))?.syspath.clone()),
        };
        self.switch.set(one.as_deref(), on);
        if on {
            self.said_no.retain(|p| one.as_ref().is_some_and(|one| one != p));
        }
        for pad in self.pads.clone() {
            self.place(&pad);
        }
        Ok(())
    }

    pub fn switch_is_all(&self) -> bool {
        self.switch.is_all()
    }

    pub fn pads(&self) -> Vec<PadReport> {
        self.pads
            .iter()
            .map(|p| {
                let ours = self.ours.iter().find(|o| o.syspath == p.syspath);
                PadReport {
                    device: name(&p.node),
                    is_built_in: p.pad == Some(true),
                    reader: match ours {
                        Some(_) => "ours",
                        None if self.held.has(&p.syspath) => "library",
                        None => "none",
                    },
                    why_not: self.switch.refused.get(&p.syspath).cloned(),
                    fault: self.switch.faults.get(&p.syspath).map(|f| f.words()),
                    frames: ours.map_or(0, |o| o.reading.sink.frames),
                }
            })
            .collect()
    }
}

fn name(node: &Path) -> String {
    node.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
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
        Found { syspath: format!("/sys/devices/input{n}/event{n}").into(), node: format!("/dev/input/event{n}").into(), pad: None }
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
    fn the_switch_is_for_all_pads_or_one_and_a_fault_is_one_pads() {
        let (a, b) = (device(1).syspath, device(2).syspath);
        let mut switch = Switch::default();
        assert!(!switch.is_wanted(&a) && !switch.is_all(), "off unless switched on");
        switch.set(None, true);
        assert!(switch.is_wanted(&a) && switch.is_wanted(&b));
        switch.faults.insert(a.clone(), Fault::IdTwice);
        assert!(!switch.is_wanted(&a) && switch.is_wanted(&b), "one pad's fault");
        switch.set(Some(&a), true);
        assert!(switch.is_wanted(&a));
        switch.set(Some(&b), false);
        assert!(switch.is_wanted(&a) && !switch.is_wanted(&b), "one pad's switch");
        switch.set(None, false);
        assert!(!switch.is_wanted(&a) && !switch.is_wanted(&b), "all, over what one was told");
        switch.set(Some(&b), true);
        assert!(!switch.is_wanted(&a) && switch.is_wanted(&b));
        switch.forget(&b);
        assert!(!switch.is_wanted(&b), "plugged in again, it is as all are");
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
