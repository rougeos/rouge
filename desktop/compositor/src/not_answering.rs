//! Apps that do not answer (D202): the ping at an act of the person, the pong's time, and what
//! is taken back from a client that is late.

use std::{
    cell::RefCell,
    rc::Rc,
    sync::atomic::Ordering,
};

use smithay::{
    desktop::Window,
    reexports::wayland_server::backend::ClientId,
    utils::Serial,
    wayland::shell::xdg::ShellClient,
};

use crate::state::{ClientState, Comp, WinData, client_id, win_id};

/// How long a client has to answer a ping before it is "not answering"
/// (docs/window-frames.md; a default awaiting the owner).
pub const PING_DELAY: std::time::Duration = std::time::Duration::from_secs(3);

/// No more than one ping a second to a client (so to a window).
pub const PING_EVERY: std::time::Duration = std::time::Duration::from_secs(1);

/// How much later than asked for the compositor may look whether the answer
/// came, and still judge the client by it.
const OWN_LATENESS: std::time::Duration = std::time::Duration::from_millis(500);

/// A client's ping: the xdg_wm_base it went through (its pong comes back
/// there), the one waiting for its pong, when the last was sent, and
/// whether it answers.
pub struct Ping {
    pub shell: Rc<ShellClient>,
    pub pending: Option<Serial>,
    pub last: Option<std::time::Instant>,
    /// By when, if its pong is waited for.
    pub due: Option<std::time::Instant>,
    pub answering: bool,
    /// What was typed after a key waited for its pong in vain (typing.rs), and does not wait again until it
    /// answers.
    pub is_missed: bool,
    /// The one waited for was sent by `ping_unmarked`: nothing is timed.
    pub is_untimed: bool,
}

impl Comp {
    /// Ping the client of a window the person acts on, at most once a
    /// second (but for a key in a field where text follows it, typing.rs);
    /// no pong within `ping_delay` marks it not answering.
    ///
    /// The rule, in one place: a ping is sent only at an act of the person
    /// on that window that the compositor itself saw: a press or a key it
    /// delivered to the client's window, a press on the window's frame, a
    /// press on the window that its dialog holds (`press_on`), or a close it
    /// sends at the person's (or the control socket's) asking;
    /// never at a client's own request (a move or resize request is
    /// answered without one: its press was pinged when it was delivered).
    /// One exception: as a dialog begins to hold a window (`hold_begins`), so
    /// that one that hangs at once does not hold it until the next press.
    /// An app is also asked, with a window or none, as the person starts it
    /// again or acts on it in the shell (apps.rs).
    pub fn ping_window(&mut self, w: &Window) {
        if let (Some(tl), Some(id)) = (w.toplevel(), client_id(w)) {
            self.ping(id, Rc::new(tl.client()));
        }
    }

    /// Ping a client through `shell`, a bind of its.
    pub fn ping(&mut self, id: ClientId, shell: Rc<ShellClient>) {
        let is_soon = |p: &Ping| p.last.is_some_and(|t| t.elapsed() < PING_EVERY);
        if !self.pings.get(&id).is_some_and(is_soon) {
            self.ping_now(id, shell);
        }
    }

    /// The same, however short a time after the last one: whether it was sent. None is while
    /// another is waited for.
    pub fn ping_now(&mut self, id: ClientId, shell: Rc<ShellClient>) -> bool {
        if !shell.alive() || self.client_paused(&id) {
            return false;
        }
        let p = self.pings.entry(id.clone()).or_insert_with(|| Ping { shell: shell.clone(), pending: None, last: None, due: None, answering: true, is_missed: false, is_untimed: false });
        let now = std::time::Instant::now();
        if let Some(serial) = p.pending {
            // One that nothing times becomes this one, timed from now.
            if !std::mem::take(&mut p.is_untimed) || self.pong_waits(&id, serial).is_none() {
                return false;
            }
            if let Some(p) = self.pings.get_mut(&id) {
                p.last = Some(now);
            }
            return true;
        }
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        // Its timer first: a ping with no end would be waited for always, and
        // no other sent.
        let Some(timer) = self.pong_waits(&id, serial) else { return false };
        if shell.send_ping(serial).is_err() {
            self.handle.remove(timer);
            return false;
        }
        // Sent now, not at the end of this turn of the loop: the frame drawn
        // after the press that caused it (an idle callback, before the
        // turn's flush) can take longer than the delay, which would count
        // against the client (T357: CI's GLES runs marked an answering
        // client and lost its menu). Its pong, read before an expired
        // timer is (calloop), then counts.
        let _ = self.dh.backend_handle().flush(Some(id.clone()));
        if let Some(p) = self.pings.get_mut(&id) {
            (p.shell, p.pending, p.last) = (shell, Some(serial), Some(now));
        }
        true
    }

