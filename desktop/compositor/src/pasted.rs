//! An app gets what is copied when the person pastes, and not before (T781; README, "Copying and
//! pasting").
//!
//! An app is told that something is copied, and the names of its types, when it gets the keyboard, as
//! in every desktop. It gets the content right after the person presses a key or a button in it, and
//! at no other time. No app says which press was a paste, so none is asked: any press counts, also the
//! click that brings its window to the front (the owner, 2026-12-26). A modifier alone is none.
//!
//! - **Right after** is while the press is held, and `PASTE_LIFE` from its release: an app that has to
//!   wait for the processor asks seconds after a real paste. It ends when another app gets the keyboard,
//!   and when the screen is locked.
//!   The record of the presses is in activation.rs (`Presses::since_press`).
//! - **An app that asks at another time gets an empty answer:** its descriptor is closed with nothing
//!   written. That is no error, and the app goes on.
//! - **It is offered the same copy again as the next press reaches it.** Toolkits keep the empty answer
//!   for as long as the offer is the same one, and would paste nothing.
//! - **An app that makes its data device while it has the keyboard** is offered what is copied then.
//! - **Two bounds:** `ANSWERS` for one press, and `OFFERS_MAX` for what the offers hold that an app has
//!   not destroyed.
//! - **One late copy** (T2208): an app pressed less than `LATE` before the key that switches apps may
//!   copy once more, `LATE` from that key at most, though the keyboard has left it, and until the
//!   person presses a key or a button in another app. Only that: it is offered nothing meanwhile. A
//!   Command-C with a Command-Tab at its heels copies so, also in an app that is slow about it.
//! - **What is dragged is not under this rule:** toolkits read it while it is still over them.
//!
//! The library hands an app's copy on by itself and says nothing of who asks. So what it is given is a
//! copy of ours that names the source and the one client it is offered to, and each request for it
//! comes here (`asked_for_copy`).

use std::{
    fmt,
    os::fd::{AsFd, OwnedFd},
    sync::{Arc, Weak, atomic::Ordering},
    time::{Duration, Instant},
};

use smithay::{
    input::dnd::Source,
    reexports::wayland_server::{
        Client, Resource,
        backend::{ClientId, ObjectId},
        protocol::wl_data_source::WlDataSource,
    },
    wayland::selection::data_device::{clear_data_device_selection, set_data_device_focus, set_data_device_selection},
};

use crate::{
    clients,
    state::{ClientState, Comp},
};

/// How long after a press an app is given what is copied. Of the apps tried with next to no processor,
/// most asked within it, and the last 8.2 s after the key; at rest all did within 0.9 s (T781).
const PASTE_LIFE: Duration = Duration::from_secs(5);
/// How long an app may still copy once the switcher has taken the keyboard from it, and how recent
/// its press must have been: since its release, or with a key still held.
const LATE: Duration = Duration::from_secs(1);
/// The answers an app gets for one press, and for each second that one is held, at most. Of the apps
/// tried each asked once for a paste, and 17 times a second while the keys were held (T781).
const ANSWERS: u32 = 256;
/// What the offers may hold that one process or app has been sent and has not destroyed, at most. Each
/// has the names of the copy's types: 2 KB for the longest list found (copied.rs), 23 KB at most. A
/// program keeps the last one.
const OFFERS_MAX: usize = 64 << 20;
/// What an offer holds beside the names, about.
const OFFER: usize = 512;
/// The log says so again of the same client after this.
const TOLD_AGAIN: Duration = Duration::from_secs(60);

/// A copy as one client is offered it: what the library gives back with each request for it.
#[derive(Clone, Debug)]
pub struct Offered {
    source: WlDataSource,
    to: ClientId,
    /// Held once for each offer that is left of it, and once by the library while it is the last.
    _kept: Arc<()>,
}

/// The offers of one copy to one client, as long as any is left.
struct Kept {
    by: clients::Key,
    offers: Weak<()>,
    bytes: usize,
}

/// A client that may still copy, though the keyboard has left it.
struct Late {
    from: ClientId,
    until: Instant,
}

pub struct Clipboard {
    late: Option<Late>,
    copy: Option<WlDataSource>,
    /// The client with the keyboard: the one that is offered what is copied.
    reader: Option<ClientId>,
    /// It got an empty answer since it was last offered the copy.
    is_refused: bool,
    kept: Vec<Kept>,
    /// `PASTE_LIFE`; shorter for the check, through a test-only variable.
    pub life: Duration,
}

impl Default for Clipboard {
    fn default() -> Self {
        Self { late: None, copy: None, reader: None, is_refused: false, kept: Vec::new(), life: PASTE_LIFE }
    }
}

impl Clipboard {
    /// Whether this client is to be offered a copy that another has made, once it has the keyboard.
    pub fn is_news_to(&self, client: &ClientId) -> bool {
        self.reader.as_ref() != Some(client) && self.copy.as_ref().and_then(|c| c.client()).is_some_and(|c| c.id() != *client)
    }
}

