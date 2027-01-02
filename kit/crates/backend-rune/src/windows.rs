//! The app's windows (docs/proposals/several-windows.md). Each `window` at the top of the tree is
//! drawn in one of its own: added, it opens, and removed, it closes. An app with no such node has the
//! one window, which draws all of the tree.
//!
//! The first is the app's own ([`OWN_WINDOW`]): made before the app has said anything, and drawn by
//! the state that applies the batches, which is there as long as the process. Its window comes and
//! goes like any other, and the next one opened takes its place. Every other window is made when the
//! tree asks for it, with a state of its own over the one tree (host.rs), and both are gone once it is
//! closed.
//!
//! A batch is applied by the app's own state; each window it changed then takes its share, and the
//! others draw no frame for it ([`after_batch`]).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use kit_core::props::WindowProps;
use kit_core::protocol::WindowControls;
use kit_core::tree::{Effect, Place};
use kit_core::{NOWHERE, NodeId, ROOT};
use rune::{AppHandle, Tx, WindowHandle};

use crate::drawers::{self, Drawer};
use crate::app_size::Given;
use crate::host::{Host, Left, OWN_WINDOW, Program, Share, Slot, unanswered};

/// The app's windows. Changed on the drawing thread, but for [`start`]; read on any. Never held while
/// the app is told something.
static TABLE: Mutex<Table> = Mutex::new(Table { windows: Vec::new(), last_slot: OWN_WINDOW, uses: 0, closed: Vec::new(), seconds: Vec::new(), first: None });

struct Table {
    /// The app's own first, open or not, then the others in the order they were opened.
    windows: Vec<Window>,
    /// The one given last: each window has one of its own, for the process's life.
    last_slot: Slot,
    /// How often a window was used: the last of them has the highest number.
    uses: u64,
    /// The nodes still in the tree whose window the person closed: they are given no other.
    closed: Vec<NodeId>,
    /// The nodes that are not drawn, as another before them has their `id`: said once.
    seconds: Vec<NodeId>,
    /// The first node of a window in the tree: what is at the top in none is drawn with it.
    first: Option<NodeId>,
}

struct Window {
    slot: Slot,
    handle: AppHandle<Host>,
    /// The node in it, from the batch that opens it until its close.
    node: Option<NodeId>,
    /// The root its state draws: that node; with none, what is at the top of a tree that has no window
    /// ([`ROOT`]), or nothing ([`NOWHERE`]).
    draws: NodeId,
    /// The app's name for it, as the last node in it said.
    id: Option<String>,
    is_open: bool,
    /// It was given a parent, whatever became of that: a dialog of another program's window, which no
    /// launch takes for the app's own.
    is_others_dialog: bool,
    /// Its close is held while the app answers it (closing.rs): that hold's number.
    held: Option<u64>,
    used: u64,
    /// The app has taken it away, and it stays on the screen for the one in its place. It is not open.
    leaving: Option<Leaving>,
}

fn table() -> MutexGuard<'static, Table> {
    TABLE.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Table {
    fn get(&mut self, slot: Slot) -> Option<&mut Window> {
        self.windows.iter_mut().find(|w| w.slot == slot)
    }

    /// The open window used last.
    fn last_used(&self) -> Option<&Window> {
        self.windows.iter().filter(|w| w.is_open).max_by_key(|w| w.used)
    }

    /// What each window draws from here on, and those that drew another root until now.
    fn redraw(&mut self, has_nodes: bool) -> Vec<Slot> {
        let loose = if has_nodes { None } else { Some(self.last_used().map_or(OWN_WINDOW, |w| w.slot)) };
        let mut changed = Vec::new();
        for w in &mut self.windows {
            let draws = w.node.or(w.leaving.map(|l| l.node)).unwrap_or(if loose == Some(w.slot) { ROOT } else { NOWHERE });
            if std::mem::replace(&mut w.draws, draws) != draws {
                changed.push(w.slot);
            }
        }
        changed
    }

    /// The window that draws each root.
    fn drawing(&self) -> HashMap<NodeId, Slot> {
        self.windows.iter().filter(|w| w.draws != NOWHERE).map(|w| (w.draws, w.slot)).collect()
    }
}

/// At the app's start, before its loop runs: its own window, open or not.
pub(crate) fn start(handle: AppHandle<Host>, is_open: bool) {
    table().windows =
        vec![Window { slot: OWN_WINDOW, handle, node: None, draws: ROOT, id: None, is_open, is_others_dialog: false, held: None, used: 0, leaving: None }];
}

/// Whether a window of the app is open. One counts from the batch that opens it on, however late its
/// first frame is.
pub(crate) fn is_any_open() -> bool {
    table().windows.iter().any(|w| w.is_open)
}

pub(crate) fn is_open(slot: Slot) -> bool {
    table().get(slot).is_some_and(|w| w.is_open)
}

/// Whether one is open beside `slot`.
pub(crate) fn is_another_open(slot: Slot) -> bool {
    table().windows.iter().any(|w| w.is_open && w.slot != slot)
}

/// The windows open now.
pub(crate) fn open() -> Vec<Slot> {
    table().windows.iter().filter(|w| w.is_open).map(|w| w.slot).collect()
}

/// Those of them that show something, or are about to; every one when none does. What the inspect
/// interface waits for.
pub(crate) fn on_screen() -> Vec<Slot> {
    let (empty, shown): (Vec<_>, Vec<_>) = open().into_iter().partition(|slot| crate::first_content::is_empty(*slot));
    if shown.is_empty() { empty } else { shown }
}

/// The window used last, while one is open.
pub(crate) fn used_last() -> Option<(Slot, AppHandle<Host>)> {
    table().last_used().map(|w| (w.slot, w.handle.clone()))
}

/// The one a launch brings forward: the window used last of those that are the app's own work. With
/// only dialogs of other programs' windows open, none.
pub(crate) fn for_a_launch() -> Option<(Slot, AppHandle<Host>)> {
    table().windows.iter().filter(|w| w.is_open && !w.is_others_dialog).max_by_key(|w| w.used).map(|w| (w.slot, w.handle.clone()))
}

/// Whether `slot` is the only open window that a launch may go to. Never a dialog of another program's.
pub(crate) fn is_alone_for_a_launch(slot: Slot) -> bool {
    let t = table();
    let mut all = t.windows.iter().filter(|w| w.is_open && !w.is_others_dialog);
    all.next().is_some_and(|w| w.slot == slot) && all.next().is_none()
}

