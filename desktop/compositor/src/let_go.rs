//! A drop that waits (T3212): a window in a sandbox that asked to read a drag while the drag was over
//! it is given what it asked for when the person lets go, and is told of the drop only after it has
//! had it. Chromium reads a drag once, as it comes over, and drops what it has not read by the drop:
//! with the reads held to the drop (held.rs), a file never arrived.
//!
//! **Nothing of a drag is given before the person lets go over this window.** "This window" is the
//! surface that lies under the point of the release: looked at as the button goes up, before each
//! piece of data is passed on, before the drop, and at each turn of the loop in between. A window
//! that has gone, is covered or has moved away, a screen that locked, a question of the system, another
//! person's session: what has not gone yet does not go, there is no drop, and the program that drags
//! is told that the drag is cancelled. It was not told of any drop before.
//!
//! The order, from the release:
//! 1. What was asked goes to the program that drags, into pipes of ours, and from them on into the
//!    window's own (`Transfer`): passed as it comes, whatever its size, and held up by a window that
//!    reads slowly. Only `splice` with its own no-wait flag touches the window's descriptor, so that
//!    nothing about its file is changed.
//! 2. Once the window has read it all (its pipe is empty), `ROUNDS` times: `SETTLE`, a ping, its
//!    pong, a motion. The motion is what Chromium answers with what its page said.
//! 3. Then the drop, as the library would send it: the window must still accept a type and, if it
//!    ever chose an action, have one.
//!
//! **`SETTLE` is a time, as nothing says when a program has dealt with what it read**: the pong comes
//! from the thread that answers the display, the data is read on another, and what the page says of
//! the drag comes from a third process. Without it the drop was lost every time in the trials; a page
//! busy for longer than it still loses it, and is then as it was without all this.
//!
//! The wait ends after `CAP` (and `STILL` since a byte last moved), at the latest after `LONGEST`: the
//! drop is sent then, and what is still on its way goes on being passed. A second drag ends the wait
//! too. A window that asked for nothing is told of its drop at once. With no drop waiting no timer
//! runs; a transfer that is still going is woken by its pipes alone.

use std::{
    collections::HashMap,
    io::PipeReader,
    os::{
        fd::{AsFd, AsRawFd, OwnedFd},
        unix::fs::FileTypeExt,
    },
    sync::Arc,
    time::{Duration, Instant},
};

use smithay::{
    input::{
        Seat,
        dnd::{DndFocus, Source},
    },
    reexports::{
        calloop::{
            Interest, Mode, PostAction, RegistrationToken,
            generic::Generic,
            timer::{TimeoutAction, Timer},
        },
        wayland_server::{
            Resource,
            protocol::{wl_data_source::WlDataSource, wl_surface::WlSurface},
        },
    },
    utils::{IsAlive, Logical, Point},
    wayland::selection::data_device::WlOfferData,
};

use crate::{held, state::Comp};

const SETTLE: Duration = Duration::from_millis(20);
const ROUNDS: u32 = 2;
const CAP: Duration = Duration::from_millis(700);
const STILL: Duration = Duration::from_millis(200);
const LONGEST: Duration = Duration::from_secs(5);
/// Transfers at once. One more is handed to the program that drags with the window's own pipe, as
/// without a wait: nothing is lost, only not watched.
const MOST: usize = 128;
/// Bytes one transfer moves at a turn of the loop.
const TURN: usize = 1 << 20;

/// A drop that has not been told.
struct Waiting {
    target: WlSurface,
    seat: Seat<Comp>,
    source: WlDataSource,
    reads: Arc<held::Reads>,
    /// The point of the release, on the screen; and in the window's own points.
    at: Point<f64, Logical>,
    place: Point<f64, Logical>,
    since: Instant,
    /// Since the window has had everything: rounds made, since when in this one, and whether its
    /// ping was sent.
    is_read: bool,
    rounds: u32,
    step: Instant,
    is_pinged: bool,
    /// The next look at a pipe that is not empty yet.
    look: Duration,
    timer: Option<RegistrationToken>,
}

