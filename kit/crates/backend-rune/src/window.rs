//! A window opened without its title bar (kit_core::backend::TitleBar::Hidden): the renderer's
//! frame for it, the window's own controls placed where the app's element asks
//! (`window_controls`), the element sized to them, and the bar that moves the window
//! (`moves_window`).
//!
//! On macOS the window is the renderer's titlebar window (`App::titlebar`): a full-size content
//! view under a transparent, title-less title bar, only the elements marked `.window_drag()`
//! moving the window, and AppKit's own three buttons kept, at AppKit's size and pitch, with the
//! close button's top-left where `Titlebar::traffic_lights` puts it (kept there by the renderer
//! across resizes and AppKit's own relayouts; in full screen the system moves them, and the
//! renderer reports none over the content). On Linux, on our compositor (one that offers its
//! window shape protocol, shape.rs), the window opens bare (the renderer's borderless window: no
//! frame of the compositor's, none of the renderer's), the compositor draws the controls where
//! the element asks and moves the window from the bar (shape.rs tells it), the element is as wide
//! as the design's lights, and the bar also moves the window itself while the app answers.
//! Elsewhere the request changes nothing for now: the window keeps its frame, nothing moves it
//! from the content, and the controls' element takes no room.

use std::cell::{Cell, RefCell};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use kit_core::NodeId;
use kit_core::backend::TitleBar;
use kit_core::protocol::WindowControls;
use rune::{App, Chrome, Cx, El, Titlebar, TransientOutcome, TransientParent, Tx, WindowOptions};

use crate::host::{Host, Slot};
use crate::windows::PerWindow;

/// The windows are opened without their title bar on a platform where that means something.
static FRAMELESS: AtomicBool = AtomicBool::new(false);
/// The app asked for its windows without their title bar, wherever it runs.
static ASKED_HIDDEN: AtomicBool = AtomicBool::new(false);
/// The app's name, for a window that the app gives no title.
static APP_NAME: OnceLock<&'static str> = OnceLock::new();

/// A window's own controls.
#[derive(Default)]
struct Controls {
    /// Where they end, from its start edge, in the last view run: the renderer's titlebar inset (0
    /// when none are over the content).
    inset: Cell<f32>,
    /// The element that asked for them, as last built.
    asked: Cell<Option<NodeId>>,
    /// What the person may not do with it, as the app last said ([`set_controls`]).
    is_close_off: Cell<bool>,
    is_minimize_off: Cell<bool>,
    drawn_on: RefCell<Option<DrawnOn>>,
}

thread_local! {
    static CONTROLS: PerWindow<Controls> = const { PerWindow::new() };
}

fn of(slot: Slot) -> std::rc::Rc<Controls> {
    CONTROLS.with(|all| all.of(slot))
}

/// A further window's go with it.
pub(crate) fn forget(slot: Slot) {
    CONTROLS.with(|all| all.forget(slot));
}

/// The bar's height the window opens with, until the app's element places the controls: the
/// Window component's bar with large controls (44), whose center line the renderer's default
/// placement (16 in, centered in the band) already matches.
const OPENING_BAR: f32 = 44.0;

/// The room of the window's controls on our compositor: the design's three 12-point lights, 8
/// apart (windowFrame.tsx). The compositor draws its own buttons centered in it.
const SHAPED_CONTROLS: f32 = 52.0;

/// The app's own name, by which its windows open.
pub(crate) fn app_is_called(name: &'static str) {
    let _ = APP_NAME.set(name);
}

pub(crate) fn app_name() -> &'static str {
    APP_NAME.get().copied().unwrap_or_default()
}

/// The window is called `title`, or else as the app is: where the desktop lists windows, in the
/// platform's title bar, and by a screen reader.
pub(crate) fn call(h: &mut Host, title: Option<String>, tx: &mut Tx) {
    if h.title != title {
        tx.set_title(title.as_deref().unwrap_or(app_name()));
        h.title = title;
    }
}