/// The person used a window: it has the keyboard, or was made the active one.
pub(crate) fn note_used(slot: Slot) {
    let mut t = table();
    t.uses += 1;
    let uses = t.uses;
    if let Some(w) = t.get(slot) {
        w.used = uses;
    }
}

/// The window that draws `root`, when it is not the app's own.
pub(crate) fn drawing(root: NodeId) -> Option<AppHandle<Host>> {
    table().windows.iter().find(|w| w.draws == root && w.slot != OWN_WINDOW).map(|w| w.handle.clone())
}

pub(crate) fn of_slot(slot: Slot) -> Option<AppHandle<Host>> {
    table().get(slot).map(|w| w.handle.clone())
}

/// The windows that are not the app's own.
pub(crate) fn others() -> Vec<AppHandle<Host>> {
    table().windows.iter().filter(|w| w.slot != OWN_WINDOW).map(|w| w.handle.clone()).collect()
}

/// The node in a window, for the events that name it, also of one that stays for another: what comes
/// of that one is nobody's. None for a window that no node is in.
pub(crate) fn node_of(slot: Slot) -> Option<NodeId> {
    table().get(slot).and_then(|w| w.node.or(w.leaving.map(|l| l.node)))
}

/// Whether the app calls the window by this `id`.
pub(crate) fn is_called(slot: Slot, id: &str) -> bool {
    table().get(slot).is_some_and(|w| w.id.as_deref() == Some(id))
}

/// The open window whose node `node` is.
pub(crate) fn slot_with(node: NodeId) -> Option<Slot> {
    table().windows.iter().find(|w| w.is_open && w.node == Some(node)).map(|w| w.slot)
}

/// The windows open now, each with its `id`, for the inspect interface.
pub(crate) fn named() -> Vec<(Slot, Option<String>)> {
    table().windows.iter().filter(|w| w.is_open).map(|w| (w.slot, w.id.clone())).collect()
}

/// The renderer's name for a window: its own word for the app's own, and ours for the others.
pub(crate) fn key(slot: Slot) -> Option<String> {
    (slot != OWN_WINDOW).then(|| format!("window-{slot}"))
}

/// A window's close is held (closing.rs), under this number. False when it is already.
pub(crate) fn hold(slot: Slot, number: u64) -> bool {
    let mut t = table();
    let Some(w) = t.get(slot).filter(|w| w.is_open && w.held.is_none()) else { return false };
    w.held = Some(number);
    true
}

/// A window's held close is over: the hold of this number, or whichever it has. Whether it had it.
pub(crate) fn end_hold(slot: Slot, number: Option<u64>) -> bool {
    table().get(slot).is_some_and(|w| w.held.take_if(|held| number.is_none_or(|n| n == *held)).is_some())
}

/// The person closed a window: it draws no node from here on, and its node, which the app is still to
/// take away, is given no other. Its node.
pub(crate) fn closed_by_person(slot: Slot) -> Option<NodeId> {
    let mut t = table();
    let w = t.get(slot)?;
    w.is_open = false;
    crate::window_names::left(slot);
    w.held = None;
    let node = w.node.take();
    t.closed.extend(node);
    drop(t);
    crate::front::set(slot, false);
    node
}

/// Whether the close of a window only hides it: the app's own, whose state is the program's and would
/// end with it, in an app that ends with its last window.
pub(crate) fn is_kept(slot: Slot) -> bool {
    slot == OWN_WINDOW && !crate::closing::runs_without_window()
}

// ------------------------------------------------------------------ which window draws what

/// A window as [`place`] reads it.
struct Has<'a> {
    slot: Slot,
    node: Option<NodeId>,
    id: Option<&'a str>,
    is_open: bool,
    used: u64,
}

/// Where a node goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum To {
    /// A window that is open.
    Window(Slot),
    /// The app's own, opened again.
    Own,
    /// One more.
    New,
}

#[derive(Debug, Default, PartialEq)]
struct Placed {
    /// In the tree's order.
    to: Vec<(NodeId, To)>,
    /// The windows that close: their node is gone, and no other took it over.
    closes: Vec<Slot>,
    /// The nodes that another before them keeps from being drawn: it has their `id`.
    seconds: Vec<NodeId>,
}

/// The windows for the tree's `window` nodes, `asked`, in order, each with its `id`: the one that has
/// the node; one whose node went, of the same `id` (none counts as one); one that no node was in yet;
/// the app's own, opened again; one more. `goes_on`: the app runs without a window. In any other, the
/// one used last stays open and empty once the app has taken every node away itself: it ends when the
/// person closes that.
fn place(windows: &[Has], asked: &[(NodeId, Option<&str>)], goes_on: bool) -> Placed {
    let is_kept = |node: NodeId| windows.iter().find(|w| w.is_open && w.node == Some(node));
    let is_asked = |node: NodeId| asked.iter().any(|(n, _)| *n == node);
    let mut placed = Placed::default();
    let mut taken: Vec<Slot> = Vec::new();
    let mut to: HashMap<NodeId, To> = HashMap::new();
    let mut names: Vec<Option<&str>> = Vec::new();
    for (node, id) in asked {
        if let Some(w) = is_kept(*node) {
            taken.push(w.slot);
            to.insert(*node, To::Window(w.slot));
            names.push(*id);
        }
    }
    for (node, id) in asked.iter().filter(|(node, _)| is_kept(*node).is_none()) {
        if names.contains(id) {
            placed.seconds.push(*node);
            continue;
        }
        names.push(*id);
        let is_free = |w: &&Has| w.is_open && !taken.contains(&w.slot);
        let same = windows.iter().filter(is_free).find(|w| w.node.is_some_and(|n| !is_asked(n)) && w.id == *id);
        let empty = windows.iter().filter(is_free).find(|w| w.node.is_none());
        let own = windows.iter().find(|w| w.slot == OWN_WINDOW && !w.is_open && !taken.contains(&w.slot));
        let goes_to = match (same.or(empty), own) {
            (Some(w), _) => {
                taken.push(w.slot);
                To::Window(w.slot)
            }
            (None, Some(own)) => {
                taken.push(own.slot);
                To::Own
            }
            (None, None) => To::New,
        };
        to.insert(*node, goes_to);
    }
    placed.to = asked.iter().filter_map(|(node, _)| Some((*node, *to.get(node)?))).collect();
    let mut left: Vec<&Has> = windows.iter().filter(|w| w.is_open && w.node.is_some() && !taken.contains(&w.slot)).collect();
    if placed.to.is_empty() && !goes_on && !windows.iter().any(|w| w.is_open && w.node.is_none()) {
        let last = left.iter().enumerate().max_by_key(|(_, w)| w.used).map(|(i, _)| i);
        last.map(|i| left.remove(i));
    }
    placed.closes = left.into_iter().map(|w| w.slot).collect();
    placed
}

