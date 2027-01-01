//! A window opened without its title bar, on our compositor (Linux): the window's shape, told to
//! the compositor through its `rouge_window_shape_v1` (desktop/compositor/protocols/
//! rouge-window-shape-v1.xml; the compositor's side is desktop/compositor/src/shape.rs). The only
//! file that names the protocol. docs/protocol.md, "The window's title bar".
//!
//! Before the window opens, [`probe`] asks the compositor, in a connection of its own that it
//! closes before returning, whether it offers the protocol; it waits at most [`PROBE_BOUND`], and
//! a compositor that has not answered by then is taken as one without it (one line on stderr).
//! With it, the window opens with no frame (window.rs), and just before each frame is handed over
//! [`frame_ready`] works out the shape from the tree as drawn and tells the compositor what changed:
//!
//! - the radius: the `window_radius` of the tree (the components' frame gives the
//!   `rounded-window` token);
//! - the controls: the `window_controls` node's start edge, as drawn, and its center line;
//! - the drag region: the `moves_window` nodes as drawn, less what is drawn over them and takes
//!   presses, wherever it is in the tree, and less the `window_controls` node and the overlays
//!   (a menu drawn over the bar). A press there is the compositor's: it moves the window with no
//!   round trip, also when we do not answer.
//!
//! "Drawn over" is the tree's own order: a node is drawn over every node before it (an ancestor
//! or an earlier sibling's subtree), and the overlays, which have a layer of their own, over all.
//! Nothing else reorders what we draw (the styles have no `z`, `sticky` or `fixed`). So the
//! region is built in that order, adding each mover and taking out each such node that follows
//! it: a page that scrolls behind a bar drawn after it is covered again by the bar. A node is cut
//! by the scroll areas and clipping boxes around it, as on the screen, and a scroll area that
//! lies over a mover also keeps the strip where its scroll bar is drawn. Other systems decide by
//! the renderer's own hit test (window.rs, `mover`).
//!
//! What a node costs: its drawn rectangle, which the renderer writes on each frame. The nodes in
//! a scroll area that lies over no mover are not asked for theirs (`Made::pruned`), so a long list
//! under a bar costs what it did. An area is not known to lie over none until it has been drawn:
//! one with many nodes in it has its window built once more then (`Made::unsure`, [`MANY`]).
//!
//! The line just inside the window's edge is ours to draw ([`rim`]): the compositor draws the one
//! just outside, with the window's shadow. We tell it whether the window is drawn light or dark
//! ([`drawn_in`]), and its shadow, that line and its buttons follow (T812). A compositor whose
//! protocol is older than the request is not told, and draws light's.
//!
//! A window drawn busy says so, with the frame that has the busy layer and until the first without it
//! ([`drawn_in`]): the compositor, which finds the app not answering a little later, then draws nothing
//! of its own over it, and still sends its closes (T662).
//!
//! A window with the compositor's own frame tells it only these, from the first time there is something
//! to tell: which of its buttons do nothing ([`controls_said`]), that it is drawn busy, and that it is
//! drawn dark (T828), as its title bar, that bar's title and buttons, and its shadow are then too.
//!
//! The requests take effect with the window's next commit, which is that frame's own: a window that
//! turns dark is never shown with light's shadow for a frame, nor a bar that moved with its old
//! controls. A frame with nothing new to show may have no commit, so once told we also ask the
//! renderer for one more ([`frame_drawn`]). A maximized or fullscreen window keeps its declaration: the
//! compositor decides what applies in each state (its README, "A window's shape"). The objects are
//! made on the renderer's own Wayland connection, for the window's own toplevel
//! (`windows::native`), as the renderer does for its own extensions. Each window has its own.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use kit_core::NodeId;
use kit_core::protocol::listen;
use kit_core::protocol::Kind;
use kit_core::style::Style;
use kit_core::tree::Node;
use rune::{El, Live};

use crate::host::{Host, Slot};
use crate::windows::{self, PerWindow};

/// How long the probe waits for the compositor's answer. Long, as what it says holds for the app's
/// life, and a compositor that sets a session up answers late (400 ms were seen at a sign-in; T2839).
/// The wait costs nothing of its own: the window needs the same compositor's answer to open.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) const PROBE_BOUND: Duration = Duration::from_secs(5);
/// The protocol's bounds: a radius up to 32 points, a region of up to 64 rectangles.
const RADIUS_MAX: f32 = 32.0;
const RECTS_MAX: usize = 64;
/// More nodes than this asked for their rectangles in a scroll area that lies over no mover are
/// worth one more build of the window, which leaves them out.
const MANY: usize = 64;

/// The windows are opened for our compositor's shape (the probe found the protocol).
static ACTIVE: AtomicBool = AtomicBool::new(false);
/// The compositor tells an app which of its windows wait (restore.rs; T426).
static CAN_RESTORE: AtomicBool = AtomicBool::new(false);
/// The compositor takes the address of a window's menus (menu_address.rs; T741).
static TAKES_MENUS: AtomicBool = AtomicBool::new(false);
/// The app has said that a button of a window of its does nothing ([`controls_said`]), or a window was
/// drawn busy, or dark. From then on a window with the compositor's own frame has a shape object too, for these
/// alone.
static HAS_WORD: AtomicBool = AtomicBool::new(false);
/// The compositor says when a window's close is for a quit ([`closes_for_quit`]). Then every window has
/// a shape object, also one with the compositor's own frame that says nothing through it.
static HEARS_QUIT: AtomicBool = AtomicBool::new(false);

/// What a drawn node is to the shape.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Part {
    /// It moves the window (`moves_window`).
    Mover,
    /// It takes presses: they are its own where it is drawn over a mover.
    Press,
    /// An overlay: drawn over everything.
    Overlay,
    /// It holds the window's controls, their center line this far from the window's top.
    Controls(f32),
    /// None of these: it cuts off what is inside it.
    Box,
}