/// Why an answer is empty. For the log and the tests, never told a client.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Refusal {
    /// Nothing was pressed in it since it got the keyboard, or another has it.
    NotPressed,
    /// It was pressed this long ago.
    Late(Duration),
    /// Something else is copied now, or nothing.
    Replaced,
    /// The app that copied it does not read what it is asked.
    Unread,
    /// The app that copied it is paused (paused.rs).
    Paused,
    /// It had `ANSWERS` for its last press.
    TooMany,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::NotPressed => f.write_str("nothing was pressed in it"),
            Refusal::Late(since) => write!(f, "its last press was {:.1} s ago", since.as_secs_f32()),
            Refusal::Replaced => f.write_str("that copy is no longer there"),
            Refusal::Unread => f.write_str("the app that copied it does not answer"),
            Refusal::Paused => f.write_str("the app that copied it is paused"),
            Refusal::TooMany => write!(f, "it had {ANSWERS} answers for its last press"),
        }
    }
}

/// Whether a client that was pressed so long ago is given the copy now.
fn judge(is_there: bool, since_press: Option<Duration>, life: Duration) -> Result<(), Refusal> {
    match since_press {
        _ if !is_there => Err(Refusal::Replaced),
        None => Err(Refusal::NotPressed),
        Some(since) if since > life => Err(Refusal::Late(since)),
        Some(_) => Ok(()),
    }
}

impl Comp {
    /// A client copies, or empties what is copied. Only the one with the keyboard may, as the library has it.
    pub fn copies(&mut self, client: &Client, source: Option<WlDataSource>) {
        let now = Instant::now();
        let is_late = self.clipboard.late.as_ref().is_some_and(|l| l.from == client.id() && now < l.until);
        if (self.clipboard.reader != Some(client.id()) && !is_late) || self.clipboard.copy == source {
            return;
        }
        // Whoever copies, what was copied late would be older.
        self.clipboard.late = None;
        if let Some(old) = std::mem::replace(&mut self.clipboard.copy, source) {
            old.cancelled();
        }
        self.copy_offered();
    }

    /// A source is gone, and what it had copied with it.
    pub fn copy_gone(&mut self, source: &ObjectId) {
        if self.clipboard.copy.take_if(|c| c.id() == *source).is_some() {
            self.copy_offered();
        }
    }

    /// The keyboard goes to a client, or to nobody.
    pub fn copy_follows(&mut self, client: Option<Client>) {
        let id = client.as_ref().map(|c| c.id());
        if self.clipboard.reader != id {
            // Nobody has it for a moment as one window of an app closes and
            // the next takes it. Nothing is copied meanwhile, so its press goes on.
            if let Some(id) = &id {
                self.activation.presses.only(id);
            }
            self.clipboard.reader = id;
            // The library offers what it has to who gets the keyboard: first
            // nobody has it, so that it offers only the one made for `client`.
            set_data_device_focus(&self.dh, &self.seat, None);
            self.copy_offered();
        }
        set_data_device_focus(&self.dh, &self.seat, client);
    }

    /// The switcher is about to take the keyboard: whoever has it may copy still, if it was just
    /// pressed. If it was not, what was noted before stays.
    pub fn copy_late_noted(&mut self) {
        let now = Instant::now();
        let just_pressed = |id: &ClientId| self.activation.presses.since_press(id, now).is_some_and(|since| since < LATE);
        if let Some(from) = self.clipboard.reader.clone().filter(just_pressed) {
            self.clipboard.late = Some(Late { from, until: now + LATE });
        }
    }

    /// Nobody may copy but who has the keyboard.
    pub fn copy_late_ends(&mut self) {
        self.clipboard.late = None;
    }

    /// The client is about to be sent a press: if it got an empty answer, it
    /// is offered the copy again before.
    pub fn copy_again(&mut self, pressed: &ClientId) {
        if self.clipboard.late.as_ref().is_some_and(|l| l.from != *pressed) {
            self.copy_late_ends();
        }
        if self.clipboard.is_refused && self.clipboard.reader.as_ref() == Some(pressed) {
            self.copy_offered();
        }
    }

    /// A client made a data device. The library tells one only of what comes after it.
    pub fn data_device_made(&mut self, client: &Client) {
        if let Some(data) = client.get_data::<ClientState>() {
            data.data_devices.fetch_add(1, Ordering::Relaxed);
        }
        if self.clipboard.copy.is_some() && self.clipboard.reader == Some(client.id()) {
            self.copy_offered();
        }
    }

    pub fn data_device_gone(&mut self, client: &ClientId) {
        if let Ok(data) = self.dh.backend_handle().get_client_data(client.clone())
            && let Some(data) = data.downcast_ref::<ClientState>()
        {
            data.data_devices.fetch_sub(1, Ordering::Relaxed);
        }
    }

