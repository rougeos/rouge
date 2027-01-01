//! Overlays in a surface of their own (`docs/proposals/overlay-surfaces.md`, T535): the spike.
//!
//! Behind the build feature `overlay-surfaces` (it needs the renderer's proposed patches
//! `popup-parent-state`, `popup-cpu-frames` and `popup-fitted-open`) and, at run time,
//! `KIT_OVERLAY_SURFACES=1`, on Linux and macOS. Everything else keeps the in-window overlay of
//! overlay.rs.
//!
//! An anchored overlay's node stays in the window's tree. Its element, built for the window's
//! state, is shown in a popup of the window (the renderer's popup host), opened in the view that
//! asks for it at the size its own runtime lays it out to (P3), placed against its anchor by the
//! display server, free to leave the window. The window draws nothing of it: it keeps only a
//! zero-size stand-in placed against the anchor, whose layout says when the anchor moved. A later
//! change of the overlay's size is read from the popup's own layout. The popup's handlers reach
//! the window's state because the window lends it while it steps its popups
//! (`rune::popup::lend_parent_state`).
//!
//! An overlay inside one shown in a popup (a submenu in its menu) opens in a popup of that popup,
//! anchored to its item's place in it, and takes no grab: the keys stay with the menu, which hands
//! them on as in the window.
//!
//! What a popup's nodes report in points (the pointer's moves, their drawn rects) is in its
//! surface's points; `surface_to_window` moves it into the window's, the one place that does,
//! with the popup's origin as the display server last placed it. So a menu's safe triangle, and
//! anything that reads a rect, works across surfaces.
//!
//! In a shell surface (shell.rs) the popups hang from the layer surface that draws the element, and
//! every anchored overlay has one, whatever the switch says: a bar is as tall as its titles, so a
//! menu has no room in it (T879). The bar never takes the keyboard; the popup's grab gives it to the
//! menu. What is here called the window is then the shell surface, and each has popups of its own
//! ([`Popups`]).
//!
//! An overlay inside one shown in a popup, but anchored to a node outside it (the live areas a menu
//! bar lays over its titles), stays in the window, above what catches a press there.
//!
//! With KIT_OVERLAY_TRACE=1 it prints, for the spike's measurement, when each overlay's first
//! frame is out on either path (`kit: overlay-first-frame path=surface|window`) and where each
//! popup was placed (`kit: overlay-placed`).
//!
//! A popup's elements are in the inspect tree, under the element it opened from (`held`), and the
//! renderer tells a screen reader of them on Linux (T535).
//!
//! A popup has nothing of its window under it, so a menu's backdrop blur is our compositor's to
//! draw behind it, told of its rectangle (material.rs). Where it draws it, the menu keeps its
//! translucent tint; anywhere else it is painted opaque (paint.rs).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use kit_core::NodeId;
use kit_core::overlay::{Align, Overlay, Side};
use kit_core::protocol::{Event, Kind, listen};
use kit_core::style::Env;
use kit_core::tree::{Effect, Tree};
use rune::popup::{
    PopupAnchorEdge, PopupAnchorRect, PopupConstraintAdjustment, PopupDismissReason, PopupGrabPolicy, PopupGravity, PopupHost, PopupId,
    PopupNotification, PopupOutcome, PopupParent, PopupPlacement, PopupSpec,
};
use rune::WakeKey;
use rune::{Cx, El, OverlayHandle, OverlayTarget, Tx, WindowHandle, col, el};

use crate::emit;
use crate::host::{OWN_WINDOW, Slot};
use crate::view::Host;

/// The transparent margin round a popup, in points, for the shadow it draws (`shadow-menu`
/// reaches about 16 points below a menu).
const MARGIN: f32 = 24.0;

/// Whether anchored overlays open in a surface of their own: always in a shell surface, and in a
/// window with the switch, read once. On our desktop (Wayland popups) and on macOS (the renderer's
/// child panels).
pub(crate) fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    crate::shell::active()
        || *ON.get_or_init(|| {
            cfg!(any(target_os = "linux", target_os = "macos")) && std::env::var("KIT_OVERLAY_SURFACES").is_ok_and(|v| v == "1")
        })
}

/// Whether to print when each overlay's first frame is out (the spike's measurement).
fn tracing() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("KIT_OVERLAY_TRACE").is_ok_and(|v| v == "1"))
}

/// The trace's line for a finished popup, as it starts its stay and as it ends (KIT_OVERLAY_TRACE).
fn trace_finished(node: NodeId, what: &str) {
    if tracing() {
        eprintln!("kit: overlay-{what} id={node} wall={:.1}", crate::now_ms());
    }
}

/// What the view asked for in its last run: an anchored overlay and its element.
struct Wanted {
    /// The key of the element it is anchored to.
    anchor: String,
    /// The overlay it is inside, when that one goes to a popup: it opens in that popup.
    parent: Option<NodeId>,
    overlay: Overlay,
    content: El,
    /// Its element has an exit: the compositor shows it leaving (popup_exit.rs).
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    leaves: bool,
    /// A menu or a select's list, which the screen may shorten on either axis, and the heights it
    /// may then take (`overlay::step_down`).
    list: Option<[f32; 2]>,
    /// The corners its blur is told with, if its element is a material (material.rs).
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    corner: Option<i32>,
    /// Laying its content out asks for the window's state (`needs_state`).
    needs_state: bool,
    /// A password field is in it: in a popup, the popup stays out of captures (capture.rs).
    has_secret: bool,
}

/// The wake that ends a finished popup's stay (`State::finishing`).
const FINISHING: WakeKey = WakeKey::new(u64::from_le_bytes(*b"kit-fini"));

/// An overlay shown in a popup.
struct Shown {
    popup: PopupId,
    /// The placement last asked for, to move the popup only when it changes.
    asked: PopupPlacement,
    /// Its content's size, in points: its own runtime's layout (P3), then the popup's.
    size: [f32; 2],
    /// The shadow's margin round the content in the popup's surface, in points.
    margin: f32,
    /// The content's height as the display server last gave it, when shorter than asked: the
    /// content is held to it, and scrolls (`fit`).
    held: Option<f32>,
    /// How long it stays drawn once it goes (`exit-delay-*`), as its last view had it.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    lingers: f32,
    /// The compositor was told that it has done its work (`popup_exit::finish`).
    is_finished: bool,
}

#[derive(Default)]
struct State {
    host: Option<PopupHost>,
    wanted: HashMap<NodeId, Wanted>,
    shown: HashMap<NodeId, Shown>,
    /// Each wanted overlay's anchor: in window points, or in its parent popup's content points
    /// for one inside another.
    anchors: HashMap<NodeId, [f32; 4]>,
    /// The window's size at its last view, in points.
    window: (f32, f32),
    /// When each overlay was first wanted, until its first frame is out (KIT_OVERLAY_TRACE).
    since: HashMap<NodeId, Instant>,
    /// The overlays whose first window frame, since the view asked for them, was traced.
    framed: std::collections::HashSet<NodeId>,
    /// Overlays drawn in the window waiting for their first frame (KIT_OVERLAY_TRACE).
    in_window: Vec<(NodeId, Instant)>,
    /// The in-window overlays of the last build and of this one (KIT_OVERLAY_TRACE).
    window_last: std::collections::HashSet<NodeId>,
    window_now: std::collections::HashSet<NodeId>,
    /// The overlays for whose popup the window has given up the keyboard, and those whose popup
    /// never will have it: refused, dismissed, or drawn in the window after all (`opening`).
    keyed: std::collections::HashSet<NodeId>,
    failed: std::collections::HashSet<NodeId>,
    /// Popups whose overlays are gone and that are drawn until then (`popup_exit::finish`): a
    /// chosen menu's blink. Another popup's opening takes them at once.
    finishing: Vec<(NodeId, PopupId, Instant)>,
    /// One waits to be opened with the window's state lent (`needs_state`): the next poll does.
    is_waiting_for_state: bool,
}

impl State {
    /// Dismisses the finished popups that are due by `until`.
    fn end_finished(&mut self, at: Slot, until: Option<Instant>) {
        let Some(host) = self.host.as_mut() else { return };
        self.finishing.retain(|&(node, popup, due)| {
            let stays = until.is_some_and(|t| due > t);
            if !stays {
                crate::material::popup_gone(at, node);
                host.dismiss(popup, PopupDismissReason::Programmatic);
                trace_finished(node, "finished");
            }
            stays
        });
    }
}

/// The popups of one window, or of one shell surface.
struct Popups {
    /// What they hang from.
    at: Slot,
    state: RefCell<State>,
    /// The popup overlay each node is inside (its own node included). Kept across views: a
    /// subtree the view reuses (its memo) is not walked again, so only the nodes built are
    /// updated, and those gone from the tree are dropped (`after_build`).
    owners: RefCell<HashMap<NodeId, NodeId>>,
    /// Sizes the popups' own layouts reported, and anchors their watches found (with the
    /// overlay each is inside), not yet applied: a layout can run while the state is borrowed
    /// (the host steps a popup's runtime) or while the host is out being polled.
    laid: RefCell<Vec<(NodeId, [f32; 2])>>,
    #[allow(clippy::type_complexity, reason = "read once, in the order it was reported")]
    anchored: RefCell<Vec<(NodeId, Option<NodeId>, [f32; 4])>>,
    /// Something was reported since the popups last followed.
    is_dirty: Cell<bool>,
    /// What the app asked of nodes in popups' overlays, each with its overlay, in the order asked,
    /// until it is done on that popup's own tx (`route`), and whether a blur was asked.
    asked: RefCell<Vec<(NodeId, Effect)>>,
    is_blur_asked: Cell<bool>,
    /// The window the popups hang from, to wake its loop: a popup's new content is laid out, and
    /// what a layout reported is followed, only at the window's next poll. None for a shell surface,
    /// whose poll is asked for as an update (`poll_soon`).
    window: RefCell<Option<WindowHandle>>,
    /// Whether the window holds the keyboard itself (not one of its popups), as it last said.
    is_focused: Cell<bool>,
    /// When the window last took the keyboard (KIT_OVERLAY_TRACE): the frames drawn soon after
    /// are traced, to see what a press that gives the focus waits for.
    focused_at: Cell<Option<Instant>>,
    /// The modal overlay whose popup is open, as the other shell surfaces were last told
    /// (`tell_others`): a press on any of them closes it.
    open: Cell<Option<NodeId>>,
    /// The keys pressed at the window that went to a menu still opening, whose release goes with
    /// them.
    taken: RefCell<Vec<rune::Key>>,
}

