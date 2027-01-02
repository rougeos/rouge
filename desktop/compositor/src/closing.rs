//! Asking windows to close: before a session ends (T933; specs/34-session.md,
//! section 5), and the windows of apps that the person said to quit (below).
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
//! An app may ask inside its window, where no dialog shows it. So one that still stands a moment after
//! it was asked, with no dialog, comes forward once, as a dialog does: one window of an app, and none
//! once the person has gone elsewhere since the order.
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
//!
//! **Each window that is asked here is told so** (T3032): these closes are for a quit or for the
//! session's end, never the person's close of that window, and an app that keeps its windows has to
//! know which (shape.rs, `says_quit`). An app whose client asked for no shape is closed as ever.
//!
//! **Quitting apps** (T111). The piece whose file says `apps = yes` says
//! `{"apps":"quit","by":"disk","ids":["org.example.Draw"]}`, with a press of the
//! person's on it: every window of those apps is asked to close, by the rules
//! above for a dialog, the window it holds, a minimized one and a paused app.
//! Whether an app names its windows says nothing here. `by` is one of a short
//! list. A new order takes the place of one of its sender's that names one of the
//! same apps, and stands beside the others: two apps quit one after the other in the
//! dock both have their question brought forward. An empty one takes back all of its
//! sender's, and a window that two orders name is asked once. A window
//! that was asked and then has a question is brought forward once. It is the
//! order's no longer, but for one thing: where it stands 5 s with no dialog of its
//! own (the person said no, or it is still saving), the piece is told
//! `{"quit":"kept","by":"disk","id":"org.example.Draw"}`, and after 30 s one that
//! was asked and never had a dialog. An order that is not taken (no press, an end
//! stands, the lock) is answered `{"quit":"refused","by":"disk"}`, and so is one
//! that stands as an end begins. The lock, such an end and the feed going take
//! every order back.
//!
//! **Whether one that stays answers** (T2656) goes with that word, `"answers":false` where the app is
//! marked not answering (not_answering.rs: the one knowledge of it, from the pings of the person's acts and of
//! this order's own start). A paused app is not marked. One that is marked is not waited for: the piece
//! is told `{"quit":"answers","by":"disk","id":"org.example.Draw","answers":false}` at once, and again
//! each time that changes while the order stands. That word gives no window up: what is asked, brought
//! forward and said to stay goes on as above. After the last window has stayed the order stands on,
//! only to say so, for as long as one of them does not answer.
//!
//! An app's question may be answered inside its window, where none of this sees the answer, and a
//! window that was kept may be closed by the person before the times above run out. So the disk's order
//! is also told, once, of the first press of the person's that is not on a dialog of its windows:
//! `{"quit":"pressed","by":"disk"}`. From then on a window that goes may have gone by their hand.
//!
//! **Task Manager** (T1151, D541) says the same of running copies, by `rouge_quit_v1`
//! (quit_orders.rs), from the image's Task Manager alone and with a press on it. A copy is
//! one launch, named by the starts of its units: a window is asked where the unit that its
//! program connected from has one of those starts, read again at the order. Never by the
//! app, so no other copy of it, nor a later one. Each copy has its own answer on the
//! order's object. As for a piece, a new order takes the place of those of its program that
//! name one of the same starts, and stands beside the others. Whether it answers goes to an order of
//! version 2 as `stays`, for both the words above; one of version 1 has `kept` alone.

use std::{
    collections::{BTreeMap, HashSet},
    sync::atomic::Ordering,
    time::Duration,
};

use smithay::{
    desktop::Window,
    reexports::calloop::timer::{TimeoutAction, Timer},
    reexports::wayland_server::{Resource, backend::ClientId},
    utils::IsAlive,
};

use crate::{
    apps::{Asker, Which},
    dialogs::{parent_of, root_of},
    leave::Order,
    quit_orders::{self, QuitOrder, Word},
    state::{ClientState, Comp, client_id},
    switcher::used,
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
    asked: Asked,
    /// What the piece was last told.
    pub left: serde_json::Value,
}

