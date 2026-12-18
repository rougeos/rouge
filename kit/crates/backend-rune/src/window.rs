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
//! renderer reports none over the content). Elsewhere the request changes nothing for now: the
//! window keeps its frame, nothing moves it from the content, and the controls' element takes no
//! room.

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};

use kit_core::NodeId;
use kit_core::backend::TitleBar;
use rune::{App, Chrome, Cx, El, Titlebar};

use crate::view::Host;

/// The window was opened without its title bar on a platform where that means something.
static FRAMELESS: AtomicBool = AtomicBool::new(false);
/// The app asked for the window without its title bar, wherever it runs.
static ASKED_HIDDEN: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// Where the window's controls end, from its start edge, in the last view run: the
    /// renderer's titlebar inset (0 when none are over the content).
    static INSET: Cell<f32> = const { Cell::new(0.0) };
    /// The element that asked for the controls, as last built.
    static ASKED: Cell<Option<NodeId>> = const { Cell::new(None) };
}

/// The bar's height the window opens with, until the app's element places the controls: the
/// Window component's bar with large controls (44), whose center line the renderer's default
/// placement (16 in, centered in the band) already matches.
const OPENING_BAR: f32 = 44.0;

/// The window's frame for `title_bar`.
pub(crate) fn apply(app: App<Host>, title_bar: TitleBar) -> App<Host> {
    ASKED_HIDDEN.store(title_bar == TitleBar::Hidden, Ordering::Relaxed);
    if cfg!(target_os = "macos") && title_bar == TitleBar::Hidden {
        FRAMELESS.store(true, Ordering::Relaxed);
        return app.chrome(Chrome { full_size_content: true, drag_regions: true, traffic_lights: None }).titlebar(Titlebar::new(OPENING_BAR));
    }
    // An ordinary titled window: macOS's title bar above our content.
    app.chrome(Chrome { full_size_content: false, ..Chrome::DEFAULT })
}

/// Whether the window was opened without its title bar where that changes the window.
pub(crate) fn frameless() -> bool {
    FRAMELESS.load(Ordering::Relaxed)
}

/// Before the tree is built: what the window's controls take, for the elements that hold them.
pub(crate) fn before_build(cx: &Cx<Host>) {
    INSET.with(|i| i.set(if frameless() { cx.titlebar_inset() } else { 0.0 }));
}

/// A value that changes when what the controls take does, for the built subtrees' versions:
/// an element that holds them is built again when it changes (entering full screen).
pub(crate) fn version() -> u64 {
    INSET.with(|i| i.get().to_bits() as u64)
}

/// The element that holds the controls, asking for them at `start` from the window's start
/// edge: as wide as they are, from `start` to their end edge, or taking no room when the window
/// has none over its content.
pub(crate) fn holder(e: El, id: NodeId, start: f32) -> El {
    ASKED.with(|a| a.set(Some(id)));
    let inset = INSET.with(Cell::get);
    if inset > start { e.w(inset - start).min_w(inset - start) } else { e.hidden(true) }
}

/// An element that moves the window: only in a window opened without its title bar.
pub(crate) fn mover(e: El) -> El {
    if frameless() { e.window_drag() } else { e }
}

/// After the tree is built: the controls go where the element that holds them asks, their center
/// on its center line. The renderer moves them from the next frame on, and what they take with
/// them.
pub(crate) fn after_build(h: &Host, cx: &mut Cx<Host>) {
    if !frameless() {
        return;
    }
    let asked = ASKED.with(Cell::get).and_then(|id| h.tree.nodes.get(&id)).and_then(|n| n.props.window_controls);
    let Some(c) = asked else {
        ASKED.with(|a| a.set(None));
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
/// changed the window here (`frameless`), and the frames of its own controls over the content.
pub(crate) fn report() -> serde_json::Value {
    #[cfg(target_os = "macos")]
    let (controls, full_screen) = macos::controls();
    #[cfg(not(target_os = "macos"))]
    let (controls, full_screen): (Vec<[f32; 4]>, bool) = (Vec::new(), false);
    serde_json::json!({
        "titleBar": if ASKED_HIDDEN.load(Ordering::Relaxed) { "hidden" } else { "shown" },
        "frameless": frameless(),
        "controls": controls,
        "fullScreen": full_screen,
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

    thread_local! {
        /// The close button's frame height, once read.
        static HEIGHT: std::cell::Cell<Option<f32>> = const { std::cell::Cell::new(None) };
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