/// A node that makes the shape.
struct Piece {
    part: Part,
    /// Its rectangle as drawn, not cut by what is around it (window points).
    drawn: Live<[f32; 4]>,
    /// What is inside it is cut at its edges.
    is_clip: bool,
    /// The axis of the scroll bar it draws: `Some(true)` across, `Some(false)` down.
    bar: Option<bool>,
    /// Its place in the order of drawing: which child it is, from the top down.
    order: Vec<u32>,
    /// What it is inside of, the nearest first.
    around: Vec<NodeId>,
}

/// What makes a window's shape, as last built.
#[derive(Default)]
struct Made {
    /// The nodes that make it.
    parts: RefCell<HashMap<NodeId, Piece>>,
    /// Which of them move the window.
    movers: RefCell<HashSet<NodeId>>,
    /// Scroll areas not yet drawn when a node inside one was asked for its rectangle.
    unsure: RefCell<HashSet<NodeId>>,
    /// The tree's revision their places in it were last taken at.
    placed: Cell<u64>,
    /// Scroll areas that lay over no mover when a node inside one was built, which was not asked
    /// for its rectangle. One that lies over a mover later has them built again.
    pruned: RefCell<HashSet<NodeId>>,
    /// How often that happened: part of what an element is built from ([`generation`]).
    generation: Cell<u64>,
    /// Its `window_radius` and the node that gives it.
    radius: Cell<Option<(NodeId, f32)>>,
    /// The appearance its view was last built in ([`drawn_in`]).
    is_dark: Cell<bool>,
    /// The busy layer was in that view.
    is_busy: Cell<bool>,
    /// Something was told just before the frame being handed over ([`frame_ready`]).
    #[cfg(target_os = "linux")]
    is_told: Cell<bool>,
}

thread_local! {
    /// The windows' views run on this thread (window.rs, before each build): the nodes built here
    /// are a window's, not an off-screen picture's.
    static WINDOW_THREAD: Cell<bool> = const { Cell::new(false) };
    static MADE: PerWindow<Made> = const { PerWindow::new() };
}

fn of(slot: Slot) -> std::rc::Rc<Made> {
    MADE.with(|all| all.of(slot))
}

/// A further window's goes with it.
pub(crate) fn forget(slot: Slot) {
    MADE.with(|all| all.forget(slot));
    #[cfg(target_os = "linux")]
    wl::forget(slot);
}

/// Whether the app's windows are opened for our compositor's shape.
pub(crate) fn active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

/// The app said what the person may do with the window: `said`, its own word, which counts for
/// nothing while the window is drawn busy (window.rs, `controls`) and counts again once the app
/// answers. Told with a frame, as the rest is, and this may be all that changed: one is asked for.
pub(crate) fn controls_said(said: kit_core::protocol::WindowControls, tx: &mut rune::Tx) {
    if !(said.closable && said.minimizable) {
        HAS_WORD.store(true, Ordering::Relaxed);
    }
    if is_told() {
        tx.after_presented(|_h: &mut Host, _o, _tx: &mut rune::Tx| {});
    }
}

/// Whether the compositor is told anything of a window.
fn is_told() -> bool {
    active() || (cfg!(target_os = "linux") && HAS_WORD.load(Ordering::Relaxed))
}

/// Whether the desktop can be asked which windows wait, as the probe found.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn can_restore() -> bool {
    CAN_RESTORE.load(Ordering::Relaxed)
}

/// Whether the menus of the app's windows are for the desktop to show: ours, and it takes them.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn takes_menus() -> bool {
    active() && TAKES_MENUS.load(Ordering::Relaxed)
}

/// Before the window opens: whether the compositor offers the shape protocol, for a window opened
/// without its title bar (`is_hidden`), and whether it says when a close is for a quit, for any. Never for a shell app (it opens no window) or a process the shell
/// started with its end of a socket (`WAYLAND_SOCKET`: the painter), and not off Wayland. Asked once,
/// for every window the app opens ([`active`]).
pub(crate) fn probe(shell: bool, is_hidden: bool) {
    if shell || std::env::var_os("WAYLAND_SOCKET").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_none() {
        return;
    }
    #[cfg(target_os = "linux")]
    {
        let t0 = std::time::Instant::now();
        let found = match wl::probe(PROBE_BOUND) {
            Ok(probe) => {
                HEARS_QUIT.store(probe.version.min(wl::newest()) >= wl::HEARS_QUIT_SINCE, Ordering::Relaxed);
                if is_hidden {
                    CAN_RESTORE.store(probe.can_restore, Ordering::Relaxed);
                    TAKES_MENUS.store(probe.takes_menus, Ordering::Relaxed);
                }
                probe.found && is_hidden
            }
            Err(wl::ProbeError::TimedOut) => {
                eprintln!(
                    "kit: the compositor did not answer the window shape probe within {} ms (waited {} ms); the window keeps its frame",
                    PROBE_BOUND.as_millis(),
                    t0.elapsed().as_millis()
                );
                false
            }
            Err(wl::ProbeError::Failed) => false,
        };
        ACTIVE.store(found, Ordering::Relaxed);
    }
}

/// Whether the nodes being built are the window's (not an off-screen picture's).
pub(crate) fn on_window_thread() -> bool {
    WINDOW_THREAD.with(Cell::get)
}

/// The window's view is being built on this thread (window.rs).
pub(crate) fn window_view() {
    WINDOW_THREAD.with(|w| w.set(true));
}