/// One read on its way.
struct Transfer {
    reads: Arc<held::Reads>,
    /// From the program that drags; none once it has closed.
    from: Option<PipeReader>,
    /// The window's own.
    to: OwnedFd,
    /// What the loop watches: the token, and whether it is the window's end.
    watch: Option<(RegistrationToken, bool)>,
}

#[derive(Default)]
pub struct LetGo {
    waiting: Option<Waiting>,
    transfers: HashMap<u64, Transfer>,
    last_id: u64,
    moved: Option<Instant>,
}

/// What a transfer is after a turn.
enum Turn {
    /// It waits: for the window to read (true), or for more from the source.
    For(bool),
    /// The source has closed, and all of it is in the window's pipe.
    Passed,
    /// Nobody reads it any more, or it cannot be passed on.
    Broken,
}

/// As much as there is, and no wait for either end.
fn pass(from: &PipeReader, to: &OwnedFd, moved: &mut usize) -> Turn {
    loop {
        // SAFETY: two descriptors that are held, no offsets, and no wait (the flag says so for a
        // pipe, whatever its own flags are).
        let n = unsafe { libc::splice(from.as_raw_fd(), std::ptr::null_mut(), to.as_raw_fd(), std::ptr::null_mut(), 1 << 16, libc::SPLICE_F_NONBLOCK) };
        match n {
            0 => return Turn::Passed,
            n if n > 0 => {
                *moved += n as usize;
                if *moved >= TURN {
                    return Turn::For(!is_writable(to));
                }
            }
            _ => match std::io::Error::last_os_error().kind() {
                std::io::ErrorKind::WouldBlock => return Turn::For(!is_writable(to)),
                std::io::ErrorKind::Interrupted => {}
                _ => return Turn::Broken,
            },
        }
    }
}

fn is_writable(fd: &OwnedFd) -> bool {
    let mut asked = libc::pollfd { fd: fd.as_raw_fd(), events: libc::POLLOUT, revents: 0 };
    // SAFETY: one pollfd, of a descriptor that is held, and no wait.
    unsafe { libc::poll(&mut asked, 1, 0) > 0 && asked.revents & libc::POLLOUT != 0 }
}

/// Bytes in a pipe that nobody has read. It changes nothing.
fn unread(fd: &OwnedFd) -> usize {
    let mut n: libc::c_int = 0;
    // SAFETY: one int, of a descriptor that is held.
    if unsafe { libc::ioctl(fd.as_raw_fd(), libc::FIONREAD, &mut n) } == 0 { n.max(0) as usize } else { 0 }
}

fn is_pipe(fd: &OwnedFd) -> bool {
    fd.try_clone().is_ok_and(|fd| std::fs::File::from(fd).metadata().is_ok_and(|m| m.file_type().is_fifo()))
}

/// The library's `drop` and `leave`, with no offer at hand: its check of the offer's action is
/// `Reads::may_drop`'s.
fn tell_drop(data: &mut Comp, target: &WlSurface, seat: &Seat<Comp>) {
    DndFocus::<Comp>::drop(target, data, None::<&mut WlOfferData<held::Held<WlDataSource>>>, seat);
}

fn tell_leave(data: &mut Comp, target: &WlSurface, seat: &Seat<Comp>) {
    DndFocus::<Comp>::leave(target, data, None::<&mut WlOfferData<held::Held<WlDataSource>>>, seat);
}

impl Comp {
    /// Whether `surface` is what lies under `at`, and nothing of ours has come between.
    fn let_go_over(&self, surface: &WlSurface, at: Point<f64, Logical>) -> bool {
        self.backend.is_active() && !self.input_is_taken() && surface.alive() && self.surface_under(at).is_some_and(|(s, _)| s == *surface)
    }

