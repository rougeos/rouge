//! Our own reading of a touchpad (T3195; docs/proposals/touchpad.md, 6.1): the
//! kernel's events made into whole frames, in the form of a recorded trace,
//! for whatever takes them (`Sink`): here the touchpad library, one `Driven` a
//! pad (T3198), whose events pad_events.rs gives the seat.
//! Off unless switched on (seat_input.rs).
//!
//! Which touchpads can be read so: every one that udev marks a touchpad and
//! whose node says it has type B contacts with tracking ids (not semi-mt), a
//! resolution on both axes and a button or a button pad, built in or not. A
//! pad's device that breaks what that promised is a fault, and that pad goes
//! back to the input library.
//!
//! Nothing here writes where a finger is into a log, an answer or a file.

use std::{
    io,
    os::fd::RawFd,
};

use rouge_touchpad_pad::{self as library, Description, Fact, Pad, What};
use rouge_touchpad_record::{Decoder, Event, Has, Out, code::*, device};
use rouge_touchpad_trace::{Axis, Button, Frame, Header, Prop};

/// So many times the kernel's queue may overflow within `DROP_WINDOW_US`: one
/// more is a fault.
const DROPS: usize = 3;
const DROP_WINDOW_US: u64 = 10_000_000;

/// What takes a pad's frames, one pad each.
pub trait Sink {
    /// One whole frame, at the kernel's time of it (the monotonic clock).
    fn frame(&mut self, frame: &Frame);
    /// Nothing more comes: what is in progress ends now.
    fn end(&mut self, now_us: u64);
}

/// One event of the library's, as it waits for the seat.
#[derive(Clone, Copy, Debug)]
pub struct Made {
    pub event: library::Event,
    /// At a scroll's lift: the axes that it moved on.
    pub axes: [bool; 2],
}

/// One pad's library, and what it made that nobody took yet.
pub struct Driven {
    pad: Pad,
    out: Vec<library::Event>,
    /// The axes that the scroll in progress has moved on.
    scrolled: [bool; 2],
    pub frames: u64,
}

impl Driven {
    pub fn new(header: &Header, is_built_in: bool, settings: library::Settings) -> Driven {
        let description = Description { header: header.clone(), is_built_in };
        Driven { pad: Pad::new(&description, settings), out: Vec::new(), scrolled: [false; 2], frames: 0 }
    }

    pub fn fact(&mut self, fact: Fact, now_us: u64) {
        self.pad.fact(fact, now_us, &mut self.out);
    }

    pub fn tick(&mut self, now_us: u64) {
        self.pad.tick(now_us, &mut self.out);
    }

    /// When it wants a tick, if nothing comes before.
    pub fn wake_at(&self) -> Option<u64> {
        self.pad.wake_at()
    }

    /// What it made since this was last asked, in order.
    pub fn take(&mut self) -> Vec<Made> {
        let scrolled = &mut self.scrolled;
        self.out
            .drain(..)
            .map(|event| {
                let mut axes = [false; 2];
                match event.what {
                    What::Scroll { mm } => {
                        for (moved, by) in scrolled.iter_mut().zip(mm) {
                            *moved |= by != 0.0;
                        }
                    }
                    What::ScrollLifted { .. } => axes = std::mem::take(scrolled),
                    _ => {}
                }
                Made { event, axes }
            })
            .collect()
    }
}

impl Sink for Driven {
    fn frame(&mut self, frame: &Frame) {
        self.frames += 1;
        self.pad.frame(frame, &mut self.out);
    }

    fn end(&mut self, now_us: u64) {
        self.pad.end(now_us, &mut self.out);
    }
}

/// What a pad did that it cannot have done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// Two contacts at once with one tracking id.
    IdTwice,
    /// A position outside the range of its axis.
    OutsideRange,
    /// The kernel's queue overflowed again and again.
    Drops,
}

impl Fault {
    pub fn words(self) -> &'static str {
        match self {
            Fault::IdTwice => "one tracking id on two contacts",
            Fault::OutsideRange => "a position outside its range",
            Fault::Drops => "events lost again and again",
        }
    }
}

/// Whether a pad of this description can be ours; why not.
pub fn class(pad: &Header) -> Result<(), &'static str> {
    if pad.props.contains(&Prop::SemiMt) {
        Err("it tells of a box around its contacts only (semi-mt)")
    } else if pad.axes.x.res <= 0 || pad.axes.y.res <= 0 {
        Err("it has no resolution on both axes")
    } else if !pad.props.contains(&Prop::Buttonpad) && !pad.buttons.contains(&Button::Left) {
        Err("it has no button and is no button pad")
    } else {
        Ok(())
    }
}