    /// The client with the keyboard is told what is copied now.
    fn copy_offered(&mut self) {
        self.clipboard.is_refused = false;
        let Some(source) = self.clipboard.copy.clone() else {
            return clear_data_device_selection(&self.dh, &self.seat);
        };
        // What the library keeps is what whoever gets the keyboard is told, and it took the source
        // as it was copied: so it is given ours for this client, or nothing.
        if let Some(to) = self.clipboard.reader.clone() {
            let types = source.metadata().map(|m| m.mime_types).unwrap_or_default();
            let types = crate::held::copy_types(&self.dh, source.client().map(|c| c.id()), &to, types);
            let kept = Arc::new(());
            if !types.is_empty() && self.keeps(&to, &types, &kept) {
                return set_data_device_selection(&self.dh, &self.seat, types, Offered { source, to, _kept: kept });
            }
        }
        clear_data_device_selection(&self.dh, &self.seat);
    }

    /// Counts what the client's offers hold, with the one that it is about to be sent on each of its
    /// data devices: false if that is too much, and the client is ended. The shell's pieces are ours
    /// and are not counted.
    fn keeps(&mut self, client: &ClientId, types: &[String], next: &Arc<()>) -> bool {
        let Ok(data) = self.dh.backend_handle().get_client_data(client.clone()) else { return true };
        let Some(data) = data.downcast_ref::<ClientState>() else { return true };
        let Some(by) = clients::key_of(data) else { return true };
        let kept = &mut self.clipboard.kept;
        kept.retain(|k| k.offers.strong_count() > 0);
        let bytes = OFFER + types.iter().map(|t| size_of::<String>() + t.len()).sum::<usize>();
        let had: usize = kept.iter().filter(|k| k.by == by).map(|k| k.bytes * k.offers.strong_count()).sum();
        if had + bytes * data.data_devices.load(Ordering::Relaxed) as usize > OFFERS_MAX {
            let why = format!("the offers it was sent and keeps hold {} MB", had >> 20);
            tracing::warn!("{by}: {why}: disconnected");
            clients::end(self, client, &why);
            return false;
        }
        kept.push(Kept { by, offers: Arc::downgrade(next), bytes });
        true
    }

    /// Whether the client that was offered this copy is given it now.
    ///
    /// Each other way to a yes has its place here, and none of these is built: an app that the person
    /// allows to read what is copied at any time, and the desktop's own history of what was copied
    /// (T743), a piece of the shell. What the desktop does for the person, as Paste chosen for an app
    /// in the bar, is a press of that app (`Presses::went_down`).
    fn may_read(&self, offered: &Offered, now: Instant) -> Result<(), Refusal> {
        let is_there = self.clipboard.copy.as_ref() == Some(&offered.source);
        judge(is_there, self.activation.presses.since_press(&offered.to, now), self.clipboard.life)
    }

    /// The client that was offered this copy asks for it.
    pub fn asked_for_copy(&mut self, offered: &Offered, mime_type: String, answer: OwnedFd) {
        let now = Instant::now();
        let given = self.may_read(offered, now).and_then(|()| {
            let source = offered.source.client().ok_or(Refusal::Replaced)?;
            if self.client_paused(&source.id()) {
                return Err(Refusal::Paused);
            }
            if !clients::takes_another(self, &source) {
                return Err(Refusal::Unread);
            }
            if self.activation.presses.answer(&offered.to, ANSWERS, now) { Ok(source) } else { Err(Refusal::TooMany) }
        });
        match given {
            Ok(source) => {
                offered.source.send(mime_type, answer.as_fd());
                clients::after_answer(self, &source);
            }
            // The descriptor closes here: the empty answer.
            Err(why) => {
                // (One that asked of an older copy knows of this one.)
                self.clipboard.is_refused |= why != Refusal::Replaced && self.clipboard.reader.as_ref() == Some(&offered.to);
                self.tell_refused(&offered.to, why, now);
            }
        }
    }

    /// One line of the log for a client's empty answers, a minute.
    fn tell_refused(&self, client: &ClientId, why: Refusal, now: Instant) {
        let Ok(data) = self.dh.backend_handle().get_client_data(client.clone()) else { return };
        let Some(data) = data.downcast_ref::<ClientState>() else { return };
        let mut told = data.copy_told.lock().unwrap();
        if told.is_none_or(|t| now.saturating_duration_since(t) >= TOLD_AGAIN) {
            *told = Some(now);
            let who = clients::key_of(data).map_or_else(|| "a piece of the shell".to_owned(), |k| k.to_string());
            tracing::info!("{who} asked for what is copied and got an empty answer: {why}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_copied_is_given_right_after_a_press_only() {
        let at = |ms| Some(Duration::from_millis(ms));
        let judged = |is_there, since| judge(is_there, since, PASTE_LIFE);
        assert_eq!(judged(true, at(0)), Ok(()), "while it is held");
        assert_eq!(judged(true, at(5_000)), Ok(()));
        assert_eq!(judged(true, at(5_001)), Err(Refusal::Late(Duration::from_millis(5_001))));
        assert_eq!(judged(true, None), Err(Refusal::NotPressed));
        for since in [at(0), at(9_000), None] {
            assert_eq!(judged(false, since), Err(Refusal::Replaced));
        }
    }

    #[test]
    fn the_log_says_why_and_nothing_of_the_copy() {
        assert_eq!(Refusal::Late(Duration::from_millis(12_340)).to_string(), "its last press was 12.3 s ago");
        assert_eq!(Refusal::NotPressed.to_string(), "nothing was pressed in it");
    }
}