    /// At the release, before the drop is passed on. True: it is not to be passed on now: it waits,
    /// or, over a window that is not the one under the release, there is none.
    pub fn let_go_takes(&mut self, target: &WlSurface, seat: &Seat<Comp>, is_valid: bool) -> bool {
        let Some(drag) = &self.drag else { return false };
        // (A window that is answered at once, or one that has accepted nothing: as ever.)
        if !drag.reads.is_held() {
            return false;
        }
        let (reads, source) = (drag.reads.clone(), drag.source.clone());
        let Some(at) = self.drag_released_at else { return false };
        if !self.let_go_over(target, at) {
            tracing::info!("a drag was let go where another window lies now: nothing of it is given, and there is no drop");
            reads.refuse();
            return true;
        }
        let Some(source) = source.filter(|_| is_valid && reads.has_held()) else { return false };
        reads.wait();
        let now = Instant::now();
        self.let_go.moved = None;
        self.let_go.waiting = Some(Waiting {
            target: target.clone(),
            seat: seat.clone(),
            source,
            reads,
            at,
            place: self.drag_place,
            since: now,
            is_read: false,
            rounds: 0,
            step: now,
            is_pinged: false,
            look: Duration::from_millis(1),
            timer: None,
        });
        true
    }

    /// Whether the window's `leave` is to wait for its drop.
    pub fn let_go_keeps(&self, window: &WlSurface) -> bool {
        self.let_go.waiting.as_ref().is_some_and(|w| w.target == *window)
    }

    /// From the loop's pass, and as the drag's grab ends: what was asked since goes on its way, and a
    /// wait that may not go on ends.
    pub fn let_go_follow(&mut self) {
        let is_new = self.let_go_pass();
        if is_new || self.let_go.waiting.as_ref().is_some_and(|w| w.timer.is_none()) {
            self.let_go_step();
        }
    }

    /// The same without a look at the drop itself. True: something was passed on.
    fn let_go_pass(&mut self) -> bool {
        let Some(w) = &self.let_go.waiting else { return false };
        if w.reads.is_ended() || !w.source.alive() || !self.let_go_over(&w.target, w.at) {
            self.let_go_none();
            return false;
        }
        let asked = w.reads.take_asked();
        let (is_new, reads, source) = (!asked.is_empty(), w.reads.clone(), w.source.clone());
        for (mime, to) in asked {
            self.transfer_start(&reads, &source, mime, to);
        }
        is_new
    }

    /// No drop, and nothing more of the drag for its window.
    fn let_go_none(&mut self) {
        let Some(w) = self.let_go.waiting.take() else { return };
        tracing::info!("a drop that waited is not made");
        if let Some(timer) = w.timer {
            self.handle.remove(timer);
        }
        let was_ended = w.reads.is_ended();
        w.reads.end();
        let its: Vec<u64> = self.let_go.transfers.iter().filter(|(_, t)| Arc::ptr_eq(&t.reads, &w.reads)).map(|(id, _)| *id).collect();
        for id in its {
            self.transfer_end(id);
        }
        // (It has heard of no drop: `cancelled` is all it hears. One whose offer was destroyed by the
        // window has been told so already.)
        if !was_ended && w.source.alive() {
            Source::cancel(&w.source);
        }
        tell_leave(self, &w.target, &w.seat);
    }

    /// The drop, now: to the window, and to the program that drags.
    pub fn let_go_now(&mut self) {
        self.let_go_pass();
        let Some(w) = self.let_go.waiting.as_ref() else { return };
        if !w.reads.may_drop() {
            return self.let_go_none();
        }
        let Some(w) = self.let_go.waiting.take() else { return };
        tracing::debug!("a drop after {} ms, {} rounds", w.since.elapsed().as_millis(), w.rounds);
        if let Some(timer) = w.timer {
            self.handle.remove(timer);
        }
        w.reads.told();
        tell_drop(self, &w.target, &w.seat);
        Source::drop_performed(&w.source);
        tell_leave(self, &w.target, &w.seat);
        // What the window has still to read is in its pipe, or on its way to it.
        let done: Vec<u64> = self.let_go.transfers.iter().filter(|(_, t)| t.from.is_none()).map(|(id, _)| *id).collect();
        for id in done {
            self.transfer_end(id);
        }
    }