/// Whether a pad is part of the computer, from udev: what it says of it
/// (`ID_INPUT_TOUCHPAD_INTEGRATION`), and the bus it is on (`ID_BUS`) where it
/// says nothing.
pub fn is_built_in(integration: Option<&str>, bus: Option<&str>) -> bool {
    match integration {
        Some("internal") => true,
        Some("external") => false,
        _ => !matches!(bus, Some("usb" | "bluetooth")),
    }
}

/// The frames of a pad's events, and what is wrong with them.
pub struct Stream {
    decoder: Decoder,
    x: Axis,
    y: Axis,
    /// The contacts and buttons that were down as we began: not shown until
    /// they are up, since what they began with somebody else saw.
    were_down: Vec<i32>,
    were_held: Vec<Button>,
    drops: Vec<u64>,
}

impl Stream {
    /// `now`: the pad's state as we begin, read back into `decoder`.
    pub fn new(pad: &Header, mut decoder: Decoder) -> Stream {
        let now = decoder.frame(0);
        Stream {
            were_down: now.c.iter().map(|c| c.id).collect(),
            were_held: now.btn,
            decoder,
            x: pad.axes.x,
            y: pad.axes.y,
            drops: Vec::new(),
        }
    }

    /// One event; a frame as a report ends. `read_back` fills the decoder with
    /// the pad's state, after a loss.
    pub fn feed(&mut self, event: &Event, read_back: impl FnOnce(&mut Decoder) -> io::Result<()>) -> Result<Option<Frame>, Fault> {
        let frame = match self.decoder.feed(event) {
            None => return Ok(None),
            Some(Out::Frame(frame)) => frame,
            Some(Out::Dropped { t }) => {
                self.drops.retain(|at| t.saturating_sub(*at) < DROP_WINDOW_US);
                self.drops.push(t);
                return if self.drops.len() > DROPS { Err(Fault::Drops) } else { Ok(None) };
            }
            Some(Out::Resync { t }) => {
                // A pad that cannot say its state is gone: its next read says so.
                if read_back(&mut self.decoder).is_err() {
                    return Ok(None);
                }
                self.decoder.frame(t)
            }
        };
        self.check(frame).map(Some)
    }

    fn check(&mut self, mut frame: Frame) -> Result<Frame, Fault> {
        for (i, c) in frame.c.iter().enumerate() {
            if frame.c[..i].iter().any(|other| other.id == c.id) {
                return Err(Fault::IdTwice);
            }
            if !(self.x.min..=self.x.max).contains(&c.x) || !(self.y.min..=self.y.max).contains(&c.y) {
                return Err(Fault::OutsideRange);
            }
        }
        self.were_down.retain(|id| frame.c.iter().any(|c| c.id == *id));
        self.were_held.retain(|b| frame.btn.contains(b));
        let all = frame.c.len();
        frame.c.retain(|c| !self.were_down.contains(&c.id));
        frame.n = frame.n.saturating_sub((all - frame.c.len()) as u32);
        frame.btn.retain(|b| !self.were_held.contains(b));
        Ok(frame)
    }
}

/// Why a pad is read no more.
#[derive(Debug, PartialEq)]
pub enum Stop {
    /// It is gone, or taken from the session: nothing is wrong with it.
    Gone,
    Fault(Fault),
}

/// A pad as we read it.
pub struct Reading {
    stream: Stream,
    pad: Header,
    has: Has,
    slots: usize,
    pub sink: Driven,
}

impl Reading {
    /// What the pad on `fd` is.
    pub fn describe(fd: RawFd) -> Result<(Header, Has, usize), String> {
        device::describe(fd)
    }