/// A node as it is built: what it is to the shape, with its drawn rectangle published. `st` is
/// its style, and `bar` the axis of the scroll bar it draws (`Some(true)`: across).
pub(crate) fn element(e: El, h: &Host, n: &Node, id: NodeId, st: &Style, bar: Option<bool>) -> El {
    if !active() || !WINDOW_THREAD.with(Cell::get) {
        return e;
    }
    let p = &n.props;
    let made = of(h.slot);
    if let Some(r) = p.window_radius {
        made.radius.set(Some((id, r)));
    }
    let is_scroll = matches!(n.kind, Kind::Scroll | Kind::VList | Kind::TList);
    let is_clip = is_scroll || (st.clip == Some(true) && !n.children.is_empty() && n.kind != Kind::Text);
    let part = if p.moves_window {
        Part::Mover
    } else if let Some(c) = p.window_controls {
        Part::Controls(c.center)
    } else if p.overlay.is_some() {
        Part::Overlay
    } else if takes_presses(h, n, st) {
        Part::Press
    } else {
        Part::Box
    };
    let is_needed = match part {
        Part::Box if !is_clip => false,
        Part::Box | Part::Press => !is_out_of_reach(h, n, &made),
        Part::Mover | Part::Overlay | Part::Controls(_) => true,
    };
    let mut parts = made.parts.borrow_mut();
    if is_needed && part == Part::Mover {
        made.movers.borrow_mut().insert(id);
    } else {
        made.movers.borrow_mut().remove(&id);
    }
    if !is_needed {
        parts.remove(&id);
        return e;
    }
    let (order, around) = place(&h.tree(), id);
    let entry = parts.entry(id).or_insert_with(|| {
        Piece { part, drawn: Live::new([0.0; 4]), is_clip, bar, order: Vec::new(), around: Vec::new() }
    });
    // An element publishes its rectangle to one value, the last one given it. Where another of
    // ours gives it the shared one later (a measured element, view.rs; a password field,
    // capture.rs; a swiped one, swipe.rs), that one is read here too.
    if is_published_elsewhere(h, n) {
        entry.drawn = crate::live::shared().rects.entry(id).or_insert_with(|| Live::new([0.0; 4])).clone();
    }
    (entry.part, entry.is_clip, entry.bar, entry.order, entry.around) = (part, is_clip, bar, order, around);
    e.drawn_rect_into(&entry.drawn)
}

/// Whether the node's drawn rectangle goes to the shared value of its, as well as here.
fn is_published_elsewhere(h: &Host, n: &Node) -> bool {
    let p = &n.props;
    crate::capture::is_secret(n)
        || p.listens(listen::MEASURE)
        || p.measure
        || p.zoomable.is_some()
        || p.draggable.is_some()
        || p.handle_of.is_some()
        || (p.listens(listen::SWIPE) && !p.disabled)
        || {
            let tree = h.tree();
            n.children.iter().any(|c| tree.nodes.get(c).is_some_and(|c| c.props.draggable.is_some()))
        }
}

/// Whether a press on the node is its own: it listens for one (a press, a double press, a held
/// press, a secondary one, a track, an adjustment, typing), is a field, shows what takes presses
/// of its own, has text that can be selected, is dragged or drags another, or takes the focus.
fn takes_presses(h: &Host, n: &Node, st: &Style) -> bool {
    let p = &n.props;
    let bits = listen::PRESS | listen::DOUBLE_PRESS | listen::LONG_PRESS | listen::CONTEXT | listen::TRACK | listen::ADJUST | listen::INPUT | listen::SUBMIT;
    p.ev & bits != 0
        || matches!(n.kind, Kind::Input | Kind::Surface | Kind::Terminal)
        || st.select == Some(true)
        || p.drag.is_some()
        || p.handle_of.is_some()
        || p.focusable == Some(true)
        || p.floating_panel
        // A text's links are runs of it, with no element of their own.
        || (n.kind == Kind::Text && !n.children.is_empty() && {
            let tree = h.tree();
            n.children.iter().any(|c| tree.nodes.get(c).is_some_and(|c| c.props.ev & bits != 0))
        })
}

/// A node's place in the order of drawing, and what it is inside of, the nearest first.
fn place(tree: &kit_core::tree::Tree, id: NodeId) -> (Vec<u32>, Vec<NodeId>) {
    let (mut order, mut around, mut at) = (Vec::new(), Vec::new(), id);
    for _ in 0..256 {
        let Some(n) = tree.nodes.get(&at) else { break };
        let among = tree.nodes.get(&n.parent).map_or(&tree.root, |up| &up.children);
        order.push(among.iter().position(|c| *c == at).unwrap_or(0) as u32);
        if n.parent == at || !tree.nodes.contains_key(&n.parent) {
            break;
        }
        at = n.parent;
        around.push(at);
    }
    order.reverse();
    (order, around)
}

/// Whether nothing at this node can be over a mover for a press: it is inside an overlay, which
/// keeps all of it, or inside a scroll area that lies over no mover as last drawn.
fn is_out_of_reach(h: &Host, n: &Node, made: &Made) -> bool {
    let tree = h.tree();
    let parts = made.parts.borrow();
    let mut at = n.parent;
    for _ in 0..256 {
        let Some(up) = tree.nodes.get(&at) else { return false };
        if up.props.overlay.is_some() {
            return true;
        }
        if matches!(up.kind, Kind::Scroll | Kind::VList | Kind::TList) {
            match parts.get(&at).map(|piece| piece.drawn.get()).filter(shown) {
                Some(area) if is_over_no_mover(made, &parts, &area) => {
                    made.pruned.borrow_mut().insert(at);
                    return true;
                }
                Some(_) => {}
                None => {
                    made.unsure.borrow_mut().insert(at);
                }
            }
        }
        if up.parent == at {
            return false;
        }
        at = up.parent;
    }
    false
}

fn shown(r: &[f32; 4]) -> bool {
    r[2] > 0.0 && r[3] > 0.0
}