thread_local! {
    /// The overlay whose popup's content is being laid out to be measured (`open_fitted`).
    static MEASURING: Cell<Option<NodeId>> = const { Cell::new(None) };
    /// Who took the focus in a popup that was only measured (`is_focus_told`): by window, node and
    /// whether it is the focus within, the overlay measured.
    static MEASURED_FOCUS: RefCell<HashMap<(Slot, NodeId, bool), NodeId>> = RefCell::new(HashMap::new());
    static ALL: RefCell<HashMap<Slot, Rc<Popups>>> = RefCell::new(HashMap::new());
    /// Whose view is running, or ran last.
    static BUILT_FOR: Cell<Slot> = const { Cell::new(OWN_WINDOW) };
    /// The overlays being built, outermost first, each with whether it goes to a popup, and whether
    /// its element there is a material.
    static BUILDING: RefCell<Vec<(NodeId, bool, bool)>> = const { RefCell::new(Vec::new()) };
    /// Whether the compositor draws the blur behind popups, in the view running or run last.
    static BLURRED: Cell<bool> = const { Cell::new(false) };
}

impl Popups {
    fn new(at: Slot) -> Rc<Popups> {
        Rc::new(Popups {
            at,
            state: RefCell::default(),
            owners: RefCell::default(),
            laid: RefCell::default(),
            anchored: RefCell::default(),
            is_dirty: Cell::new(false),
            asked: RefCell::default(),
            is_blur_asked: Cell::new(false),
            window: RefCell::new(None),
            // A shell surface has it only once it is told so (`parent_focus`): a bar never is.
            is_focused: Cell::new(!crate::shell::active()),
            focused_at: Cell::new(None),
            open: Cell::new(None),
            taken: RefCell::default(),
        })
    }

    /// The window's loop runs its poll again soon (`poll`, which then follows what was reported).
    fn wake(&self) {
        match self.window.borrow().as_ref() {
            Some(w) => w.wake_app(),
            None => poll_soon(self.at),
        }
    }
}

/// The popups of `at`: with no host, so none, for a window or a shell surface that is not there.
fn of(at: Slot) -> Rc<Popups> {
    ALL.with(|all| all.borrow().get(&at).cloned().unwrap_or_else(|| Popups::new(at)))
}

/// The popups of the window or shell surface whose view is running.
fn now() -> Rc<Popups> {
    of(BUILT_FOR.get())
}

/// The popups are polled with the state of the window or shell surface they hang from, as an update
/// of it: a wake alone runs nothing until the window's next frame, and one that is hidden has none.
fn poll_soon(at: Slot) {
    if let Some(d) = crate::drawers::of_slot(at) {
        d.update_if(poll);
    }
}

/// Where each node drawn in a popup has its points: which popup overlay it is in (from the last
/// view), and that overlay's frame. Read from any thread (a request for a rect is answered off
/// the window's).
#[derive(Default)]
struct Frames {
    owners: HashMap<NodeId, NodeId>,
    /// Each shown overlay's content origin in the window, in points, and its surface's margin.
    frames: HashMap<NodeId, ([f32; 2], f32)>,
}

/// Of each window, or shell surface.
fn frames() -> std::sync::MutexGuard<'static, HashMap<Slot, Frames>> {
    static F: OnceLock<Mutex<HashMap<Slot, Frames>>> = OnceLock::new();
    F.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

/// A point of a popup's surface in its window's points: the surface's content lies `margin` in
/// from its corner, and the window has that content's corner at `origin`. The one place where a
/// point changes its frame of reference.
fn surface_to_window(origin: [f32; 2], margin: f32, p: [f32; 2]) -> [f32; 2] {
    [origin[0] + p[0] - margin, origin[1] + p[1] - margin]
}

/// Node `id`'s point `p`, in window points: moved out of its popup's surface when it is drawn
/// in one.
pub(crate) fn point_in_window(id: NodeId, p: [f32; 2]) -> [f32; 2] {
    match frames().values().find_map(|f| f.owners.get(&id).and_then(|o| f.frames.get(o))) {
        Some(&(origin, margin)) => surface_to_window(origin, margin, p),
        None => p,
    }
}

/// Node `id`'s drawn rect, in window points.
pub(crate) fn rect_in_window(id: NodeId, r: [f32; 4]) -> [f32; 4] {
    let [x, y] = point_in_window(id, [r[0], r[1]]);
    [x, y, r[2], r[3]]
}

/// The view starts building node `id`, an overlay when `o` is given (view.rs).
pub(crate) fn enter(h: &Host, id: NodeId, o: Option<&Overlay>, env: &Env) {
    if let Some(o) = o {
        let popup = wants(o);
        let is_material = popup && corner(h, id, env).is_some();
        BUILDING.with(|b| b.borrow_mut().push((id, popup, is_material)));
    }
    // Inside a popup's overlay: its points are that popup's; outside, the window's.
    let owner = building_in().map(|(o, _)| o);
    let popups = now();
    let mut owners = popups.owners.borrow_mut();
    match owner {
        Some(owner) => owners.insert(id, owner),
        None => owners.remove(&id),
    };
}

/// Whether node `id` is drawn in a popup, whose focus and selection are its own runtime's.
pub(crate) fn holds(id: NodeId) -> bool {
    ALL.with(|all| all.borrow().values().any(|p| p.owners.borrow().contains_key(&id)))
}

/// The popup overlay being built in, and whether its element is a material.
fn building_in() -> Option<(NodeId, bool)> {
    BUILDING.with(|b| b.borrow().last().filter(|(_, popup, _)| *popup).map(|(o, _, is_material)| (*o, *is_material)))
}

fn corner(h: &Host, id: NodeId, env: &Env) -> Option<i32> {
    crate::material::popup_corner(&h.overrides().effective_style(&h.tree(), id, env).0)
}

/// What an open popup holds, for the inspect tree.
pub(crate) struct Held {
    /// The window or shell surface it hangs from.
    pub at: Slot,
    /// That shell surface's name; none for a window.
    pub surface: Option<String>,
    /// The key of the element it opened from.
    pub anchor: String,
    /// Where its surface's corner is, in window points.
    pub origin: [f32; 2],
    /// Its accessibility tree, as the renderer writes a window's.
    pub tree: String,
}

/// The open popups of every window, or shell surface, a popup before those that opened from
/// inside it. On the thread that holds the tree.
pub(crate) fn held() -> Vec<Held> {
    let mut all: Vec<Rc<Popups>> = ALL.with(|all| all.borrow().values().cloned().collect());
    all.sort_unstable_by_key(|p| p.at);
    all.iter().flat_map(|p| held_by(p)).collect()
}

fn held_by(popups: &Popups) -> Vec<Held> {
    let surface = crate::shell::name_of(popups.at);
    let s = &mut *popups.state.borrow_mut();
    let Some(host) = s.host.as_mut() else { return Vec::new() };
    let mut held = Vec::new();
    for popup in host.live_ids() {
        let Some((id, _)) = s.shown.iter().find(|(_, sh)| sh.popup == popup) else { continue };
        let place = frames().get(&popups.at).and_then(|f| f.frames.get(id).copied());
        if let (Some(w), Some((origin, margin)), Some(tree)) = (s.wanted.get(id), place, host.accessibility_json(popup)) {
            held.push(Held { at: popups.at, surface: surface.clone(), anchor: w.anchor.clone(), origin: surface_to_window(origin, margin, [0.0; 2]), tree });
        }
    }
    held
}

/// Presses the element keyed `key` in the topmost popup of `at` that holds it, or gives it the
/// focus. Whether it took that; `None` when no popup holds it. On the thread that holds the tree.
pub(crate) fn act(at: Slot, key: &str, action: kit_core::inspect::Action) -> Option<bool> {
    let popups = of(at);
    let took = popups.state.borrow_mut().host.as_mut().and_then(|host| {
        host.live_ids().into_iter().rev().find_map(|popup| match action {
            kit_core::inspect::Action::Press => host.press_element(popup, key),
            kit_core::inspect::Action::Focus => host.focus_element(popup, key),
        })
    });
    if took == Some(true) {
        poll_soon(at);
    }
    took
}

/// Whether what is being built goes to a popup, and if so whether the compositor blurs behind it.
/// A popup's surface has nothing under it, so the renderer's blur there blurs nothing, and without the
/// compositor's what is behind the popup would show through sharp: a material is then painted
/// opaque (paint.rs).
pub(crate) fn blur_behind() -> Option<bool> {
    building_in().map(|(_, is_material)| is_material && BLURRED.get())
}

/// What the view's memos are told of popups: whether theirs paint the translucent form.
pub(crate) fn is_blurred() -> bool {
    BLURRED.get()
}

/// The view has built the node `enter` was given.
pub(crate) fn leave(o: Option<&Overlay>) {
    if o.is_some() {
        BUILDING.with(|b| b.borrow_mut().pop());
    }
}

/// The window is made with the switch off: said only when traced, for the checks
/// (test/overlay_surfaces.py), which need the trace this feature prints on either path.
pub(crate) fn built_in_but_off() {
    if tracing() {
        eprintln!("kit: overlays in surfaces of their own: off (built in; KIT_OVERLAY_SURFACES=1 turns them on)");
    }
}

