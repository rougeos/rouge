//! A TRIAL (T3212), not for landing: a window that asked to read a drag while it was over it is
//! given the data at the release, and told of the drop only after it has had it.
//!
//! Only after a release over that window, with a type and an action accepted (what a drop needs
//! today). Order: the reads held go to the program that drags, into pipes of ours; once it has
//! closed them, and the window is still what lies under the point of the release, the data goes to
//! the window; once that is read, rounds of a ping and a motion; then the drop. Each wait is bounded,
//! and the whole by `CAP`: then the drop is sent as it is today. A window with nothing held at the
//! release has its drop at once, as before.

use std::{
    io::{Read, Write},
    os::fd::{AsRawFd, OwnedFd},
    sync::Arc,
    time::{Duration, Instant},
};

use smithay::{
    input::{Seat, dnd::DndFocus},
    reexports::{
        calloop::timer::{TimeoutAction, Timer},
        wayland_server::{Resource, protocol::{wl_data_source::WlDataSource, wl_surface::WlSurface}},
    },
    utils::{IsAlive, Logical, Point},
    wayland::selection::data_device::WlOfferData,
};

use crate::{held, state::Comp};

/// From the release to the drop, at most.
const CAP: Duration = Duration::from_millis(700);
/// A pipe that is not through by then is closed, whatever the drop did.
const PIPE_CAP: Duration = Duration::from_secs(5);
const MOST: usize = 1 << 20;

/// One read: from the program that drags to the window.
pub struct Pipe {
    from: Option<std::io::PipeReader>,
    to: Option<std::fs::File>,
    data: Vec<u8>,
    written: usize,
}

impl Pipe {
    /// The read end is ours, `to` the window's.
    pub fn new(from: std::io::PipeReader, to: OwnedFd) -> Self {
        nonblocking(from.as_raw_fd());
        nonblocking(to.as_raw_fd());
        Pipe { from: Some(from), to: Some(to.into()), data: Vec::new(), written: 0 }
    }