fn meets(a: &[f32; 4], b: &[f32; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

/// Whether the movers are known and none of them is met by `area`.
fn is_over_no_mover(made: &Made, parts: &HashMap<NodeId, Piece>, area: &[f32; 4]) -> bool {
    let ids = made.movers.borrow();
    let mut movers = ids.iter().filter_map(|id| parts.get(id)).map(|p| p.drawn.get()).filter(shown).peekable();
    movers.peek().is_some() && !movers.any(|m| meets(&m, area))
}

/// After a frame: whether the window is to be built again, as a scroll area whose nodes were left
/// out lies over a mover now, or one that many were kept in has been drawn over none.
fn is_to_rebuild(slot: Slot) -> bool {
    let made = of(slot);
    let is_to = {
        let parts = made.parts.borrow();
        let area = |id: &NodeId| parts.get(id).map(|p| p.drawn.get()).filter(shown);
        let is_reached = made.pruned.borrow().iter().any(|id| area(id).is_some_and(|a| !is_over_no_mover(&made, &parts, &a)));
        let mut unsure = made.unsure.borrow_mut();
        let mut has_many = false;
        unsure.retain(|id| {
            let Some(a) = area(id) else { return parts.contains_key(id) };
            has_many |= is_over_no_mover(&made, &parts, &a) && parts.values().filter(|p| p.around.contains(id)).nth(MANY).is_some();
            false
        });
        is_reached || has_many
    };
    if is_to {
        made.pruned.borrow_mut().clear();
        made.generation.set(made.generation.get() + 1);
    }
    is_to
}

/// Changes when what was left out of the shape is to be built again.
pub(crate) fn generation(slot: Slot) -> u64 {
    if active() { of(slot).generation.get() } else { 0 }
}

/// The window's corner radius as told to the compositor, in whole points (0: square).
pub(crate) fn radius(slot: Slot) -> u32 {
    of(slot).radius.get().map_or(0, |(_, r)| r.clamp(0.0, RADIUS_MAX).round() as u32)
}

/// The line just inside the edge of a window the compositor frames, over the app's content, on the
/// corners the compositor cuts. None on a window that fills the screen, which the compositor
/// draws square and with no shadow; and none where the platform frames the window (macOS, another
/// compositor), which draws an edge of its own. A press goes through it. Read as the view is
/// built, so the view runs again when the window is maximized, made full screen, or put back.
pub(crate) fn rim(slot: Slot, cx: &rune::Cx<Host>, dark: bool) -> Option<El> {
    let radius = radius(slot);
    if !active() || radius == 0 || cx.is_maximized() || cx.is_full_screen() {
        return None;
    }
    let line = rune::el().key("kit-rim").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).radius(radius as f32).continuous_corners();
    Some(line.border(kit_core::theme::WINDOW_RIM_WIDTH, crate::paint::cv(&kit_core::theme::window_rim(), dark)).motion(rune::Spring::NONE).inert())
}

/// The appearance the window's view is being built in, and whether with the busy layer: the compositor
/// is told with the frame that draws it, as with the rest of the shape.
pub(crate) fn drawn_in(slot: Slot, dark: bool, is_busy: bool) {
    let made = of(slot);
    made.is_dark.set(dark);
    made.is_busy.set(is_busy);
    // (Light needs no word: it is what the compositor takes a window for that has said nothing.)
    if is_busy || dark {
        HAS_WORD.store(true, Ordering::Relaxed);
    }
}

/// After the window's tree is built: forget the nodes that left it.
pub(crate) fn after_build(h: &Host) {
    if !active() {
        return;
    }
    let (tree, made) = (h.tree(), of(h.slot));
    let is_in_it = |id: NodeId| tree.root_of(id).is_some_and(|root| h.draws(root));
    let mut parts = made.parts.borrow_mut();
    parts.retain(|id, _| is_in_it(*id));
    made.pruned.borrow_mut().retain(|id| parts.contains_key(id));
    made.movers.borrow_mut().retain(|id| parts.contains_key(id));
    // An element built before its place in the tree changed, and not built again: its place.
    if made.placed.replace(tree.root_ver) != tree.root_ver {
        for (id, piece) in parts.iter_mut() {
            (piece.order, piece.around) = place(&tree, *id);
        }
    }
    drop(parts);
    if made.radius.get().is_some_and(|(id, _)| !is_in_it(id) || tree.nodes.get(&id).is_none_or(|n| n.props.window_radius.is_none())) {
        made.radius.set(None);
    }
}

/// The shape as the compositor is told it, in whole points from the window's top-left.
#[derive(Clone, PartialEq, Debug, Default)]
pub(crate) struct Declared {
    pub radius: u32,
    /// The controls' start edge and center line; none when the tree has no node for them.
    pub controls: Option<(i32, i32)>,
    /// The drag region, rectangles added then subtracted; none when nothing moves the window.
    #[allow(clippy::type_complexity, reason = "the protocol's own order: added or subtracted, then x, y, width, height")]
    pub region: Option<Vec<(bool, i32, i32, i32, i32)>>,
    /// Whether the window is drawn dark.
    pub dark: bool,
    /// The buttons that do nothing now (window.rs, `controls`), drawn disabled.
    pub is_close_off: bool,
    pub is_minimize_off: bool,
    /// Whether the window is drawn busy.
    pub is_busy: bool,
}

/// The shape of the tree as last drawn. `last` is what was told before: a controls node hidden
/// (full screen) keeps the controls told.
fn current(slot: Slot, last: Option<&Declared>) -> Declared {
    let may = crate::window::controls(slot);
    let (is_close_off, is_minimize_off) = (!may.closable, !may.minimizable);
    let made = of(slot);
    let (dark, is_busy) = (made.is_dark.get(), made.is_busy.get());
    if !active() {
        return Declared { dark, is_close_off, is_minimize_off, is_busy, ..Declared::default() };
    }
    let parts = made.parts.borrow();
    // Only what can be in the shape: what meets a mover as drawn, before anything cuts it.
    let movers: Vec<[f32; 4]> = made.movers.borrow().iter().filter_map(|id| parts.get(id)).map(|p| p.drawn.get()).filter(shown).collect();
    let mut in_order: Vec<&Piece> = parts
        .values()
        .filter(|p| matches!(p.part, Part::Mover | Part::Overlay | Part::Controls(_)) || {
            let r = p.drawn.get();
            (p.part == Part::Press || p.bar.is_some()) && movers.iter().any(|m| meets(m, &r))
        })
        .collect();
    in_order.sort_unstable_by(|a, b| a.order.cmp(&b.order));
    // A node's rectangle as it is on the screen: cut by the boxes around it.
    let on_screen = |p: &Piece| {
        let mut r = p.drawn.get();
        for up in p.around.iter().filter_map(|id| parts.get(id)).filter(|up| up.is_clip) {
            let c = up.drawn.get();
            if shown(&c) {
                let (x0, y0) = (r[0].max(c[0]), r[1].max(c[1]));
                let (x1, y1) = ((r[0] + r[2]).min(c[0] + c[2]), (r[1] + r[3]).min(c[1] + c[3]));
                r = [x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0)];
            }
        }
        r
    };
    let mut controls = None;
    let mut has_controls_node = false;
    let mut region = Region::default();
    let mut last_of_all = Vec::new();
    for piece in &in_order {
        let r = on_screen(piece);
        match piece.part {
            Part::Mover => region.add(r),
            Part::Press => region.take_out(r),
            Part::Overlay => last_of_all.push(r),
            Part::Controls(center) => {
                has_controls_node = true;
                if shown(&r) {
                    controls = Some((r[0].round() as i32, center.round() as i32));
                }
                last_of_all.push(r);
            }
            Part::Box => {}
        }
        if let Some(is_across) = piece.bar {
            region.take_out(bar_strip(r, is_across));
        }
    }
    last_of_all.into_iter().for_each(|r| region.take_out(r));
    if controls.is_none() && has_controls_node {
        controls = last.and_then(|l| l.controls);
    }
    let region = if region.movers.is_empty() {
        None
    } else {
        let rects = region.rects;
        if rects.len() > RECTS_MAX {
            TOO_COMPLEX.with(|said| {
                if !said.replace(true) {
                    eprintln!("kit: the window's drag region has {} rectangles, over the {RECTS_MAX} the compositor takes; the compositor does not move the window from it", rects.len());
                }
            });
            None
        } else {
            Some(rects)
        }
    };
    Declared { radius: radius(slot), controls, region, dark, is_close_off, is_minimize_off, is_busy }
}