/// The window belongs to the one that its element names, another program's (`<Window parent isModal>`),
/// and holds it while the app answers ([`crate::busy::lets_go`]). In the batch that says so, so
/// before the window's first frame: the renderer takes this ahead of the release or the open that
/// goes with it. macOS has nothing like it, and the window is left as it is.
pub(crate) fn belong_as_it_says(h: &mut Host) {
    if !cfg!(target_os = "linux") {
        return;
    }
    let (parent, is_modal) = h.tree().window_props(h.root).map(|n| (n.parent.clone(), n.modal)).unwrap_or_default();
    let is_modal = is_modal && parent.is_some() && !crate::busy::lets_go();
    if h.belongs == (parent.clone(), is_modal) {
        return;
    }
    let is_another = h.belongs.0 != parent;
    let over = parent.as_deref().and_then(TransientParent::parse_foreign);
    if is_another {
        if parent.is_some() && over.is_none() {
            stands_alone("what names it cannot be read");
        }
        h.awaits_parent.set(over.is_some());
    }
    if let Some(handle) = crate::windows::of_slot(h.slot) {
        handle.set_transient_for(over, is_modal);
    }
    h.belongs = (parent, is_modal);
}

/// The app's own window opens again, another one to the display server. It keeps the parent it closed
/// with until its element names one, and how that goes is read again.
pub(crate) fn opened(h: &Host) {
    h.awaits_parent.set(h.belongs.0.is_some());
}

/// Whether the app answers has changed: the windows that hold another let go of it, or hold it again.
pub(crate) fn holds_or_lets_go() {
    for window in crate::windows::open().into_iter().filter_map(crate::windows::of_slot) {
        window.update_if(|h, _| {
            belong_as_it_says(h);
            false
        });
    }
}

/// How it went with the parent the window was given, once the display server has said: a line in the
/// log when it has none after all. The app is not told, and the window is an ordinary one.
pub(crate) fn read_parent(h: &Host) {
    if !h.awaits_parent.get() {
        return;
    }
    let Some(outcome) = crate::windows::transient_outcome(h.slot) else { return };
    h.awaits_parent.set(false);
    match outcome {
        TransientOutcome::Applied => {}
        TransientOutcome::ParentGone => stands_alone("that window is gone, or was refused"),
        _ => stands_alone("the desktop has no way to, or that window is an X11 program's"),
    }
}

/// Never with the handle: whoever has it can hold that window.
fn stands_alone(why: &str) {
    eprintln!("kit: a window is shown on its own, not over the window it belongs to: {why}");
}

/// At the app's start, before its window: how its windows' frames are asked for, and whether our
/// compositor is there to draw their shape. `shell`: the app opens no window.
pub(crate) fn start(title_bar: TitleBar, shell: bool) {
    let is_hidden = title_bar == TitleBar::Hidden;
    ASKED_HIDDEN.store(is_hidden, Ordering::Relaxed);
    FRAMELESS.store(cfg!(target_os = "macos") && is_hidden, Ordering::Relaxed);
    if cfg!(target_os = "linux") && is_hidden {
        crate::shape::probe(shell);
    }
}

/// The frame of one of the app's windows, once [`start`] has said which.
pub(crate) fn apply(app: App<Host>) -> App<Host> {
    if frameless() {
        return app.chrome(Chrome { full_size_content: true, drag_regions: true, traffic_lights: None }).titlebar(Titlebar::new(OPENING_BAR));
    }
    if crate::shape::active() {
        // Bare: no decorations (the compositor is asked for none of its own), no frame of the
        // renderer's, and `.window_drag()` moving the window while we answer. Transparent: a
        // frame whose chrome is the material (material.rs) is drawn translucent over the
        // compositor's blur, which an opaque window (an opaque buffer, an opaque region over
        // the whole window) would hide; in its opaque form it paints every pixel anyway.
        return app
            .window_options(WindowOptions::default().borderless(true).transparent(true))
            .chrome(Chrome { full_size_content: false, drag_regions: true, traffic_lights: None });
    }
    // An ordinary titled window: macOS's title bar above our content.
    app.chrome(Chrome { full_size_content: false, ..Chrome::DEFAULT })
}

