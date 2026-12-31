//! Shell surfaces (`kit_core::shell`, `docs/shell-surfaces.md`): an app with no window draws its
//! tree in surfaces attached to the display, layer surfaces on Wayland.
//!
//! The app starts without a window. Each `shell_surface` at the top of the program's tree has an
//! overlay of the renderer, whose own state draws that root of the tree (host.rs). Mounted means
//! shown: removing the element closes the surface. One is known by its name: an element that goes
//! and another of the same name that comes in the same batch are one surface, which stays on the
//! screen. Of two with one name the second is not shown.
//!
//! A batch is applied by the app's own state, which draws nothing; each surface it changed then
//! takes its share (host.rs), and the others draw no frame for it ([`after_batch`]).
//!
//! Where no such surface can be had (macOS, Windows, X11, a compositor that offers none to this
//! process), the process prints one line saying why and exits with
//! [`kit_core::shell::UNAVAILABLE_EXIT`].

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use kit_core::NodeId;
use kit_core::protocol::Event;
use kit_core::shell::{EdgeAlign, Keyboard, Level, Pointer, ScreenEdge, ShellSurface, UNAVAILABLE_EXIT};
use kit_core::tree::Place;
use rune::{Availability, ContentSizing, DisplayTarget, ExclusiveZone, KeyPolicy, OverlayHandle, OverlayInput, OverlayOptions, OverlayPlacement, OverlaySpec, Tx, WaylandLayer, WaylandSurface};

use crate::drawers::{self, Drawer};
use crate::emit;
use crate::host::{Left, OWN_WINDOW, Program, Share, Slot, unanswered};
use crate::view::Host;

/// The app was started with no window (`WindowSpec::shell`).
static ACTIVE: AtomicBool = AtomicBool::new(false);
/// The app's id, which names its surfaces to the display server.
static APP_ID: OnceLock<Option<String>> = OnceLock::new();

/// The program's surfaces. Changed on the drawing thread only; the inspect interface and the
/// thread that submits batches read it. Never held while the app is told something.
static TABLE: Mutex<Table> = Mutex::new(Table { surfaces: Vec::new(), declared: Vec::new(), last_slot: OWN_WINDOW, shows: 0, is_ever_shown: false });

struct Table {
    /// In the order they were made.
    surfaces: Vec<Surface>,
    /// What the tree declared at its last batch, in order.
    declared: Vec<Declared>,
    /// The one given last: each has one of its own, for the process's life.
    last_slot: Slot,
    shows: u32,
    /// One of them has been shown: losing one later is no reason to end the program.
    is_ever_shown: bool,
}

struct Surface {
    slot: Slot,
    /// The renderer's name for its overlay (the layer surface's namespace), by which the
    /// renderer's inspect socket knows it.
    overlay: &'static str,
    handle: OverlayHandle<Host>,
    /// The element it draws.
    node: NodeId,
    /// What was last asked of the overlay, to change only what changed.
    asked: ShellSurface,
    phase: Phase,
    is_ever_shown: bool,
    /// Its content was laid out larger than its thickness, which has been said.
    is_said_taller: bool,
    /// The display it names is not there: it is on the main one, or waits for it (`needs_display`).
    is_elsewhere: bool,
    /// The Wayland surface that the display server was told is opaque, by its number.
    #[cfg(target_os = "linux")]
    told_opaque: Option<u64>,
}

struct Declared {
    node: NodeId,
    name: String,
    level: Level,
    /// Another before it has its name: it is not shown.
    is_second: bool,
}

impl Table {
    fn of_slot(&mut self, slot: Slot) -> Option<&mut Surface> {
        self.surfaces.iter_mut().find(|s| s.slot == slot)
    }

    fn of_node(&self, node: NodeId) -> Option<&Surface> {
        self.surfaces.iter().find(|s| s.node == node)
    }
}

impl Surface {
    /// Showing was asked for and not taken back (`opening` or `shown`).
    fn is_requested(&self) -> bool {
        matches!(self.phase, Phase::Opening { .. } | Phase::Shown { .. })
    }

    fn step(&mut self, event: PhaseEvent) {
        let before = self.phase;
        self.phase = step(before, event);
        if before == self.phase {
            return;
        }
        match self.phase {
            Phase::Shown { .. } => self.trace("shown"),
            Phase::Taken => self.trace("taken away by the display server"),
            _ => {}
        }
    }

    /// Looks for the display it names, and says so when there is none.
    fn look_for_display(&mut self) {
        let missing = self.asked.display.as_deref().filter(|name| named_display(name).is_none());
        if let Some(name) = missing {
            let place = if self.asked.needs_display { "it is not shown until there is" } else { "it is on the main display" };
            eprintln!("kit: shell surface {}: there is no display {name:?}; {place}", self.asked.name);
        }
        self.is_elsewhere = missing.is_some();
    }

    /// One timed line of the surface's life, with KIT_SHELL_TRACE.
    fn trace(&self, what: &str) {
        trace_at(&format!("{}: {what}", self.asked.name));
    }
}

fn table() -> MutexGuard<'static, Table> {
    TABLE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Where a surface is between being asked for and being on screen. `Shown` is the truth the