    /// A round trip for the compositor's own sake (let_go.rs), not at an act of the person: a client
    /// that is busy is not marked for its sake, and none that is marked is asked.
    pub fn ping_unmarked(&mut self, id: ClientId, shell: Rc<ShellClient>) {
        if !shell.alive() || self.client_paused(&id) {
            return;
        }
        let p = self.pings.entry(id.clone()).or_insert_with(|| Ping { shell: shell.clone(), pending: None, last: None, due: None, answering: true, is_missed: false, is_untimed: false });
        if p.pending.is_some() {
            return;
        }
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        if shell.send_ping(serial).is_ok() {
            (p.shell, p.pending, p.due, p.is_untimed) = (shell, Some(serial), None, true);
            let _ = self.dh.backend_handle().flush(Some(id));
        }
    }

    /// Whether a pong is still to come from a client that answers.
    pub fn ping_pends(&self, id: &ClientId) -> bool {
        self.pings.get(id).is_some_and(|p| p.pending.is_some() && p.answering)
    }

    /// The pong of that serial has its time from now on. None: that could not be timed.
    fn pong_waits(&mut self, id: &ClientId, serial: Serial) -> Option<smithay::reexports::calloop::RegistrationToken> {
        let delay = self.ping_delay;
        let due = std::time::Instant::now() + delay;
        let mut has_more = false;
        let client = id.clone();
        let id = client.clone();
        let timer = smithay::reexports::calloop::timer::Timer::from_duration(delay);
        let inserted = self.handle.insert_source(timer, move |_, _, state| {
            // A client gone: its record goes, and nothing is said.
            if state.dh.backend_handle().get_client_data(id.clone()).is_err() {
                state.pings.remove(&id);
                return smithay::reexports::calloop::timer::TimeoutAction::Drop;
            }
            if let Some(p) = state.pings.get_mut(&id)
                && p.pending == Some(serial)
                && p.due == Some(due)
                && p.answering
            {
                // We are late ourselves: what held us up may have held up the
                // client too, so it has the time once more, and no third time.
                let late = std::time::Instant::now().saturating_duration_since(due);
                if late > OWN_LATENESS && !has_more {
                    tracing::info!("the answer to a ping is looked at {} ms late: the client has {} ms more", late.as_millis(), delay.as_millis());
                    has_more = true;
                    return smithay::reexports::calloop::timer::TimeoutAction::ToDuration(delay);
                }
                p.answering = false;
                tracing::warn!("{} did not answer a ping within {} ms: not answering", state.client_named(&id), delay.as_millis());
                state.stuck_started(&id);
                state.feed_apps();
            }
            smithay::reexports::calloop::timer::TimeoutAction::Drop
        });
        let timer = inserted.map_err(|e| tracing::warn!("the ping's timer could not be registered: {e}: not asked")).ok()?;
        if let Some(p) = self.pings.get_mut(&client) {
            p.due = Some(due);
        }
        Some(timer)
    }

    /// Its app is paused (paused.rs): its pong is not waited for, and it is not marked.
    pub fn ping_stands(&mut self, id: &ClientId) {
        let Some(p) = self.pings.get_mut(id) else { return };
        p.due = None;
        if !std::mem::replace(&mut p.answering, true) {
            self.stuck_over(id);
        }
    }