/// Whether the window was opened without its title bar where that changes the window.
pub(crate) fn frameless() -> bool {
    FRAMELESS.load(Ordering::Relaxed)
}

/// The app's word on the person's close and minimize of the window. Whether it is another.
pub(crate) fn set_controls(slot: Slot, c: WindowControls) -> bool {
    let w = of(slot);
    let was = (w.is_close_off.replace(!c.closable), w.is_minimize_off.replace(!c.minimizable));
    #[cfg(target_os = "macos")]
    macos::set_buttons(controls(slot));
    was != (!c.closable, !c.minimizable)
}

/// What the person may do with the window now: what the app said, while it answers. Once it is drawn
/// busy, or its thread has ended, it could not take its word back: both then.
pub(crate) fn controls(slot: Slot) -> WindowControls {
    let (w, has_word) = (of(slot), !crate::busy::shown());
    WindowControls { closable: !w.is_close_off.get() || !has_word, minimizable: !w.is_minimize_off.get() || !has_word }
}

/// Whether a close the person asks for does nothing.
pub(crate) fn refuses_close(slot: Slot) -> bool {
    !controls(slot).closable
}

/// What draws the window, as the inspect's `window` request reports it and the log says when it
/// changes: `on` is "gpu", "gpu-software" (a GPU that is a software rasterizer, such as a VM's),
/// "cpu" (the software painter) or "pending" (not settled yet: the first frames are drawn on the
/// CPU while the GPU is made); `gpu` names the GPU adapter once one was made; `why` is the reason
/// the GPU was given up, when it was.
#[derive(Clone, Default, PartialEq)]
struct DrawnOn {
    on: &'static str,
    gpu: Option<&'static str>,
    why: Option<&'static str>,
}

/// The window built last is drawn on a GPU.
static ON_GPU: AtomicBool = AtomicBool::new(false);

/// Whether the windows are drawn on a GPU, where a large picture is put apart from the frames
/// (image.rs). Not while the CPU draws the first ones: it draws a picture as soon as it is decoded.
pub(crate) fn is_on_gpu() -> bool {
    ON_GPU.load(Ordering::Relaxed)
}

/// Reads what draws the window, at each build: the renderer settles it per window and says why it
/// gave the GPU up. One line on the log when it changes.
fn read_drawn_on(w: &Controls, cx: &Cx<Host>) {
    let on = match cx.render_tier() {
        None => "pending",
        Some(rune::RenderTier::HardwareGpu) => "gpu",
        Some(rune::RenderTier::SoftwareGpu) => "gpu-software",
        Some(rune::RenderTier::SoftwareCpu) => "cpu",
        Some(_) => "other",
    };
    let notes = rune::marks::notes();
    let note = |key: &str| notes.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
    let now = DrawnOn { on, gpu: note("adapter"), why: note("gpu.window.why") };
    // macOS draws nothing on the CPU first, and off screen never says that it has settled.
    let is_first_on_gpu = cfg!(target_os = "macos") && on == "pending" && now.gpu.is_some();
    ON_GPU.store(is_first_on_gpu || matches!(on, "gpu" | "gpu-software"), Ordering::Relaxed);
    let mut last = w.drawn_on.borrow_mut();
    if last.as_ref() != Some(&now) {
        let gpu = now.gpu.map(|g| format!(" (GPU: {g})")).unwrap_or_default();
        let why = now.why.map(|w| format!("; the GPU was given up: {w}")).unwrap_or_default();
        eprintln!("kit: the window is drawn on: {on}{gpu}{why}");
        *last = Some(now);
    }
}