/// inspect interface and the app may rely on: the first frame after the show has been presented
/// by the compositor. For a surface that reserves space, that frame carries the reservation: it
/// is set from the declared thickness before the surface's first commit (T390). Each show has
/// its own number, so that an answer about an earlier show changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// Made, and not asked to be shown yet.
    Made,
    Opening { show: u32 },
    Shown { show: u32 },
    /// The display server took it away (its display went), which the app was told (`onClose`). Its
    /// element is still in the tree: it is shown again once another one is mounted in its place, or
    /// once it is given another display.
    Taken,
}

#[derive(Clone, Copy, Debug)]
enum PhaseEvent {
    /// A show was asked for.
    ShowRequested { show: u32 },
    /// A frame of that show was presented.
    FramePresented { show: u32 },
    /// It was hidden, that show or whichever it is, and not by us, who only close.
    TakenAway { show: Option<u32> },
}

fn step(phase: Phase, event: PhaseEvent) -> Phase {
    match (phase, event) {
        (_, PhaseEvent::ShowRequested { show }) => Phase::Opening { show },
        (Phase::Opening { show }, PhaseEvent::FramePresented { show: s }) if s == show => Phase::Shown { show },
        (Phase::Opening { show } | Phase::Shown { show }, PhaseEvent::TakenAway { show: s }) if s.is_none_or(|s| s == show) => Phase::Taken,
        (p, _) => p,
    }
}

/// Whether this process draws shell surfaces instead of a window.
pub fn active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

/// The overlay that draws the surface whose element is `node`.
pub(crate) fn drawing(node: NodeId) -> Option<OverlayHandle<Host>> {
    table().of_node(node).map(|s| s.handle.clone())
}

/// The overlay of a surface.
pub(crate) fn of_slot(slot: Slot) -> Option<OverlayHandle<Host>> {
    table().of_slot(slot).map(|s| s.handle.clone())
}

/// The overlays of all the surfaces, those taken away too.
pub(crate) fn all() -> Vec<OverlayHandle<Host>> {
    table().surfaces.iter().map(|s| s.handle.clone()).collect()
}

/// The overlays of the surfaces asked to be shown.
pub(crate) fn requested() -> Vec<OverlayHandle<Host>> {
    table().surfaces.iter().filter(|s| s.is_requested()).map(|s| s.handle.clone()).collect()
}

/// Whether the surface `slot` is asked to be shown.
pub(crate) fn is_requested(slot: Slot) -> bool {
    table().of_slot(slot).is_some_and(|s| s.is_requested())
}

/// The surface drawn by the overlay of this name.
pub(crate) fn slot_of(overlay: &str) -> Option<Slot> {
    table().surfaces.iter().find(|s| s.overlay == overlay).map(|s| s.slot)
}

pub(crate) fn name_of(slot: Slot) -> Option<String> {
    table().of_slot(slot).map(|s| s.asked.name.clone())
}

/// Whether the surface is at the bottom of its display.
#[cfg(feature = "overlay-surfaces")]
pub(crate) fn is_at_bottom(slot: Slot) -> bool {
    table().of_slot(slot).is_some_and(|s| s.asked.edge == Some(ScreenEdge::Bottom))
}

/// Those of all the surfaces, as [`all`].
pub(crate) fn slots() -> Vec<Slot> {
    table().surfaces.iter().map(|s| s.slot).collect()
}

/// Says why no shell surface can be had, on one line, and exits with status 69.
///
/// It ends the process with `_exit`, not `std::process::exit`. `exit` runs the process's
/// teardown (the C library's exit handlers, the host runtime's static destructors) on the
/// calling thread, and in a host whose app runs on another thread (Node's worker), that thread
/// may still be starting and using what is torn down: the process then aborted, faulted or threw
/// instead of exiting 69, most of the times it was started with no display (T257), and a
/// compositor restarted a piece that had asked not to be. `_exit` ends the process at once; the
/// line is already written (standard error is unbuffered) and nothing else here needs flushing.
pub fn unavailable(reason: &str) -> ! {
    eprintln!("{}", reason_line(reason));
    unsafe extern "C" {
        fn _exit(status: i32) -> !;
    }
    // SAFETY: `_exit` is in every C library this builds against, takes any status, and does not
    // return.
    unsafe { _exit(UNAVAILABLE_EXIT) }
}

/// The one line an app that cannot have a shell surface prints before exiting 69.
fn reason_line(reason: &str) -> String {
    format!("kit: no shell surface: {reason}")
}

/// What losing a surface means. One that was shown was closed by the display server (`onClose`).
/// One that never was, was refused: while the program has shown none the process exits 69 with the
/// renderer's reason, and once it has shown another the app is told as of a closed one, with a line.
#[derive(Debug, PartialEq)]
enum Lost {
    Refused(String),
    RefusedBesideOthers(String),
    Closed,
}

fn lost(is_ever_shown: bool, is_any_ever_shown: bool, failure: Option<String>) -> Lost {
    let why = || failure.unwrap_or_else(|| "the display server refused the surface".into());
    match (is_ever_shown, is_any_ever_shown) {
        (true, _) => Lost::Closed,
        (false, true) => Lost::RefusedBesideOthers(why()),
        (false, false) => Lost::Refused(why()),
    }
}

