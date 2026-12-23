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
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard, PoisonError};

use kit_core::tree::Place;
use kit_core::{NOWHERE, NodeId, ROOT};
use rune::{AppHandle, Tx, WindowHandle};

use crate::drawers::{self, Drawer};
use crate::host::{Host, Left, OWN_WINDOW, Program, Share, Slot, unanswered};

/// The app's windows. Changed on the drawing thread, but for [`start`]; read on any. Never held while
/// the app is told something.
static TABLE: Mutex<Table> = Mutex::new(Table { windows: Vec::new(), last_slot: OWN_WINDOW, uses: 0, closed: Vec::new(), seconds: Vec::new() });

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
    /// Its close is held while the app answers it (closing.rs): that hold's number.
    held: Option<u64>,
    used: u64,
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
            let draws = w.node.unwrap_or(if loose == Some(w.slot) { ROOT } else { NOWHERE });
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
    table().windows = vec![Window { slot: OWN_WINDOW, handle, node: None, draws: ROOT, id: None, is_open, held: None, used: 0 }];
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

/// The window used last, while one is open: the one a launch brings forward.
pub(crate) fn used_last() -> Option<(Slot, AppHandle<Host>)> {
    table().last_used().map(|w| (w.slot, w.handle.clone()))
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

/// The node in a window, for the events that name it. None for a window that no node is in.
pub(crate) fn node_of(slot: Slot) -> Option<NodeId> {
    table().get(slot).and_then(|w| w.node)
}

/// The open window whose node `node` is.
pub(crate) fn slot_with(node: NodeId) -> Option<Slot> {
    table().windows.iter().find(|w| w.is_open && w.node == Some(node)).map(|w| w.slot)
}

/// The open windows, each with its `id`, for the inspect interface.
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
    w.held = None;
    let node = w.node.take();
    t.closed.extend(node);
    node
}

/// The window that no node is in is open, or closed (`Request::Window`). Whether that changed it.
pub(crate) fn set_own_open(is_open: bool) -> bool {
    table().get(OWN_WINDOW).is_some_and(|w| std::mem::replace(&mut w.is_open, is_open) != is_open)
}