/// Before the tree is built: what the window's controls take, for the elements that hold them.
pub(crate) fn before_build(slot: Slot, cx: &Cx<Host>) {
    let w = of(slot);
    read_drawn_on(&w, cx);
    crate::shape::window_view();
    // On our compositor, the controls are over the content except in full screen (none there).
    let inset = if frameless() {
        cx.titlebar_inset()
    } else if crate::shape::active() && !cx.is_full_screen() {
        SHAPED_CONTROLS
    } else {
        0.0
    };
    w.inset.set(inset);
}

/// A value that changes when what the controls take does, for the built subtrees' versions:
/// an element that holds them is built again when it changes (entering full screen).
pub(crate) fn version(slot: Slot) -> u64 {
    of(slot).inset.get().to_bits() as u64
}

/// The element that holds the controls, asking for them at `start` from the window's start
/// edge: as wide as they are, from `start` to their end edge, or taking no room when the window
/// has none over its content.
pub(crate) fn holder(e: El, slot: Slot, id: NodeId, start: f32) -> El {
    let w = of(slot);
    w.asked.set(Some(id));
    let inset = w.inset.get();
    if crate::shape::active() {
        // The controls' own width, wherever the element is (the compositor puts them on it).
        return if inset > 0.0 { e.w(inset).min_w(inset) } else { e.hidden(true) };
    }
    if inset > start { e.w(inset - start).min_w(inset - start) } else { e.hidden(true) }
}

/// An element that moves the window: only in a window opened without its title bar.
pub(crate) fn mover(e: El) -> El {
    if frameless() || crate::shape::active() { e.window_drag() } else { e }
}

/// After the tree is built: the controls go where the element that holds them asks, their center
/// on its center line. The renderer moves them from the next frame on, and what they take with
/// them.
pub(crate) fn after_build(h: &Host, cx: &mut Cx<Host>) {
    crate::shape::after_build(h);
    crate::material::after_build(h);
    // A window just opened has all its buttons, and one drawn busy gets them back.
    #[cfg(target_os = "macos")]
    macos::set_buttons(controls(h.slot));
    crate::content_size::after_build(h);
    if !frameless() {
        return;
    }
    let w = of(h.slot);
    let Some(c) = w.asked.get().and_then(|id| h.tree().nodes.get(&id)?.props.window_controls) else {
        w.asked.set(None);
        return;
    };
    // The renderer places the buttons by their frame's top: the frame's own height, read from
    // the window (16 points on macOS 27, round a 14-point light), centered on the line.
    #[cfg(target_os = "macos")]
    let height = macos::button_height().unwrap_or(Chrome::TRAFFIC_LIGHT);
    #[cfg(not(target_os = "macos"))]
    let height = Chrome::TRAFFIC_LIGHT;
    let top = c.center - height / 2.0;
    cx.set_titlebar(Titlebar::new(2.0 * c.center).traffic_lights(c.start, top));
}

/// The inspect interface's `window` request: the title bar the app asked for, whether that
/// changed the window here (`frameless`), its shape and its material as told to our compositor
/// (null where nothing is asked), the frames of its own controls over the content, whether the
/// person may close and minimize it (`closable`, `minimizable`; `buttons`: which of macOS's close,
/// minimize and zoom buttons take a press), and what draws it (`drawnOn`, as of the last build).
pub(crate) fn report(slot: Slot) -> serde_json::Value {
    #[cfg(target_os = "macos")]
    let (controls, full_screen) = macos::controls();
    #[cfg(not(target_os = "macos"))]
    let (controls, full_screen): (Vec<[f32; 4]>, bool) = (Vec::new(), false);
    #[cfg(target_os = "macos")]
    let buttons = macos::enabled_buttons();
    #[cfg(not(target_os = "macos"))]
    let buttons: Option<[bool; 3]> = None;
    let may = self::controls(slot);
    let drawn = of(slot).drawn_on.borrow().clone().unwrap_or_default();
    serde_json::json!({
        "titleBar": if ASKED_HIDDEN.load(Ordering::Relaxed) { "hidden" } else { "shown" },
        "frameless": frameless(),
        "shaped": crate::shape::active(),
        "shape": crate::shape::report(slot),
        "material": crate::material::report(slot),
        "controls": controls,
        "closable": may.closable,
        "minimizable": may.minimizable,
        "buttons": buttons,
        "fullScreen": full_screen,
        "drawnOn": { "on": if drawn.on.is_empty() { "pending" } else { drawn.on }, "gpu": drawn.gpu, "why": drawn.why },
    })
}

