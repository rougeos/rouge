//! Shell surfaces (`kit_core::shell`, `docs/shell-surfaces.md`): an app with no window draws
//! its tree in a surface attached to the display, a layer surface on Wayland.
//!
//! The app starts without a window. When the first `shell_surface` appears at the top of the
//! program's tree, an overlay of the renderer is made for it, whose own state draws that root of
//! the tree (host.rs); batches queued on the app after that are handed on to the overlay
//! ([`crate::Handle::update_if`]). Mounted means shown: removing the
//! element hides the surface, mounting one again shows it. One surface per process for now: a
//! second one is warned of and not shown.
//!
//! Where no such surface can be had (macOS, Windows, X11, a compositor that offers none to this
//! process), the process prints one line saying why and exits with
//! [`kit_core::shell::UNAVAILABLE_EXIT`].

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

use kit_core::shell::{EdgeAlign, Keyboard, Level, Pointer, ScreenEdge, ShellSurface, UNAVAILABLE_EXIT};
use rune::{Availability, ContentSizing, DisplayTarget, ExclusiveZone, KeyPolicy, OverlayHandle, OverlayInput, OverlayOptions, OverlayPlacement, OverlaySpec, Tx, WaylandLayer, WaylandSurface};

use crate::view::Host;

/// The app was started with no window (`WindowSpec::shell`).
static ACTIVE: AtomicBool = AtomicBool::new(false);
/// The app's id, which names its surfaces to the display server.
static APP_ID: OnceLock<Option<String>> = OnceLock::new();
/// The overlay that draws the surface, once one has been mounted.
static OVERLAY: OnceLock<OverlayHandle<Host>> = OnceLock::new();
/// The overlay's name (the layer surface's namespace), by which the renderer's inspect socket
/// knows it.
static OVERLAY_NAME: OnceLock<&'static str> = OnceLock::new();
/// What was last asked of the overlay, to change only what changed.
static APPLIED: Mutex<Option<Applied>> = Mutex::new(None);
/// Content laid out larger than the declared thickness has been said (once per process).
static TALLER_SAID: AtomicBool = AtomicBool::new(false);

#[derive(Clone, PartialEq)]
struct Applied {
    node: kit_core::NodeId,
    surface: ShellSurface,
    phase: Phase,
}

impl Applied {
    /// Showing was asked for and not taken back (`opening` or `shown`).
    fn requested(&self) -> bool {
        self.phase != Phase::Hidden
    }
}

/// Where a surface is between being asked for and being on screen. `Shown` is the truth the
/// inspect interface and the app may rely on: the first frame after the show has been presented
/// by the compositor. For a surface that reserves space, that frame carries the reservation: it
/// is set from the declared thickness before the surface's first commit (T390). Each show has
/// its own number, so that an answer about an earlier show changes nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Hidden,
    Opening { show: u32 },
    Shown,
}

#[derive(Clone, Copy, Debug)]
enum PhaseEvent {
    /// A show was asked for.
    ShowRequested { show: u32 },
    /// A frame of that show was presented.
    FramePresented { show: u32 },
    Hidden,
}

fn step(phase: Phase, event: PhaseEvent) -> Phase {
    match (phase, event) {
        (_, PhaseEvent::Hidden) => Phase::Hidden,
        (_, PhaseEvent::ShowRequested { show }) => Phase::Opening { show },
        (Phase::Opening { show }, PhaseEvent::FramePresented { show: s }) if s == show => Phase::Shown,
        (p, _) => p,
    }
}

/// The number of the latest show.
static SHOW: AtomicU32 = AtomicU32::new(0);

fn phase_event(e: PhaseEvent) {
    let mut applied = APPLIED.lock().unwrap();
    if let Some(a) = applied.as_mut() {
        let before = a.phase;
        a.phase = step(a.phase, e);
        if before != Phase::Shown && a.phase == Phase::Shown {
            trace_at("shown");
        }
    }
}

/// Whether this process draws shell surfaces instead of a window.
pub fn active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

/// Batches whose presentation the app asked for (`Batch::notify`) while its tree had no surface
/// to show it: a shell app has no window that presents one, until its first surface is shown. They are answered when that surface's first frame is presented.
static PRESENTED_PENDING: Mutex<Vec<u64>> = Mutex::new(Vec::new());

/// For a batch the app wants told of when presented: whether it waits here for the first
/// surface's first frame (a shell app that has shown no surface yet). Otherwise the
/// caller asks the transaction it applies in, as for a window or for a surface already made.
pub(crate) fn defer_presented(seq: u64) -> bool {
    if !active() || OVERLAY.get().is_some() {
        return false;
    }
    PRESENTED_PENDING.lock().unwrap().push(seq);
    true
}

/// The overlay that draws the surface, once there is one.
pub(crate) fn overlay() -> Option<&'static OverlayHandle<Host>> {
    OVERLAY.get()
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