/// Checks, before anything opens, that this process can have shell surfaces at all, and marks
/// it as drawing them. Exits with status 69 where it cannot.
pub fn start(app_id: Option<String>) {
    if !cfg!(target_os = "linux") {
        unavailable(&format!("shell surfaces are drawn by our OS's compositor; this is {}", std::env::consts::OS));
    }
    let wayland = std::env::var_os("WAYLAND_SOCKET").is_some_and(|v| !v.is_empty())
        || std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());
    if !wayland {
        unavailable("no Wayland display (neither WAYLAND_SOCKET nor WAYLAND_DISPLAY is set)");
    }
    let _ = APP_ID.set(app_id);
    ACTIVE.store(true, Ordering::Relaxed);
}

fn layer(level: Level) -> WaylandLayer {
    match level {
        Level::Background => WaylandLayer::Background,
        Level::BelowWindows => WaylandLayer::Bottom,
        Level::AboveWindows => WaylandLayer::Top,
        Level::AboveAll => WaylandLayer::Overlay,
    }
}

fn edge(e: ScreenEdge) -> rune::ScreenEdge {
    match e {
        ScreenEdge::Top => rune::ScreenEdge::Top,
        ScreenEdge::Bottom => rune::ScreenEdge::Bottom,
        ScreenEdge::Left => rune::ScreenEdge::Left,
        ScreenEdge::Right => rune::ScreenEdge::Right,
    }
}

fn placement(s: &ShellSurface) -> OverlayPlacement {
    match s.edge {
        None => OverlayPlacement::FullScreen,
        Some(e) => OverlayPlacement::Edge {
            edge: edge(e),
            margin: s.offset,
            align: match s.align {
                EdgeAlign::Start => rune::Align::Start,
                EdgeAlign::End => rune::Align::End,
                EdgeAlign::Stretch | EdgeAlign::Center => rune::Align::Center,
            },
            inset: 0.0,
        },
    }
}

fn sizing(s: &ShellSurface) -> ContentSizing {
    let d = s.display_sized();
    match (d.width, d.height) {
        (true, true) => ContentSizing::Fixed,
        (true, false) => ContentSizing::FitHeight,
        (false, true) => ContentSizing::FitWidth,
        (false, false) => ContentSizing::Fit,
    }
}

fn input(p: Pointer) -> OverlayInput {
    match p {
        Pointer::All => OverlayInput::All,
        Pointer::None => OverlayInput::None,
        // The renderer sets the layer surface's input region from the elements marked as hit
        // areas (view.rs, `takes_pointer`), committed with the frame.
        Pointer::Regions => OverlayInput::Regions,
    }
}

/// The display of this name, while there is one. On the drawing thread.
fn named_display(name: &str) -> Option<DisplayTarget> {
    let named = rune::displays().into_iter().find(|d| d.name.as_deref() == Some(name))?;
    named.id.map(DisplayTarget::Id)
}

/// The display `s` is shown on: the one it names, or the main one.
fn display(s: &ShellSurface) -> DisplayTarget {
    s.display.as_deref().and_then(named_display).unwrap_or(DisplayTarget::Primary)
}

/// A display came, went or changed: a surface that names one that was not there goes to it, and is
/// shown now if it waited for it. One whose display went is hidden by the renderer, and its app told
/// ([`taken_away`]).
pub(crate) fn displays_changed(_e: &rune::DisplayEvent, _displays: &[rune::Display]) {
    let mut table = table();
    let Table { surfaces, shows, .. } = &mut *table;
    for s in surfaces.iter_mut().filter(|s| s.is_elsewhere) {
        if let Some(target) = s.asked.display.as_deref().and_then(named_display) {
            s.is_elsewhere = false;
            s.handle.set_display(target);
            if s.asked.needs_display && !s.is_requested() {
                *shows += 1;
                show(s, *shows);
            }
        }
    }
}

/// The overlay's spec for a surface. What cannot change later is chosen here: the name (the layer
/// surface's namespace) and whether it takes the keyboard on a press.
fn spec(overlay: &'static str, slot: Slot, s: &ShellSurface) -> OverlaySpec<Host> {
    let keys = if takes_keys_on_press(s) { KeyPolicy::OnDemand } else { KeyPolicy::Exclusive };
    let options = OverlayOptions { placement: Some(placement(s)), display: display(s), keys, input: input(s.pointer), ..OverlayOptions::default() };
    let mut spec = OverlaySpec::new(overlay, (0.0, 0.0), crate::view::view)
        .poll(crate::view::poll)
        .on_key(on_key)
        .compositor(rune::compose::StatelessCompositor::new(crate::scene::Scenes::default()))
        // A layer surface, never an ordinary window in its place: where none is offered the
        // overlay fails, and the process exits 69 (patches/rune/README.md, "Overlays: a layer
        // surface or nothing").
        .wayland(WaylandSurface::LayerOnly)
        .on_availability(on_availability)
        .on_frame_encoded(move |f: &rune::FrameEncoded| {
            crate::rows::frame_encoded(slot, f);
            crate::present::frame_ended(f);
            crate::closing::frame_drawn();
        })
        .on_frame_drawn(move |rt: &rune::Runtime<Host>| {
            crate::caret::drawn(rt);
            crate::view::keys_drawn(rt);
            crate::rows::frame_drawn(rt);
            crate::material::frame_drawn(slot);
            crate::capture::frame_drawn(slot);
            #[cfg(target_os = "linux")]
            tell_opaque(slot);
            #[cfg(target_os = "linux")]
            crate::window_pictures::frame_drawn(slot);
        })
        .options(options)
        .keyboard_dispatch(crate::platform::INPUT_AT_ONCE.0)
        .pointer_dispatch(crate::platform::INPUT_AT_ONCE.1)
        .sizing(sizing(s))
        .wayland_layer(layer(s.level))
        .span_edge(is_across_edge(s))
        // The reserved space is known from the props, so it goes with the surface's first
        // commit, before anything is laid out or drawn (T390).
        .exclusive_zone(zone(s));
    // As in a window (lib.rs): an element with no motion of its own appears and leaves at once. The
    // renderer has no call for it on an overlay, whose elements would fade in and out.
    spec.runtime.presence_opt_in = true;
    spec
}