#[cfg(target_os = "macos")]
mod macos {
    use objc2::runtime::AnyObject;
    use objc2::{Encode, Encoding, class, msg_send};

    /// An `NSRect` (`CGRect` on 64-bit macOS).
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Rect {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    }

    // SAFETY: the layout and encoding of `CGRect` (two structs of two doubles).
    unsafe impl Encode for Rect {
        const ENCODING: Encoding = Encoding::Struct(
            "CGRect",
            &[Encoding::Struct("CGPoint", &[f64::ENCODING, f64::ENCODING]), Encoding::Struct("CGSize", &[f64::ENCODING, f64::ENCODING])],
        );
    }

    /// NSWindowStyleMaskFullScreen and NSWindowStyleMaskFullSizeContentView.
    const FULL_SCREEN: u64 = 1 << 14;
    const FULL_SIZE_CONTENT: u64 = 1 << 15;
    /// NSWindowStyleMaskTitled, NSWindowStyleMaskClosable and NSWindowStyleMaskMiniaturizable.
    const TITLED: u64 = 1;
    const CLOSABLE: u64 = 1 << 1;
    const MINIATURIZABLE: u64 = 1 << 2;

    thread_local! {
        /// The close button's frame height, once read.
        static HEIGHT: std::cell::Cell<Option<f32>> = const { std::cell::Cell::new(None) };
    }

    /// The app's window, titled and no panel (a menu's surface): the backend opens one. Null without.
    ///
    /// # Safety
    /// On the main thread.
    unsafe fn app_window() -> *mut AnyObject {
        // SAFETY: AppKit getters on the main thread, as the caller says.
        unsafe {
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            let windows: *mut AnyObject = if app.is_null() { app } else { msg_send![app, windows] };
            let n: usize = if windows.is_null() { 0 } else { msg_send![windows, count] };
            for i in 0..n {
                let win: *mut AnyObject = msg_send![windows, objectAtIndex: i];
                let mask: u64 = msg_send![win, styleMask];
                let is_panel: bool = msg_send![win, isKindOfClass: class!(NSPanel)];
                if mask & TITLED != 0 && !is_panel {
                    return win;
                }
            }
            std::ptr::null_mut()
        }
    }

    /// Whether the window's close and minimize buttons, their menu items and their shortcuts take the
    /// person's press: AppKit draws the ones that do not in the grey of an inactive window. The
    /// renderer sets this only as it makes a window, all on. Done when it changes, and looked at each
    /// time the view is built while one is off, for a window opened since.
    pub(super) fn set_buttons(may: super::WindowControls) {
        thread_local! {
            static IS_ANY_OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        }
        let is_any_off = !(may.closable && may.minimizable);
        if !is_any_off && !IS_ANY_OFF.with(std::cell::Cell::get) {
            return;
        }
        // SAFETY: AppKit on the main thread (the caller runs on the drawing thread, macOS's main
        // thread); null objects are checked before use.
        unsafe {
            let win = app_window();
            if win.is_null() {
                return;
            }
            IS_ANY_OFF.with(|c| c.set(is_any_off));
            let was: u64 = msg_send![win, styleMask];
            let mut mask = was & !(CLOSABLE | MINIATURIZABLE);
            if may.closable {
                mask |= CLOSABLE;
            }
            if may.minimizable {
                mask |= MINIATURIZABLE;
            }
            if mask == was {
                return;
            }
            // AppKit may take the keyboard from the content as the style changes: given back, as
            // the renderer's own change of the style does.
            let responder: *mut AnyObject = msg_send![win, firstResponder];
            let _: () = msg_send![win, setStyleMask: mask];
            let now: *mut AnyObject = msg_send![win, firstResponder];
            if now != responder && !responder.is_null() {
                let _: bool = msg_send![win, makeFirstResponder: responder];
            }
        }
    }