    /// Begin: the monotonic clock, what waits in the queue thrown away (it is
    /// from before us) and the state as it is now.
    pub fn begin(fd: RawFd, pad: &Header, has: Has, slots: usize, sink: Driven) -> io::Result<Reading> {
        // SAFETY: flags of a descriptor we were given.
        unsafe {
            let flags = libc::fcntl(fd, libc::F_GETFL);
            if flags < 0 || libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) < 0 {
                return Err(io::Error::last_os_error());
            }
        }
        device::set_monotonic(fd)?;
        let stream = Reading::from_now(fd, pad, has, slots)?;
        Ok(Reading { stream, pad: pad.clone(), has, slots, sink })
    }

    fn from_now(fd: RawFd, pad: &Header, has: Has, slots: usize) -> io::Result<Stream> {
        drain(fd);
        let mut decoder = Decoder::new(slots, has);
        device::resync(fd, &mut decoder, has, slots)?;
        Ok(Stream::new(pad, decoder))
    }

    /// Everything in progress ends, and what is down now is not shown until it
    /// is up: after a sleep. A pad that cannot say its state keeps the old one,
    /// and its next read says what is wrong.
    pub fn restart(&mut self, fd: RawFd) {
        self.end();
        if let Ok(stream) = Reading::from_now(fd, &self.pad, self.has, self.slots) {
            self.stream = stream;
        }
    }

    /// All that waits on `fd`.
    pub fn read(&mut self, fd: RawFd) -> Result<(), Stop> {
        let mut events = [EMPTY; 64];
        loop {
            // SAFETY: the kernel writes whole events, no more than the buffer holds.
            let got = unsafe { libc::read(fd, events.as_mut_ptr().cast(), std::mem::size_of_val(&events)) };
            if got <= 0 {
                let error = io::Error::last_os_error();
                return match error.kind() {
                    io::ErrorKind::WouldBlock if got < 0 => Ok(()),
                    io::ErrorKind::Interrupted if got < 0 => continue,
                    _ => Err(Stop::Gone),
                };
            }
            for e in &events[..got as usize / std::mem::size_of::<libc::input_event>()] {
                let t = e.time.tv_sec as u64 * 1_000_000 + e.time.tv_usec as u64;
                let event = Event { t, kind: e.type_, code: e.code, value: e.value };
                let (has, slots) = (self.has, self.slots);
                match self.stream.feed(&event, |d| device::resync(fd, d, has, slots)) {
                    Ok(Some(frame)) => self.sink.frame(&frame),
                    Ok(None) => {}
                    Err(fault) => return Err(Stop::Fault(fault)),
                }
            }
        }
    }

    /// Nothing more of it: what is in progress ends.
    pub fn end(&mut self) {
        self.sink.end(monotonic_us());
    }
}

const EMPTY: libc::input_event = libc::input_event { time: libc::timeval { tv_sec: 0, tv_usec: 0 }, type_: EV_SYN, code: SYN_REPORT, value: 0 };

/// What waits in the queue of `fd`, thrown away: for who reads it next.
pub fn drain(fd: RawFd) {
    let mut events = [EMPTY; 64];
    // SAFETY: as in `Reading::read`; ends when nothing waits or on an error.
    while unsafe { libc::read(fd, events.as_mut_ptr().cast(), std::mem::size_of_val(&events)) } > 0 {}
}

pub fn monotonic_us() -> u64 {
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: clock_gettime writes the struct given.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) };
    ts.tv_sec as u64 * 1_000_000 + ts.tv_nsec as u64 / 1000
}

#[cfg(test)]
mod tests {
    use rouge_touchpad_trace::{Axes, Clock, Origin, VERSION};

    use super::*;

    const AXIS: Axis = Axis { min: 0, max: 999, res: 10 };

    fn pad(props: &[Prop], buttons: &[Button], x: Axis) -> Header {
        Header {
            v: VERSION,
            clock: Clock::Monotonic,
            origin: Origin::Recorder,
            invented: true,
            axes: Axes { x, y: AXIS, pressure: None, touch_major: None, touch_minor: None, orientation: None },
            slots: 3,
            props: props.to_vec(),
            buttons: buttons.to_vec(),
            fingers: 3,
            msc: false,
            haptic: false,
            lib: None,
        }
    }

    fn a_pad() -> Header {
        pad(&[Prop::Buttonpad], &[Button::Left], AXIS)
    }

    #[test]
    fn the_class_is_by_what_a_pad_says_of_itself() {
        assert_eq!(class(&a_pad()), Ok(()));
        assert_eq!(class(&pad(&[], &[Button::Left], AXIS)), Ok(()), "a button, no button pad");
        assert_eq!(class(&pad(&[Prop::Buttonpad], &[], AXIS)), Ok(()));
        assert!(class(&pad(&[], &[Button::Right], AXIS)).is_err(), "no left button");
        assert!(class(&pad(&[Prop::Buttonpad, Prop::SemiMt], &[], AXIS)).is_err());
        assert!(class(&pad(&[Prop::Buttonpad], &[], Axis { res: 0, ..AXIS })).is_err());
    }

    #[test]
    fn built_in_by_what_udev_says_and_else_by_the_bus() {
        assert!(is_built_in(Some("internal"), Some("usb")));
        assert!(!is_built_in(Some("external"), None));
        assert!(!is_built_in(None, Some("usb")) && !is_built_in(None, Some("bluetooth")));
        assert!(is_built_in(None, Some("i2c")) && is_built_in(None, None));
    }

    fn ev(t: u64, kind: u16, code: u16, value: i32) -> Event {
        Event { t, kind, code, value }
    }

    fn contact(slot: i32, id: i32, x: i32) -> [Event; 4] {
        [
            ev(0, EV_ABS, ABS_MT_SLOT, slot),
            ev(0, EV_ABS, ABS_MT_TRACKING_ID, id),
            ev(0, EV_ABS, ABS_MT_POSITION_X, x),
            ev(0, EV_ABS, ABS_MT_POSITION_Y, 5),
        ]
    }