/// The strip of a scroll area where its scroll bar is drawn: at its end side, or its bottom.
fn bar_strip(area: [f32; 4], is_across: bool) -> [f32; 4] {
    let t = kit_core::theme::scroll_bar();
    let [x, y, w, h] = area;
    let wide = t.width_hover + t.edge;
    if is_across { [x, y + h - wide.min(h), w, wide.min(h)] } else { [x + w - wide.min(w), y, wide.min(w), h] }
}

/// The drag region as it is built, in the order of drawing.
#[derive(Default)]
struct Region {
    /// Added or subtracted, then x, y, width, height, as the protocol takes them.
    rects: Vec<(bool, i32, i32, i32, i32)>,
    movers: Vec<[f32; 4]>,
    /// Where the taken-out rectangles since the last mover begin.
    since: usize,
}

impl Region {
    fn add(&mut self, m: [f32; 4]) {
        if !shown(&m) {
            return;
        }
        let (x0, y0, x1, y1) = (m[0].round(), m[1].round(), (m[0] + m[2]).round(), (m[1] + m[3]).round());
        self.rects.push((true, x0 as i32, y0 as i32, (x1 - x0) as i32, (y1 - y0) as i32));
        self.movers.push(m);
        self.since = self.rects.len();
    }

    /// Takes out what meets a mover added before it. A hole is taken out whole: its edges
    /// outward, so that a press on it is always its own.
    fn take_out(&mut self, h: [f32; 4]) {
        if !shown(&h) || !self.movers.iter().any(|m| meets(m, &h)) {
            return;
        }
        let (x0, y0, x1, y1) = (h[0].floor() as i32, h[1].floor() as i32, (h[0] + h[2]).ceil() as i32, (h[1] + h[3]).ceil() as i32);
        let is_out = self.rects[self.since..].iter().any(|&(_, x, y, w, h)| x <= x0 && y <= y0 && x + w >= x1 && y + h >= y1);
        if !is_out {
            self.rects.push((false, x0, y0, x1 - x0, y1 - y0));
        }
    }
}

thread_local! {
    static TOO_COMPLEX: Cell<bool> = const { Cell::new(false) };
}

/// Just before a frame of the window is handed over (the renderer's hook, on the window's thread,
/// with the frame's rectangles known): what changed in the shape, told to the compositor, so that
/// the frame's own commit carries it.
pub(crate) fn frame_ready(slot: Slot) {
    #[cfg(target_os = "linux")]
    if is_told() && wl::declare(slot) {
        of(slot).is_told.set(true);
    }
    #[cfg(not(target_os = "linux"))]
    let _ = slot;
}

/// After each drawn frame of the window: what changed in the shape and was not told with it (a
/// frame that is not handed over, because it looks like the last one), and one more frame asked for
/// when anything was told, whose commit carries it if this frame had none.
pub(crate) fn frame_drawn(slot: Slot) {
    if !is_told() {
        #[cfg(target_os = "linux")]
        if HEARS_QUIT.load(Ordering::Relaxed) {
            wl::listen(slot);
        }
        return;
    }
    #[cfg(target_os = "linux")]
    if wl::declare(slot) | of(slot).is_told.replace(false) | is_to_rebuild(slot) {
        crate::drawers::draw_anyway(slot);
    }
    #[cfg(not(target_os = "linux"))]
    let _ = slot;
}

/// Whether the compositor said, just before the close of this window that is now being answered, that
/// it is for a quit or for the session's end. The word goes with that one close: asked once, it is gone.
pub(crate) fn closes_for_quit(slot: Slot) -> bool {
    #[cfg(target_os = "linux")]
    return wl::closes_for_quit(slot);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = slot;
        false
    }
}

/// The window is about to be destroyed: our object for it goes first (`windows::released`).
pub(crate) fn window_released(slot: Slot) {
    #[cfg(target_os = "linux")]
    wl::release(slot);
    #[cfg(not(target_os = "linux"))]
    let _ = slot;
}

/// A window was made, before its first frame: what its connection gives is asked anew.
pub(crate) fn window_opened(slot: Slot) {
    #[cfg(target_os = "linux")]
    wl::window_opened(slot);
    #[cfg(not(target_os = "linux"))]
    let _ = slot;
}

/// The inspect interface's `window` request: what was last told.
pub(crate) fn report(slot: Slot) -> serde_json::Value {
    #[cfg(not(target_os = "linux"))]
    let _ = slot;
    #[cfg(target_os = "linux")]
    if let Some(d) = wl::told(slot) {
        let buttons = [(d.is_close_off, "close"), (d.is_minimize_off, "minimize")];
        let disabled: Vec<&str> = buttons.into_iter().filter(|(is_off, _)| *is_off).map(|(_, name)| name).collect();
        return serde_json::json!({
            "radius": d.radius,
            "dark": d.dark,
            "controls": d.controls.map(|(x, y)| [x, y]),
            "disabled": disabled,
            "busy": d.is_busy,
            "region": d.region.map(|r| r.iter().map(|(add, x, y, w, h)| serde_json::json!([if *add { "add" } else { "sub" }, x, y, w, h])).collect::<Vec<_>>()),
        });
    }
    serde_json::Value::Null
}