    /// Whether the window's close, minimize and zoom buttons take a press; None without a window.
    pub(super) fn enabled_buttons() -> Option<[bool; 3]> {
        // SAFETY: as in set_buttons.
        unsafe {
            let win = app_window();
            if win.is_null() {
                return None;
            }
            // NSWindowCloseButton, NSWindowMiniaturizeButton, NSWindowZoomButton.
            Some([0usize, 1, 2].map(|kind| {
                let b: *mut AnyObject = msg_send![win, standardWindowButton: kind];
                if b.is_null() {
                    return false;
                }
                let is_enabled: bool = msg_send![b, isEnabled];
                is_enabled
            }))
        }
    }

    /// The height of the window's close button's frame, in points: what the renderer's
    /// placement counts from (`Titlebar::traffic_lights` is that frame's top). Read once.
    pub(super) fn button_height() -> Option<f32> {
        if let Some(h) = HEIGHT.with(std::cell::Cell::get) {
            return Some(h);
        }
        let h = controls_frames(false).0.first().map(|r| r[3]).filter(|h| *h > 0.0);
        HEIGHT.with(|c| c.set(h));
        h
    }

    /// The frames of the window's close, minimize and zoom buttons, in the content view's points
    /// from its top-left, when they are shown over a full-size content view (none under a title
    /// bar, in full screen, or hidden); and whether the window is in full screen. The app's first
    /// visible window: the backend opens one.
    pub(super) fn controls() -> (Vec<[f32; 4]>, bool) {
        controls_frames(true)
    }

    /// As `controls`; with `over_content` false, the buttons' frames whatever the window's style.
    fn controls_frames(over_content: bool) -> (Vec<[f32; 4]>, bool) {
        // SAFETY: AppKit getters on the main thread (the caller runs on the drawing thread,
        // macOS's main thread); null objects are checked before use.
        unsafe {
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            if app.is_null() {
                return (Vec::new(), false);
            }
            let windows: *mut AnyObject = msg_send![app, windows];
            let n: usize = if windows.is_null() { 0 } else { msg_send![windows, count] };
            for i in 0..n {
                let win: *mut AnyObject = msg_send![windows, objectAtIndex: i];
                let visible: bool = msg_send![win, isVisible];
                let content: *mut AnyObject = msg_send![win, contentView];
                if !visible || content.is_null() {
                    continue;
                }
                let mask: u64 = msg_send![win, styleMask];
                let full_screen = mask & FULL_SCREEN != 0;
                if over_content && (full_screen || mask & FULL_SIZE_CONTENT == 0) {
                    return (Vec::new(), full_screen);
                }
                let flipped: bool = msg_send![content, isFlipped];
                let bounds: Rect = msg_send![content, bounds];
                let mut out = Vec::new();
                // NSWindowCloseButton, NSWindowMiniaturizeButton, NSWindowZoomButton.
                for kind in 0usize..3 {
                    let b: *mut AnyObject = msg_send![win, standardWindowButton: kind];
                    if b.is_null() {
                        continue;
                    }
                    let hidden: bool = msg_send![b, isHiddenOrHasHiddenAncestor];
                    if hidden {
                        continue;
                    }
                    let own: Rect = msg_send![b, bounds];
                    let r: Rect = msg_send![content, convertRect: own, fromView: b];
                    let y = if flipped { r.y } else { bounds.h - r.y - r.h };
                    out.push([r.x as f32, y as f32, r.w as f32, r.h as f32]);
                }
                // From the start: the button nearest the window's start edge first.
                out.sort_by(|a, b| a[0].total_cmp(&b[0]));
                return (out, false);
            }
            (Vec::new(), false)
        }
    }
}