    /// One look at the drop that waits, and when the next is.
    pub fn let_go_step(&mut self) {
        let Some(mut w) = self.let_go.waiting.take() else { return };
        if let Some(timer) = w.timer.take() {
            self.handle.remove(timer);
        }
        let moved = self.let_go.moved;
        let is_over = w.since.elapsed() >= LONGEST || (w.since.elapsed() >= CAP && moved.is_none_or(|m| m.elapsed() >= STILL));
        if !w.is_read {
            let its = self.let_go.transfers.values().filter(|t| Arc::ptr_eq(&t.reads, &w.reads));
            if its.fold(true, |all, t| all && t.from.is_none() && unread(&t.to) == 0) {
                let done: Vec<u64> = self.let_go.transfers.iter().filter(|(_, t)| Arc::ptr_eq(&t.reads, &w.reads)).map(|(id, _)| *id).collect();
                for id in done {
                    self.transfer_end(id);
                }
                (w.is_read, w.step) = (true, Instant::now());
            }
        }
        let client = w.target.client().map(|c| c.id());
        let mut is_answered = false;
        if w.is_read && w.step.elapsed() >= SETTLE {
            if w.rounds >= ROUNDS && w.reads.may_drop() {
                is_answered = true;
            } else if !w.is_pinged {
                // (None to ping for a surface with no window of its own.)
                let shell = self.window_of(&w.target).and_then(|win| win.toplevel().map(|t| t.client()));
                if let (Some(id), Some(shell)) = (&client, shell) {
                    self.ping_unmarked(id.clone(), std::rc::Rc::new(shell));
                }
                w.is_pinged = true;
            }
        }
        if w.is_pinged && !client.is_some_and(|id| self.ping_pends(&id)) {
            DndFocus::<Comp>::motion(&w.target, self, None::<&mut WlOfferData<held::Held<WlDataSource>>>, &w.seat, w.place, smithay::backend::input::InputTime::now());
            (w.is_pinged, w.step) = (false, Instant::now());
            w.rounds += 1;
        }
        let end = if w.since.elapsed() < CAP { CAP - w.since.elapsed() } else { STILL };
        let next = if !w.is_read {
            // Nothing says that a pipe was emptied: looked at, less and less often. While the source
            // still writes, its pipes wake us.
            let is_passed = self.let_go.transfers.values().filter(|t| Arc::ptr_eq(&t.reads, &w.reads)).all(|t| t.from.is_none());
            if is_passed {
                w.look = (w.look * 2).min(Duration::from_millis(16));
                w.look.min(end)
            } else {
                end
            }
        } else if w.is_pinged {
            end
        } else {
            SETTLE.saturating_sub(w.step.elapsed()).max(Duration::from_millis(1))
        };
        if !is_answered && !is_over {
            let timer = self.handle.insert_source(Timer::from_duration(next), |_, _, state| {
                if let Some(w) = state.let_go.waiting.as_mut() {
                    w.timer = None;
                }
                state.let_go_step();
                TimeoutAction::Drop
            });
            match timer {
                Ok(timer) => w.timer = Some(timer),
                Err(e) => tracing::warn!("no timer for a drop that waits: {e}: it is made now"),
            }
        }
        let is_now = w.timer.is_none();
        self.let_go.waiting = Some(w);
        if is_now {
            self.let_go_now();
        }
    }