/// The window `slot` is made: its popups hang from it.
pub(crate) fn bind(slot: Slot, window: &WindowHandle) {
    let mut host = PopupHost::new();
    host.set_settings(crate::platform::popup_settings());
    host.bind_window(window.clone());
    host.set_waker(move || poll_soon(slot));
    host.set_accessibility_waker(move || poll_soon(slot));
    eprintln!("kit: overlays in surfaces of their own: on (native popups here: {})", host.is_native_supported());
    let popups = ALL.with(|all| all.borrow_mut().entry(slot).or_insert_with(|| Popups::new(slot)).clone());
    popups.state.borrow_mut().host = Some(host);
    *popups.window.borrow_mut() = Some(window.clone());
}

/// Shell surface `slot` is made, and drawn by `overlay`: its popups hang from the layer surface of
/// that, a new one each time it is shown, so this is said once, before the first.
pub(crate) fn bind_shell(slot: Slot, overlay: &OverlayHandle<Host>) {
    let mut host = PopupHost::new();
    host.set_settings(crate::platform::popup_settings());
    host.bind_overlay(overlay);
    host.set_waker(move || poll_soon(slot));
    host.set_accessibility_waker(move || poll_soon(slot));
    let popups = Popups::new(slot);
    popups.state.borrow_mut().host = Some(host);
    ALL.with(|all| all.borrow_mut().insert(slot, popups));
}

/// Whether `o` opens in a popup: an overlay placed against a node or a point (a context menu)
/// that lets the pointer in, while the switch is on and the window has a popup host.
pub(crate) fn wants(o: &Overlay) -> bool {
    // One that stays inside a part of the window is the window's own to draw.
    enabled() && (o.anchor.is_some() || o.at.is_some()) && !o.passive && o.within.is_none() && now().state.borrow().host.is_some()
}

/// Before the view builds the tree. What it asks for is not gathered from scratch: a subtree the
/// view reuses (its memo, view.rs `build`) does not call `want` again for the overlays in it, which
/// stay wanted while their nodes are in the tree with their overlay (`after_build`).
pub(crate) fn before_build(h: &Host) {
    BUILT_FOR.set(h.slot);
    BLURRED.set(enabled() && crate::material::popups_blurred(h.slot));
    // A window's are kept from its first view on, with a host or none: an overlay drawn in the window is
    // traced from the view to the frame that shows it (`note_in_window`, `frame_drawn`).
    if !crate::shell::active() {
        ALL.with(|all| {
            all.borrow_mut().entry(h.slot).or_insert_with(|| Popups::new(h.slot));
        });
    }
    let popups = now();
    let s = &mut *popups.state.borrow_mut();
    s.window_last = std::mem::take(&mut s.window_now);
}

/// Whether node `id` is still an overlay that goes to a popup, in the window's or the shell surface's
/// part of the tree.
fn still_wanted(h: &Host, id: NodeId) -> bool {
    h.tree().nodes.get(&id).and_then(|n| n.props.overlay.as_ref()).is_some_and(|o| {
        enabled() && (o.anchor.is_some() || o.at.is_some()) && !o.passive
    }) && h.tree().root_of(id).is_some_and(|root| h.draws(root))
}

/// The overlay that goes to a popup and holds node `id`: the innermost one, `id` itself counted.
/// None for what is drawn in the window.
fn popup_of(h: &Host, id: NodeId) -> Option<NodeId> {
    let popups = of(h.slot);
    // The host is out while the popups are polled; what is shown says that there are popups then.
    if !enabled() || !popups.state.try_borrow().is_ok_and(|s| s.host.is_some() || !s.shown.is_empty()) {
        return None;
    }
    let mut at = id;
    loop {
        if still_wanted(h, at) && !popups.state.borrow().failed.contains(&at) {
            return Some(at);
        }
        let parent = h.tree().nodes.get(&at)?.parent;
        if parent == at {
            return None;
        }
        at = parent;
    }
}

/// Takes an effect of a batch for the popup its node is in: the window's tx has no such node, so
/// it is held and done on the popup's own (`run_asked`). Gives back what is the window's. Among
/// the requests for the focus the last one asked wins, wherever each was to go (T2217).
///
/// What only asks, and moves nothing (`FocusPlace`, `PresentedIn`), stays with the window: a menu's
/// choice uses the place of its row as "a frame is drawn" (`afterDrawn`).
pub(crate) fn route(h: &Host, fx: Effect) -> Option<Effect> {
    let find = |key: &str| h.tree().find_key_in(h.root, key);
    let node = match &fx {
        Effect::Focus(key) | Effect::Reveal(key, _) | Effect::Fling(key, _) => find(key),
        Effect::ScrollTo(_, id, ..) | Effect::Show(_, id, ..) | Effect::Follow(_, id) => Some(*id),
        Effect::InsertText(id, _) | Effect::Edit(id, _) => Some(*id),
        // Not `FocusPlace` or `PresentedIn`: they ask and move nothing, and a choice waits for the
        // window's own answer to the first as its sign that a frame is drawn (`afterDrawn`): from
        // a popup it came at another time, and what was copied then was lost.
        Effect::FocusFirst(id, _) => Some(*id),
        // Every popup that has the focus loses it, and nothing held takes it after.
        Effect::Blur => {
            drop_held_focus(h.slot);
            // The window's own is taken as ever.
            let popups = of(h.slot);
            if popups.state.try_borrow().is_ok_and(|s| !s.shown.is_empty()) {
                popups.is_blur_asked.set(true);
                popups.wake();
                poll_soon(h.slot);
            }
            None
        }
        // What is open in popups of their own, and the window as ever.
        Effect::Rest => {
            let shown: Vec<NodeId> = of(h.slot).state.try_borrow().map(|s| s.shown.keys().copied().collect()).unwrap_or_default();
            for overlay in shown {
                ask(h.slot, overlay, Effect::Rest);
            }
            None
        }
        _ => None,
    };
    let is_focus = matches!(fx, Effect::Focus(_) | Effect::FocusFirst(..));
    if is_focus {
        drop_held_focus(h.slot);
    }
    match node.and_then(|id| popup_of(h, id)) {
        Some(overlay) => {
            ask(h.slot, overlay, fx);
            None
        }
        None => Some(fx),
    }
}

fn ask(at: Slot, overlay: NodeId, what: Effect) {
    let popups = of(at);
    popups.asked.borrow_mut().push((overlay, what));
    popups.wake();
    poll_soon(at);
}

/// The requests for the focus still held are dropped: a later one, or a blur, replaces them.
fn drop_held_focus(at: Slot) {
    let popups = of(at);
    let (focus, others): (Vec<_>, Vec<_>) = std::mem::take(&mut *popups.asked.borrow_mut())
        .into_iter()
        .partition(|(_, fx)| matches!(fx, Effect::Focus(_) | Effect::FocusFirst(..)));
    *popups.asked.borrow_mut() = others;
    crate::host::unanswered(focus.into_iter().map(|(_, fx)| fx).collect());
}

/// Does what was held for popups that are open, each on its own tx. What is for one not open yet
/// is kept; for one that is gone, dropped, and answered where the app waits for an answer; for
/// one drawn in the window after all, done on the window's.
fn run_asked(h: &mut Host, popups: &Popups, tx: &mut Tx) {
    let is_blur = popups.is_blur_asked.take();
    if !is_blur && popups.asked.borrow().is_empty() {
        return;
    }
    let Some(mut host) = popups.state.borrow_mut().host.take() else { return };
    if is_blur {
        // Nothing for one without the focus.
        let shown: Vec<PopupId> = popups.state.borrow().shown.values().map(|sh| sh.popup).collect();
        for popup in shown {
            host.update_popup_tx(popup, |tx| tx.blur());
        }
    }
    let asked = std::mem::take(&mut *popups.asked.borrow_mut());
    let mut kept = Vec::new();
    let mut is_done = is_blur;
    for (overlay, what) in asked {
        let (popup, is_in_window) = {
            let s = popups.state.borrow();
            (s.shown.get(&overlay).map(|sh| sh.popup), s.failed.contains(&overlay))
        };
        match popup {
            Some(popup) => {
                is_done = true;
                host.update_popup_tx(popup, |tx| match what {
                    // Once shown: its content may not have been given to the popup yet.
                    Effect::Focus(key) => {
                        let ring = tx.focus_visible();
                        tx.focus_when_shown(key, ring);
                    }
                    fx => h.effect(fx, tx),
                });
            }
            None if is_in_window => h.effect(what, tx),
            None if still_wanted(h, overlay) => kept.push((overlay, what)),
            None => crate::host::unanswered(vec![what]),
        }
    }
    // What was asked meanwhile comes after what is kept.
    let mut held = popups.asked.borrow_mut();
    kept.append(&mut held);
    *held = kept;
    drop(held);
    popups.state.borrow_mut().host = Some(host);
    // The popup commits it at its next poll.
    if is_done {
        popups.wake();
        poll_soon(popups.at);
    }
}