/// An order to quit apps that stands, and who gave it.
#[derive(Debug)]
pub struct Quitting {
    from: From,
    /// The apps that a piece named, or the starts that Task Manager did.
    ids: Vec<String>,
    /// Of a piece's order: each window with the name that it was chosen by, which is told if it stays.
    names: Vec<(Window, String)>,
    asked: Asked,
    /// Those that were asked and whose question was then brought forward: what the person does with them,
    /// and with a dialog they open later, is theirs. They are only watched for staying.
    answering: Vec<Window>,
    /// Those of both that stand with no dialog, and since when.
    quiet: Vec<(Window, Duration)>,
    /// The number of the last press that was looked at, and whether the piece was told of one.
    press: u64,
    is_pressed: bool,
    /// Those that it gave up as staying: only watched for whether their app answers.
    stayed: Vec<Window>,
    /// What was last said of each that stays: whether it answers.
    said: BTreeMap<Named, bool>,
}

/// What an order says that a window stays by: an app that a piece named, or a copy of Task Manager's.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Named {
    App(String),
    Copy(u32),
}

/// Who gave an order to quit, and where it is answered.
#[derive(Debug)]
enum From {
    /// A piece of the desktop, on its feed.
    Piece { i: usize, generation: u64, by: Asker },
    /// Task Manager, by its order's object. `program`: whose it is. `copies`: the windows of each
    /// copy that it named.
    Copies { order: QuitOrder, program: u64, copies: Vec<(u32, Window)> },
}

/// How long a window that was asked may stand with no dialog of its own before the order gives it up:
/// its app may be asking inside the window.
const NO_DIALOG: Duration = Duration::from_secs(30);
/// The same after its dialog went: the person said no to the app's question, or the app is still saving.
const KEPT: Duration = Duration::from_secs(5);
/// How long one that was asked stands with no dialog before it comes forward: one that just closes is gone.
const MOMENT: Duration = Duration::from_secs(1);

impl Quitting {
    fn holds(&self, window: &Window) -> bool {
        self.asked.windows.iter().any(|(w, _)| w == window) || self.answering.contains(window)
    }

    /// Whether it still has a window to close: one that has none only says whether those that stayed answer.
    fn is_asking(&self) -> bool {
        !self.asked.windows.is_empty() || !self.answering.is_empty()
    }

    fn names_of<'a>(&'a self, window: &'a Window) -> impl Iterator<Item = Named> + 'a {
        let apps = self.names.iter().filter(move |(w, _)| w == window).map(|(_, id)| Named::App(id.clone()));
        let copies = match &self.from {
            From::Copies { copies, .. } => &copies[..],
            From::Piece { .. } => &[],
        };
        apps.chain(copies.iter().filter(move |(_, w)| w == window).map(|(copy, _)| Named::Copy(*copy)))
    }
}

/// The windows that are to close.
#[derive(Debug, Default)]
struct Asked {
    /// Those that are still open, and whether each was asked yet.
    windows: Vec<(Window, bool)>,
    /// The dialogs that were brought forward.
    shown: Vec<Window>,
    /// Those that were minimized (minimize.rs): they are back to ask their question, and go again if the
    /// order is taken back.
    minimized: Vec<Window>,
    /// Those that were asked and may yet come forward for it: since when they stand, none while paused.
    waiting: Vec<(Window, Option<Duration>)>,
    /// The connections of who gave the order, and of the windows that it named.
    giver: Vec<ClientId>,
    of: HashSet<ClientId>,
    /// The window that had the keyboard at the order.
    had: Option<Window>,
    /// The number of the last press that was looked at, and whether one since the order was on the order's
    /// own (its windows and who gave it, which may still have taken the person elsewhere) or on what is not.
    press: u64,
    is_touched: bool,
    is_left: bool,
}