    /// It goes on: a pong that is still to come has its time anew.
    pub fn ping_goes_on(&mut self, id: &ClientId) {
        if let Some(serial) = self.pings.get(id).filter(|p| !p.is_untimed).and_then(|p| p.pending) {
            let _ = self.pong_waits(id, serial);
        }
    }

    /// The client answered through this bind of its, if it was asked there last.
    pub(crate) fn answered(&mut self, shell: ShellClient) {
        let Some((id, p)) = self.pings.iter_mut().find(|(_, p)| *p.shell == shell) else { return };
        let is_there = self.dh.backend_handle().get_client_data(id.clone()).is_ok_and(|d| d.downcast_ref::<ClientState>().is_some_and(|c| !c.gone.load(Ordering::Relaxed)));
        if !is_there {
            return;
        }
        let id = id.clone();
        p.pending = None;
        p.is_missed = false;
        p.is_untimed = false;
        if !p.answering {
            p.answering = true;
            tracing::info!("{} answers again", self.client_named(&id));
            self.stuck_over(&id);
            self.stuck_answers(&id);
        }
        // (In this order: both may ask again, one ping serves one of them, and the menu asks until its own went.)
        self.typing_app_answers(&id);
        self.app_menu_answered(&id);
    }

    /// A client is not marked any more.
    fn stuck_over(&mut self, id: &ClientId) {
        self.feed_apps();
        // Its windows' dark layers go now, shown or not (S4).
        for w in self.windows().chain(self.unmapped.iter()).filter(|w| client_id(w).as_ref() == Some(id)) {
            if let Some(d) = w.user_data().get::<RefCell<WinData>>() {
                d.borrow_mut().frame.stuck_ended(self.reduced_motion);
            }
        }
        self.pointer_recheck = true;
        self.schedule_redraw();
        // Its modal dialogs hold their windows again.
        let its: Vec<Window> = self.windows().filter(|w| crate::dialogs::is_modal(w) && client_id(w).as_ref() == Some(id)).cloned().collect();
        for w in its {
            self.holds_now(&w);
        }
    }

    /// A client has just been marked not answering (D202, S1): what it
    /// held of the person's input is taken back, as at the take-out
    /// (`mode::release_input`): its popups dismissed, and the pointer's or
    /// the keyboard's grab ended if it is the client's (a popup grab, a
    /// drag and drop it started, a move or resize it asked for; the
    /// compositor's own move of its window is kept). Then the pointer's
    /// focus is looked at again (through `pointer_recheck`, never from
    /// inside a grab) and its windows are drawn stuck.
    fn stuck_started(&mut self, id: &ClientId) {
        let windows: Vec<Window> = self.windows().chain(self.unmapped.iter()).filter(|w| client_id(w).as_ref() == Some(id)).cloned().collect();
        self.release_input(&windows, Some(id));
        self.pointer_recheck = true;
        self.schedule_redraw();
    }

    /// Whether a window's client answers its pings (true until one is late).
    pub fn answering(&self, w: &Window) -> bool {
        client_id(w).is_none_or(|id| !self.client_stuck(&id))
    }

    /// Whether a client is marked not answering.
    pub fn client_stuck(&self, id: &ClientId) -> bool {
        self.pings.get(id).is_some_and(|p| !p.answering)
    }

    /// Whether a client is given nothing of the person's input: it is marked, or
    /// paused (paused.rs).
    pub fn out_of_reach(&self, id: &ClientId) -> bool {
        self.client_stuck(id) || self.client_paused(id)
    }

    /// A client by the ids of its windows, for the log; of one with none, by
    /// its process or its app.
    fn client_named(&self, id: &ClientId) -> String {
        let ids: Vec<u64> = self.windows().filter(|w| client_id(w).as_ref() == Some(id)).map(win_id).collect();
        if !ids.is_empty() {
            return format!("windows {ids:?}: their client");
        }
        let data = self.dh.backend_handle().get_client_data(id.clone()).ok();
        let peer = data.as_ref().and_then(|d| d.downcast_ref::<ClientState>()).and_then(|c| c.peer.as_ref());
        peer.map_or("a piece of the shell".into(), |p| format!("{p}, which has no window,"))
    }
}