/// The overlay `id`, built as `content` (with its `modal` behavior), goes to a popup placed
/// against the element keyed `anchor` (its node, or a point's stand-in). Returns what stays where
/// the overlay would be drawn: `watch`, a zero-size element placed against the anchor as the
/// overlay would be, drawn nothing of and taking no input, whose layout says where the anchor is.
/// For one inside another popup's overlay, the watch is laid out in that popup.
pub(crate) fn want(id: NodeId, o: &Overlay, anchor: String, content: El, watch: El, list: Option<[f32; 2]>) -> El {
    // Inside an overlay that goes to a popup: built by `child` for that overlay's content.
    let parent = building_in().map(|(p, _)| p);
    // A popup of the window takes the keyboard as it opens (`spec`), modal or not: a menu is not
    // modal while the press that opened it is held (menu-hold.ts), and with nothing in its popup
    // focused until it was, a key pressed just after it showed was lost (T1584).
    let content = if parent.is_none() && !o.modal { content.autofocus() } else { content };
    let popups = now();
    {
        let mut s = popups.state.borrow_mut();
        if tracing() && !s.shown.contains_key(&id) && !s.since.contains_key(&id) {
            s.since.insert(id, Instant::now());
            eprintln!("kit: overlay-step id={id} view ms=0.00 wall={:.1}", crate::now_ms());
        }
        s.wanted.insert(id, Wanted { anchor: anchor.clone(), parent, overlay: o.clone(), content, leaves: false, list, corner: None, needs_state: false, has_secret: false });
    }
    let (at, key) = (popups.at, anchor);
    let opener = o.opener.clone();
    watch.inert().on_layout_any(move |_r, tx: &mut Tx| {
        // Where the anchor is, after this layout: in the window, or in the parent's popup. The
        // popup opens, or moves, from here: the view does not run again for a layout.
        let opener = opener.clone().unwrap_or_else(|| key.clone());
        // Asked here: what `read_layout` runs is told of no focus, whatever has it.
        let is_nowhere = tx.focused().is_none();
        tx.read_layout(key.clone(), move |h: &mut Host, rect: Option<[f32; 4]>, tx: &mut Tx| {
            // A press on what opens a menu leaves the focus where it is (view.rs). With the focus
            // nowhere, that element takes it, to have it once the menu has closed.
            if is_nowhere && h.opens_menu(&opener) {
                tx.focus(opener.clone(), false);
            }
            // Followed at the window's next poll, not here: a popup opened from inside the
            // window's layout was asked for only after the next input arrived, seconds later, and
            // the display server then refused its grab (T535, run 20261222-224936-4987).
            if let Some(r) = rect {
                let popups = of(at);
                popups.anchored.borrow_mut().push((id, parent, r));
                popups.is_dirty.set(true);
                popups.wake();
            }
            tx.live_only();
        });
        tx.live_only();
    })
}

/// The popups follow what was reported since they last did, when the state is free and the host
/// is in: not while the host steps a popup (whose layout runs then), which `poll` makes up for.
fn follow(popups: &Popups) {
    let is_deferred = || {
        let Ok(mut s) = popups.state.try_borrow_mut() else { return popups.is_dirty.get() };
        if s.host.is_none() {
            return popups.is_dirty.get();
        }
        if popups.is_dirty.take() {
            apply(popups, &mut s);
            if tracing() {
                let ids: Vec<NodeId> = s.wanted.keys().copied().collect();
                let shown: Vec<NodeId> = s.shown.keys().copied().collect();
                eprintln!("kit: overlay-follow wanted={ids:?} shown={shown:?} wall={:.1}", crate::now_ms());
            }
            sync(popups, &mut s, true, false);
        }
        false
    };
    // Not now: at the window's next poll, which is asked for.
    if is_deferred() {
        if tracing() {
            eprintln!("kit: overlay-follow deferred wall={:.1}", crate::now_ms());
        }
        popups.wake();
    }
}

/// What the popups' layouts reported, into the state: each content's size, and each anchor (one
/// laid out in a parent's popup is in that popup's surface points: its margin comes off).
fn apply(popups: &Popups, s: &mut State) {
    for (id, size) in popups.laid.take() {
        let Some(sh) = s.shown.get_mut(&id) else { continue };
        // Held to the height it was given, it reports that height: its own stays as it was.
        if sh.held.is_some_and(|h| (size[1] - h).abs() <= 0.5) {
            continue;
        }
        if (sh.size[0] - size[0]).abs() > 0.5 || (sh.size[1] - size[1]).abs() > 0.5 {
            sh.size = size;
            if tracing() {
                eprintln!("kit: overlay-step id={id} resized={}x{}", size[0], size[1]);
            }
        }
    }
    for (id, parent, r) in popups.anchored.take() {
        let r = match parent {
            Some(p) => match s.shown.get(&p) {
                Some(sh) => [r[0] - sh.margin, r[1] - sh.margin, r[2], r[3]],
                None => continue,
            },
            None => r,
        };
        if s.anchors.insert(id, r) != Some(r)
            && let Some(t) = s.since.get(&id).filter(|_| tracing())
        {
            eprintln!("kit: overlay-step id={id} anchored ms={:.2} wall={:.1}", t.elapsed().as_secs_f64() * 1e3, crate::now_ms());
        }
    }
}

/// An overlay is drawn in the window in this build (KIT_OVERLAY_TRACE): a new one's first frame
/// is timed.
pub(crate) fn note_in_window(id: NodeId) {
    if !tracing() {
        return;
    }
    let popups = now();
    let s = &mut *popups.state.borrow_mut();
    s.window_now.insert(id);
    if !s.window_last.contains(&id) {
        eprintln!("kit: overlay-step id={id} view ms=0.00 wall={:.1}", crate::now_ms());
        s.in_window.push((id, Instant::now()));
    }
}

/// A frame was drawn in the window `slot` (lib.rs's frame hook).
pub(crate) fn frame_drawn(slot: Slot, f: &rune::FrameEncoded) {
    if !tracing() {
        return;
    }
    // Every frame the window drew: when, how long it took, and what for (the press to the
    // menu's first frame, split: T535).
    let popups = of(slot);
    let since = popups.focused_at.get().map_or(-1.0, |t| t.elapsed().as_secs_f64() * 1e3);
    eprintln!(
        "kit: overlay-window-frame after-focus ms={since:.2} took={:.2} present={:.2} update={:.2} encode={:.2} path={:?} pacing={:?} input={:.2} wall={:.1}",
        f.started().map_or(-1.0, |s| f.at().saturating_duration_since(s).as_secs_f64() * 1e3),
        f.present_returned().map_or(-1.0, |p| p.saturating_duration_since(f.at()).as_secs_f64() * 1e3),
        f.update_ms().unwrap_or(-1.0),
        f.encode_ms().unwrap_or(-1.0),
        f.exec_path(),
        f.pacing_code(),
        f.input_to_frame().map_or(-1.0, |d| d.as_secs_f64() * 1e3),
        crate::now_ms()
    );
    let s = &mut *popups.state.borrow_mut();
    for (id, t) in s.in_window.drain(..) {
        eprintln!("kit: overlay-first-frame path=window id={id} ms={:.2} wall={:.1}", t.elapsed().as_secs_f64() * 1e3, crate::now_ms());
    }
    // The popup path: the window's first frame since the view asked for the overlay.
    s.framed.retain(|id| s.since.contains_key(id));
    for (id, t) in &s.since {
        if !s.shown.contains_key(id) && s.framed.insert(*id) {
            eprintln!("kit: overlay-step id={id} window-frame ms={:.2}", t.elapsed().as_secs_f64() * 1e3);
        }
    }
}

fn edges(side: Side, align: Align) -> (PopupAnchorEdge, PopupGravity) {
    use PopupAnchorEdge as A;
    use PopupGravity as G;
    // Start and end are left and right while text runs left to right (D75; right to left, Q86).
    match (side, align) {
        (Side::Bottom, Align::Start) => (A::BottomLeft, G::BottomRight),
        (Side::Bottom, Align::Center) => (A::Bottom, G::Bottom),
        (Side::Bottom, Align::End) => (A::BottomRight, G::BottomLeft),
        (Side::Top, Align::Start) => (A::TopLeft, G::TopRight),
        (Side::Top, Align::Center) => (A::Top, G::Top),
        (Side::Top, Align::End) => (A::TopRight, G::TopLeft),
        (Side::End, Align::Start) => (A::TopRight, G::BottomRight),
        (Side::End, Align::Center) => (A::Right, G::Right),
        (Side::End, Align::End) => (A::BottomRight, G::TopRight),
        (Side::Start, Align::Start) => (A::TopLeft, G::BottomLeft),
        (Side::Start, Align::Center) => (A::Left, G::Left),
        (Side::Start, Align::End) => (A::BottomLeft, G::TopLeft),
    }
}

/// The side of its anchor an overlay is asked to open on: its own; or above, for one that would open
/// below a surface at the bottom of the display (`is_at_bottom`), where the display server would turn
/// it round. It turns it wrong where the anchor is as tall as its surface: the protocol wants an anchor
/// inside its parent, so the gap past it goes as an offset, which is not turned round, and the overlay
/// would cover its anchor by the gap.
fn side(o: &Overlay, anchor: [f32; 4], window: (f32, f32), is_at_bottom: bool) -> Side {
    let has_no_room = anchor[1] + anchor[3] + o.gap > window.1;
    if is_at_bottom && o.side == Side::Bottom && has_no_room { Side::Top } else { o.side }
}

/// Where the overlay is asked to go: on `side` of its anchor's rect in its parent (the window, or the
/// popup it opens in), flipping on that side's axis and sliding along the other, shortened on that
/// side's axis with `fit`.
fn placement(o: &Overlay, side: Side, anchor: [f32; 4], size: [f32; 2], window: (f32, f32), is_list: bool) -> PopupPlacement {
    let (edge, gravity) = edges(side, o.align);
    let vertical = matches!(side, Side::Top | Side::Bottom);
    let mut c = PopupConstraintAdjustment::NONE;
    c = c.set(if vertical { PopupConstraintAdjustment::FLIP_Y } else { PopupConstraintAdjustment::FLIP_X }, true);
    c = c.set(if vertical { PopupConstraintAdjustment::SLIDE_X } else { PopupConstraintAdjustment::SLIDE_Y }, true);
    if o.fit {
        c = c.set(if vertical { PopupConstraintAdjustment::RESIZE_Y } else { PopupConstraintAdjustment::RESIZE_X }, true);
    }
    // Longer than the screen: shortened, and what is in it scrolls.
    if is_list {
        c = c.set(PopupConstraintAdjustment::RESIZE_Y, true);
    }
    // A gap below zero (a submenu overlapping its menu) is not a positioner's gap, which must
    // not be negative: the anchor's rect is narrowed by it on both sides of that axis instead, so
    // that the overlap is kept on whichever side the popup is flipped to.
    let mut anchor = anchor;
    let gap = o.gap.max(0.0);
    let inset = (-o.gap).max(0.0);
    if inset > 0.0 {
        let (at, len) = if vertical { (1, 3) } else { (0, 2) };
        let d = inset.min(anchor[len] / 2.0);
        anchor[at] += d;
        anchor[len] -= 2.0 * d;
    }
    let (gx, gy) = if vertical { (0.0, gap) } else { (gap, 0.0) };
    PopupPlacement::new(PopupAnchorRect::from_array(anchor), (size[0].max(1.0), size[1].max(1.0)))
        .anchor(edge)
        .gravity(gravity)
        .gap_xy(gx, gy)
        .constraints(c)
        .reactive(true)
        .parent_size(window.0, window.1)
}