/// After a drawn frame, when its Wayland surface is there: the display server is told whether the surface
/// `slot` is opaque (`ShellSurface::opaque`), once for each Wayland surface that it has.
#[cfg(target_os = "linux")]
fn tell_opaque(slot: Slot) {
    // (The renderer is asked with the table let go.)
    let Some(overlay) = table().of_slot(slot).filter(|s| s.asked.opaque || s.told_opaque.is_some()).map(|s| s.handle.clone()) else { return };
    let Some((display, surface, number)) = overlay.wayland_surface() else { return };
    let is_opaque = {
        let mut table = table();
        let Some(s) = table.of_slot(slot) else { return };
        let now = s.asked.opaque.then_some(number);
        if std::mem::replace(&mut s.told_opaque, now) == now {
            return;
        }
        now.is_some()
    };
    crate::opaque::tell(display, surface, is_opaque);
    // (It goes with a commit.)
    drawers::draw_anyway(slot);
}

/// Whether it takes the keyboard when it is pressed, which its overlay is made with.
fn takes_keys_on_press(s: &ShellSurface) -> bool {
    s.keyboard == Keyboard::OnPress
}

fn is_across_edge(s: &ShellSurface) -> bool {
    s.edge.is_some() && s.align == EdgeAlign::Stretch
}

/// The space a surface keeps windows out of, as the overlay takes it.
fn zone(s: &ShellSurface) -> ExclusiveZone {
    s.reserved().map_or(ExclusiveZone::Auto, ExclusiveZone::Reserve)
}

/// Asks for the surface to be shown. `KIT_SHELL_TEST_SHOW_DELAY_MS` (tests only) holds the
/// request back that long, standing in for a slow first frame. `show`: this show's number.
fn show(s: &mut Surface, show: u32) {
    s.trace("show requested");
    let o = &s.handle;
    o.update_if(|h: &mut Host, _tx: &mut Tx| {
        crate::signals::surface_hidden(h);
        false
    });
    let delay = std::env::var("KIT_SHELL_TEST_SHOW_DELAY_MS").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
    if delay > 0 {
        let o = o.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(delay));
            o.show();
        });
    } else {
        o.show();
    }
    let slot = s.slot;
    o.after_presented(move |h: &mut Host, p, _tx: &mut Tx| {
        let handle = table().of_slot(slot).map(|s| {
            s.trace(&format!("first frame presented after the show: {p:?}"));
            if p.is_presented() {
                s.step(PhaseEvent::FramePresented { show });
                #[cfg(target_os = "linux")]
                crate::hung::shown();
            }
            s.handle.clone()
        });
        crate::signals::surface_presented(h, p);
        // A surface whose display goes is hidden by the renderer, which says no more of it.
        if let Some(o) = handle {
            o.after_hidden(move |_h: &mut Host, _tx: &mut Tx| taken_away(slot, Some(show)));
        }
        if p.is_presented() {
            // Told as they are dropped, with nothing borrowed.
            let waited = std::mem::take(&mut *h.program.unshown.borrow_mut());
            drop(waited);
        }
    });
    s.step(PhaseEvent::ShowRequested { show });
}

/// The surface is hidden, which we never ask for: its app is told that it was closed (`onClose`),
/// once.
fn taken_away(slot: Slot, show: Option<u32>) {
    let node = {
        let mut table = table();
        let Some(s) = table.of_slot(slot).filter(|s| s.is_requested()) else { return };
        s.step(PhaseEvent::TakenAway { show });
        (s.phase == Phase::Taken).then_some(s.node)
    };
    if let Some(id) = node {
        emit(Event::Dismiss { id });
    }
}

/// One timed line of the surface's life, with KIT_SHELL_TRACE (wall clock, ms).
pub(crate) fn trace_at(what: &str) {
    if trace() {
        eprintln!("kit: shell trace {:.0} {what}", crate::now_ms());
    }
}

fn trace() -> bool {
    std::env::var_os("KIT_SHELL_TRACE").is_some()
}

/// Keys reaching the surface (the view's own handler), traced with KIT_SHELL_TRACE.
fn on_key(h: &mut Host, k: &rune::KeyEvent, tx: &mut Tx) -> bool {
    if trace() && !crate::password::has_keyboard(h) {
        eprintln!("kit: shell surface key: {k:?}");
    }
    crate::view::on_key(h, k, tx)
}