/// How long a window that the app has taken away stays for the first frame of the one in its place.
const STAYS_FOR: Duration = Duration::from_millis(500);

/// Why a window that the app has taken away is still there: another came in the same batch, and
/// something stays on the screen until that one is on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Leaving {
    /// Its node, which the tree keeps for it.
    node: NodeId,
    /// The window it stays for.
    until: Slot,
    /// Which of the stays it is, for its bound.
    number: u64,
}

/// What a batch has changed of the windows.
pub(crate) struct Moves {
    before: HashMap<NodeId, Slot>,
    after: HashMap<NodeId, Slot>,
    /// Those that draw another root from here on.
    changed: Vec<Slot>,
    opened: Vec<Slot>,
    /// Those whose held close it has answered.
    answered: Vec<Slot>,
    closes: Vec<Slot>,
    /// Roots that are to be drawn again though nothing in them changed.
    touched: Vec<NodeId>,
}

/// Which window stays for which: those that go in a batch and the ones that come, each in the tree's
/// order, two by two, and what is over for the last that comes. `is_shown`: it has something on the
/// screen, or nothing would be missed. And those that `stay` already, for one that goes itself: for the
/// one in its place now, or no more. What each window stays for, if for any.
fn stays(closes: &[Slot], opened: &[Slot], is_shown: impl Fn(Slot) -> bool, stay: &[(Slot, Slot)]) -> Vec<(Slot, Option<Slot>)> {
    let in_place_of = |slot: Slot| closes.iter().position(|s| *s == slot).map(|i| opened.get(i).or(opened.last()).copied());
    let new = closes.iter().map(|slot| (*slot, in_place_of(*slot).flatten().filter(|_| is_shown(*slot))));
    new.chain(stay.iter().filter_map(|(slot, until)| Some((*slot, in_place_of(*until)?)))).collect()
}