/// A press on one of our windows closes a popup through the catcher there (`after_build`), in the
/// order the press came, as inside the window. The popup host's own outside click closes it as
/// the press arrives, ahead of presses held for the app's answer: the catcher is then gone when
/// this one is let through, and it reaches what was under it. So an app that is stuck keeps its
/// menu (presses are dropped while the window is drawn busy) until it answers, or until a press
/// on another app's window. Wayland only: elsewhere the press may reach the popup's host alone.
fn closes_in_order() -> bool {
    cfg!(target_os = "linux") && ["WAYLAND_DISPLAY", "WAYLAND_SOCKET"].iter().any(|v| std::env::var_os(v).is_some())
}

/// How an overlay's popup is asked for, at `asked`: of the window, with a grab, or of its
/// parent's popup, without one (its parent keeps the keys).
fn spec(o: &Overlay, asked: PopupPlacement, parent: Option<PopupId>) -> PopupSpec {
    let spec = match parent {
        Some(p) => PopupSpec::new(asked).parent(PopupParent::Popup(p)).grab(PopupGrabPolicy::None),
        // Not by `o.modal`: a menu held open from its trigger becomes modal on the release.
        None => PopupSpec::new(asked).grab(PopupGrabPolicy::PreferGrab).dismiss_on_outside_click(o.passive || !closes_in_order()),
    };
    spec.dismiss_on_escape(false)
        .native_shadow(false)
        .shadow_insets(MARGIN)
        .return_focus_on_dismiss(o.restore)
}

/// The largest a popup is measured at before it opens, in points: past its window, within any
/// screen (the compositor shortens it to the usable area, and `fit` lets it scroll).
const FITTED_MAX: (f32, f32) = (2048.0, 2048.0);

/// What a popup draws: the overlay's element `margin` in from the surface's corner (the room its
/// shadow needs) at the size it takes, held to `held` points high when the display server gave
/// it less than that, with an overlay layer of its own for what the element puts in one. Its
/// laid-out size is reported for the overlay `id` of `at` (`apply`).
/// `is_first`: the element of a popup being opened, whose size the display server has not answered
/// yet. It is held to its surface by the layout itself, so that the frame drawn as the answer comes
/// is already shortened; it reports no size, which is the one it was opened at.
fn root(at: Slot, id: NodeId, content: El, margin: f32, held: Option<f32>, corner: Option<i32>, is_first: bool) -> El {
    #[cfg(not(target_os = "linux"))]
    let _ = corner;
    let content = match held {
        Some(h) => content.max_h(h),
        None if is_first => content.shrink().min_h(0.0),
        None => content,
    };
    let bottom = is_first.then_some(margin);
    let fit = el().key("kit-popup-content").pin(Some(margin), Some(margin), None, bottom);
    // Around the content, so that what is told is its size and not the room's.
    let sized = col().key("kit-popup-size").shrink().min_h(0.0).child(content).on_layout_any(move |r, tx: &mut Tx| {
        // Now, in the frame that has this size, so that its commit carries it.
        #[cfg(target_os = "linux")]
        crate::material::popup_laid(at, id, margin, [r[2], r[3]], corner);
        let popups = of(at);
        if !is_first {
            popups.laid.borrow_mut().push((id, [r[2], r[3]]));
            popups.is_dirty.set(true);
            follow(&popups);
        }
        tx.live_only();
    });
    // An element's handler comes before the renderer's default button, so a Return is told only
    // where the popup has no button to take it.
    let root = el().key("kit-popup-root").w_full().h_full().on_key(move |h: &mut Host, k: &rune::KeyEvent, tx: &mut Tx| {
        if k.key == rune::Key::Enter && !has_default_button(h, id) {
            crate::keys::on_popup_return(h, id, k, tx);
        }
        false
    });
    crate::signals::notes_presses(root, false).child(fit.child(sized)).child(crate::overlay::layer())
}

/// Whether popup `id` holds a default button that Return can press: not one behind an inert or a
/// switched-off element, nor one in what opens over the popup.
fn has_default_button(h: &Host, id: NodeId) -> bool {
    let tree = h.tree();
    let mut left = vec![id];
    while let Some(next) = left.pop() {
        let Some(n) = tree.nodes.get(&next).filter(|n| next == id || n.props.overlay.is_none()) else { continue };
        if crate::view::default_button(h, next, &n.props) == Some(true) {
            return true;
        }
        if !n.props.inert && !n.props.disabled {
            left.extend(n.children.iter().copied());
        }
    }
    false
}

/// Whether a change of focus of node `id` (of what is within it, when `is_within`) is the app's to
/// hear (view.rs). A popup's content is first laid out only to be measured, takes the focus there,
/// and loses it as the popup takes the content: neither is told, so that the app hears the popup's
/// own focus, once. A loss of what did not take the focus while measured is told as any (T2043).
pub(crate) fn is_focus_told(h: &Host, id: NodeId, is_within: bool, on: bool) -> bool {
    MEASURED_FOCUS.with_borrow_mut(|measured| {
        if on && let Some(overlay) = MEASURING.get() {
            measured.retain(|&(slot, node, _), _| slot != h.slot || h.tree().nodes.contains_key(&node));
            measured.insert((h.slot, id, is_within), overlay);
            return false;
        }
        measured.remove(&(h.slot, id, is_within)).is_none() || on
    })
}

/// Whether a password field is in node `id`'s content.
fn has_secret(tree: &Tree, id: NodeId) -> bool {
    tree.nodes.get(&id).is_some_and(|n| crate::capture::is_secret(n) || n.children.iter().any(|&child| has_secret(tree, child)))
}

/// Whether the layout that opens a popup of node `id`'s content calls a handler that asks for the
/// window's state: a text field's (its text, and the focus it takes), or those of what hears of the
/// focus (view.rs), which the popup gives of itself, asked for or not. Such a popup opens only while
/// the state is lent (T2043). Read from the tree, so one in a part that is laid out only later counts
/// too.
fn needs_state(tree: &Tree, id: NodeId) -> bool {
    tree.nodes.get(&id).is_some_and(|n| {
        n.kind == Kind::Input
            || n.props.listens(listen::FOCUS)
            || n.props.listens(listen::FOCUS_WITHIN)
            || n.children.iter().any(|&child| needs_state(tree, child))
    })
}