fn on_availability(h: &mut Host, a: Availability, tx: &mut Tx) {
    let slot = h.slot;
    match a {
        Availability::Available => {
            // As a window of the app is called: else a screen reader says the display server's name for it.
            tx.set_title(crate::window::app_name());
            let (handle, wants_keys, is_first) = {
                let mut table = table();
                table.is_ever_shown = true;
                let Some(s) = table.of_slot(slot) else { return };
                s.trace("available");
                let wants_keys = s.is_requested() && s.asked.keyboard == Keyboard::WhileShown;
                (s.handle.clone(), wants_keys, !std::mem::replace(&mut s.is_ever_shown, true))
            };
            // The keyboard is asked for once the surface exists: a request made before it is
            // mapped is not kept.
            if wants_keys {
                handle.request_keys();
                // The field marked to take focus first takes it now that the surface has the
                // keyboard: at the first build it had none to take.
                let first = {
                    let tree = h.tree();
                    let ours = tree.nodes.iter().filter(|(id, n)| n.props.autofocus && tree.root_of(**id) == Some(h.root));
                    ours.map(|(_, n)| &n.key).min().cloned()
                };
                if let Some(key) = first {
                    tx.focus(key, false);
                }
            }
            if is_first && trace() {
                let d = handle.surface_description().unwrap_or_default();
                eprintln!("kit: shell surface available: {d}; keys asked: {wants_keys}; {:?}", handle.capabilities());
            }
        }
        Availability::Unavailable => {
            let (name, lost) = {
                let mut table = table();
                let is_any_ever_shown = table.is_ever_shown;
                let Some(s) = table.of_slot(slot) else { return };
                (s.asked.name.clone(), lost(s.is_ever_shown, is_any_ever_shown, s.handle.failure()))
            };
            match lost {
                Lost::Refused(why) => unavailable(&why),
                Lost::RefusedBesideOthers(why) => eprintln!("kit: shell surface {name} is not shown: {why}"),
                Lost::Closed => {}
            }
            taken_away(slot, None);
        }
        _ => {}
    }
}

/// After a batch has been applied to the tree, on the drawing thread: makes, shows, changes and
/// closes the surfaces as the tree declares them, and leaves each its share of what the batch asks.
pub(crate) fn after_batch(program: &Rc<Program>, batch: Left) {
    let asked: Vec<(NodeId, ShellSurface)> = program.tree().shell_surfaces().into_iter().map(|(id, s)| (id, s.clone())).collect();
    let mut undrawn = Vec::new();
    let waits_for_one;
    {
        let mut table = table();
        let before: HashMap<NodeId, Slot> = table.surfaces.iter().map(|s| (s.node, s.slot)).collect();
        let is_known_second: HashSet<NodeId> = table.declared.iter().filter(|d| d.is_second).map(|d| d.node).collect();
        let mut names = HashSet::new();
        table.declared = asked.iter().map(|(node, s)| Declared { node: *node, name: s.name.clone(), level: s.level, is_second: !names.insert(&s.name) }).collect();
        for d in table.declared.iter().filter(|d| d.is_second && !is_known_second.contains(&d.node)) {
            eprintln!("kit: shell surface {}: another one has this name; this one is not shown", d.name);
        }

        let mut shares: HashMap<Slot, Share> = HashMap::new();
        let mut after: HashMap<NodeId, Slot> = HashMap::new();
        // Taken out of the table: no longer declared, or replaced by another, which their name or
        // their keyboard asks.
        let mut closing: Vec<Surface> = Vec::new();
        let shown: Vec<_> = asked.iter().zip(&table.declared).filter(|(_, d)| !d.is_second).map(|(a, _)| a.clone()).collect();
        for (node, s) in shown {
            if let Some(i) = table.surfaces.iter().position(|o| o.asked.name == s.name && takes_keys_on_press(&o.asked) != takes_keys_on_press(&s)) {
                closing.push(table.surfaces.remove(i));
            }
            let known = table.surfaces.iter().find(|o| o.asked.name == s.name).map(|o| o.slot);
            let slot = known.unwrap_or_else(|| table.make(program, node, s.clone()));
            let is_new_root = table.update(slot, node, s, known.is_none());
            if is_new_root {
                let share = shares.entry(slot).or_default();
                share.root = Some(node);
                share.is_changed = true;
            }
            after.insert(node, slot);
        }
        let (declared, gone): (Vec<_>, Vec<_>) = std::mem::take(&mut table.surfaces).into_iter().partition(|s| after.values().any(|slot| *slot == s.slot));
        table.surfaces = declared;
        closing.extend(gone);
        // An element drawn by another surface from here on takes what is typed in it along.
        for (node, slot) in &after {
            if let Some(from) = before.get(node).filter(|from| *from != slot) {
                shares.entry(*from).or_default().gives_inputs_to = Some(*slot);
            }
        }
        for s in &closing {
            shares.entry(s.slot).or_default().closes = Some(Drawer::Surface(s.handle.clone()));
        }

        let drawing = |root: &NodeId| after.get(root).or_else(|| before.get(root)).copied();
        for root in &batch.touched {
            if let Some(slot) = drawing(root) {
                shares.entry(slot).or_default().is_changed = true;
            }
        }
        for (place, effect) in batch.effects {
            match place {
                Place::Root(root) => match drawing(&root) {
                    Some(slot) => shares.entry(slot).or_default().effects.push(effect),
                    None => undrawn.push(effect),
                },
                Place::EveryRoot => {
                    for s in &table.surfaces {
                        shares.entry(s.slot).or_default().effects.push(effect.clone());
                    }
                }
                Place::Program => {}
            }
        }
        let mut is_shown_by_one = false;
        let mut kept = program.shares.borrow_mut();
        for (slot, mut share) in shares {
            let s = table.surfaces.iter().chain(&closing).find(|s| s.slot == slot);
            let Some(s) = s else { continue };
            share.is_animated = batch.is_animated && share.is_changed;
            share.landing.push(batch.landing.clone());
            share.lost.push(batch.lost.clone());
            if share.is_changed && share.closes.is_none() && s.is_requested() && let Some(p) = &batch.presenting {
                share.presenting.push(p.clone());
                is_shown_by_one = true;
            }
            kept.entry(slot).or_default().add(share);
            drawers::take_share(&Drawer::Surface(s.handle.clone()));
        }
        waits_for_one = !is_shown_by_one && !table.surfaces.iter().any(Surface::is_requested);
    }
    // While no surface is there to show it, a batch is presented with the first that is. One that
    // changed nothing on the screen is told as presented here, where it is dropped.
    if waits_for_one {
        program.unshown.borrow_mut().extend(batch.presenting);
    }
    unanswered(undrawn);
}