impl Comp {
    /// The order of `by` to quit the apps of `ids`, in the place of those of its own that name one of them;
    /// with none, it takes all of its own back.
    pub fn quit_said(&mut self, i: usize, generation: u64, by: Asker, ids: &[String]) {
        if ids.is_empty() {
            return self.quit_back(|q| matches!(q.from, From::Piece { i: of, by: its, .. } if of == i && its == by));
        }
        // The link's order closes an app to start it again, and the press that asked for that is the
        // start's as well: the order needs it and uses none of it (T2969). The start, which comes once
        // the windows are gone, then has what any start from the desktop has, unless the person has
        // pressed something else since.
        let is_pressed = match by {
            Asker::Link => self.shell[i].client.as_ref().is_some_and(|c| self.activation.presses.is_unused_on(c)),
            Asker::Disk | Asker::Dock | Asker::Bar => self.feed_is_pressed(i, "apps to quit"),
        };
        // An end that stands asks every window itself.
        if !is_pressed || self.closing.is_some() || self.lock.is_shut() {
            return self.feed_event(i, &serde_json::json!({"quit": "refused", "by": by}));
        }
        // The press may have been on a menu's row, and a dialog comes forward at once.
        self.menu_goes();
        self.quit_back(|q| matches!(q.from, From::Piece { by: its, .. } if its == by) && q.ids.iter().any(|id| ids.contains(id)));
        let who = self.apps_who();
        // By what a window is shown as, or by its package: a part's Quit is that part's windows, and
        // a package's is all of them.
        let name_of = |w: &Window| {
            let its = who.get(&client_id(w)?)?;
            let names = [self.shown_as(w, &who)?, its.clone()];
            names.into_iter().find_map(|a| match a {
                Which::App(id) if ids.contains(&id) => Some(id),
                _ => None,
            })
        };
        let names: Vec<(Window, String)> = self.windows().filter(|w| w.alive()).filter_map(|w| Some((w.clone(), name_of(w)?))).collect();
        self.quit_order(From::Piece { i, generation, by }, ids, names.iter().map(|(w, _)| w.clone()).collect(), names, self.shell[i].client.iter().cloned().collect());
    }

    /// Task Manager's order (quit_orders.rs) to quit the copies of `starts`, each a unit's start with
    /// its copy's number: `client` is the connection that gave it, any one of its program's.
    pub fn quit_copies(&mut self, client: ClientId, order: QuitOrder, starts: &[(u32, String)]) {
        // The press went to the connection with the program's windows, which need not be this one.
        let peer = self.dh.backend_handle().get_client_data(client).ok().and_then(|d| d.downcast_ref::<ClientState>()?.peer.clone());
        let Some(peer) = peer else { return quit_orders::tell(&order, Word::Refused) };
        let mut of_program = self.connections_of(&peer).into_iter();
        if !of_program.any(|c| self.activation.presses.take(&c)) || self.closing.is_some() || self.lock.is_shut() {
            return quit_orders::tell(&order, Word::Refused);
        }
        // The press may have been on a menu's row, and a dialog comes forward at once.
        self.menu_goes();
        let ids: Vec<String> = starts.iter().map(|(_, start)| start.clone()).filter(|start| !start.is_empty()).collect();
        self.quit_back(|q| matches!(&q.from, From::Copies { program, .. } if *program == peer.number) && q.ids.iter().any(|id| ids.contains(id)));
        let handle = self.dh.backend_handle();
        let mut copies: Vec<(u32, Window)> = Vec::new();
        for w in self.windows().filter(|w| w.alive()) {
            let data = client_id(w).and_then(|c| handle.get_client_data(c).ok());
            let Some((unit, came)) = data.as_ref().and_then(|d| d.downcast_ref::<ClientState>()).and_then(|c| c.copy_unit.as_ref().zip(c.start.as_ref())) else { continue };
            // By its unit's start, read again now: never by its app, which a later copy shares.
            if crate::awake::start_of(unit, &self.awake.places).as_ref() != Some(came) {
                continue;
            }
            copies.extend(starts.iter().find(|(_, start)| start == came).map(|(copy, _)| (*copy, w.clone())));
        }
        let mut named: Vec<u32> = starts.iter().map(|(copy, _)| *copy).collect();
        named.sort_unstable();
        named.dedup();
        for copy in named {
            let has_window = copies.iter().any(|(of, _)| *of == copy);
            quit_orders::tell(&order, if has_window { Word::Asked(copy) } else { Word::NoWindow(copy) });
        }
        let of: Vec<Window> = copies.iter().map(|(_, w)| w.clone()).collect();
        // (Any connection of Task Manager's may have its window.)
        let giver = self.connections_of(&peer);
        self.quit_order(From::Copies { order, program: peer.number, copies }, &ids, of, Vec::new(), giver);
    }