/// Each wanted overlay whose anchor is known: its popup opened, or moved and given the view's
/// element. `opening_only`: the ones shown are moved but not given their element again (after a
/// layout, where the view has not run again). `is_lent`: the window's state is lent to the popups
/// while this runs; without it, one whose layout asks for it opens at the window's next poll.
fn sync(popups: &Popups, s: &mut State, opening_only: bool, is_lent: bool) {
    let Some(host) = s.host.as_mut() else { return };
    // A window's host read the window's scale as the window was made, before the compositor had
    // said it, and hears no more of it. Without this a popup is fitted at that scale and moved once
    // it is laid out at its own. A shell surface's host reads its overlay's at each open.
    let scale = popups.window.borrow().as_ref().and_then(WindowHandle::scale).map(|s| s as f32);
    if let Some(scale) = scale.filter(|&s| s != host.scale_factor()) {
        host.set_scale_factor(scale);
    }
    // A new content is laid out in its popup at the window's next poll, and its size followed then.
    let mut woken = false;
    let is_at_bottom = crate::shell::is_at_bottom(popups.at);
    for (&id, w) in &s.wanted {
        let Some(anchor) = s.anchors.get(&id).copied() else {
            if let Some(t) = s.since.get(&id).filter(|_| tracing() && !s.shown.contains_key(&id)) {
                eprintln!("kit: overlay-step id={id} no-anchor ms={:.2}", t.elapsed().as_secs_f64() * 1e3);
            }
            continue;
        };
        // One inside another: once its parent's popup is open, in that popup's room.
        let parent = match w.parent {
            Some(p) => match s.shown.get(&p) {
                Some(sh) => Some((sh.popup, sh.size)),
                None => {
                    if let Some(t) = s.since.get(&id).filter(|_| tracing() && !s.shown.contains_key(&id)) {
                        eprintln!("kit: overlay-step id={id} no-parent ms={:.2}", t.elapsed().as_secs_f64() * 1e3);
                    }
                    continue;
                }
            },
            None => None,
        };
        let room = parent.map_or(s.window, |(_, size)| (size[0], size[1]));
        let parent = parent.map(|(popup, _)| popup);
        let side = side(&w.overlay, anchor, room, is_at_bottom && parent.is_none());
        let Some(size) = s.shown.get(&id).map(|sh| sh.size) else {
            if w.needs_state && !is_lent {
                s.is_waiting_for_state = true;
                woken = true;
                continue;
            }
            // Not open yet: the renderer lays the content out in the popup's own runtime and
            // opens the popup at the size it takes (P3); after a layout too (a point's stand-in,
            // or an item in a parent's popup, laid out for the first time).
            {
                if let Some(t) = s.since.get(&id).filter(|_| tracing()) {
                    eprintln!("kit: overlay-step id={id} opening ms={:.2} parent={parent:?} after-layout={opening_only}", t.elapsed().as_secs_f64() * 1e3);
                }
                let spec = spec(&w.overlay, placement(&w.overlay, side, anchor, [1.0, 1.0], room, w.list.is_some()), parent);
                MEASURING.set(Some(id));
                let (outcome, fitted) = host.open_fitted(&spec, FITTED_MAX, w.content.clone());
                MEASURING.set(None);
                if !matches!(outcome, PopupOutcome::Native(_)) {
                    MEASURED_FOCUS.with_borrow_mut(|measured| measured.retain(|&(slot, ..), &mut overlay| slot != popups.at || overlay != id));
                }
                if let PopupOutcome::Native(handle) = outcome {
                    if let Some(t) = s.since.get(&id).filter(|_| tracing()) {
                        eprintln!("kit: overlay-step id={id} opened ms={:.2} fitted={}x{}", t.elapsed().as_secs_f64() * 1e3, fitted.0, fitted.1);
                    }
                    // Set the content the ordinary way every time: open_fitted installs the
                    // runtime it laid the content out in only when open() gave the id it
                    // predicted, and a popup opened under another id would otherwise show
                    // nothing. When it did install it, this only wraps the same content in the
                    // shadow's inset.
                    let margin = host.effective_shadow_insets(handle.id());
                    #[cfg(target_os = "linux")]
                    if w.leaves {
                        crate::popup_exit::tell(host, handle.id(), true);
                    }
                    let size = [fitted.0, fitted.1];
                    // Before the popup has a buffer: its first frame has the blur.
                    #[cfg(target_os = "linux")]
                    if let Some(wayland) = host.wayland_surface(handle.id()) {
                        crate::material::popup_opened(popups.at, id, wayland, margin, size, w.corner);
                    }
                    #[cfg(target_os = "linux")]
                    crate::capture::popup(popups.at, id, host.wayland_surface(handle.id()), w.has_secret);
                    host.set_content(handle.id(), root(popups.at, id, w.content.clone(), margin, None, w.corner, true));
                    let asked = placement(&w.overlay, side, anchor, size, room, w.list.is_some());
                    s.shown.insert(id, Shown { popup: handle.id(), asked, size, margin, held: None, lingers: 0.0, is_finished: false });
                    woken = true;
                } else if let PopupOutcome::FallbackInWindow(reason) = outcome {
                    s.failed.insert(id);
                    eprintln!("kit: overlay {id}: no popup ({reason:?})");
                }
            }
            continue;
        };
        let asked = placement(&w.overlay, side, anchor, size, room, w.list.is_some());
        if let Some(sh) = s.shown.get_mut(&id) {
            if sh.asked != asked {
                let _ = host.reposition(sh.popup, asked);
                sh.asked = asked;
            }
            if !opening_only {
                #[cfg(target_os = "linux")]
                crate::capture::popup(popups.at, id, host.wayland_surface(sh.popup), w.has_secret);
                host.set_content(sh.popup, root(popups.at, id, w.content.clone(), sh.margin, sh.held, w.corner, false));
                woken = true;
            }
        }
    }
    if woken {
        popups.wake();
    }
    // A wake alone runs the poll with the window's next frame: one that waits for the state to open
    // is opened as soon as this view is done (T2217).
    if s.is_waiting_for_state {
        poll_soon(popups.at);
    }
}

/// Where the overlays that stay in the window, though inside a popup's, are drawn: above what
/// catches a press outside that popup.
const ABOVE: OverlayTarget = OverlayTarget::new("kit-overlays-above");

/// The wanted overlays that are inside a popup's but anchored to a node of the window: a menu bar's
/// live areas over its titles (menuBar.tsx). In the popup they would have nothing to stand on: their
/// watch there never finds its anchor, so `sync` opens no popup for them.
fn anchored_in_window(h: &Host, s: &State, owners: &HashMap<NodeId, NodeId>) -> Vec<NodeId> {
    let in_window = |w: &Wanted| w.parent.is_some() && h.tree().find_key_in(h.root, &w.anchor).is_some_and(|a| !owners.contains_key(&a));
    let mut ids: Vec<NodeId> = s.wanted.iter().filter(|(_, w)| in_window(w)).map(|(id, _)| *id).collect();
    ids.sort_unstable();
    ids
}

/// An overlay of the window, placed as `overlay::attach` places one there.
fn in_place(w: &Wanted) -> El {
    let o = &w.overlay;
    w.content.clone().anchored(w.anchor.clone(), crate::overlay::side(o.side), crate::overlay::align(o.align), o.gap).anchored_margin(o.margin)
}

/// Tells the program's other windows, or shell surfaces, when a modal popup of this one opens, and
/// when none is open any more. The display server gives a press on them to them, as they are the same
/// program's, and leaves the popup open: so each lays a catcher over itself meanwhile (`after_build`).
fn tell_others(popups: &Popups, open: Option<NodeId>) {
    if popups.open.replace(open) != open {
        crate::drawers::redraw_others(popups.at);
    }
}

fn open_modal(s: &State) -> Option<NodeId> {
    s.wanted.iter().find(|(id, w)| w.overlay.modal && s.shown.contains_key(id)).map(|(id, _)| *id)
}

/// The modal overlay open in a popup of another window, or shell surface, than `at`.
fn open_elsewhere(at: Slot) -> Option<NodeId> {
    ALL.with(|all| all.borrow().values().filter(|p| p.at != at).find_map(|p| p.open.get()))
}

/// Over the window while a modal overlay is open in a popup: a press closes the overlay and
/// reaches nothing under it, as an in-window modal overlay's outside press does.
fn catcher(id: NodeId) -> El {
    let close = move |tx: &mut Tx| {
        emit(Event::Dismiss { id });
        tx.live_only();
    };
    let catcher = el().key("kit-popup-catcher").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0));
    if !closes_in_order() {
        return catcher.on_press(move |_h: &mut Host, tx: &mut Tx| close(tx));
    }
    // As the button goes down, whichever it is; the handlers that do nothing keep the press from
    // what is under.
    catcher
        .on_any_press(move |_h: &mut Host, _button, _at, tx: &mut Tx| close(tx))
        .on_press(|_h: &mut Host, tx: &mut Tx| tx.live_only())
        .on_secondary_press(|_h: &mut Host, _at, tx: &mut Tx| tx.live_only())
        .on_middle_press(|_h: &mut Host, tx: &mut Tx| tx.live_only())
}

/// The menu a key at the window is for: on its way to a popup of this window, for which the window
/// has not yet heard that it gave up the keyboard, so what it is given was typed for the menu
/// (T1606).
/// A key that was held for the app's answer (`is_late`) was typed before that, and is the menu's
/// though its popup has the keyboard by now. With the menu's keys (`keys`). A popover with a field
/// claims none, so nothing is taken for it: what is typed then goes to the window's focus.
fn opening(h: &Host, is_late: bool) -> Option<(NodeId, Vec<String>)> {
    let popups = of(h.slot);
    let s = popups.state.try_borrow().ok()?;
    let tree = h.tree();
    tree.nodes
        .iter()
        .filter(|(id, _)| still_wanted(h, **id) && !s.failed.contains(*id) && (is_late || !s.keyed.contains(*id)))
        .filter(|(_, n)| n.props.listens(listen::KEY))
        // Not one whose anchor is nowhere: its popup never opens.
        .filter(|(_, n)| n.props.overlay.as_ref().and_then(|o| o.anchor.as_deref()).is_none_or(|k| tree.find_key_in(h.root, k).is_some()))
        .filter_map(|(id, n)| Some((*id, n.props.keys.clone().filter(|k| !k.is_empty())?)))
        .max_by_key(|(id, _)| *id)
}

/// Before anything that has the focus in the window, and before the window's own shortcuts: what
/// is pressed while a menu is opening goes to the menu as to its own element (`view.rs`), and to
/// nothing else, as once its popup has the keyboard.
fn keys_layer() -> El {
    el().key("kit-popup-keys")
        .pin(Some(0.0), Some(0.0), None, None)
        .w(0.0)
        .h(0.0)
        .key_layer(|h: &mut Host, k: &rune::KeyEvent, tx: &mut Tx| {
            let Some((id, keys)) = opening(h, rune::input_replayed()) else { return false };
            of(h.slot).taken.borrow_mut().push(k.key.clone());
            let typed = matches!(&k.key, rune::Key::Text(t) if !t.trim().is_empty()) && !k.mods.cmd && !k.mods.ctrl && !k.mods.logo;
            if let Some(key) = crate::keys::key_name(k)
                && kit_core::props::claims_key(&keys, &key, k.mods.cmd, k.mods.ctrl, typed)
            {
                let early = crate::signals::early(h, tx, 0);
                emit(Event::KeyDown { id, key, shift: k.mods.shift, cmd: k.mods.cmd, alt: k.mods.alt, ctrl: k.mods.ctrl, repeat: tx.key_repeat(), early, began: None });
            }
            tx.live_only();
            true
        })
        .key_layer_up(|h: &mut Host, k: &rune::KeyEvent, tx: &mut Tx| {
            let popups = of(h.slot);
            let mut taken = popups.taken.borrow_mut();
            let had = taken.contains(&k.key);
            taken.retain(|key| *key != k.key);
            tx.live_only();
            had
        })
}