/// Objects of ours on the renderer's display, kept by the windows' thread (this file's and
/// material.rs's): dropped only while the display is live, on that thread, as the window is
/// released (`windows::released`) or as a further one goes (each file's `forget`, which drops them
/// first). What is left when the
/// thread's destructors run is forgotten, not destroyed (T623): when the compositor goes away, the
/// renderer's loop ends on the lost connection, closes its display and exits (status 1) on this
/// thread, and the C library's `exit` runs this thread's destructors after that. A destroy, or the
/// queue's, on the closed display wrote into freed memory: every app with our shape ended with
/// SIGSEGV there. The process is ending; the objects go with the connection.
#[cfg(target_os = "linux")]
pub(crate) struct Held<T>(RefCell<Option<T>>);

#[cfg(target_os = "linux")]
impl<T> Default for Held<T> {
    fn default() -> Self {
        Held(RefCell::new(None))
    }
}

#[cfg(target_os = "linux")]
impl<T> Drop for Held<T> {
    fn drop(&mut self) {
        std::mem::forget(self.0.get_mut().take());
    }
}

#[cfg(target_os = "linux")]
impl<T> std::ops::Deref for Held<T> {
    type Target = RefCell<Option<T>>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[cfg(target_os = "linux")]
pub(crate) mod wl {
    use std::io::ErrorKind;
    use std::os::fd::AsRawFd;
    use std::ptr::NonNull;
    use std::time::{Duration, Instant};

    use wayland_client::backend::{Backend, ObjectId, WaylandError};
    use wayland_client::globals::{GlobalListContents, registry_queue_init};
    use wayland_client::protocol::{wl_callback, wl_compositor::WlCompositor, wl_region::WlRegion, wl_registry};
    use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, delegate_noop};
    use wayland_protocols::xdg::shell::client::xdg_toplevel::XdgToplevel;

    use super::{Declared, Held};
    use crate::host::Slot;
    use crate::windows::PerWindow;

    #[allow(non_upper_case_globals, non_camel_case_types, dead_code, unused_imports, clippy::all)]
    mod proto {
        use wayland_client;
        use wayland_client::protocol::*;
        use wayland_protocols::xdg::shell::client::*;
        pub mod __interfaces {
            use wayland_client::backend as wayland_backend;
            use wayland_client::protocol::__interfaces::*;
            use wayland_protocols::xdg::shell::client::__interfaces::*;
            wayland_scanner::generate_interfaces!("../../../desktop/compositor/protocols/rouge-window-shape-v1.xml");
        }
        use self::__interfaces::*;
        wayland_scanner::generate_client_code!("../../../desktop/compositor/protocols/rouge-window-shape-v1.xml");
    }
    use proto::rouge_window_shape_manager_v1::RougeWindowShapeManagerV1;
    use proto::rouge_window_shape_v1::{Appearance, Control, OwnMark, RougeWindowShapeV1};

    /// The XML as an input of this file, so a change to it rebuilds the crate.
    const _PROTOCOL: &[u8] = include_bytes!("../../../../desktop/compositor/protocols/rouge-window-shape-v1.xml");
    const MANAGER: &str = "rouge_window_shape_manager_v1";

    pub(crate) enum ProbeError {
        TimedOut,
        Failed,
    }

    /// What the compositor offers.
    #[derive(Default)]
    pub(super) struct Probe {
        pub found: bool,
        /// The manager's version.
        pub version: u32,
        pub can_restore: bool,
        pub takes_menus: bool,
        done: bool,
    }

    impl Dispatch<wl_registry::WlRegistry, ()> for Probe {
        fn event(s: &mut Self, _: &wl_registry::WlRegistry, e: wl_registry::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            if let wl_registry::Event::Global { interface, version, .. } = e {
                s.found |= interface == MANAGER;
                if interface == MANAGER {
                    s.version = version;
                }
                s.can_restore |= interface == crate::restore::MANAGER;
                s.takes_menus |= interface == crate::menu_address::MANAGER;
            }
        }
    }

    impl Dispatch<wl_callback::WlCallback, ()> for Probe {
        fn event(s: &mut Self, _: &wl_callback::WlCallback, e: wl_callback::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            if let wl_callback::Event::Done { .. } = e {
                s.done = true;
            }
        }
    }

    /// The globals, then a sync, within `bound`: whether the manager is among them, the one that
    /// says which windows wait, and the one that takes the menus' addresses. The connection is ours and is closed when this returns.
    pub(super) fn probe(bound: Duration) -> Result<Probe, ProbeError> {
        let conn = Connection::connect_to_env().map_err(|_| ProbeError::Failed)?;
        let mut queue: EventQueue<Probe> = conn.new_event_queue();
        let qh = queue.handle();
        let display = conn.display();
        let _registry = display.get_registry(&qh, ());
        let _sync = display.sync(&qh, ());
        let mut state = Probe::default();
        wait_until(&conn, &mut queue, &mut state, Instant::now() + bound, |s| s.done)?;
        Ok(state)
    }