/// The app waits until each surface has given the display server its picture (`Op::Handed`). Told
/// once: when the last of them has said whether it did, or is gone.
struct Handed {
    ask: u64,
    /// Those that have not.
    left: AtomicUsize,
}

impl Drop for Handed {
    fn drop(&mut self) {
        let handed = *self.left.get_mut() == 0;
        trace_at(if handed { "every surface has given its picture" } else { "a surface went before it gave its picture" });
        emit(Event::Handed { ask: self.ask, handed });
    }
}

/// Answers `ask` once every surface that is to be shown has committed its picture as the last batch
/// left it: also one that the display server shows nothing of, for which nobody says that it was
/// presented (`after_presented`). On the drawing thread, after [`after_batch`].
pub(crate) fn tell_once_handed(ask: u64) {
    let surfaces: Vec<_> = table().surfaces.iter().filter(|s| s.is_requested()).map(|s| s.handle.clone()).collect();
    // With none there is nothing that was handed over.
    let handed = Arc::new(Handed { ask, left: AtomicUsize::new(surfaces.len().max(1)) });
    for s in surfaces {
        let handed = handed.clone();
        s.after_committed(move |_h: &mut Host, outcome, _tx: &mut Tx| {
            if outcome.is_committed() {
                handed.left.fetch_sub(1, Ordering::Relaxed);
            }
        });
    }
}