/// After the view built the tree: popups opened for new overlays, changed for changed ones,
/// closed for those gone. Also lays a catcher over the window while a modal one is open
/// (`catcher`).
pub(crate) fn after_build(h: &Host, cx: &Cx<Host>, root_el: El) -> El {
    if !enabled() {
        return root_el;
    }
    let window = cx.window_size();
    let popups = of(h.slot);
    let (modal, above) = 'built: {
        let s = &mut *popups.state.borrow_mut();
        s.window = window;
        // Gone from the tree, or no longer an overlay for a popup: no longer wanted.
        s.wanted.retain(|id, _| still_wanted(h, *id));
        s.keyed.retain(|id| still_wanted(h, *id));
        s.failed.retain(|id| still_wanted(h, *id));
        for (id, w) in &mut s.wanted {
            w.leaves = h.env.get().is_some_and(|env| h.overrides().effective_style(&h.tree(), *id, &env).0.exit.is_some());
            w.corner = h.env.get().and_then(|env| corner(h, *id, &env));
            w.needs_state = needs_state(&h.tree(), *id);
            w.has_secret = has_secret(&h.tree(), *id);
            if let Some(sh) = s.shown.get_mut(id) {
                sh.lingers = h.env.get().and_then(|env| h.overrides().effective_style(&h.tree(), *id, &env).0.exit_delay).unwrap_or(0.0);
                // It will stay once it goes: its work is done. Told now, ahead of what the
                // choice does, so that no key typed after it is sent here for longer than it
                // takes this to arrive. The compositor ends its grab, and so does the renderer,
                // which else goes on giving this popup the keys that are the window's again.
                #[cfg(target_os = "linux")]
                if sh.lingers > 0.0
                    && !sh.is_finished
                    && let Some(host) = s.host.as_mut()
                    && crate::popup_exit::finish(host, sh.popup)
                {
                    host.release_grab(sh.popup);
                    sh.is_finished = true;
                }
            }
        }
        let Some(host) = s.host.as_mut() else { break 'built (None, Vec::new()) };
        // Gone from the tree: closed.
        let gone: Vec<NodeId> = s.shown.keys().filter(|id| !s.wanted.contains_key(id)).copied().collect();
        // As in the window (overlay.rs): a menu that another replaces, or that goes with its page.
        #[cfg(target_os = "linux")]
        let at_once = h.program.overlays.borrow().closes_at_once(|root| h.draws(root));
        #[cfg(target_os = "linux")]
        if at_once {
            for sh in gone.iter().filter_map(|id| s.shown.get(id)) {
                crate::popup_exit::tell(host, sh.popup, false);
            }
            s.end_finished(popups.at, None);
        }
        let Some(host) = s.host.as_mut() else { break 'built (None, Vec::new()) };
        let mut is_finishing = false;
        for id in gone {
            if let Some(sh) = s.shown.remove(&id) {
                #[cfg(target_os = "linux")]
                if !at_once && sh.lingers > 0.0 && sh.is_finished {
                    s.finishing.push((id, sh.popup, Instant::now() + Duration::from_secs_f32(sh.lingers)));
                    is_finishing = true;
                    trace_finished(id, "finishing");
                }
                if !s.finishing.iter().any(|f| f.0 == id) {
                    crate::material::popup_gone(popups.at, id);
                    host.dismiss(sh.popup, PopupDismissReason::Programmatic);
                }
                if tracing() {
                    eprintln!("kit: overlay-closed id={id}");
                }
            }
            s.anchors.remove(&id);
            s.since.remove(&id);
        }
        // Which popup each node of this view is drawn in, for its points (`point_in_window`).
        let owners = {
            let mut n = popups.owners.borrow_mut();
            n.retain(|id, owner| h.tree().nodes.contains_key(id) && s.wanted.contains_key(owner));
            n.clone()
        };
        let above = anchored_in_window(h, s, &owners);
        {
            let mut all = frames();
            let f = all.entry(popups.at).or_default();
            f.owners = owners;
            f.frames.retain(|id, _| s.shown.contains_key(id));
        }
        apply(&popups, s);
        popups.is_dirty.set(false);
        // Its wake is armed at the next poll.
        if is_finishing {
            popups.wake();
        }
        // A new one's anchor, from the window's last layout: its trigger was laid out before
        // the press that opens it.
        let new: Vec<(NodeId, String)> = s
            .wanted
            .iter()
            .filter(|(id, w)| w.parent.is_none() && !s.shown.contains_key(id) && !s.anchors.contains_key(id))
            .map(|(id, w)| (*id, w.anchor.clone()))
            .collect();
        for (id, key) in new {
            if let Some(r) = cx.window_layout(&key) {
                s.anchors.insert(id, r);
                // Not `trace`: the state is borrowed here.
                if let Some(t) = s.since.get(&id).filter(|_| tracing()) {
                    eprintln!("kit: overlay-step id={id} anchored-at-view ms={:.2} wall={:.1}", t.elapsed().as_secs_f64() * 1e3, crate::now_ms());
                }
            }
        }
        // What changed in this view is shown in the popups already open; a new one opens now,
        // laid out in its own runtime (P3), once its anchor's place is known (for one inside
        // another popup, from its watch's layout there: `want`).
        sync(&popups, s, false, false);
        tell_others(&popups, open_modal(s));
        let above: Vec<El> = above.iter().filter_map(|id| s.wanted.get(id)).map(in_place).collect();
        (s.wanted.iter().find(|(_, w)| w.overlay.modal).map(|(id, _)| *id), above)
    };
    let root_el = match modal.or_else(|| open_elsewhere(popups.at)) {
        Some(id) => root_el.child(catcher(id)),
        None => root_el,
    };
    // Laid in every view, not only one that has a menu: a key held for the app's answer comes
    // after the answer's changes to the tree, and may come before the view that follows them.
    let root_el = root_el.child(keys_layer());
    if above.is_empty() {
        return root_el;
    }
    let layer = el().key("kit-overlays-above").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).overlay_target(ABOVE);
    above.into_iter().fold(root_el, |root, e| root.portal(ABOVE, e)).child(layer)
}

/// In the behaviour checks' build only: with KIT_TEST_LATE_LEAVE, that the keyboard left a popup is heard
/// once another overlay is in the tree (`asked`), or once that one's popup is open (`open`), as it is now
/// and then without it.
#[cfg(feature = "test-hooks")]
fn late_leave(h: &Host, at: Slot, s: &State, notes: Vec<PopupNotification>) -> Vec<PopupNotification> {
    thread_local!(static LATE: RefCell<Vec<(Slot, PopupNotification)>> = const { RefCell::new(Vec::new()) });
    let Some(until) = std::env::var_os("KIT_TEST_LATE_LEAVE") else { return notes };
    let left = |n: &PopupNotification| match n {
        PopupNotification::KeyboardFocusChanged { id, focused: false } => Some(*id),
        _ => None,
    };
    let is_due = |popup: PopupId| {
        let others = crate::overlay::closed_outside(h);
        others.iter().any(|(id, _)| s.shown.get(id).map_or(until == "asked", |sh| sh.popup != popup))
    };
    let (leaves, mut now): (Vec<_>, Vec<_>) = notes.into_iter().partition(|n| left(n).is_some());
    LATE.with_borrow_mut(|late| {
        late.extend(leaves.into_iter().map(|n| (at, n)));
        let (due, rest): (Vec<_>, Vec<_>) = std::mem::take(late).into_iter().partition(|(slot, n)| *slot == at && left(n).is_some_and(is_due));
        *late = rest;
        now.extend(due.into_iter().map(|(_, n)| n));
    });
    now
}

/// What the fields in popups hold: the text, the caret and what an input method is composing.
/// A field is drawn from its editor as it was when the window's view last ran, and a key or a press
/// in a popup changes the editor alone: where this differs once the popups were stepped, the view
/// runs again (T2465). A hash, so that no copy of a password is made.
fn held_in_fields(h: &Host, s: &State) -> u64 {
    let tree = h.tree();
    let is_in_popup = |mut id: NodeId| {
        while id != kit_core::ROOT {
            if s.shown.contains_key(&id) {
                return true;
            }
            let Some(node) = tree.nodes.get(&id) else { break };
            id = node.parent;
        }
        false
    };
    h.editors.iter().filter(|(id, _)| is_in_popup(**id)).fold(0u64, |all, (id, edit)| {
        let mut one = DefaultHasher::new();
        (id, &edit.text, edit.anchor, edit.focus, edit.preedit()).hash(&mut one);
        all.wrapping_add(one.finish())
    })
}