    fn take_in(&mut self) {
        let Some(from) = self.from.as_mut() else { return };
        let mut some = [0; 4096];
        loop {
            match from.read(&mut some) {
                Ok(0) => return self.from = None,
                Ok(n) if self.data.len() + n <= MOST => self.data.extend_from_slice(&some[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return,
                _ => {
                    (self.from, self.to) = (None, None);
                    return;
                }
            }
        }
    }

    /// Whether the window has had all of it: written, read out of the pipe, and closed.
    fn give(&mut self) -> bool {
        let Some(to) = self.to.as_mut() else { return true };
        if self.from.is_some() {
            return false;
        }
        while self.written < self.data.len() {
            match to.write(&self.data[self.written..]) {
                Ok(n) if n > 0 => self.written += n,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return false,
                _ => break,
            }
        }
        let mut unread: libc::c_int = 0;
        // SAFETY: one int, of a descriptor that is held.
        if self.written == self.data.len() && unsafe { libc::ioctl(to.as_raw_fd(), libc::FIONREAD, &mut unread) } == 0 && unread > 0 {
            return false;
        }
        self.to = None;
        true
    }
}

fn nonblocking(fd: i32) {
    // SAFETY: flags of a descriptor that is held.
    unsafe { libc::fcntl(fd, libc::F_SETFL, libc::fcntl(fd, libc::F_GETFL) | libc::O_NONBLOCK) };
}

#[derive(Debug, PartialEq)]
enum Stage {
    Source,
    Window,
    Answer,
    Told,
}

pub struct Late {
    target: WlSurface,
    seat: Seat<Comp>,
    source: Option<WlDataSource>,
    reads: Arc<held::Reads>,
    /// The point of the release, on the screen; and in the window's own points.
    at: Point<f64, Logical>,
    place: Point<f64, Logical>,
    pipes: Vec<Pipe>,
    since: Instant,
    stage: Stage,
    rounds: u32,
    is_asked: bool,
    last: Instant,
}

impl Comp {
    /// At the release, before the drop is passed on: true when it is kept back (or there is to be
    /// none, which `refused` says), false when it goes now.
    pub fn late_drop(&mut self, target: &WlSurface, seat: &Seat<Comp>, is_valid: bool) -> bool {
        let Some(drag) = &self.drag else { return false };
        if !is_valid || !drag.reads.has_held() {
            return false;
        }
        let Some(at) = self.drag_released_at else { return false };
        if self.surface_under(at).is_none_or(|(s, _)| s != *target) {
            tracing::info!("trial: another window lies at the point of the release: no content, no drop");
            drag.reads.refuse();
            return true;
        }
        drag.reads.set_late();
        let now = Instant::now();
        let late = Late {
            target: target.clone(),
            seat: seat.clone(),
            source: drag.source.clone(),
            reads: drag.reads.clone(),
            at,
            place: self.drag_place,
            pipes: Vec::new(),
            since: now,
            stage: Stage::Source,
            rounds: 0,
            is_asked: false,
            last: now,
        };
        self.late_finish();
        self.late = Some(late);
        let inserted = self.handle.insert_source(Timer::immediate(), |_, _, state| {
            if state.late_step() { TimeoutAction::ToDuration(Duration::from_millis(2)) } else { TimeoutAction::Drop }
        });
        if let Err(e) = inserted {
            tracing::warn!("trial: no timer: {e}");
            self.late = None;
            return false;
        }
        true
    }

    /// Whether the window's `leave` waits for its drop.
    pub fn late_keeps(&self, window: &WlSurface) -> bool {
        self.late.as_ref().is_some_and(|l| l.stage != Stage::Told && l.target == *window)
    }

    /// A drop that is still kept back goes now (another drag begins).
    pub fn late_finish(&mut self) {
        if self.late.as_ref().is_some_and(|l| l.stage != Stage::Told) {
            self.late_tell("another drag");
        }
    }

    fn late_tell(&mut self, why: &str) {
        let Some(mut late) = self.late.take() else { return };
        tracing::info!("trial: the drop after {} ms ({why}), {} rounds, at {:?}", late.since.elapsed().as_millis(), late.rounds, late.stage);
        late.stage = Stage::Told;
        let (target, seat) = (late.target.clone(), late.seat.clone());
        let none: Option<&mut WlOfferData<held::Held<WlDataSource>>> = None;
        DndFocus::<Comp>::drop(&target, self, none, &seat);
        let none: Option<&mut WlOfferData<held::Held<WlDataSource>>> = None;
        DndFocus::<Comp>::leave(&target, self, none, &seat);
        self.late = Some(late);
    }

    /// One look; whether another is to come.
    fn late_step(&mut self) -> bool {
        let Some(mut late) = self.late.take() else { return false };
        late.pipes.extend(late.reads.take_pipes());
        for p in &mut late.pipes {
            p.take_in();
        }
        let is_there = late.target.alive() && self.surface_under(late.at).is_some_and(|(s, _)| s == late.target);
        if late.stage != Stage::Told && !is_there {
            tracing::info!("trial: the window is gone or covered after {} ms: no content, no drop", late.since.elapsed().as_millis());
            late.reads.refuse();
            if let Some(s) = late.source.as_ref().filter(|s| s.is_alive()) {
                s.cancelled();
            }
            let none: Option<&mut WlOfferData<held::Held<WlDataSource>>> = None;
            DndFocus::<Comp>::leave(&late.target, self, none, &late.seat);
            // (The window's ends are closed; what the source still writes is read and let go.)
            late.stage = Stage::Told;
            late.pipes.iter_mut().for_each(|p| p.to = None);
        }
        if late.stage == Stage::Source && late.pipes.iter().all(|p| p.from.is_none()) {
            tracing::info!("trial: the source has closed after {} ms", late.since.elapsed().as_millis());
            late.stage = Stage::Window;
        }
        let mut has_all = late.stage != Stage::Source;
        if has_all {
            for p in &mut late.pipes {
                has_all &= p.give();
            }
        }
        if late.stage == Stage::Window && has_all {
            tracing::info!("trial: the window has read it after {} ms", late.since.elapsed().as_millis());
            late.stage = Stage::Answer;
            late.last = Instant::now();
        }
        let env = |name: &str, or: u64| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
        if late.stage == Stage::Answer {
            let shell = self.window_of(&late.target).and_then(|w| w.toplevel().map(|t| t.client()));
            let id = late.target.client().map(|c| c.id());
            let waits = id.as_ref().and_then(|id| self.pings.get(id)).is_some_and(|p| p.pending.is_some());
            if !late.is_asked {
                if late.last.elapsed() >= Duration::from_millis(env("ROUGE_T3212_GAP_MS", 20)) {
                    if let (Some(id), Some(shell)) = (id, shell) {
                        self.ping_now(id, std::rc::Rc::new(shell));
                    }
                    late.is_asked = true;
                }
            } else if !waits {
                let none: Option<&mut WlOfferData<held::Held<WlDataSource>>> = None;
                DndFocus::<Comp>::motion(&late.target, self, none, &late.seat, late.place, smithay::backend::input::InputTime::now());
                late.rounds += 1;
                late.is_asked = false;
                late.last = Instant::now();
            }
        }
        let is_answered = late.stage == Stage::Answer
            && u64::from(late.rounds) >= env("ROUGE_T3212_ROUNDS", 2)
            && late.last.elapsed() >= Duration::from_millis(env("ROUGE_T3212_GAP_MS", 20))
            && late.reads.has_action();
        let is_over = late.since.elapsed() >= CAP;
        let more = late.since.elapsed() < PIPE_CAP
            && (late.stage != Stage::Told || late.pipes.iter().any(|p| p.to.is_some() || p.from.is_some()));
        self.late = Some(late);
        if self.late.as_ref().is_some_and(|l| l.stage != Stage::Told) && (is_answered || is_over) {
            self.late_tell(if is_answered { "answered" } else { "the bound" });
        }
        if !more {
            self.late = None;
        }
        more
    }
}