    fn quit_order(&mut self, from: From, ids: &[String], of: Vec<Window>, names: Vec<(Window, String)>, giver: Vec<ClientId>) {
        // One that another order brought back from being minimized is this one's to put back too.
        let was_minimized: Vec<Window> = of.iter().filter(|w| self.quitting.iter().any(|q| q.asked.minimized.contains(w))).cloned().collect();
        let mut asked = self.ask_from_now(of, giver);
        asked.minimized.extend(was_minimized);
        let press = self.activation.presses.number();
        self.quitting.push(Quitting { from, ids: ids.to_vec(), names, asked, answering: Vec::new(), quiet: Vec::new(), press, is_pressed: false, stayed: Vec::new(), said: BTreeMap::new() });
        self.closing_follow();
    }

    /// The orders to quit that `is_over` names are taken back: what was not asked yet is not asked. A
    /// window that another order holds too stays as it is.
    fn quit_back(&mut self, is_over: impl FnMut(&Quitting) -> bool) {
        let mut is_over = is_over;
        let (over, stand): (Vec<_>, Vec<_>) = std::mem::take(&mut self.quitting).into_iter().partition(|q| is_over(q));
        self.quitting = stand;
        for mut order in over {
            let is_held = |w: &Window| self.quitting.iter().any(|q| q.holds(w));
            order.asked.windows.retain(|(w, _)| !is_held(w));
            order.asked.minimized.retain(|w| !is_held(w));
            self.ask_no_more(&order.asked);
            if let From::Copies { order: object, .. } = &order.from {
                quit_orders::tell(object, Word::Done);
            }
        }
    }

    /// The order is not taken, or not taken any more: its sender is told.
    fn quit_refused(&mut self) {
        let mut pieces = Vec::new();
        for order in self.quitting.iter().filter(|q| q.is_asking()) {
            match &order.from {
                From::Piece { i, by, .. } => pieces.push((*i, *by)),
                From::Copies { order: object, .. } => quit_orders::tell(object, Word::Refused),
            }
        }
        for (piece, by) in pieces {
            self.feed_event(piece, &serde_json::json!({"quit": "refused", "by": by}));
        }
    }

    /// Each order to quit: what may be asked now, which window has a question, and which one stays.
    fn quit_follow(&mut self) {
        let is_shut = self.lock.is_shut();
        // (A piece's feed, or Task Manager's object, has gone.)
        let is_lost: Vec<bool> = self.quitting.iter().map(|q| is_shut || match &q.from {
            From::Piece { i, generation, .. } => !self.feed_stands(*i, *generation),
            From::Copies { order: object, .. } => !object.is_alive(),
        }).collect();
        if is_lost.contains(&true) {
            let mut is_lost = is_lost.into_iter();
            self.quit_back(|_| is_lost.next() == Some(true));
        }
        if self.quitting.is_empty() {
            return;
        }
        let mut orders = std::mem::take(&mut self.quitting);
        let open: Vec<Window> = self.windows().filter(|w| w.alive()).cloned().collect();
        let now = crate::apps::now();
        for k in 0..orders.len() {
            // A window that two orders name is asked once, and its question brought forward once.
            let others = || orders.iter().enumerate().filter(move |(j, _)| *j != k).map(|(_, q)| q);
            // (One whose question is over is asked anew: the press of this order is a new one.)
            let has_dialog = |w: &&Window| open.iter().any(|d| parent_of(d).as_ref() == Some(*w));
            let sent: Vec<Window> = others().flat_map(|q| q.asked.windows.iter().filter(|(_, is_asked)| *is_asked).map(|(w, _)| w).chain(q.answering.iter().filter(has_dialog))).cloned().collect();
            let brought: Vec<Window> = others().flat_map(|q| &q.asked.shown).cloned().collect();
            // (What another order holds is that one's to take back.)
            let held: Vec<Window> = others().flat_map(|q| q.asked.windows.iter().map(|(w, _)| w).chain(&q.answering)).cloned().collect();
            let order = &mut orders[k];
            // (Before the windows that have gone are dropped: a press may be what closed one.)
            self.quit_pressed(order);
            for (w, is_asked) in &mut order.asked.windows {
                *is_asked |= sent.contains(w);
            }
            // (Only what is not there: two lists that take each other whole grow with each turn.)
            for d in brought {
                if !order.asked.shown.contains(&d) {
                    order.asked.shown.push(d);
                }
            }
            let came = self.ask_to_close(&mut order.asked, &open);
            // (The person may be answering inside one: it is not minimized under their hands later.)
            order.asked.minimized.retain(|w| !came.contains(w));
            let Asked { windows, shown, minimized, .. } = &mut order.asked;
            let answering = &mut order.answering;
            windows.retain(|(w, is_asked)| {
                let has_question = *is_asked && shown.iter().any(|d| parent_of(d).as_ref() == Some(w));
                if has_question {
                    answering.push(w.clone());
                    minimized.retain(|m| m != w);
                }
                !has_question
            });
            let given_up = self.quit_stays(order, &held, &open, now);
            self.quit_say(order, &open, &given_up);
            if !order.is_asking() {
                // (Nothing of it is brought forward any more, so another order may.)
                order.asked.shown.clear();
                order.stayed.retain(|w| !self.answering(w));
            }
        }
        orders.retain(|q| {
            let stands = q.is_asking() || !q.stayed.is_empty();
            if let (false, From::Copies { order: object, .. }) = (stands, &q.from) {
                quit_orders::tell(object, Word::Done);
            }
            stands
        });
        self.quitting = orders;
    }