/// After a batch's operations have been applied to the tree, by the app's own state: which window draws
/// what from here on. The nodes of those that close at once are deleted.
pub(crate) fn place_all(program: &Rc<Program>) -> Moves {
    let asked: Vec<(NodeId, Option<String>)> = program.tree().windows().map(|(node, id)| (node, id.map(str::to_string))).collect();
    let dialogs: Vec<NodeId> = asked.iter().map(|(node, _)| *node).filter(|node| program.tree().window_props(*node).is_some_and(|p| p.parent.is_some())).collect();
    let (mut opened, mut answered, mut touched) = (Vec::new(), Vec::new(), Vec::new());
    let mut stay_for = Vec::new();
    let t = &mut *table();
    let before = t.drawing();
    t.closed.retain(|node| asked.iter().any(|(n, _)| n == node));
    let placed = {
        let windows: Vec<Has> =
            t.windows.iter().filter(|w| w.leaving.is_none()).map(|w| Has { slot: w.slot, node: w.node, id: w.id.as_deref(), is_open: w.is_open, used: w.used }).collect();
        let asked: Vec<_> = asked.iter().filter(|(node, _)| !t.closed.contains(node)).map(|(node, id)| (*node, id.as_deref())).collect();
        place(&windows, &asked, crate::closing::runs_without_window())
    };
    let id_of = |node: &NodeId| asked.iter().find(|(n, _)| n == node).and_then(|(_, id)| id.clone());
    for node in placed.seconds.iter().filter(|node| !t.seconds.contains(node)) {
        let which = id_of(node).map_or_else(|| "without an id".to_string(), |id| format!("with the id {id:?}"));
        eprintln!("kit: another <Window> {which} is open: this one is not shown");
    }
    t.seconds = placed.seconds;
    let mut went = Vec::new();
    let mut others_dialogs = Vec::new();
    for w in &mut t.windows {
        if placed.closes.contains(&w.slot) {
            w.is_open = false;
            answered.extend(w.held.take().map(|_| w.slot));
            went.extend(w.node.map(|node| (w.slot, node)));
            others_dialogs.extend(w.is_others_dialog.then_some(w.slot));
        }
        // One left open with nothing in it takes the next node, whatever its `id`.
        if w.node.is_some_and(|node| !placed.to.iter().any(|(n, _)| *n == node)) {
            (w.node, w.id, w.is_others_dialog) = (None, None, false);
            crate::window_names::left(w.slot);
        }
    }
    for (node, to) in &placed.to {
        let slot = match to {
            To::Window(slot) => *slot,
            To::Own => OWN_WINDOW,
            To::New => {
                t.last_slot += 1;
                let handle = make(program, t.last_slot);
                t.windows.push(Window {
                    slot: t.last_slot,
                    handle,
                    node: None,
                    draws: NOWHERE,
                    id: None,
                    is_open: false,
                    is_others_dialog: false,
                    held: None,
                    used: 0,
                    leaving: None,
                });
                t.last_slot
            }
        };
        t.uses += 1;
        let uses = t.uses;
        let w = t.get(slot).expect("in the table");
        if w.node != Some(*node) {
            // What its close was held for: the app has put something else in it.
            answered.extend(w.held.take().map(|_| slot));
        }
        if !std::mem::replace(&mut w.is_open, true) {
            // The one opened last is in front.
            w.used = uses;
            opened.push(slot);
        }
        (w.node, w.id, w.is_others_dialog) = (Some(*node), id_of(node), dialogs.contains(node));
    }
    let staying: Vec<(Slot, Slot)> = t.windows.iter().filter_map(|w| Some((w.slot, w.leaving?.until))).collect();
    // A dialog of another program's window is in no one's place, and no one in its.
    let is_others_dialog = |slot: Slot| t.windows.iter().any(|w| w.slot == slot && w.is_others_dialog);
    let in_place: Vec<Slot> = opened.iter().copied().filter(|slot| !is_others_dialog(*slot)).collect();
    let is_shown = |slot: Slot| !others_dialogs.contains(&slot) && crate::first_content::is_released(slot);
    let mut closes = Vec::new();
    for (slot, until) in stays(&placed.closes, &in_place, is_shown, &staying) {
        let node = went.iter().find(|(s, _)| *s == slot).map(|(_, node)| *node);
        let w = t.get(slot).expect("in the table");
        w.leaving = match (until, w.leaving, node) {
            (Some(until), Some(was), _) => Some(Leaving { until, ..was }),
            (Some(until), None, Some(node)) => {
                let number = NEXT_STAY.fetch_add(1, Ordering::Relaxed) + 1;
                stay_for.push((slot, number));
                Some(Leaving { node, until, number })
            }
            _ => {
                closes.push(slot);
                None
            }
        };
    }
    let changed = t.redraw(!asked.is_empty());
    let first = asked.first().map(|(node, _)| *node);
    let was_first = std::mem::replace(&mut t.first, first);
    if was_first != first && first.is_some_and(|node| program.tree().drawn_in(node).nth(1).is_some()) {
        touched.extend(was_first.into_iter().chain(first));
    }
    // The tree keeps those of the windows that stay, and no other.
    let kept: Vec<NodeId> = t.windows.iter().filter_map(|w| Some(w.leaving?.node)).collect();
    let gone: Vec<NodeId> = program.tree().left().iter().filter(|node| !kept.contains(node)).copied().collect();
    gone.into_iter().for_each(|node| program.let_go(node));
    for (slot, number) in stay_for {
        crate::trace_window("stays", &format!(r#""window":{slot}"#));
        end_in_time(slot, number);
    }
    Moves { before, after: t.drawing(), changed, opened, answered, closes, touched }
}

static NEXT_STAY: AtomicU64 = AtomicU64::new(0);

/// A window that stays goes when its time is over, whatever has become of the one it stays for.
fn end_in_time(slot: Slot, number: u64) {
    let _ = std::thread::Builder::new().name("kit-window-stays".into()).spawn(move || {
        std::thread::sleep(STAYS_FOR);
        let Some(h) = crate::HANDLE.get() else { return };
        h.app.update_if(move |h: &mut Host, tx: &mut Tx| {
            leave(h, tx, "bound", |w, stays| w == slot && stays.number == number);
            false
        });
    });
}

/// The first frame of the window `slot` with its content is on the screen: those that stayed for it go.
pub(crate) fn is_on_screen(h: &mut Host, tx: &mut Tx) {
    let slot = h.slot;
    leave(h, tx, "shown", |_, stays| stays.until == slot);
}

/// The person closes a window that the app has taken away already and that stays for another.
pub(crate) fn leaves_now(h: &mut Host, tx: &mut Tx) -> bool {
    let slot = h.slot;
    leave(h, tx, "closed", |w, _| w == slot)
}

/// The windows of those that stay for which `goes` is true close, by any state `h` of the program.
/// Whether there was one.
fn leave(h: &mut Host, tx: &mut Tx, why: &str, goes: impl Fn(Slot, Leaving) -> bool) -> bool {
    let gone: Vec<(Slot, NodeId)> = {
        let t = &mut *table();
        let gone: Vec<_> = t.windows.iter_mut().filter_map(|w| Some((w.slot, w.leaving.take_if(|stays| goes(w.slot, *stays))?.node))).collect();
        if !gone.is_empty() {
            let has_nodes = h.program.tree().windows().next().is_some();
            t.redraw(has_nodes);
        }
        gone
    };
    if gone.is_empty() {
        return false;
    }
    let program = h.program.clone();
    for (slot, node) in &gone {
        crate::trace_window("leaves", &format!(r#""window":{slot},"why":"{why}""#));
        program.let_go(*node);
    }
    let (programs, effects) = program.take_effects();
    for effect in programs {
        h.effect(effect, tx);
    }
    for (slot, node) in &gone {
        let of_it = effects.iter().filter(|(place, _)| *place == Place::Root(*node)).map(|(_, effect)| effect.clone()).collect();
        let share = Share { root: Some(NOWHERE), effects: of_it, closes: of_slot(*slot).map(Drawer::Window), ..Share::default() };
        program.shares.borrow_mut().entry(*slot).or_default().add(share);
        if let Some(w) = of_slot(*slot) {
            drawers::take_share(&Drawer::Window(w));
        }
    }
    true
}

/// After a batch has been applied to the tree, by the app's own state `h`: opens the windows of the
/// nodes that came, closes those of the nodes that went, and leaves each its share of what the batch
/// asks. The app's own window's is for `h` to take next.
pub(crate) fn after_batch(h: &mut Host, mut batch: Left, moves: Moves) {
    let program = h.program.clone();
    let Moves { before, after, changed, opened, answered, closes, touched } = moves;
    for slot in answered {
        crate::trace_window("close-answered", &format!(r#""open":{}"#, is_open(slot)));
    }
    for slot in opened {
        opens(h, slot);
    }

    let effects = std::mem::take(&mut batch.effects);
    // One that stays is drawn as it is.
    let stays: Vec<NodeId> = program.tree().left().to_vec();
    let touched = std::mem::take(&mut batch.touched).into_iter().filter(|root| !stays.contains(root)).chain(touched).collect();
    let (mut shares, undrawn) = share_out(effects, touched, changed, &before, &after);
    for slot in &closes {
        shares.entry(*slot).or_default().closes = of_slot(*slot).map(Drawer::Window);
    }
    // The app's own takes a share of every batch: an interface built before a window's element said
    // what the app says of it sends that beside the tree (`heed`).
    shares.entry(OWN_WINDOW).or_default();
    let open = open();
    let is_shown_by_one = shares.iter().any(|(slot, share)| share.is_changed && open.contains(slot));
    if !is_shown_by_one {
        // One that changed nothing in a window is presented too, with the next frame of the one used
        // last; with none open, of the next one that opens, which is the app's own.
        shares.entry(used_last().map_or(OWN_WINDOW, |(slot, _)| slot)).or_default().presenting.extend(batch.presenting.clone());
    }
    let slots: Vec<Slot> = shares.keys().copied().collect();
    let mut kept = program.shares.borrow_mut();
    for (slot, mut share) in shares {
        share.is_animated = batch.is_animated;
        share.landing.push(batch.landing.clone());
        share.gone.push(batch.gone.clone());
        if is_shown_by_one && share.is_changed && open.contains(&slot) {
            share.presenting.extend(batch.presenting.clone());
        }
        kept.entry(slot).or_default().add(share);
    }
    drop(kept);
    for w in slots.into_iter().filter(|slot| *slot != OWN_WINDOW).filter_map(of_slot) {
        drawers::take_share(&Drawer::Window(w));
    }
    unanswered(undrawn);
    if !closes.is_empty() && !is_any_open() {
        crate::busy::window_gone();
    }
}

/// What the app says of the window that `h` draws, heard after its share of a batch: its name, what
/// the person may do with it, its sizes, and with its content whether it is shown. Whether it is to be
/// drawn again for that.
pub(crate) fn heed(h: &mut Host, tx: &mut Tx) -> bool {
    let slot = h.slot;
    let (has_content, said) = {
        let tree = h.tree();
        (tree.has_content(h.root), tree.window_props(h.root).cloned().unwrap_or_default())
    };
    let has_node = ![ROOT, NOWHERE].contains(&h.root);
    // Its mark goes with its next frame (capture.rs), for which one is drawn.
    if crate::capture::said(slot, said.hidden_from_captures) {
        tx.after_presented(|_h: &mut Host, _o, _tx: &mut Tx| {});
    }
    let said = match h.program.said.borrow().clone().filter(|_| slot == OWN_WINDOW) {
        Some(beside) => WindowProps { id: said.id, title: said.title, ..beside },
        None => said,
    };
    crate::window::call(h, said.title, tx);
    crate::window::belong_as_it_says(h);
    // Its first commit waits for which window it is (window_names.rs).
    crate::window_names::says(slot, has_node || has_content, said.id.as_deref(), said.restorable && said.parent.is_none());
    // Its first content, and the frame that shows it (KIT_TRACE_LAUNCH).
    crate::launches::first_content(slot, has_content, tx);
    // The node in it is told how its window stands (signals.rs).
    if has_content {
        crate::signals::has_content(h, tx);
    }
    crate::signals::focus(h);
    let may = WindowControls { closable: said.closable, minimizable: said.minimizable };
    if crate::window::set_controls(slot, may) {
        crate::shape::controls_said(may, tx);
    }
    let size = |size: &(f32, f32)| size.0 > 0.0 && size.1 > 0.0;
    let app_size = said.size.filter(size).map(|(width, height)| Given::Size(width, height)).or(said.size_content.filter(|width| *width > 0.0).map(Given::Content));
    crate::app_size::told(slot, said.tells_late_size);
    let defers_minimum = (cfg!(target_os = "macos") || said.should_animate_resize) && crate::app_size::is_about_to_give(slot, app_size);
    let mut is_drawn_again = crate::min_size::give(slot, said.min_size.filter(size), h.env.get().map(|e| (e.width, e.height)), defers_minimum, tx);
    // After the minimum, which may have changed with it.
    is_drawn_again |= crate::app_size::give(slot, app_size, said.should_animate_resize, tx);
    // Its first present waits for content (first_content.rs, T590).
    let says = crate::first_content::Says {
        loading: said.loading,
        first_size: said.first_size.filter(size),
        app_size,
        content_size: said.content_size.filter(|c| size(&(c.width, c.height))),
        tells_late: said.tells_late_size,
    };
    if crate::first_content::applied(slot, has_content, says) && h.follows_a_size() {
        crate::first_content::lay_out_held(slot);
    }
    is_drawn_again
}

/// What a batch leaves each window to do, from the roots its effects are about and those it `touched`:
/// `before` and `after` say which window drew each root, `changed` those that draw another from here
/// on. And the effects of roots that no window draws.
fn share_out(
    effects: Vec<(Place, Effect)>,
    touched: Vec<NodeId>,
    changed: Vec<Slot>,
    before: &HashMap<NodeId, Slot>,
    after: &HashMap<NodeId, Slot>,
) -> (HashMap<Slot, Share>, Vec<Effect>) {
    let mut shares: HashMap<Slot, Share> = HashMap::new();
    for slot in changed {
        let share = shares.entry(slot).or_default();
        share.root = after.iter().find(|(_, s)| **s == slot).map(|(root, _)| *root).or(Some(NOWHERE));
        share.is_changed = true;
    }
    // Everything at the top is one window's when the tree has no node for one ([`ROOT`]). What was in
    // a node that went is still its window's: an editor to forget, say.
    let drawing = |root: &NodeId| after.get(root).or_else(|| after.get(&ROOT)).or_else(|| before.get(root)).copied();
    for slot in touched.iter().filter_map(drawing) {
        shares.entry(slot).or_default().is_changed = true;
    }
    let mut undrawn = Vec::new();
    for (place, effect) in effects {
        match place {
            Place::Root(root) => match drawing(&root) {
                Some(slot) => shares.entry(slot).or_default().effects.push(effect),
                None => undrawn.push(effect),
            },
            Place::EveryRoot => after.values().for_each(|slot| shares.entry(*slot).or_default().effects.push(effect.clone())),
            Place::Program => {}
        }
    }
    (shares, undrawn)
}

/// The app opens or closes the window that no node is in (`Request::Window`), after the batches sent
/// before it. One with a node opens and closes with that. Whether it is to be drawn again.
pub(crate) fn ask_open(h: &mut Host, is_open: bool, tx: &mut Tx) -> bool {
    if h.tree().windows().next().is_some() {
        return false;
    }
    // The answer to a held close: the window goes on, with what the app has put in it, or goes.
    if end_hold(OWN_WINDOW, None) {
        crate::trace_window("close-answered", &format!(r#""open":{is_open}"#));
    }
    let is_changed = {
        let t = &mut *table();
        t.uses += 1;
        let uses = t.uses;
        t.get(OWN_WINDOW).is_some_and(|w| {
            w.used = uses;
            std::mem::replace(&mut w.is_open, is_open) != is_open
        })
    };
    if !is_changed {
        return false;
    }
    if is_open {
        opens(h, OWN_WINDOW);
        return heed(h, tx);
    }
    crate::window_names::left(OWN_WINDOW);
    close(OWN_WINDOW);
    if !is_any_open() {
        crate::busy::window_gone();
    }
    false
}

/// The app's Close Window command (`Request::CloseWindow`): the window with the node `root`, or
/// without one that the person used last, closes as if they had asked for it.
pub(crate) fn ask_close(root: Option<NodeId>) {
    let slot = match root {
        Some(root) => slot_with(root),
        None => used_last().map(|(slot, _)| slot),
    };
    if let Some(slot) = slot {
        press_close(slot, false);
    }
}

/// The person's Quit in an app that runs without a window (`Request::Quit`): each of its windows
/// closes as if they had asked for that one, but is told that it is a quit's, and the process stays. One that may not close stays, one
/// with work under way asks the app as at any close, and a dialog of another program's window is not
/// answered for them.
pub(crate) fn ask_close_all() {
    let own: Vec<Slot> = table().windows.iter().filter(|w| w.is_open && !w.is_others_dialog).map(|w| w.slot).collect();
    own.into_iter().for_each(|slot| press_close(slot, true));
}

fn press_close(slot: Slot, is_quit: bool) {
    let Some(handle) = of_slot(slot) else { return };
    handle.update_if(move |h: &mut Host, tx: &mut Tx| {
        if is_open(slot) && matches!(crate::closing::close_asked(h, tx, is_quit), rune::CloseResponse::Close) {
            close(slot);
        }
        false
    });
}

/// An app's thread connects: what the one before said of its window beside the tree is not this one's.
pub(crate) fn connected(h: &mut Host, tx: &mut Tx) -> bool {
    let said = h.program.said.take();
    said.is_some() && heed(h, tx)
}

/// A further window, with a state of its own that draws nothing until it takes its share.
fn make(program: &Rc<Program>, slot: Slot) -> AppHandle<Host> {
    let app = crate::app_for(slot).with_state(Host::of_window(program, slot)).on_close(|h: &mut Host, _tx| gone(h)).on_open_failed(failed);
    let handle = app.handle();
    // The look the app asked for, which the others were given when it was.
    if let Some(dark) = program.dark_override.get() {
        handle.update_if(move |_h: &mut Host, tx: &mut Tx| {
            tx.set_color_scheme(crate::scheme(Some(dark)));
            true
        });
    }
    rune::open_window(rune::WindowSpec::from_app(key(slot).expect("not the app's own"), app));
    handle
}

/// A window opens, held until it has content (first_content.rs), with the token of the launch it
/// answers. The renderer does both after this turn.
pub(crate) fn opens(h: &mut Host, slot: Slot) {
    crate::first_content::window_made(slot);
    crate::launches::forget_first_content(slot);
    let Some(handle) = of_slot(slot) else { return };
    crate::launches::opens(slot);
    if slot == OWN_WINDOW {
        crate::activation::opened(h);
        crate::window::opened(h);
        crate::launches::show(&handle);
    } else {
        crate::launches::made(&handle);
    }
    crate::launches::opened(slot);
}

/// The window closes: the person asked for it, or the app took its node away.
pub(crate) fn close(slot: Slot) {
    let Some(handle) = of_slot(slot) else { return };
    crate::front::set(slot, false);
    crate::clipboard::window_closed(slot);
    if is_kept(slot) {
        // The renderer calls no hook of a close for it.
        #[cfg(feature = "overlay-surfaces")]
        crate::popups::parent_closed(slot);
        handle.hide();
    } else {
        handle.close();
    }
}

/// A further window has closed, and its state goes: nothing is kept of it.
fn gone(h: &mut Host) {
    let slot = h.slot;
    table().windows.retain(|w| w.slot != slot);
    crate::front::set(slot, false);
    crate::activation::forget(slot);
    // (One that went without our closing it, too.)
    crate::clipboard::window_closed(slot);
    crate::launches::forget_asked_forward(slot);
    // What a batch left it since it last took its share.
    let share = h.program.shares.borrow_mut().remove(&slot);
    unanswered(share.map(|s| s.effects).unwrap_or_default());
    h.forget_inputs();
    #[cfg(feature = "overlay-surfaces")]
    crate::popups::forget(slot);
    crate::shape::forget(slot);
    crate::material::forget(slot);
    crate::capture::forget(slot);
    #[cfg(target_os = "linux")]
    crate::menu_address::forget(slot);
    crate::window::forget(slot);
    crate::window_names::forget(slot);
    crate::content_size::forget(slot);
    crate::resized::forget(slot);
    crate::first_content::forget(slot);
    crate::launches::forget_first_content(slot);
    crate::min_size::forget(slot);
    crate::app_size::forget(slot);
}

/// A further window could not be made: the app is told that it closed, and the others stay. With none
/// left, an app that ends with its last window ends.
fn failed(h: &mut Host, why: &str, _tx: &mut Tx) {
    eprintln!("kit: a window could not be opened: {why}");
    never_opened(h);
}

/// Its state goes as a closed one's does: it never runs what is asked of it, so a batch left for it would
/// never count as applied, and the keys typed after that batch would wait for good.
fn never_opened(h: &mut Host) {
    crate::closing::could_not_open(h.slot);
    gone(h);
}

// ------------------------------------------------------------------ what a module keeps of each

/// What a module keeps of each window, or of each shell surface (material.rs), on the drawing thread. A
/// list: it is read for elements as they are built, and an app has a few.
pub(crate) struct PerWindow<T>(RefCell<Vec<(Slot, Rc<T>)>>);

impl<T: Default> PerWindow<T> {
    pub(crate) const fn new() -> Self {
        PerWindow(RefCell::new(Vec::new()))
    }

    pub(crate) fn of(&self, slot: Slot) -> Rc<T> {
        let mut all = self.0.borrow_mut();
        if let Some((_, kept)) = all.iter().find(|(s, _)| *s == slot) {
            return kept.clone();
        }
        let new = Rc::new(T::default());
        all.push((slot, new.clone()));
        new
    }

    /// Those kept now.
    #[cfg(target_os = "linux")]
    pub(crate) fn all(&self) -> Vec<(Slot, Rc<T>)> {
        self.0.borrow().clone()
    }

    pub(crate) fn forget(&self, slot: Slot) {
        let mut all = self.0.borrow_mut();
        let gone = all.iter().position(|(s, _)| *s == slot).map(|i| all.remove(i));
        drop(all);
        drop(gone);
    }
}

thread_local! {
    /// The renderer's own window for each of ours, from its making to its release.
    static MADE: RefCell<Vec<(Slot, WindowHandle)>> = const { RefCell::new(Vec::new()) };
}

/// The renderer's own window, once it is made.
pub(crate) fn made_window(slot: Slot) -> Option<WindowHandle> {
    MADE.with(|m| m.borrow().iter().find(|(s, _)| *s == slot).map(|(_, w)| w.clone()))
}

/// Every window goes from the screen, for a process that is ending and has something left to
/// finish (closing.rs): nobody sees the wait.
pub(crate) fn hide_all() {
    let made = MADE.with(|m| m.borrow().clone());
    for (_, handle) in made {
        handle.hide();
    }
}

/// A window was made, before its first frame (the renderer's hook, on the drawing thread).
pub(crate) fn made(slot: Slot, window: &WindowHandle) {
    MADE.with(|m| m.borrow_mut().push((slot, window.clone())));
    crate::window_names::made(slot);
    crate::shape::window_opened(slot);
    crate::resized::window_opened(slot);
}

/// A window is about to be destroyed (the renderer's hook, on the drawing thread, its display
/// server's objects still live): our own objects for it go first, the shape's and the material's, and
/// none are made until it is opened again ([`made`]).
///
/// Nothing later can tell that they are stale. The window's objects are of the renderer's own client
/// library, so ours cannot see that they are gone (its `is_alive` always says yes), and the next
/// window's are often made at the same address. One kept past its window was used for the next, and the
/// compositor ended the app ("the toplevel is gone"); or it wrote to a surface already freed (T668,
/// T766).
pub(crate) fn released(slot: Slot) {
    MADE.with(|m| m.borrow_mut().retain(|(s, _)| *s != slot));
    crate::window_names::released(slot);
    crate::shape::window_released(slot);
    crate::material::released(slot);
    crate::capture::released(slot);
    #[cfg(target_os = "linux")]
    crate::menu_address::forget(slot);
    #[cfg(target_os = "linux")]
    crate::bus::chooser::window_gone(slot);
    #[cfg(all(feature = "overlay-surfaces", target_os = "linux"))]
    crate::popup_exit::window_released();
}

/// How it went with the parent a window was given: none before the display server has said, or
/// without one.
pub(crate) fn transient_outcome(slot: Slot) -> Option<rune::TransientOutcome> {
    MADE.with(|m| m.borrow().iter().find(|(s, _)| *s == slot).and_then(|(_, w)| w.transient_outcome()))
}

/// The renderer's own window, while it is there: not once it is released, though the renderer may hold
/// it for a moment more (its painter's thread does).
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn native(slot: Slot) -> Option<std::sync::Arc<rune_window::window::Window>> {
    MADE.with(|m| m.borrow().iter().find(|(s, _)| *s == slot).and_then(|(_, w)| w.native_window()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BROWSER: Option<&str> = Some("browser");
    const TRANSFER: Option<&str> = Some("transfer");

    fn open<'a>(slot: Slot, node: Option<NodeId>, id: Option<&'a str>) -> Has<'a> {
        Has { slot, node, id, is_open: true, used: slot as u64 }
    }

    fn closed(slot: Slot) -> Has<'static> {
        Has { slot, node: None, id: None, is_open: false, used: 0 }
    }

    fn placed(to: &[(NodeId, To)], closes: &[Slot]) -> Placed {
        Placed { to: to.to_vec(), closes: closes.to_vec(), seconds: Vec::new() }
    }

    #[test]
    fn the_window_made_at_the_start_is_the_first_nodes_and_each_other_gets_its_own() {
        assert_eq!(place(&[open(0, None, None)], &[(5, None)], false), placed(&[(5, To::Window(0))], &[]));
        assert_eq!(place(&[open(0, Some(5), BROWSER)], &[(5, BROWSER), (9, TRANSFER)], false), placed(&[(5, To::Window(0)), (9, To::New)], &[]));
        // Both in the first commit, whatever their order.
        assert_eq!(place(&[open(0, None, None)], &[(5, BROWSER), (9, TRANSFER)], false), placed(&[(5, To::Window(0)), (9, To::New)], &[]));
        // With no window open, the app's own is opened first.
        assert_eq!(place(&[closed(0)], &[(5, BROWSER), (9, TRANSFER)], true), placed(&[(5, To::Own), (9, To::New)], &[]));
    }

    #[test]
    fn a_window_closes_with_its_node_and_the_others_stay() {
        let two = [open(0, Some(5), BROWSER), open(1, Some(9), TRANSFER)];
        assert_eq!(place(&two, &[(5, BROWSER)], false), placed(&[(5, To::Window(0))], &[1]));
        // The app's own first: what is opened next takes its place.
        assert_eq!(place(&two, &[(9, TRANSFER)], false), placed(&[(9, To::Window(1))], &[0]));
        let left = [closed(0), open(1, Some(9), TRANSFER)];
        assert_eq!(place(&left, &[(9, TRANSFER), (12, BROWSER)], false), placed(&[(9, To::Window(1)), (12, To::Own)], &[]));
        let three = [open(0, Some(12), BROWSER), open(1, Some(9), TRANSFER)];
        assert_eq!(place(&three, &[(9, TRANSFER), (12, BROWSER), (15, Some("third"))], false).to[2], (15, To::New));
    }

    #[test]
    fn the_same_id_is_the_same_window() {
        // No `id` counts as one: an app with one window that puts another `<Window>` in its place.
        assert_eq!(place(&[open(0, Some(5), None)], &[(9, None)], true), placed(&[(9, To::Window(0))], &[]));
        let two = [open(0, Some(5), BROWSER), open(1, Some(9), TRANSFER)];
        assert_eq!(place(&two, &[(5, BROWSER), (12, TRANSFER)], false), placed(&[(5, To::Window(0)), (12, To::Window(1))], &[]));
        // Another `id` is another window.
        assert_eq!(place(&two, &[(5, BROWSER), (12, Some("third"))], false), placed(&[(5, To::Window(0)), (12, To::New)], &[1]));
        // Not while the first is there: the second is not drawn, wherever it is in the tree.
        let one = [open(0, Some(5), BROWSER)];
        assert_eq!(place(&one, &[(9, BROWSER), (5, BROWSER)], false), Placed { to: vec![(5, To::Window(0))], closes: vec![], seconds: vec![9] });
        assert_eq!(place(&[open(0, None, None)], &[(5, None), (9, None)], false), Placed { to: vec![(5, To::Window(0))], closes: vec![], seconds: vec![9] });
    }

    #[test]
    fn a_window_stays_for_the_one_in_its_place() {
        let all = |_| true;
        assert_eq!(stays(&[0], &[1], all, &[]), vec![(0, Some(1))]);
        // With none in its place, or with nothing of it on the screen, it goes at once.
        assert_eq!(stays(&[0], &[], all, &[]), vec![(0, None)]);
        assert_eq!(stays(&[0], &[1], |_| false, &[]), vec![(0, None)]);
        // Two for two, and what is over for the last.
        assert_eq!(stays(&[0, 1, 2], &[3, 4], all, &[]), vec![(0, Some(3)), (1, Some(4)), (2, Some(4))]);
        // The one it stays for is replaced before its first frame: it stays for that one's, or no longer.
        let is_old = |slot| slot == 0;
        assert_eq!(stays(&[1], &[2], is_old, &[(0, 1)]), vec![(1, None), (0, Some(2))]);
        assert_eq!(stays(&[1], &[], is_old, &[(0, 1)]), vec![(1, None), (0, None)]);
        // What becomes of the others is nothing to it.
        assert_eq!(stays(&[5], &[6], all, &[(0, 1)]), vec![(5, Some(6))]);
    }

    /// A batch that is submitted and left for the window `slot`, as `after_batch` leaves it, or for none: its
    /// number, and a state of that window's, the only one that could take it.
    fn left_for(slot: Option<Slot>) -> (u64, Host) {
        let program = Rc::new(Program::default());
        let number = crate::busy::batch_submitted();
        let landing = Rc::new(crate::host::Landing { input: None, batch: number });
        if let Some(slot) = slot {
            program.shares.borrow_mut().entry(slot).or_default().landing.push(landing);
        }
        (number, Host::of_window(&program, slot.unwrap_or(1)))
    }

    fn batches_alone() -> MutexGuard<'static, ()> {
        crate::busy::TEST_BATCHES.lock().unwrap_or_else(PoisonError::into_inner)
    }

    // A batch whose number stayed would hold every later key of the app.
    #[test]
    fn a_batch_that_touches_no_window_is_applied() {
        let _alone = batches_alone();
        let (number, _h) = left_for(None);
        assert_eq!(crate::busy::not_applied(number), 0);
    }

    #[test]
    fn a_window_that_closes_before_it_took_a_batch_holds_nothing() {
        let _alone = batches_alone();
        let (number, mut h) = left_for(Some(7));
        assert_eq!(crate::busy::not_applied(number), 1);
        gone(&mut h);
        assert_eq!(crate::busy::not_applied(number), 0);
    }

    #[test]
    fn a_window_that_never_opened_holds_nothing() {
        let _alone = batches_alone();
        let (number, mut h) = left_for(Some(8));
        assert_eq!(crate::busy::not_applied(number), 1);
        never_opened(&mut h);
        assert_eq!(crate::busy::not_applied(number), 0);
    }

    #[test]
    fn a_batch_is_each_windows_own() {
        let drawn = |by: &[(NodeId, Slot)]| by.iter().copied().collect::<HashMap<_, _>>();
        let share = |effects: Vec<(Place, Effect)>, touched: &[NodeId], changed: &[Slot], before: &[(NodeId, Slot)], after: &[(NodeId, Slot)]| {
            let (shares, undrawn) = share_out(effects, touched.to_vec(), changed.to_vec(), &drawn(before), &drawn(after));
            let mut shares: Vec<_> = shares.into_iter().map(|(slot, s)| (slot, s.root, s.is_changed, s.effects)).collect();
            shares.sort_by_key(|s| s.0);
            (shares, undrawn)
        };
        let two = [(5, 0), (9, 1)];
        // What changed in one asks nothing of the other.
        assert_eq!(share(vec![(Place::Root(9), Effect::InputCreated(10))], &[9], &[], &two, &two), (vec![(1, None, true, vec![Effect::InputCreated(10)])], vec![]));
        // With no node for a window, all that is at the top is the one's, whatever it is.
        assert_eq!(share(vec![(Place::Root(2), Effect::Blur)], &[ROOT, 2], &[], &[(ROOT, 0)], &[(ROOT, 0)]).0, vec![(0, None, true, vec![Effect::Blur])]);
        // One closes, its node gone: what went with it is its own to forget.
        let (shares, _) = share(vec![(Place::Root(9), Effect::InputRemoved(10))], &[9], &[1], &two, &[(5, 0)]);
        assert_eq!(shares, vec![(1, Some(NOWHERE), true, vec![Effect::InputRemoved(10)])]);
        // Another node takes its place in the window.
        let (shares, _) = share(vec![(Place::Root(5), Effect::InputRemoved(6)), (Place::Root(12), Effect::InputCreated(13))], &[5, 12], &[0], &two, &[(12, 0), (9, 1)]);
        assert_eq!(shares, vec![(0, Some(12), true, vec![Effect::InputRemoved(6), Effect::InputCreated(13)])]);
        // Asked of a second one of the same `id`, which is not drawn.
        assert_eq!(share(vec![(Place::Root(20), Effect::FocusFirst(21, 1))], &[20], &[], &two, &two), (vec![], vec![Effect::FocusFirst(21, 1)]));
    }

    #[test]
    fn an_app_that_takes_every_window_away() {
        let two = [open(0, Some(5), BROWSER), open(1, Some(9), TRANSFER)];
        assert_eq!(place(&two, &[], true), placed(&[], &[0, 1]));
        // One that ends with its last window keeps the one used last, for the person to close.
        assert_eq!(place(&two, &[], false), placed(&[], &[0]));
        assert_eq!(place(&[closed(0), open(1, None, None)], &[], false), placed(&[], &[]));
        // What comes next is drawn there.
        assert_eq!(place(&[closed(0), open(1, None, None)], &[(12, BROWSER)], false), placed(&[(12, To::Window(1))], &[]));
        // Of an app that runs without a window, the one that no node was in is not the tree's to close.
        assert_eq!(place(&[open(0, None, None)], &[], true), placed(&[], &[]));
    }
}
