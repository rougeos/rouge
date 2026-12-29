//! Closing what cannot say it is unsaved, before a session ends (T933;
//! specs/34-session.md, section 5).
//!
//! The piece whose file says `ends = yes` (pieces.rs) orders `{"end":"begins"}`
//! on its feed, with a press of the person's on it, once a press. The record is
//! written as at that press and then stands, and the windows of the apps that
//! have named none (restore.rs brings those back as they are) are asked to
//! close: each app then asks its own question. A dialog is not asked, nor the
//! window it holds: that would answer it for the person. Both are brought
//! forward, and the window is asked once the dialog has gone. A window that
//! opens meanwhile is not asked, and counts as left if its app was asked. A
//! minimized one (minimize.rs) comes back to be asked, behind the others, and
//! with its desktop once it has a question; `back` minimizes it again.
//!
//! The piece is told what is left, whole at each change, on its feed:
//! `"ending":{"left":[{"id":"org.example.Draw","answers":true}]}` (`program`
//! for what is no app's), no title. One whose app is paused has `"paused":true` too (paused.rs): it is
//! asked as it goes on. `left` is empty once all have closed, and
//! `ending` is there only while the order stands.
//!
//! The order stands until the piece takes it back (`{"end":"back"}`), until
//! the screen locks, or until the piece's feed goes (it ended, or closed it).
//! Once it is over the record then runs on from what is open, and what has
//! closed stays closed. The compositor sets no time limit of its own.
//!
//! One for what the person started at the locked screen itself (leave.rs) needs
//! no press on the piece, and stands behind the lock. It has that order's number,
//! `{"end":"begins","n":4}`, as its `back` has. With another number than the last
//! it is late, and nothing.
//!
//! An end that waits for work to finish is ordered later, when the person has
//! long pressed elsewhere: `{"end":"later"}` takes the press they have just
//! made and keeps one permit for that feed, which a later `begins` uses. `back`,
//! the lock and the feed going drop it. An order that is not taken is answered
//! with the line `{"end":"refused"}`.

use std::{collections::HashSet, sync::atomic::Ordering};

use smithay::{
    desktop::Window,
    reexports::wayland_server::{Resource, backend::ClientId},
    utils::IsAlive,
};

use crate::{
    apps::Which,
    dialogs::{parent_of, root_of},
    leave::Order,
    state::{ClientState, Comp, client_id},
};

/// The order that stands.
#[derive(Debug)]
pub struct Closing {
    /// Who gave it, and the feed it came on.
    piece: usize,
    generation: u64,
    /// Of what was started at the locked screen: the number of that order.
    n: Option<u64>,
    /// The end was not under way before: taking the order back takes it back.
    began: bool,
    /// The apps that are asked: whatever window of theirs is open counts as left.
    apps: HashSet<ClientId>,
    /// The windows that were open and are to close, and whether each was asked yet.
    asked: Vec<(Window, bool)>,
    /// The dialogs that were brought forward.
    shown: Vec<Window>,
    /// Those that were minimized (minimize.rs): they are back to ask their question, and go again if the
    /// order is taken back.
    minimized: Vec<Window>,
    /// What the piece was last told.
    pub left: serde_json::Value,
}

impl Comp {
    /// The piece will order an end once something has finished: the press it has
    /// now is taken for that, as none may be left to it by then.
    pub fn end_later(&mut self, i: usize, generation: u64) {
        let is_pressed = self.shell[i].client.as_ref().is_some_and(|c| self.activation.presses.take(c));
        if !is_pressed || self.closing.is_some() || self.lock.is_shut() {
            tracing::debug!("shell process `{}` orders an end later with no press on it, or one stands", self.shell[i].name());
            return self.feed_end_refused(i);
        }
        self.end_permit = Some((i, generation));
    }