/// Each poll of the window: its popups stepped, with the window's state lent to their
/// handlers. A popup closed by the display server (a press outside, the window losing focus)
/// asks its overlay to close, as a modal overlay's outside press does: the overlay never closes
/// itself.
pub(crate) fn poll(h: &mut Host, tx: &mut Tx) -> bool {
    if !enabled() {
        return false;
    }
    let popups = of(h.slot);
    {
        let s = &mut *popups.state.borrow_mut();
        s.end_finished(popups.at, Some(Instant::now()));
        if let Some(due) = s.finishing.iter().map(|f| f.2).min() {
            tx.wake_after_key(FINISHING, due.saturating_duration_since(Instant::now()));
        }
    }
    let Some(mut host) = popups.state.borrow_mut().host.take() else { return false };
    let typed = held_in_fields(h, &popups.state.borrow());
    let notes = rune::popup::lend_parent_state(h, || {
        let notes = host.poll_events();
        let _ = host.drain_actions();
        notes
    });
    let _ = host.schedule_retry_wake(tx);
    let mut changed = held_in_fields(h, &popups.state.borrow()) != typed;
    let mut reheld = Vec::new();
    #[cfg(feature = "test-hooks")]
    let notes = late_leave(h, popups.at, &popups.state.borrow(), notes);
    // Not by a popup that has done its work, or is gone: it gave the keyboard back itself, and what was
    // chosen in it may have opened another overlay by now, which `window_left` would close (T2389).
    let keyboard_left = {
        let s = popups.state.borrow();
        let is_in_use = |popup: PopupId| s.shown.values().any(|sh| sh.popup == popup && !sh.is_finished);
        notes.iter().any(|n| matches!(n, PopupNotification::KeyboardFocusChanged { id, focused: false } if is_in_use(*id)))
    };
    let left = {
        let s = &mut *popups.state.borrow_mut();
        s.host = Some(host);
        for note in notes {
            match note {
                PopupNotification::Placed { id: popup, rect, .. } | PopupNotification::Repositioned { id: popup, rect, .. } => {
                    let Some(node) = s.shown.iter().find(|(_, sh)| sh.popup == popup).map(|(n, _)| *n) else { continue };
                    let [x, y, w, h] = rect.to_array();
                    // Against the window, also for a popup of a popup (whose rect is its parent's).
                    let [rx, ry, _, _] = s.host.as_ref().and_then(|h| h.root_relative_rect(popup)).map_or([x, y, w, h], |r| r.to_array());
                    if let Some(sh) = s.shown.get_mut(&node) {
                        frames().entry(popups.at).or_default().frames.insert(node, ([rx, ry], sh.margin));
                        // Shorter than asked (the screen's usable area): the content is held
                        // to it and scrolls; as tall as asked again, it is let go.
                        let step = s.wanted.get(&node).and_then(|w| w.list).unwrap_or_default();
                        let held = (h + 0.5 < sh.size[1]).then(|| crate::overlay::step_down(h, step));
                        if held != sh.held {
                            sh.held = held;
                            reheld.push(node);
                        }
                    }
                    if !tracing() {
                        continue;
                    }
                    let inset = s.host.as_ref().map_or(0.0, |h| h.effective_shadow_insets(popup));
                    eprintln!("kit: overlay-placed id={node} x={x} y={y} w={w} h={h} rx={rx} ry={ry} inset={inset} wall={:.1}", crate::now_ms());
                    if let Some(t) = s.since.remove(&node) {
                        eprintln!(
                            "kit: overlay-first-frame path=surface id={node} ms={:.2} wall={:.1}",
                            t.elapsed().as_secs_f64() * 1e3,
                            crate::now_ms()
                        );
                    }
                }
                PopupNotification::Dismissed { id: popup, reason } => {
                    let Some(node) = s.shown.iter().find(|(_, sh)| sh.popup == popup).map(|(n, _)| *n) else { continue };
                    s.shown.remove(&node);
                    s.failed.insert(node);
                    crate::material::popup_gone(popups.at, node);
                    if let Some(f) = frames().get_mut(&popups.at) {
                        f.frames.remove(&node);
                    }
                    if tracing() {
                        eprintln!("kit: overlay-dismissed id={node} reason={reason:?}");
                    }
                    if reason != PopupDismissReason::Programmatic {
                        emit(Event::Dismiss { id: node });
                        changed = true;
                    }
                }
                PopupNotification::KeyboardFocusChanged { id: popup, focused } => {
                    if tracing() {
                        eprintln!("kit: overlay-keyboard popup={popup:?} focused={focused} wall={:.1}", crate::now_ms());
                    }
                    // Where the window stays key (macOS), the popup's word is the one there is.
                    // Elsewhere the window's own is waited for (`parent_focus`).
                    if let Some((&node, _)) = s.shown.iter().find(|(_, sh)| sh.popup == popup).filter(|_| focused && cfg!(target_os = "macos")) {
                        s.keyed.insert(node);
                    }
                }
                _ => {}
            }
        }
        // A content held, or let go: drawn again at its new height, at the next poll.
        if !reheld.is_empty() {
            popups.wake();
        }
        if let Some(host) = s.host.as_mut() {
            for node in reheld {
                if let (Some(sh), Some(w)) = (s.shown.get(&node), s.wanted.get(&node)) {
                    host.set_content(sh.popup, root(popups.at, node, w.content.clone(), sh.margin, sh.held, w.corner, false));
                }
            }
        }
        // The keyboard left a popup of ours for neither another of ours nor the window: the
        // window was left while its popup held the keyboard (another app's window given it, a
        // change of workspace).
        keyboard_left
            && !popups.is_focused.get()
            && s.host.as_ref().is_some_and(|h| h.has_live_popups() && !h.owns_keyboard_focus())
    };
    // Where the display server says itself that the window is no longer the active one, that is
    // what counts (activation.rs).
    if left && h.window_activated.is_none() {
        if tracing() {
            eprintln!("kit: overlay-window-left wall={:.1}", crate::now_ms());
        }
        crate::activation::left_from_popup(h);
        changed = true;
    }
    // One whose content asks for the window's state as it is laid out: opened here, where it can be
    // lent.
    if std::mem::take(&mut popups.state.borrow_mut().is_waiting_for_state) {
        rune::popup::lend_parent_state(h, || sync(&popups, &mut popups.state.borrow_mut(), true, true));
    }
    // What the popups' own layouts, and anchors laid out in them, reported meanwhile.
    follow(&popups);
    run_asked(h, &popups, tx);
    tell_others(&popups, open_modal(&popups.state.borrow()));
    changed
}

/// Whether a popup of this window, or shell surface, is open: ours only, the ones this module opened
/// from its own popup host (another window's or another app's never count). While one is, the
/// keyboard leaving the window may only have gone to it, so activation.rs does not take the
/// window for left. A press outside a popup with a grab closes the menu and reaches no window
/// (D63), the keyboard going back to this window, which stays active; a second press on the other
/// window then takes the keyboard from this one, with no popup open. Checked by
/// `os.surface.focus-away` and `os.surface.reactivated` (test/overlay_surfaces.py), and the
/// keyboard taken from an open popup by `active.*.menu-taken` (test/active_look.py).
pub(crate) fn has_popups(at: Slot) -> bool {
    enabled() && of(at).state.try_borrow().is_ok_and(|s| s.host.as_ref().is_some_and(|h| h.has_live_popups()))
}

/// The window, or a shell surface, gained or lost the keyboard.
pub(crate) fn parent_focus(h: &mut Host, focused: bool) {
    if tracing() {
        eprintln!("kit: overlay-window-focus focused={focused} wall={:.1}", crate::now_ms());
    }
    let popups = of(h.slot);
    popups.is_focused.set(focused);
    if focused && tracing() {
        popups.focused_at.set(Some(Instant::now()));
    }
    // Heard from the window, and in its turn among its keys: one it was given before this was
    // typed while it had the keyboard, though the popup may have said long since that it has it.
    if !focused {
        let s = &mut *popups.state.borrow_mut();
        s.keyed.extend(s.shown.keys().copied());
    }
    let Some(mut host) = popups.state.borrow_mut().host.take() else { return };
    // Losing the keyboard, the host first hands each popup the input that was already read for it
    // (a key pressed just after a menu's grab). Its handlers are the window's, as at a poll, so the
    // window's state is lent here too: without it the app aborted.
    rune::popup::lend_parent_state(h, || {
        host.handle_parent_focus_changed(focused);
        let _ = host.drain_actions();
    });
    popups.state.borrow_mut().host = Some(host);
    // What that read told of the popups is taken in at the next poll.
    popups.wake();
}

/// The window `slot` closed: every popup of its goes with it.
pub(crate) fn parent_closed(slot: Slot) {
    crate::material::popups_gone(slot);
    if let Some(host) = of(slot).state.borrow_mut().host.as_mut() {
        host.handle_parent_closed()
    }
}

/// A further window is gone, and what is kept here of it.
pub(crate) fn forget(slot: Slot) {
    parent_closed(slot);
    ALL.with(|all| all.borrow_mut().remove(&slot));
    frames().remove(&slot);
}

/// The shell surface `h` draws in is about to be closed: its popups go before it, and the overlays of
/// those that another surface draws from here on are asked to close. Where the surface goes without
/// this (its display is gone, the compositor closed it) the renderer ends its popups, and `poll` hears
/// of it.
pub(crate) fn surface_closing(h: &Host) {
    let Some(popups) = ALL.with(|all| all.borrow_mut().remove(&h.slot)) else { return };
    frames().remove(&h.slot);
    crate::material::popups_gone(h.slot);
    let s = &mut *popups.state.borrow_mut();
    if let Some(host) = s.host.as_mut() {
        host.handle_parent_closed()
    }
    for id in s.shown.keys() {
        if tracing() {
            eprintln!("kit: overlay-closed id={id}");
        }
        if h.tree().nodes.contains_key(id) {
            emit(Event::Dismiss { id: *id });
        }
    }
    tell_others(&popups, None);
}

#[cfg(test)]
mod tests {
    use super::{placement, side, surface_to_window};
    use kit_core::overlay::{Overlay, Side};

    #[test]
    fn a_submenu_overlapping_its_menu_is_a_valid_placement() {
        // A positioner's gap may not be negative: the overlap narrows the anchor instead.
        let o = Overlay { side: Side::End, gap: -4.0, ..Default::default() };
        let p = placement(&o, o.side, [10.0, 40.0, 150.0, 24.0], [120.0, 90.0], (160.0, 115.0), false);
        assert!(p.is_valid());
        assert_eq!(p.anchor_rect().to_array(), [14.0, 40.0, 142.0, 24.0]);
    }

    #[test]
    fn a_menu_out_of_a_surface_at_the_bottom_opens_above_it() {
        let o = Overlay { side: Side::Bottom, gap: 2.0, ..Default::default() };
        // A title as tall as its dock: above. The same in a bar at the top: below.
        let title = [60.0, 0.0, 80.0, 28.0];
        assert_eq!(side(&o, title, (200.0, 28.0), true), Side::Top);
        assert_eq!(side(&o, title, (200.0, 28.0), false), Side::Bottom);
        // Near the top of a tall panel at the bottom there is room under it.
        assert_eq!(side(&o, title, (200.0, 400.0), true), Side::Bottom);
    }

    #[test]
    fn a_popup_point_is_moved_by_its_origin_less_its_margin() {
        // The content's corner, 24 points in from the surface's, is the popup's origin.
        assert_eq!(surface_to_window([301.0, 230.0], 24.0, [24.0, 24.0]), [301.0, 230.0]);
        // A point on the first row, in a popup placed past the window's edge.
        assert_eq!(surface_to_window([301.0, 230.0], 24.0, [104.0, 36.0]), [381.0, 242.0]);
        // A popup with no margin, placed above and before the window's corner.
        assert_eq!(surface_to_window([-40.0, -12.5], 0.0, [10.0, 10.0]), [-30.0, -2.5]);
    }
}