impl Table {
    /// A surface for element `node`, not shown yet.
    fn make(&mut self, program: &Rc<Program>, node: NodeId, asked: ShellSurface) -> Slot {
        self.last_slot += 1;
        let slot = self.last_slot;
        let namespace = asked.namespace(APP_ID.get().cloned().flatten().as_deref());
        let overlay = overlay_name(namespace);
        let state = SendHost(Host::of_surface(program, slot, node));
        let first = asked.clone();
        let handle = crate::HANDLE.get().expect("running").app.overlay(move || (spec(overlay, slot, &first), state.take()));
        // Its menus open out of it (popups.rs).
        #[cfg(feature = "overlay-surfaces")]
        crate::popups::bind_shell(slot, &handle);
        // The look the app asked for, which the others were given when it was.
        if let Some(dark) = program.dark_override.get() {
            handle.update_if(move |_h: &mut Host, tx: &mut Tx| {
                tx.set_color_scheme(crate::scheme(Some(dark)));
                true
            });
        }
        self.surfaces.push(Surface { slot, overlay, handle, node, asked, phase: Phase::Made, is_ever_shown: false, is_said_taller: false, is_elsewhere: false, #[cfg(target_os = "linux")] told_opaque: None });
        slot
    }

    /// The surface `slot` draws `node` from here on, shown and placed as `asked`; `is_made`: it was
    /// made so just now. Whether it drew another before.
    fn update(&mut self, slot: Slot, node: NodeId, asked: ShellSurface, is_made: bool) -> bool {
        let number = self.shows + 1;
        let s = self.of_slot(slot).expect("in the table");
        let is_new_root = std::mem::replace(&mut s.node, node) != node;
        let was_requested = s.is_requested();
        let was = std::mem::replace(&mut s.asked, asked);
        let (now, o) = (&s.asked, &s.handle);
        if now.level != was.level {
            o.set_wayland_layer(layer(now.level));
        }
        if now.edge != was.edge || now.align != was.align || now.offset != was.offset {
            o.set_placement(Some(placement(now)));
            o.set_span_edge(is_across_edge(now));
        }
        if now.pointer != was.pointer {
            o.set_input(input(now.pointer));
        }
        if now.reserved() != was.reserved() {
            o.set_exclusive_zone(zone(now));
        }
        // Taken away, and nothing since that asks for it again.
        if s.phase == Phase::Taken && !is_new_root && now.display == was.display {
            return is_new_root;
        }
        let wants_keys = now.keyboard == Keyboard::WhileShown;
        let had_keys = was_requested && was.keyboard == Keyboard::WhileShown;
        // Also as it is shown again: the display it names may have gone and come meanwhile.
        if now.display != was.display || (!was_requested && now.display.is_some()) {
            if !is_made {
                o.set_display(display(now));
            }
            s.look_for_display();
        }
        let is_shown = !was_requested && !(s.asked.needs_display && s.is_elsewhere);
        if is_shown {
            show(s, number);
        }
        if wants_keys && !had_keys {
            s.handle.request_keys();
        } else if !wants_keys && had_keys {
            s.handle.release_keys();
        }
        if is_shown {
            self.shows = number;
        }
        is_new_root
    }
}

/// The renderer keeps an overlay's name for the process's life: each name once.
fn overlay_name(name: String) -> &'static str {
    static NAMES: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    let mut names = NAMES.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(known) = names.iter().copied().find(|n| *n == name) {
        return known;
    }
    let name: &'static str = Box::leak(name.into_boxed_str());
    names.push(name);
    name
}

/// The shell surface element `id` was laid out at `rect` (its surface's points): content that needs
/// more than the declared thickness is clipped, and said once a surface.
pub(crate) fn laid_out(id: NodeId, rect: [f32; 4]) {
    let mut table = table();
    let Some(s) = table.surfaces.iter_mut().find(|s| s.node == id && s.is_requested() && !s.is_said_taller) else { return };
    let (Some(edge), Some(t)) = (s.asked.edge, s.asked.across()) else { return };
    let needs = if edge.is_horizontal() { rect[3] } else { rect[2] };
    if let Some(line) = taller_line(&s.asked.name, needs, t) {
        s.is_said_taller = true;
        eprintln!("{line}");
    }
}

/// The line said when a surface's content needs more than its thickness, or None when it fits
/// (to a hundredth of a point, as layout rounds).
fn taller_line(name: &str, needs: f32, thickness: f32) -> Option<String> {
    (needs > thickness + 0.01).then(|| format!("kit: shell surface {name}: its content is {needs} points across its edge, more than its thickness of {thickness}; it is clipped"))
}

/// The view's root in a shell surface: transparent, filling the surface on the axes the display
/// decides, as thick as declared across its edge (content beyond is clipped), and as large as
/// the surface's element on the others.
pub(crate) fn root(h: &Host) -> rune::El {
    let surface = h.tree().nodes.get(&h.root).and_then(|n| n.props.shell.clone());
    let mut root = rune::col().key("kit-root");
    let d = surface.as_ref().map_or(kit_core::shell::DisplaySized { width: true, height: true }, ShellSurface::display_sized);
    if d.width {
        root = root.w_full();
    }
    if d.height {
        root = root.h_full();
    }
    if let Some(s) = &surface
        && let (Some(edge), Some(t)) = (s.edge, s.across())
    {
        root = (if edge.is_horizontal() { root.h(t) } else { root.w(t) }).clip_rounded(0.0);
    }
    root
}

/// A `shell_surface` element: a box laid out like a view, filling the surface on the axes the
/// display decides, and at least its declared thickness across its edge. Its laid-out size is
/// published (the inspect interface's `shell` answer); more than the thickness is said.
pub(crate) fn element(id: NodeId, s: Option<&ShellSurface>, is_row: bool) -> rune::El {
    // Its own size on the content's axes: never shrunk below what its content needs.
    let mut e = if is_row { rune::row() } else { rune::col() }.shrink_by(0.0);
    if let Some(s) = s {
        let d = s.display_sized();
        if d.width {
            e = e.w_full();
        }
        if d.height {
            e = e.h_full();
        }
        if let (Some(edge), Some(t)) = (s.edge, s.across()) {
            e = if edge.is_horizontal() { e.min_h(t) } else { e.min_w(t) };
        }
    }
    let live = crate::live::shared().rects.entry(id).or_insert_with(|| rune::Live::new([0.0; 4])).clone();
    e.drawn_rect_into(&live).on_layout_any(move |rect, tx: &mut Tx| {
        laid_out(id, rect);
        tx.live_only();
    })
}

/// A declared surface as the inspect interface addresses it (T543): its name, and, while it is
/// asked to be shown (opening or shown), the renderer's name for the overlay that draws it.
pub(crate) struct Addressed {
    pub name: String,
    pub overlay: Option<&'static str>,
}

/// The surfaces the tree declared at its last batch, in order, but for one whose name another
/// before it has.
pub(crate) fn addressed() -> Vec<Addressed> {
    let table = table();
    let declared = table.declared.iter().filter(|d| !d.is_second);
    declared.map(|d| Addressed { name: d.name.clone(), overlay: table.of_node(d.node).filter(|s| s.is_requested()).map(|s| s.overlay) }).collect()
}

/// What the inspect interface's `tree` says in an app of shell surfaces: a `shell` root with one
/// `shellSurface` node per surface, its id and label the surface's name, its value its level,
/// its bounds its laid-out size, and `shown` among its states while it is shown. Its children
/// are the surface's content as the renderer describes it (`content`, given the overlay's name
/// and whether the surface is shown), laid out in the surface's points as a window's are in the
/// window's: none while it is hidden.
pub(crate) fn inspect_tree(
    content: impl Fn(&'static str, bool) -> Result<Vec<kit_core::inspect::InspectNode>, String>,
) -> Result<kit_core::inspect::InspectNode, String> {
    // Read first: the content is asked of the renderer's loop, which takes both locks.
    let declared: Vec<_> = {
        let table = table();
        let one = |d: &Declared| {
            let s = table.of_node(d.node).filter(|s| !d.is_second && s.is_requested());
            (d.node, d.name.clone(), d.level, s.map(|s| (s.overlay, s.phase, s.handle.availability())))
        };
        table.declared.iter().map(one).collect()
    };
    let sizes: Vec<[f32; 4]> = {
        let live = crate::live::shared();
        declared.iter().map(|d| live.rects.get(&d.0).map(|l| l.get()).unwrap_or([0.0; 4])).collect()
    };
    let children = declared
        .into_iter()
        .zip(sizes)
        .map(|((_, name, level, surface), r)| -> Result<kit_core::inspect::InspectNode, String> {
            let (states, children) = match surface {
                None => (vec![], vec![]),
                Some((overlay, phase, availability)) => {
                    let is_shown = matches!(phase, Phase::Shown { .. });
                    let availability = match availability {
                        Availability::Available => "available",
                        Availability::Unavailable => "unavailable",
                        _ => "pending",
                    };
                    (vec![if is_shown { "shown" } else { "opening" }.into(), availability.into()], content(overlay, is_shown)?)
                }
            };
            Ok(kit_core::inspect::InspectNode {
                id: Some(name.clone()),
                role: "shellSurface".into(),
                label: Some(name),
                value: Some(level.name().into()),
                bounds: [0.0, 0.0, r[2], r[3]],
                states,
                children,
                ..Default::default()
            })
        })
        .collect::<Result<_, _>>()?;
    Ok(kit_core::inspect::InspectNode { role: "shell".into(), children, ..Default::default() })
}

/// An overlay's state, on its way there from the app's: made and consumed on the drawing thread
/// (the overlay's `build` runs there, in the loop's next turn), so it never crosses to another
/// thread, and neither does the count of who reads the program's tree (`Rc`).
struct SendHost(Host);
// SAFETY: see above: the value is created and taken on the drawing thread only.
unsafe impl Send for SendHost {}

impl SendHost {
    /// The state itself. A call, so that a closure takes the whole of this with it: naming the
    /// field there would take the field alone, which may not cross.
    fn take(self) -> Host {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_surface_refused_before_it_was_shown_is_an_exit_with_the_renderers_reason() {
        let why = "the compositor offers no layer-shell to this client".to_string();
        assert_eq!(lost(false, false, Some(why.clone())), Lost::Refused(why.clone()));
        assert_eq!(reason_line(&why), "kit: no shell surface: the compositor offers no layer-shell to this client");
        assert_eq!(lost(false, false, None), Lost::Refused("the display server refused the surface".into()));
        // Beside one that was shown, it does not end the program.
        assert_eq!(lost(false, true, Some(why.clone())), Lost::RefusedBesideOthers(why));
        assert_eq!(UNAVAILABLE_EXIT, 69);
    }

    #[test]
    fn shown_only_once_its_first_frame_is_presented() {
        let opening = step(Phase::Made, PhaseEvent::ShowRequested { show: 1 });
        assert!(matches!(opening, Phase::Opening { .. }), "asking is not showing");
        assert_eq!(step(opening, PhaseEvent::FramePresented { show: 1 }), Phase::Shown { show: 1 });
        // A frame of an earlier show changes nothing.
        let again = step(Phase::Made, PhaseEvent::ShowRequested { show: 2 });
        assert_eq!(step(again, PhaseEvent::FramePresented { show: 1 }), again);
    }

    #[test]
    fn taken_away_only_while_that_show_stands() {
        let shown = Phase::Shown { show: 2 };
        assert_eq!(step(shown, PhaseEvent::TakenAway { show: Some(2) }), Phase::Taken);
        assert_eq!(step(shown, PhaseEvent::TakenAway { show: None }), Phase::Taken);
        // The hide of an earlier show, answered late.
        assert_eq!(step(shown, PhaseEvent::TakenAway { show: Some(1) }), shown);
        assert_eq!(step(Phase::Taken, PhaseEvent::ShowRequested { show: 3 }), Phase::Opening { show: 3 });
    }

    #[test]
    fn the_reserved_space_is_in_the_overlays_spec_from_the_props() {
        let strip: ShellSurface = serde_json::from_value(serde_json::json!({"name": "dev-strip", "level": "aboveWindows", "edge": "bottom", "reserves": true, "thickness": 33})).unwrap();
        assert_eq!(zone(&strip), ExclusiveZone::Reserve(33));
        let free: ShellSurface = serde_json::from_value(serde_json::json!({"name": "b", "level": "aboveWindows", "edge": "top", "thickness": 20})).unwrap();
        assert_eq!(zone(&free), ExclusiveZone::Auto);
    }

    #[test]
    fn content_beyond_the_thickness_is_said() {
        assert_eq!(taller_line("bar", 28.0, 28.0), None);
        assert_eq!(taller_line("bar", 28.004, 28.0), None);
        assert_eq!(taller_line("bar", 60.0, 28.0).as_deref(), Some("kit: shell surface bar: its content is 60 points across its edge, more than its thickness of 28; it is clipped"));
    }

    #[test]
    fn a_surface_lost_after_it_was_shown_is_closed() {
        assert_eq!(lost(true, true, Some("output removed".into())), Lost::Closed);
    }
}