    /// Reads what the compositor says on a connection of ours until `done`, the deadline, or the
    /// connection's end.
    pub(crate) fn wait_until<S>(
        conn: &Connection,
        queue: &mut EventQueue<S>,
        state: &mut S,
        deadline: Instant,
        done: impl Fn(&S) -> bool,
    ) -> Result<(), ProbeError> {
        loop {
            queue.dispatch_pending(state).map_err(|_| ProbeError::Failed)?;
            if done(state) {
                return Ok(());
            }
            let want_write = match conn.flush() {
                Ok(()) => false,
                Err(WaylandError::Io(e)) if e.kind() == ErrorKind::WouldBlock => true,
                Err(_) => return Err(ProbeError::Failed),
            };
            let Some(guard) = queue.prepare_read() else { continue };
            let now = Instant::now();
            if now >= deadline {
                return Err(ProbeError::TimedOut);
            }
            let events = libc::POLLIN | if want_write { libc::POLLOUT } else { 0 };
            let mut pfd = libc::pollfd { fd: guard.connection_fd().as_raw_fd(), events, revents: 0 };
            // Whole milliseconds, rounded up: the wait is never shorter than the bound.
            let wait_ms = (deadline - now).as_micros().div_ceil(1000).clamp(1, i32::MAX as u128) as i32;
            // SAFETY: one pollfd, for the connection's socket, which `guard` borrows.
            let n = unsafe { libc::poll(&mut pfd, 1, wait_ms) };
            if n < 0 {
                if std::io::Error::last_os_error().kind() == ErrorKind::Interrupted {
                    continue;
                }
                return Err(ProbeError::Failed);
            }
            if n == 0 {
                // Asked again: the deadline decides, not the poll's own clock.
                continue;
            }
            if pfd.revents & (libc::POLLIN | libc::POLLHUP | libc::POLLERR) != 0 {
                match guard.read() {
                    Ok(_) => {}
                    Err(WaylandError::Io(e)) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) => {}
                    Err(_) => return Err(ProbeError::Failed),
                }
            }
        }
    }

    /// Our objects on the window's own connection.
    struct Shaped {
        conn: Connection,
        /// Read only for [`closes_for_quit`]: the renderer reads the socket, which fills it.
        queue: EventQueue<Objects>,
        heard: Objects,
        qh: QueueHandle<Objects>,
        compositor: WlCompositor,
        manager: RougeWindowShapeManagerV1,
        toplevel_ptr: NonNull<std::ffi::c_void>,
        toplevel: XdgToplevel,
        shape: RougeWindowShapeV1,
        told: Option<Declared>,
    }

    #[derive(Default)]
    struct Objects {
        /// `closes_for_quit` was heard and no close has been answered since.
        is_for_quit: bool,
    }

    impl Dispatch<RougeWindowShapeV1, ()> for Objects {
        fn event(s: &mut Self, _: &RougeWindowShapeV1, e: proto::rouge_window_shape_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
            let proto::rouge_window_shape_v1::Event::ClosesForQuit = e;
            s.is_for_quit = true;
        }
    }

    delegate_noop!(Objects: ignore WlCompositor);
    delegate_noop!(Objects: ignore WlRegion);
    delegate_noop!(Objects: ignore RougeWindowShapeManagerV1);

    impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Objects {
        fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
    }

    /// Of a window: our objects, once made.
    #[derive(Default)]
    struct Ours {
        shaped: Held<Shaped>,
        /// Its connection could not give us them: not asked again for this opening of it.
        gave_up: std::cell::Cell<bool>,
    }

    thread_local! {
        static OURS: PerWindow<Ours> = const { PerWindow::new() };
    }

    fn of(slot: Slot) -> std::rc::Rc<Ours> {
        OURS.with(|all| all.of(slot))
    }

    /// A further window's go with it. Its object first: dropping what is kept of it destroys nothing
    /// ([`Held`]), and the renderer may say only later that the window is released.
    pub(super) fn forget(slot: Slot) {
        release(slot);
        OURS.with(|all| all.forget(slot));
    }

    impl Shaped {
        fn open(display: NonNull<std::ffi::c_void>, toplevel_ptr: NonNull<std::ffi::c_void>) -> Option<Shaped> {
            // SAFETY: the renderer's `wl_display` for its event loop, which outlives the window;
            // we never close it (a connection made from a foreign display does not).
            let backend = unsafe { Backend::from_foreign_display(display.as_ptr().cast()) };
            let conn = Connection::from_backend(backend);
            let (globals, queue) = registry_queue_init::<Objects>(&conn).ok()?;
            let qh = queue.handle();
            let compositor: WlCompositor = globals.bind(&qh, 1..=4, ()).ok()?;
            let manager: RougeWindowShapeManagerV1 = globals.bind(&qh, 1..=newest(), ()).ok()?;
            // SAFETY: the window's live `xdg_toplevel` (`windows::native`), used on the
            // thread that draws the window, while it is open.
            let id = unsafe { ObjectId::from_ptr(XdgToplevel::interface(), toplevel_ptr.as_ptr().cast()) }.ok()?;
            let toplevel = XdgToplevel::from_id(&conn, id).ok()?;
            let shape = manager.get_window_shape(&toplevel, &qh, ());
            // Sent at once: a window that only listens tells nothing more.
            let _ = conn.flush();
            Some(Shaped { conn, queue, heard: Objects::default(), qh, compositor, manager, toplevel_ptr, toplevel, shape, told: None })
        }

        /// Tells what differs from what was told; whether anything was.
        fn tell(&mut self, d: Declared) -> bool {
            let last = self.told.as_ref();
            if last == Some(&d) {
                return false;
            }
            if last.map(|l| l.radius) != Some(d.radius) {
                self.shape.set_corner_radius(d.radius);
            }
            if last.is_none_or(|l| l.dark != d.dark) {
                self.set_appearance(d.dark);
            }
            let off = |d: &Declared| (d.is_close_off, d.is_minimize_off);
            if last.map_or((false, false), off) != off(&d) {
                self.set_disabled(&d);
            }
            if last.is_some_and(|l| l.is_busy) != d.is_busy {
                self.set_mark(&d);
            }
            if last.map(|l| l.controls) != Some(d.controls) {
                match d.controls {
                    Some((x, y)) => self.shape.set_controls(x, y),
                    // The controls' node left the tree: a new shape object, with no controls.
                    None if last.is_some_and(|l| l.controls.is_some()) => {
                        self.shape.destroy();
                        self.shape = self.manager.get_window_shape(&self.toplevel, &self.qh, ());
                        self.shape.set_corner_radius(d.radius);
                        self.set_appearance(d.dark);
                        self.set_disabled(&d);
                        self.set_mark(&d);
                        self.set_region(&d.region);
                        self.told = Some(d);
                        let _ = self.conn.flush();
                        return true;
                    }
                    None => {}
                }
            }
            if last.map(|l| &l.region) != Some(&d.region) {
                self.set_region(&d.region);
            }
            self.told = Some(d);
            let _ = self.conn.flush();
            true
        }

        /// For a compositor that knows it: an older one draws them live, and they do nothing.
        fn set_disabled(&self, d: &Declared) {
            if self.shape.version() >= 3 {
                let bit = |is_off: bool, control: Control| if is_off { control as u32 } else { 0 };
                self.shape.set_disabled_controls(bit(d.is_close_off, Control::Close) | bit(d.is_minimize_off, Control::Minimize));
            }
        }

        /// For a compositor that knows it: an older one darkens the window once more, and does not send its
        /// close while it finds the app not answering.
        fn set_mark(&self, d: &Declared) {
            if self.shape.version() >= 4 {
                self.shape.set_own_mark(if d.is_busy { OwnMark::NotAnswering } else { OwnMark::None });
            }
        }

        fn set_appearance(&self, dark: bool) {
            // A compositor from before the request offers version 1.
            if self.shape.version() >= 2 {
                self.shape.set_appearance(if dark { Appearance::Dark } else { Appearance::Light });
            }
        }

        #[allow(clippy::type_complexity, reason = "`Shape::region`, as it is")]
        fn set_region(&self, region: &Option<Vec<(bool, i32, i32, i32, i32)>>) {
            match region {
                Some(rects) => {
                    let r = self.compositor.create_region(&self.qh, ());
                    for &(add, x, y, w, h) in rects {
                        if add {
                            r.add(x, y, w, h)
                        } else {
                            r.subtract(x, y, w, h)
                        }
                    }
                    self.shape.set_drag_region(Some(&r));
                    r.destroy();
                }
                None => self.shape.set_drag_region(None),
            }
        }
    }

    /// The newest version of the protocol we speak. In the behaviour checks' build only,
    /// KIT_TEST_SHAPE_VERSION is an older one, as an older compositor offers.
    pub(super) fn newest() -> u32 {
        #[cfg(feature = "test-hooks")]
        if let Some(older) = std::env::var("KIT_TEST_SHAPE_VERSION").ok().and_then(|v| v.parse().ok()) {
            return older;
        }
        HEARS_QUIT_SINCE
    }

    /// The version from which the compositor says that a close is for a quit.
    pub(super) const HEARS_QUIT_SINCE: u32 = 5;

    /// In the behaviour checks' build only: with KIT_TEST_SHAPE_FAILS, the objects of the process's
    /// first window cannot be made. Said in a trace line.
    fn fails_once() -> bool {
        #[cfg(feature = "test-hooks")]
        if std::env::var_os("KIT_TEST_SHAPE_FAILS").is_some() {
            static HAS_FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if !HAS_FAILED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                eprintln!(r#"{{"event":"trace-shape","what":"shape-fails"}}"#);
                return true;
            }
        }
        false
    }

    impl Drop for Shaped {
        fn drop(&mut self) {
            self.shape.destroy();
            self.manager.destroy();
            let _ = self.conn.flush();
        }
    }

    pub(super) fn window_opened(slot: Slot) {
        of(slot).gave_up.set(false);
    }

    /// The window's shape object goes, before its toplevel does.
    pub(super) fn release(slot: Slot) {
        of(slot).shaped.borrow_mut().take();
    }

    /// The objects of the window, made for its toplevel the first time; none where it has none, or
    /// they could not be made.
    fn with_shaped<T>(slot: Slot, f: impl FnOnce(&mut Shaped) -> T) -> Option<T> {
        use rune_window::platform::wayland::WindowExtWayland;
        let ours = of(slot);
        if ours.gave_up.get() {
            return None;
        }
        // None once it is released: its toplevel, and our shape with it, are gone.
        let (display, toplevel) = super::windows::native(slot).and_then(|w| Some((w.wayland_display_ptr()?, w.xdg_toplevel()?)))?;
        let mut shaped = ours.shaped.borrow_mut();
        if shaped.as_ref().is_some_and(|s| s.toplevel_ptr != toplevel) {
            *shaped = None;
        }
        if shaped.is_none() {
            *shaped = if fails_once() { None } else { Shaped::open(display, toplevel) };
        }
        let Some(shaped) = shaped.as_mut() else {
            ours.gave_up.set(true);
            // With the compositor's own frame there may be no such protocol, and no harm.
            if super::active() {
                eprintln!("kit: the window's shape could not be told to the compositor; it keeps no frame of the compositor's");
            }
            return None;
        };
        Some(f(shaped))
    }

    /// The window's objects are there, to hear what the compositor says of it.
    pub(super) fn listen(slot: Slot) {
        with_shaped(slot, |_| ());
    }

    /// Whether `closes_for_quit` came for the window's close that is being answered. The renderer has
    /// read the socket to get that close, and the word was before it: it waits in our queue.
    pub(super) fn closes_for_quit(slot: Slot) -> bool {
        let ours = of(slot);
        let mut shaped = ours.shaped.borrow_mut();
        let Some(shaped) = shaped.as_mut() else { return false };
        let _ = shaped.queue.dispatch_pending(&mut shaped.heard);
        std::mem::take(&mut shaped.heard.is_for_quit)
    }

    /// The window's shape now (`current`), told if it changed; whether it was.
    pub(super) fn declare(slot: Slot) -> bool {
        with_shaped(slot, |shaped| {
            let mut d = super::current(slot, shaped.told.as_ref());
            // A compositor from before a request draws light's whatever the window is drawn in, and the
            // buttons live: nothing to tell it, and nothing to report as told.
            let version = shaped.shape.version();
            d.dark &= version >= 2;
            d.is_close_off &= version >= 3;
            d.is_minimize_off &= version >= 3;
            d.is_busy &= version >= 4;
            shaped.tell(d)
        })
        .unwrap_or(false)
    }

    /// What was last told.
    pub(super) fn told(slot: Slot) -> Option<Declared> {
        of(slot).shaped.borrow().as_ref().and_then(|s| s.told.clone())
    }
}