    /// Tells the disk's notice of the first press of the person's since its order that is not on a
    /// dialog of the order's windows: an answer in such a dialog is the app's to act on.
    fn quit_pressed(&mut self, order: &mut Quitting) {
        let press = self.activation.presses.number();
        let From::Piece { i, by: by @ Asker::Disk, .. } = order.from else { return };
        if order.is_pressed || press == order.press || !order.is_asking() {
            return;
        }
        order.press = press;
        // (Looked at in the turn of the press, before its app can have read it: the dialog still stands.)
        let focused = self.seat.get_keyboard().and_then(|k| k.current_focus()).and_then(|s| self.window_of(&s));
        if focused.is_some_and(|w| parent_of(&w).is_some() && order.holds(&root_of(&w))) {
            return;
        }
        order.is_pressed = true;
        self.feed_event(i, &serde_json::json!({"quit": "pressed", "by": by}));
    }

    /// Gives up the windows of `order` that stand with no dialog for too long: those are returned.
    fn quit_stays(&mut self, order: &mut Quitting, held: &[Window], open: &[Window], now: Duration) -> Vec<Window> {
        order.answering.retain(|w| open.contains(w));
        let has_dialog = |w: &Window| parent_of(w).is_some() || open.iter().any(|d| parent_of(d).as_ref() == Some(w));
        let asked = order.asked.windows.iter().filter(|(_, is_asked)| *is_asked).map(|(w, _)| (w, NO_DIALOG));
        let quiet: Vec<(Window, Duration)> = asked.chain(order.answering.iter().map(|w| (w, KEPT))).filter(|(w, _)| !has_dialog(w)).map(|(w, limit)| (w.clone(), limit)).collect();
        order.quiet.retain(|(w, _)| quiet.iter().any(|(other, _)| other == w));
        let mut kept = Vec::new();
        for (w, limit) in quiet {
            match order.quiet.iter().find(|(other, _)| *other == w) {
                None => {
                    order.quiet.push((w, now));
                    // (The loop turns then, and this is looked at.)
                    if let Err(e) = self.handle.insert_source(Timer::from_duration(limit), |_, _, _| TimeoutAction::Drop) {
                        tracing::warn!("an order to quit cannot be timed: {e}");
                    }
                }
                Some(&(_, since)) if now.saturating_sub(since) >= limit => kept.push(w),
                Some(_) => {}
            }
        }
        order.asked.windows.retain(|(w, _)| !kept.contains(w));
        order.answering.retain(|w| !kept.contains(w));
        // (The person may be answering inside it: it is not minimized under their hands later.)
        order.asked.minimized.retain(|w| !kept.contains(w));
        // (One whose app is paused has not read its word to close: it is not to close later.)
        self.close_taken_back(&kept.iter().filter(|w| !held.contains(w)).map(|w| (w.clone(), true)).collect::<Vec<_>>());
        order.stayed.extend(kept.iter().cloned());
        kept
    }