    /// What was asked goes to the program that drags; what it writes, on to `to`.
    fn transfer_start(&mut self, reads: &Arc<held::Reads>, source: &WlDataSource, mime: String, to: OwnedFd) {
        let pipe = (self.let_go.transfers.len() < MOST && is_pipe(&to)).then(std::io::pipe).and_then(Result::ok);
        // (`splice` reads our end: it is ours to set.)
        let Some((from, write)) = pipe.filter(|(from, _)| is_made_nonblocking(from)) else { return Source::send(source, &mime, to) };
        Source::send(source, &mime, write.into());
        self.let_go.last_id += 1;
        let id = self.let_go.last_id;
        self.let_go.transfers.insert(id, Transfer { reads: reads.clone(), from: Some(from), to, watch: None });
        self.transfer_turn(id);
    }

    /// Move what there is, and have the loop watch the end that is waited for.
    fn transfer_turn(&mut self, id: u64) {
        // Nothing is passed on for a drop that waits but over the window the person let go over.
        let waited = self.let_go.waiting.as_ref().filter(|w| self.let_go.transfers.get(&id).is_some_and(|t| Arc::ptr_eq(&t.reads, &w.reads)));
        if waited.is_some_and(|w| w.reads.is_ended() || !self.let_go_over(&w.target, w.at)) {
            return self.let_go_none();
        }
        let Some(t) = self.let_go.transfers.get_mut(&id) else { return };
        let Some(from) = t.from.as_ref() else { return };
        let mut moved = 0;
        let turn = pass(from, &t.to, &mut moved);
        if moved > 0 {
            self.let_go.moved = Some(Instant::now());
        }
        let window = match turn {
            Turn::For(window) => window,
            Turn::Broken => return self.transfer_end(id),
            Turn::Passed => {
                let is_waited = self.let_go.waiting.as_ref().is_some_and(|w| Arc::ptr_eq(&w.reads, &t.reads));
                if !is_waited {
                    return self.transfer_end(id);
                }
                // Kept until the window has read it: that is the sign.
                t.from = None;
                if let Some((token, _)) = t.watch.take() {
                    self.handle.remove(token);
                }
                return;
            }
        };
        if t.watch.as_ref().is_some_and(|(_, w)| *w == window) {
            return;
        }
        if let Some((token, _)) = t.watch.take() {
            self.handle.remove(token);
        }
        let (fd, interest) = if window { (t.to.as_fd(), Interest::WRITE) } else { (from.as_fd(), Interest::READ) };
        let watched = fd.try_clone_to_owned().map_err(|e| e.to_string()).and_then(|fd| {
            self.handle
                .insert_source(Generic::new(fd, interest, Mode::Level), move |_, _, state| {
                    state.transfer_turn(id);
                    if state.let_go.waiting.as_ref().is_some_and(|w| !w.is_read) {
                        state.let_go_step();
                    }
                    Ok(PostAction::Continue)
                })
                .map_err(|e| e.to_string())
        });
        match watched {
            Ok(token) => t.watch = Some((token, window)),
            Err(e) => {
                tracing::warn!("a transfer of a drag cannot be watched: {e}");
                self.transfer_end(id);
            }
        }
    }

    /// Both its ends closed.
    fn transfer_end(&mut self, id: u64) {
        if let Some((token, _)) = self.let_go.transfers.remove(&id).and_then(|t| t.watch) {
            self.handle.remove(token);
        }
    }

    /// For the check (the control socket): whether a drop waits, its timer runs, and the transfers.
    pub fn let_go_report(&self) -> (bool, bool, usize) {
        let w = self.let_go.waiting.as_ref();
        (w.is_some(), w.is_some_and(|w| w.timer.is_some()), self.let_go.transfers.len())
    }
}

fn is_made_nonblocking(fd: &PipeReader) -> bool {
    // SAFETY: flags of a descriptor that is held.
    unsafe {
        let flags = libc::fcntl(fd.as_raw_fd(), libc::F_GETFL);
        flags >= 0 && libc::fcntl(fd.as_raw_fd(), libc::F_SETFL, flags | libc::O_NONBLOCK) == 0
    }
}