    fn report(t: u64) -> Event {
        ev(t, EV_SYN, SYN_REPORT, 0)
    }

    fn feed(stream: &mut Stream, events: &[Event]) -> Result<Vec<Frame>, Fault> {
        events.iter().filter_map(|e| stream.feed(e, |_| Ok(())).transpose()).collect()
    }

    fn stream() -> Stream {
        Stream::new(&a_pad(), Decoder::new(3, Has::default()))
    }

    #[test]
    fn a_frame_a_report_with_the_events_own_time() {
        let mut s = stream();
        let mut events = contact(0, 7, 100).to_vec();
        events.extend([report(10), ev(0, EV_ABS, ABS_MT_POSITION_X, 120), report(35)]);
        let frames = feed(&mut s, &events).unwrap();
        assert_eq!(frames.iter().map(|f| (f.t, f.c.len(), f.c[0].x)).collect::<Vec<_>>(), [(10, 1, 100), (35, 1, 120)]);
    }

    #[test]
    fn one_id_on_two_contacts_and_a_place_outside_the_range_are_faults() {
        let two = |a: [Event; 4], b: [Event; 4]| {
            let mut events = a.to_vec();
            events.extend(b);
            events.push(report(1));
            feed(&mut stream(), &events)
        };
        assert!(two(contact(0, 7, 100), contact(1, 8, 200)).is_ok());
        assert_eq!(two(contact(0, 7, 100), contact(1, 7, 200)), Err(Fault::IdTwice));
        assert_eq!(two(contact(0, 7, 100), contact(1, 8, 1000)), Err(Fault::OutsideRange));
        assert_eq!(two(contact(0, 7, -1), contact(1, 8, 10)), Err(Fault::OutsideRange));
    }

    #[test]
    fn a_loss_is_read_back_and_the_fourth_in_ten_seconds_is_a_fault() {
        let mut s = stream();
        let lost = |s: &mut Stream, t| feed(s, &[ev(t, EV_SYN, SYN_DROPPED, 0), report(t + 1)]);
        let read = |s: &mut Stream| {
            s.feed(&ev(1, EV_SYN, SYN_DROPPED, 0), |_| panic!("before the report")).unwrap();
            let values = vec![(ABS_MT_TRACKING_ID, vec![4, -1, -1]), (ABS_MT_POSITION_X, vec![50, 0, 0])];
            s.feed(&report(2), |d| {
                d.resync(&values, 0, |_| false);
                Ok(())
            })
        };
        let frame = read(&mut s).unwrap().unwrap();
        assert_eq!((frame.t, frame.c.len(), frame.c[0].id, frame.c[0].x), (2, 1, 4, 50));
        assert!(lost(&mut s, 1000).is_ok() && lost(&mut s, 2000).is_ok());
        assert_eq!(lost(&mut s, 3000), Err(Fault::Drops));
        // Far apart, they are none.
        let mut s = stream();
        for i in 0..10 {
            assert!(lost(&mut s, i * DROP_WINDOW_US / 2).is_ok(), "{i}");
        }
    }

    #[test]
    fn what_was_down_as_we_began_is_not_shown_until_it_is_up() {
        let mut decoder = Decoder::new(3, Has::default());
        let values = vec![(ABS_MT_TRACKING_ID, vec![4, -1, -1])];
        decoder.resync(&values, 0, |key| key == BTN_LEFT || key == BTN_TOOL_FINGER);
        let mut s = Stream::new(&a_pad(), decoder);
        let mut events = contact(1, 5, 100).to_vec();
        events.extend([ev(0, EV_KEY, BTN_TOOL_FINGER, 0), ev(0, EV_KEY, BTN_TOOL_DOUBLETAP, 1), report(1)]);
        let frame = feed(&mut s, &events).unwrap().remove(0);
        assert_eq!((frame.c.iter().map(|c| c.id).collect::<Vec<_>>(), frame.n, frame.btn.len()), (vec![5], 1, 0));
        // Up, and down again: a new touch and a new press.
        let mut events = vec![ev(0, EV_ABS, ABS_MT_SLOT, 0), ev(0, EV_ABS, ABS_MT_TRACKING_ID, -1), ev(0, EV_KEY, BTN_LEFT, 0), report(2)];
        events.extend(contact(0, 6, 300));
        events.extend([ev(0, EV_KEY, BTN_LEFT, 1), report(3)]);
        let frame = feed(&mut s, &events).unwrap().remove(1);
        assert_eq!((frame.c.len(), frame.n, frame.btn), (2, 2, vec![Button::Left]));
    }
}