/// What losing the surface means: before it was ever shown, the display server refused it (the
/// process exits 69 with the renderer's reason); after, it closed a surface that was shown
/// (`onClose`).
#[derive(Debug, PartialEq)]
enum Lost {
    Refused(String),
    Closed,
}

fn lost(ever_shown: bool, failure: Option<String>) -> Lost {
    if ever_shown {
        Lost::Closed
    } else {
        Lost::Refused(failure.unwrap_or_else(|| "the display server refused the surface".into()))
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

fn display(s: &ShellSurface) -> DisplayTarget {
    if let Some(d) = &s.display {
        eprintln!("kit: shell surface {}: display {d:?}: naming a display is not supported yet; using the main display", s.name);
    }
    DisplayTarget::Primary
}

/// The overlay's spec for the first surface. What cannot change later is chosen here: the name
/// (the layer surface's namespace) and whether it takes the keyboard on a press.
fn spec(s: &ShellSurface) -> OverlaySpec<Host> {
    let app_id = APP_ID.get().cloned().flatten();
    let name: &'static str = Box::leak(s.namespace(app_id.as_deref()).into_boxed_str());
    let _ = OVERLAY_NAME.set(name);
    let keys = if s.keyboard == Keyboard::OnPress { KeyPolicy::OnDemand } else { KeyPolicy::Exclusive };
    let options = OverlayOptions { placement: Some(placement(s)), display: display(s), keys, input: input(s.pointer), ..OverlayOptions::default() };
    let mut spec = OverlaySpec::new(name, (0.0, 0.0), crate::view::view)
        .poll(crate::view::poll)
        .on_key(on_key)
        .compositor(rune::compose::StatelessCompositor::new(crate::scene::Scenes::default()))
        // A layer surface, never an ordinary window in its place: where none is offered the
        // overlay fails, and the process exits 69 (patches/rune/README.md, "Overlays: a layer
        // surface or nothing").
        .wayland(WaylandSurface::LayerOnly)
        .on_availability(on_availability)
        .options(options)
        .keyboard_dispatch(crate::platform::INPUT_AT_ONCE.0)
        .pointer_dispatch(crate::platform::INPUT_AT_ONCE.1)
        .sizing(sizing(s))
        .wayland_layer(layer(s.level))
        .span_edge(s.edge.is_some() && s.align == EdgeAlign::Stretch)
        // The reserved space is known from the props, so it goes with the surface's first
        // commit, before anything is laid out or drawn (T390).
        .exclusive_zone(zone(s));
    // As in a window (lib.rs): an element with no motion of its own appears and leaves at once. The
    // renderer has no call for it on an overlay, whose elements would fade in and out.
    spec.runtime.presence_opt_in = true;
    spec
}

/// The space a surface keeps windows out of, as the overlay takes it.
fn zone(s: &ShellSurface) -> ExclusiveZone {
    s.reserved().map_or(ExclusiveZone::Auto, ExclusiveZone::Reserve)
}

/// The surface has been shown at least once: losing it later is the display server closing it
/// (a display unplugged), told to the app as `onClose`, not a reason to exit.
static EVER_SHOWN: AtomicBool = AtomicBool::new(false);

/// Asks for the surface to be shown. `KIT_SHELL_TEST_SHOW_DELAY_MS` (tests only) holds the
/// request back that long, standing in for a slow first frame.
fn show(o: &OverlayHandle<Host>) -> Phase {
    trace_at("show requested");
    let n = SHOW.fetch_add(1, Ordering::Relaxed) + 1;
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
    o.after_presented(move |_h: &mut Host, p, _tx: &mut Tx| {
        trace_at(&format!("first frame presented after the show: {p:?}"));
        if p.is_presented() {
            phase_event(PhaseEvent::FramePresented { show: n });
            let ms = crate::now_ms();
            for seq in std::mem::take(&mut *PRESENTED_PENDING.lock().unwrap()) {
                crate::emit(kit_core::protocol::Event::Presented { seq, ms });
            }
        }
    });
    step(Phase::Hidden, PhaseEvent::ShowRequested { show: n })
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
    if trace() {
        eprintln!("kit: shell surface key: {k:?}");
    }
    crate::view::on_key(h, k, tx)
}

fn on_availability(h: &mut Host, a: Availability, tx: &mut Tx) {
    match a {
        Availability::Available => {
            trace_at("available");
            // The keyboard is asked for once the surface exists: a request made before it is
            // mapped is not kept.
            let wants_keys = APPLIED.lock().unwrap().as_ref().is_some_and(|a| a.requested() && a.surface.keyboard == Keyboard::WhileShown);
            if wants_keys && let Some(o) = OVERLAY.get() {
                o.request_keys();
                // The field marked to take focus first takes it now that the surface has the
                // keyboard: at the first build it had none to take.
                let first = h.tree().nodes.values().filter(|n| n.props.autofocus).min_by_key(|n| n.key.clone()).map(|n| n.key.clone());
                if let Some(key) = first {
                    tx.focus(key, false);
                }
            }
            if !EVER_SHOWN.swap(true, Ordering::Relaxed) && trace() {
                let d = OVERLAY.get().and_then(|o| o.surface_description()).unwrap_or_default();
                let c = OVERLAY.get().map(|o| o.capabilities());
                eprintln!("kit: shell surface available: {d}; keys asked: {wants_keys}; {c:?}");
            }
        }
        Availability::Unavailable => match lost(EVER_SHOWN.load(Ordering::Relaxed), OVERLAY.get().and_then(|o| o.failure())) {
            Lost::Refused(why) => unavailable(&why),
            Lost::Closed => {
                let node = APPLIED.lock().unwrap().as_ref().map(|a| a.node);
                if let Some(id) = node {
                    crate::emit(kit_core::protocol::Event::Dismiss { id });
                }
            }
        },
        _ => {}
    }
}

/// After a batch has been applied to the tree: shows, changes or hides the surface the tree
/// declares. Runs on the drawing thread, on the state the batch was applied through (the app's
/// before the first surface, the overlay's after).
pub(crate) fn after_batch(host: &mut Host) {
    if !active() {
        return;
    }
    let surfaces: Vec<(kit_core::NodeId, ShellSurface)> = host.tree().shell_surfaces().into_iter().map(|(id, s)| (id, s.clone())).collect();
    if surfaces.len() > 1 {
        let names: Vec<&str> = surfaces.iter().map(|(_, s)| s.name.as_str()).collect();
        eprintln!("kit: {} shell surfaces ({}): one per process for now; only {} is shown", names.len(), names.join(", "), names[0]);
    }
    *DECLARED.lock().unwrap() = surfaces.iter().map(|(id, s)| (*id, s.name.clone(), s.level)).collect();
    let first = surfaces.into_iter().next();
    let mut applied = APPLIED.lock().unwrap();
    let Some(o) = OVERLAY.get() else {
        // The first surface: an overlay made for it, which takes what this state keeps of it.
        if let Some((node, surface)) = first {
            let taken = SendHost(host.hand_over(node));
            let first = surface.clone();
            let handle = crate::HANDLE.get().expect("running").app.overlay(move || {
                (spec(&first), taken.take())
            });
            // Its menus open out of it (popups.rs).
            #[cfg(feature = "overlay-surfaces")]
            crate::popups::bind_shell(&handle);
            let phase = show(&handle);
            if surface.keyboard == Keyboard::WhileShown {
                handle.request_keys();
            }
            let _ = OVERLAY.set(handle);
            *applied = Some(Applied { node, surface, phase });
        }
        return;
    };
    match (first, applied.as_mut()) {
        (None, Some(a)) if a.requested() => {
            #[cfg(feature = "overlay-surfaces")]
            crate::popups::shell_hiding();
            o.hide();
            a.phase = step(a.phase, PhaseEvent::Hidden);
        }
        (Some((node, s)), Some(a)) => {
            let was = a.clone();
            if was.requested() && was.surface == s && was.node == node {
                return;
            }
            if (s.keyboard == Keyboard::OnPress) != (was.surface.keyboard == Keyboard::OnPress) {
                eprintln!("kit: shell surface {}: keyboard changed to or from onPress; this takes effect when the process starts again", s.name);
            }
            if s.name != was.surface.name {
                eprintln!("kit: shell surface {}: a surface keeps the name it was first shown with ({}) for now", s.name, was.surface.name);
            }
            if s.level != was.surface.level {
                o.set_wayland_layer(layer(s.level));
            }
            if s.edge != was.surface.edge || s.align != was.surface.align || s.offset != was.surface.offset {
                o.set_placement(Some(placement(&s)));
                o.set_span_edge(s.edge.is_some() && s.align == EdgeAlign::Stretch);
            }
            if s.pointer != was.surface.pointer {
                o.set_input(input(s.pointer));
            }
            if s.reserved() != was.surface.reserved() {
                o.set_exclusive_zone(zone(&s));
            }
            let phase = if was.requested() { was.phase } else { show(o) };
            let keys_now = s.keyboard == Keyboard::WhileShown;
            let keys_before = was.requested() && was.surface.keyboard == Keyboard::WhileShown;
            if keys_now && !keys_before {
                o.request_keys();
            } else if !keys_now && keys_before {
                o.release_keys();
            }
            *a = Applied { node, surface: s, phase };
        }
        _ => {}
    }
}

/// The shell surface's element was laid out at `rect` (window points): content that needs more
/// than the declared thickness is clipped, and said once.
pub(crate) fn laid_out(rect: [f32; 4]) {
    let applied = APPLIED.lock().unwrap();
    let Some(s) = applied.as_ref().filter(|a| a.requested()).map(|a| &a.surface) else { return };
    let (Some(edge), Some(t)) = (s.edge, s.across()) else { return };
    let needs = if edge.is_horizontal() { rect[3] } else { rect[2] };
    if let Some(line) = taller_line(&s.name, needs, t)
        && !TALLER_SAID.swap(true, Ordering::Relaxed)
    {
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
pub(crate) fn element(id: kit_core::NodeId, s: Option<&ShellSurface>, is_row: bool) -> rune::El {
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
    e.drawn_rect_into(&live).on_layout_any(|rect, tx: &mut Tx| {
        laid_out(rect);
        tx.live_only();
    })
}

static INSPECT_SAID_SHOWN: AtomicBool = AtomicBool::new(false);

/// The surfaces the tree declared at its last batch: their node, name and level.
static DECLARED: Mutex<Vec<(kit_core::NodeId, String, Level)>> = Mutex::new(Vec::new());

/// A declared surface as the inspect interface addresses it (T543): its name, and, while it is
/// asked to be shown (opening or shown), the renderer's name for the overlay that draws it.
pub(crate) struct Addressed {
    pub name: String,
    pub overlay: Option<&'static str>,
}

/// The surfaces the tree declared at its last batch, in order.
pub(crate) fn addressed() -> Vec<Addressed> {
    let applied = APPLIED.lock().unwrap().clone();
    let overlay = OVERLAY_NAME.get().copied().filter(|_| OVERLAY.get().is_some());
    DECLARED
        .lock()
        .unwrap()
        .iter()
        .map(|(id, name, _)| Addressed {
            name: name.clone(),
            overlay: overlay.filter(|_| applied.as_ref().is_some_and(|a| a.node == *id && a.requested())),
        })
        .collect()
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
    let overlay = OVERLAY_NAME.get().copied().filter(|_| OVERLAY.get().is_some());
    let applied = APPLIED.lock().unwrap().clone();
    let declared = DECLARED.lock().unwrap().clone();
    // The sizes read first: the content is asked of the renderer's loop, which takes this lock.
    let sizes: Vec<[f32; 4]> = {
        let live = crate::live::shared();
        declared.iter().map(|(id, _, _)| live.rects.get(id).map(|l| l.get()).unwrap_or([0.0; 4])).collect()
    };
    let children = declared
        .into_iter()
        .zip(sizes)
        .map(|((id, name, level), r)| -> Result<kit_core::inspect::InspectNode, String> {
            let phase = applied.as_ref().filter(|a| a.node == id).map_or(Phase::Hidden, |a| a.phase);
            let shown = phase == Phase::Shown;
            if shown && !INSPECT_SAID_SHOWN.swap(true, Ordering::Relaxed) {
                trace_at("inspect tree first says shown");
            }
            let mut states: Vec<String> = match phase {
                Phase::Hidden => vec![],
                Phase::Opening { .. } => vec!["opening".into()],
                Phase::Shown => vec!["shown".into()],
            };
            if phase != Phase::Hidden {
                states.push(match OVERLAY.get().map(|o| o.availability()) {
                    Some(Availability::Available) => "available".into(),
                    Some(Availability::Unavailable) => "unavailable".into(),
                    _ => "pending".into(),
                });
            }
            let children = match overlay {
                Some(o) if phase != Phase::Hidden => content(o, shown)?,
                _ => vec![],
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

/// The overlay's state, on its way there from the app's: made and consumed on the drawing thread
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
        assert_eq!(lost(false, Some(why.clone())), Lost::Refused(why.clone()));
        assert_eq!(reason_line(&why), "kit: no shell surface: the compositor offers no layer-shell to this client");
        assert_eq!(lost(false, None), Lost::Refused("the display server refused the surface".into()));
        assert_eq!(UNAVAILABLE_EXIT, 69);
    }

    #[test]
    fn shown_only_once_its_first_frame_is_presented() {
        let opening = step(Phase::Hidden, PhaseEvent::ShowRequested { show: 1 });
        assert!(matches!(opening, Phase::Opening { .. }), "asking is not showing");
        assert_eq!(step(opening, PhaseEvent::FramePresented { show: 1 }), Phase::Shown);
        // A frame of an earlier show changes nothing.
        let again = step(Phase::Hidden, PhaseEvent::ShowRequested { show: 2 });
        assert_eq!(step(again, PhaseEvent::FramePresented { show: 1 }), again);
        assert_eq!(step(Phase::Shown, PhaseEvent::Hidden), Phase::Hidden);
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
        assert_eq!(lost(true, Some("output removed".into())), Lost::Closed);
    }
}