    /// The piece's order: the end begins. (`n`: for the order of that number from the locked screen. If that does
    /// not stand any more, the piece was told so, and this is too late to mean anything.)
    pub fn end_begins(&mut self, i: usize, generation: u64, n: Option<u64>) {
        let order = n.map(|n| Order { piece: i, generation, n });
        if order.is_some_and(|order| !self.leave_is_order(order)) {
            return;
        }
        let is_allowed = if self.lock.is_shut() {
            self.closing.is_none() && order.is_some_and(|order| self.leave_closes(order))
        } else {
            self.end_permit.take_if(|p| *p == (i, generation)).is_some()
                || self.shell[i].client.as_ref().is_some_and(|c| self.activation.presses.take(c))
        };
        if !is_allowed || self.closing.is_some() {
            // (No louder, as a piece can say it as often as it likes.)
            tracing::debug!("shell process `{}` orders an end with no press on it, or one stands", self.shell[i].name());
            return self.feed_end_refused(i);
        }
        let began = !self.restore.is_ending();
        self.end_told("the desktop's program", false, std::time::Duration::ZERO, Box::new(|| {}));
        self.restore.stands |= began;
        let asked: Vec<(Window, bool)> = self.windows().filter(|w| w.alive() && !names_its_windows(w)).map(|w| (w.clone(), false)).collect();
        for (w, _) in &asked {
            self.ping_window(w);
        }
        let minimized: Vec<Window> = asked.iter().map(|(w, _)| w).filter(|w| self.is_minimized(w) && parent_of(w).is_none()).cloned().collect();
        for w in minimized.iter().rev() {
            self.unminimize(w, true);
        }
        let apps = asked.iter().filter_map(|(w, _)| client_id(w)).collect();
        self.closing = Some(Closing { piece: i, generation, n, began, apps, asked, shown: Vec::new(), minimized, left: serde_json::Value::Null });
        self.closing_follow();
    }

    /// The piece takes its order back: that one, and no other that stands by now.
    pub fn end_is_back(&mut self, n: Option<u64>) {
        if self.closing.as_ref().map_or(n.is_none(), |c| c.n == n) {
            self.end_back();
        }
    }

    /// The order is taken back.
    pub fn end_back(&mut self) {
        self.end_permit = None;
        let Some(closing) = self.closing.take() else { return };
        self.close_taken_back(&closing.asked);
        for w in closing.minimized.iter().filter(|w| w.alive()) {
            self.minimize(w);
        }
        if closing.began {
            self.restore.stands = false;
            self.end_taken_back();
        }
        self.feed_end();
    }

    /// At each turn of the loop: what has closed, what may be asked now, and what
    /// is left.
    pub fn closing_follow(&mut self) {
        // A permit does not outlive the lock, nor the feed it came on.
        if self.end_permit.is_some_and(|(i, generation)| self.lock.is_shut() || !self.feed_stands(i, generation)) {
            self.end_permit = None;
        }
        let Some(mut closing) = self.closing.take() else { return };
        if (self.lock.is_shut() && !self.leave_stands()) || !self.feed_stands(closing.piece, closing.generation) {
            self.closing = Some(closing);
            return self.end_back();
        }
        let open: Vec<Window> = self.windows().filter(|w| w.alive()).cloned().collect();
        closing.asked.retain(|(w, _)| open.contains(w));
        closing.shown.retain(|w| open.contains(w));
        let mut bring = Vec::new();
        for (w, is_asked) in &mut closing.asked {
            let dialog = if parent_of(w).is_some() { Some(w.clone()) } else { open.iter().find(|d| parent_of(d).as_ref() == Some(w)).cloned() };
            match dialog {
                Some(d) if !closing.shown.contains(&d) => {
                    closing.shown.push(d.clone());
                    bring.push(d);
                }
                Some(_) => {}
                None if !*is_asked => {
                    self.send_close(w);
                    *is_asked = true;
                }
                None => {}
            }
        }
        for d in bring {
            // (Its desktop comes with the question of one that was minimized: nothing else leads to it.)
            if closing.minimized.contains(&root_of(&d)) {
                self.switcher_bring(&d);
            }
            self.focus_window(&d);
        }
        let who = self.apps_who();
        let mut left: Vec<(Which, bool, bool)> = Vec::new();
        for client in open.iter().filter_map(client_id).filter(|c| closing.apps.contains(c)) {
            let Some(which) = who.get(&client) else { continue };
            let (answers, is_paused) = (!self.client_stuck(&client), self.client_paused(&client));
            match left.iter_mut().find(|(w, ..)| w == which) {
                Some((_, a, p)) => (*a, *p) = (*a && answers, *p || is_paused),
                None => left.push((which.clone(), answers, is_paused)),
            }
        }
        let left = serde_json::Value::Array(
            left.into_iter()
                .map(|(which, answers, is_paused)| {
                    let mut v = match which {
                        Which::App(id) => serde_json::json!({"id": id, "answers": answers}),
                        Which::Program(n) => serde_json::json!({"program": n, "answers": answers}),
                    };
                    if is_paused {
                        v["paused"] = true.into();
                    }
                    v
                })
                .collect(),
        );
        let is_new = left != closing.left;
        closing.left = left;
        self.closing = Some(closing);
        if is_new {
            self.feed_end();
        }
    }
}

/// Whether the app of `w` has named windows of its own, and so keeps what they show.
fn names_its_windows(w: &Window) -> bool {
    let client = w.toplevel().and_then(|t| t.wl_surface().client());
    client.is_some_and(|c| c.get_data::<ClientState>().is_some_and(|c| c.has_named.load(Ordering::Relaxed)))
}