/// Whether the tree has a node for a window, in one or not.
pub(crate) fn has_nodes(h: &Host) -> bool {
    h.tree().windows().next().is_some()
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

/// After a batch has been applied to the tree, by the app's own state `h`: opens the windows of the
/// nodes that came, closes those of the nodes that went, and leaves each its share of what the batch
/// asks. The app's own window's is for `h` to take next.
pub(crate) fn after_batch(h: &mut Host, batch: Left) {
    let program = h.program.clone();
    let asked: Vec<(NodeId, Option<String>)> = program.tree().windows().map(|(node, id)| (node, id.map(str::to_string))).collect();
    let (before, after, changed);
    let (mut opened, mut answered) = (Vec::new(), Vec::new());
    let closes;
    {
        let t = &mut *table();
        before = t.drawing();
        t.closed.retain(|node| asked.iter().any(|(n, _)| n == node));
        let placed = {
            let windows: Vec<Has> = t.windows.iter().map(|w| Has { slot: w.slot, node: w.node, id: w.id.as_deref(), is_open: w.is_open, used: w.used }).collect();
            let asked: Vec<_> = asked.iter().filter(|(node, _)| !t.closed.contains(node)).map(|(node, id)| (*node, id.as_deref())).collect();
            place(&windows, &asked, crate::closing::runs_without_window())
        };
        let id_of = |node: &NodeId| asked.iter().find(|(n, _)| n == node).and_then(|(_, id)| id.clone());
        for node in placed.seconds.iter().filter(|node| !t.seconds.contains(node)) {
            let which = id_of(node).map_or_else(|| "without an id".to_string(), |id| format!("with the id {id:?}"));
            eprintln!("kit: another <Window> {which} is open: this one is not shown");
        }
        t.seconds = placed.seconds;
        for w in &mut t.windows {
            // One left open with nothing in it takes the next node, whatever its `id`.
            if w.node.is_some_and(|node| !placed.to.iter().any(|(n, _)| *n == node)) {
                (w.node, w.id) = (None, None);
            }
            if placed.closes.contains(&w.slot) {
                w.is_open = false;
                answered.extend(w.held.take().map(|_| w.slot));
            }
        }
        for (node, to) in &placed.to {
            let slot = match to {
                To::Window(slot) => *slot,
                To::Own => OWN_WINDOW,
                To::New => {
                    t.last_slot += 1;
                    let handle = make(&program, t.last_slot);
                    t.windows.push(Window { slot: t.last_slot, handle, node: None, draws: NOWHERE, id: None, is_open: false, held: None, used: 0 });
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
            (w.node, w.id) = (Some(*node), id_of(node));
        }
        closes = placed.closes;
        changed = t.redraw(!asked.is_empty());
        after = t.drawing();
    }
    for slot in answered {
        crate::trace_window("close-answered", &format!(r#""open":{}"#, is_open(slot)));
    }
    for slot in opened {
        opens(h, slot);
    }

    let mut shares: HashMap<Slot, Share> = HashMap::new();
    for slot in changed {
        let share = shares.entry(slot).or_default();
        share.root = after.iter().find(|(_, s)| **s == slot).map(|(root, _)| *root).or(Some(NOWHERE));
        share.is_changed = true;
    }
    // What was in a node that went is still its window's: an editor to forget, say.
    let drawing = |root: &NodeId| after.get(root).or_else(|| before.get(root)).copied();
    for slot in batch.touched.iter().filter_map(drawing) {
        shares.entry(slot).or_default().is_changed = true;
    }
    let mut undrawn = Vec::new();
    for (place, effect) in batch.effects {
        match place {
            Place::Root(root) => match drawing(&root) {
                Some(slot) => shares.entry(slot).or_default().effects.push(effect),
                None => undrawn.push(effect),
            },
            Place::EveryRoot => after.values().for_each(|slot| shares.entry(*slot).or_default().effects.push(effect.clone())),
            Place::Program => {}
        }
    }
    for slot in &closes {
        shares.entry(*slot).or_default().closes = of_slot(*slot).map(Drawer::Window);
    }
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
    let Some(handle) = of_slot(slot) else { return };
    if slot == OWN_WINDOW {
        crate::activation::opened(h);
        crate::launches::show(&handle);
    } else {
        crate::launches::start_window(&handle);
    }
}

/// The window closes: the person asked for it, or the app took its node away. The app's own is hidden
/// where a close would end its state, the program's, with it: in an app that ends with its last window.
pub(crate) fn close(slot: Slot, handle: &AppHandle<Host>) {
    if slot == OWN_WINDOW && !crate::closing::runs_without_window() {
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
    // What a batch left it since it last took its share.
    let share = h.program.shares.borrow_mut().remove(&slot);
    unanswered(share.map(|s| s.effects).unwrap_or_default());
    #[cfg(feature = "overlay-surfaces")]
    crate::popups::window_gone(slot);
    crate::shape::forget(slot);
    crate::material::forget(slot);
    crate::window::forget(slot);
    crate::content_size::forget(slot);
    crate::resized::forget(slot);
    crate::first_content::forget(slot);
    crate::min_size::forget(slot);
}

/// A further window could not be made: the app is told that it closed, and the others stay. With none
/// left, an app that ends with its last window ends.
fn failed(h: &mut Host, why: &str, tx: &mut Tx) {
    eprintln!("kit: a window could not be opened: {why}");
    crate::closing::could_not_open(h.slot, tx);
}

// ------------------------------------------------------------------ what a module keeps of each

/// What a module keeps of each window, on the drawing thread.
pub(crate) struct PerWindow<T>(RefCell<BTreeMap<Slot, Rc<T>>>);

impl<T: Default> PerWindow<T> {
    pub(crate) const fn new() -> Self {
        PerWindow(RefCell::new(BTreeMap::new()))
    }

    pub(crate) fn of(&self, slot: Slot) -> Rc<T> {
        self.0.borrow_mut().entry(slot).or_default().clone()
    }

    pub(crate) fn forget(&self, slot: Slot) {
        let gone = self.0.borrow_mut().remove(&slot);
        drop(gone);
    }
}

thread_local! {
    /// The renderer's own window for each of ours, from its making to its release.
    static MADE: RefCell<BTreeMap<Slot, WindowHandle>> = const { RefCell::new(BTreeMap::new()) };
}

/// A window was made, before its first frame (the renderer's hook, on the drawing thread).
pub(crate) fn made(slot: Slot, window: &WindowHandle) {
    MADE.with(|m| m.borrow_mut().insert(slot, window.clone()));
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
    MADE.with(|m| m.borrow_mut().remove(&slot));
    crate::shape::window_released(slot);
    crate::material::window_released(slot);
}

/// The renderer's own window, while it is there: not once it is released, though the renderer may hold
/// it for a moment more (its painter's thread does).
pub(crate) fn native(slot: Slot) -> Option<std::sync::Arc<rune_window::window::Window>> {
    MADE.with(|m| m.borrow().get(&slot).and_then(WindowHandle::native_window))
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