    /// Says which apps or copies of `order` stay, each with whether it answers: those of `given_up`,
    /// one that does not answer, and each whose answer to that has changed since it was said.
    fn quit_say(&mut self, order: &mut Quitting, open: &[Window], given_up: &[Window]) {
        order.stayed.retain(|w| open.contains(w));
        // Of each: whether all of its windows answer, and whether one is given up now.
        let mut stays: BTreeMap<Named, (bool, bool)> = BTreeMap::new();
        let watched = order.asked.windows.iter().map(|(w, _)| w).chain(&order.answering).chain(&order.stayed);
        for w in watched.filter(|w| open.contains(w)) {
            let answers = self.answering(w);
            for name in order.names_of(w) {
                let of = stays.entry(name).or_insert((true, false));
                *of = (of.0 && answers, of.1 || given_up.contains(w));
            }
        }
        for (name, (answers, is_given_up)) in stays {
            let is_news = order.said.get(&name).map_or(!answers, |said| *said != answers);
            if !is_given_up && !is_news {
                continue;
            }
            order.said.insert(name.clone(), answers);
            match (&order.from, name) {
                (From::Piece { i, by, .. }, Named::App(id)) => {
                    let word = if is_given_up { "kept" } else { "answers" };
                    self.feed_event(*i, &serde_json::json!({"quit": word, "by": by, "id": id, "answers": answers}));
                }
                (From::Copies { order: object, .. }, Named::Copy(copy)) => quit_orders::tell(object, Word::Stays { copy, answers, is_given_up }),
                _ => {}
            }
        }
    }

    /// Those windows are to be asked from now on: each is asked whether it answers, and a minimized one
    /// comes back.
    fn ask_from_now(&mut self, of: Vec<Window>, giver: Vec<ClientId>) -> Asked {
        for w in &of {
            self.ping_window(w);
        }
        let minimized: Vec<Window> = of.iter().filter(|w| self.is_minimized(w) && parent_of(w).is_none()).cloned().collect();
        for w in minimized.iter().rev() {
            self.unminimize(w, true);
        }
        Asked {
            giver,
            of: of.iter().filter_map(client_id).collect(),
            had: self.switch_front(),
            press: self.activation.presses.number(),
            windows: of.into_iter().map(|w| (w, false)).collect(),
            minimized,
            ..Asked::default()
        }
    }

    /// The order is taken back before all have closed.
    fn ask_no_more(&mut self, asked: &Asked) {
        self.close_taken_back(&asked.windows);
        for w in asked.minimized.iter().filter(|w| w.alive()) {
            self.minimize_back(w);
        }
    }

    /// Asks what may be asked now, and brings forward a dialog that holds a window, or one that may be
    /// asking inside itself: those are returned. `open`: every window there is.
    fn ask_to_close(&mut self, asked: &mut Asked, open: &[Window]) -> Vec<Window> {
        asked.windows.retain(|(w, _)| open.contains(w));
        asked.shown.retain(|w| open.contains(w));
        let mut bring = Vec::new();
        for (w, is_asked) in &mut asked.windows {
            let dialog = if parent_of(w).is_some() { Some(w.clone()) } else { open.iter().find(|d| parent_of(d).as_ref() == Some(w)).cloned() };
            match dialog {
                Some(d) if !asked.shown.contains(&d) => {
                    asked.shown.push(d.clone());
                    bring.push(d);
                }
                Some(_) => {}
                None if !*is_asked => {
                    self.send_quit_close(w);
                    *is_asked = true;
                    asked.waiting.push((w.clone(), None));
                }
                None => {}
            }
        }
        let inside = self.asking_inside(asked, open);
        for d in bring.iter().chain(&inside) {
            // (Its desktop comes with the question of one that was minimized: nothing else leads to it.)
            if asked.minimized.contains(&root_of(d)) {
                self.switcher_bring(d);
            }
            self.focus_window(d);
        }
        inside
    }

    /// Those that were asked a moment ago, still stand with no dialog, and are to come forward now, each
    /// once: of an app the one used last, and the last used of all at the end.
    fn asking_inside(&mut self, asked: &mut Asked, open: &[Window]) -> Vec<Window> {
        // (Looked at in the turn of the press. What the compositor itself took went to no client.)
        let press = self.activation.presses.number();
        if press != asked.press {
            asked.press = press;
            match self.activation.presses.to() {
                Some(c) if !asked.of.contains(c) && !asked.giver.contains(c) => asked.is_left = true,
                _ => asked.is_touched = true,
            }
        }
        // (An app with a dialog up has been brought forward for it.)
        let with_dialog: HashSet<ClientId> = open.iter().filter(|d| parent_of(d).is_some()).filter_map(|d| client_id(&root_of(d))).collect();
        asked.waiting.retain(|(w, _)| asked.windows.iter().any(|(a, _)| a == w) && client_id(w).is_some_and(|c| !with_dialog.contains(&c)));
        let now = crate::apps::now();
        for (w, since) in &mut asked.waiting {
            if client_id(w).is_some_and(|c| self.client_paused(&c)) {
                *since = None;
            } else if since.is_none() {
                *since = Some(now);
                // (The loop turns then, and this is looked at.)
                if let Err(e) = self.handle.insert_source(Timer::from_duration(MOMENT), |_, _, _| TimeoutAction::Drop) {
                    tracing::warn!("a window that was asked to close cannot be timed: {e}");
                }
            }
        }
        let is_due = |since: &Option<Duration>| since.is_some_and(|since| now.saturating_sub(since) >= MOMENT);
        let early: HashSet<ClientId> = asked.waiting.iter().filter(|(_, since)| !is_due(since)).filter_map(|(w, _)| client_id(w)).collect();
        let (mut due, waiting): (Vec<_>, Vec<_>) = std::mem::take(&mut asked.waiting).into_iter().partition(|(w, _)| client_id(w).is_some_and(|c| !early.contains(&c)));
        asked.waiting = waiting;
        // (A press on the order's own, or one that the compositor took, may have taken the keyboard to another
        // window: the dock's, to another app.)
        let is_there = || {
            let front = self.switch_front();
            front == asked.had || front.and_then(|w| client_id(&w)).is_some_and(|c| asked.of.contains(&c))
        };
        if due.is_empty() || asked.is_left || asked.is_touched && !is_there() {
            return Vec::new();
        }
        due.sort_by_key(|(w, _)| std::cmp::Reverse(used(w)));
        let mut apps = HashSet::new();
        due.retain(|(w, _)| apps.insert(client_id(w)));
        due.into_iter().rev().map(|(w, _)| w).collect()
    }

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
        // An order to quit is taken back first: what it brought up or left waiting is put back, and the
        // end asks for itself. Its piece is told, as the end may be taken back and the order is not.
        self.quit_refused();
        self.quit_back(|_| true);
        let of: Vec<Window> = self.windows().filter(|w| w.alive() && !names_its_windows(w)).cloned().collect();
        let apps = of.iter().filter_map(client_id).collect();
        let asked = self.ask_from_now(of, self.shell[i].client.iter().cloned().collect());
        self.closing = Some(Closing { piece: i, generation, n, began, apps, asked, left: serde_json::Value::Null });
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
        self.ask_no_more(&closing.asked);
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
        self.quit_follow();
        let Some(mut closing) = self.closing.take() else { return };
        if (self.lock.is_shut() && !self.leave_stands()) || !self.feed_stands(closing.piece, closing.generation) {
            self.closing = Some(closing);
            return self.end_back();
        }
        let open: Vec<Window> = self.windows().filter(|w| w.alive()).cloned().collect();
        self.ask_to_close(&mut closing.asked, &open);
        let who = self.apps_who();
        let mut left: Vec<(Which, bool, bool)> = Vec::new();
        for (w, client) in open.iter().filter_map(|w| Some((w, client_id(w)?))).filter(|(_, c)| closing.apps.contains(c)) {
            let Some(which) = self.shown_as(w, &who) else { continue };
            let (answers, is_paused) = (!self.client_stuck(&client), self.client_paused(&client));
            match left.iter_mut().find(|(w, ..)| *w == which) {
                Some((_, a, p)) => (*a, *p) = (*a && answers, *p || is_paused),
                None => left.push((which, answers, is_paused)),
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
