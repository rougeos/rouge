//! Where the host platform would substitute its own behaviour for ours
//! (kit_core::backend::PlatformBehavior), mapped onto the renderer's switches, and the window
//! frame on macOS.
//!
//! On Linux the renderer's defaults are already ours, so `Own` changes nothing there; the calls
//! are made on every platform so the choice is explicit. On macOS, `Own` gives what the window
//! would do on our OS:
//! - scrolling: the renderer's own momentum and elastic edges, computed from the raw finger
//!   deltas (`App::trackpad_momentum(true)`), and macOS's momentum-phase events dropped here
//!   (`os_momentum`). The renderer does not drop them itself: its windowing library folds
//!   `momentumPhase` into the ordinary began/moved/ended phase, and with its own momentum on the
//!   renderer takes the momentum's "began" for a new touch, which stops its own coast and lets
//!   macOS's momentum pan the view 1:1 instead (read from the renderer's source; see
//!   kit/apps/canvas/README.md, "On the Mac"). A third mode, for comparison
//!   (`ScrollingMode::SystemGlide`, `Request::Scrolling`), passes the momentum through and has
//!   the renderer follow it after the lift, with its own stretch and return where it reaches an
//!   end (`ScrollPhysics::system_momentum`);
//! - text: the renderer's own rasteriser with the weights it uses on Linux
//!   (`FontSmoothing::WindfoilChromium`), not its reproduction of CoreText's smoothing;
//! - menus: menus the renderer would open by itself (a text field's context menu) are routed to
//!   a hook that dismisses them, as on Linux, where the renderer opens none.
//!
//! The window is an ordinary titled macOS window. The renderer's macOS default is a full-size
//! content view under a transparent title bar with the traffic lights over our content; that
//! waits for a frame of our own (`Chrome`, `.window_drag()` and borderless windows exist for it).

use kit_core::backend::{Behavior, PlatformBehavior, ScrollPhysics};
use kit_core::protocol::ScrollingMode;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering};

use rune::{App, Chrome, FontSmoothing, PopupMenuRequest, Tx, WindowEvent};
#[cfg(target_os = "macos")]
use rune::{GesturePhase, WheelDelta};

use crate::scroll_record;

use crate::view::Host;

pub(crate) fn apply(mut app: App<Host>, p: PlatformBehavior) -> App<Host> {
    let physics = scroll_physics(p.scroll_physics);
    *WINDOW_PHYSICS.lock().unwrap_or_else(|e| e.into_inner()) = Some(physics);
    rune::set_scroll_physics(physics);
    let own = p.scrolling == Behavior::Own;
    let mode = if own { ScrollingMode::Own } else { ScrollingMode::Platform };
    SCROLLING.store(mode as u8, Ordering::Relaxed);
    if own {
        app = app.trackpad_momentum(true);
    }
    if cfg!(target_os = "macos") && p.scroll_physics != ScrollPhysics::Renderer {
        // On macOS a mouse-wheel line is AppKit's: 10 points, shown at once (measured against
        // an NSScrollView fed the same notches: 10 pt per line, no easing); the system has
        // already scaled the line count by its wheel acceleration. Elsewhere a notch arrives
        // unaccelerated, so the renderer's own wheel stays (120 points a line on Linux, eased)
        // until the wheel is designed with our compositor.
        app = app.wheel_line(CLASSIC_WHEEL_LINE).wheel_glide(false);
    }
    // Our scrolling on macOS (the system's momentum is dropped), and the scroll recorder
    // (scroll_record.rs), both see each scroll event here.
    if cfg!(target_os = "macos") || scroll_record::enabled() || crate::rows::watches_drawn() {
        app = app.on_window_event(on_scroll_event);
    }
    if scroll_record::enabled() {
        app = app.on_frame_presented(scroll_record::presented).on_visibility(scroll_record::visibility);
    }
    // Frames recorded for checks (rows.rs, `KIT_WATCH_DRAWN`) and for scrolling.
    if scroll_record::enabled() || crate::rows::watches_drawn() {
        app = app.on_frame_drawn(|rt: &rune::Runtime<crate::view::Host>| {
            scroll_record::frame(rt);
            crate::rows::frame_drawn(rt);
        });
    }
    if p.text == Behavior::Own {
        app = app.font_smoothing(FontSmoothing::WindfoilChromium);
    }
    if p.menus == Behavior::Own {
        app = app.in_window_popup_menus(true).on_popup_menu(dismiss_menu);
    }
    app.chrome(Chrome { full_size_content: false, ..Chrome::DEFAULT })
}

/// No drawn menus yet: dismiss, as the renderer does on Linux, where it has no native menus.
fn dismiss_menu(_: &mut Host, _: PopupMenuRequest, tx: &mut Tx) {
    tx.resolve_popup_menu(None);
}

/// Whose trackpad scrolling the window uses (`ScrollingMode as u8`). Set at start from
/// `PlatformBehavior::scrolling`, and at run time by `Request::Scrolling` (measurements).
static SCROLLING: AtomicU8 = AtomicU8::new(ScrollingMode::Own as u8);

/// The physics the window started with (`PlatformBehavior::scroll_physics`), which every mode
/// but `MacList` scrolls with.
static WINDOW_PHYSICS: Mutex<Option<rune::ScrollPhysics>> = Mutex::new(None);

/// Switches the window's trackpad scrolling. The platform's glide with our ends is the
/// renderer's own scrolling told to follow the system's momentum after a lift
/// (`ScrollPhysics::system_momentum`, a process-wide setting, as the physics are); a native
/// Mac list's is ours with the renderer's preset for it.
pub(crate) fn set_scrolling(mode: ScrollingMode, tx: &mut Tx) {
    SCROLLING.store(mode as u8, Ordering::Relaxed);
    let window = *WINDOW_PHYSICS.lock().unwrap_or_else(|e| e.into_inner());
    let mut physics = match mode {
        ScrollingMode::MacList => rune::ScrollPhysics::APPKIT_NATIVE,
        _ => window.unwrap_or_else(rune::scroll_physics),
    };
    physics.system_momentum = mode == ScrollingMode::SystemGlide;
    rune::set_scroll_physics(physics);
    tx.set_trackpad_momentum(mode != ScrollingMode::Platform);
    scroll_record::mode(mode);
}

pub(crate) fn scrolling() -> ScrollingMode {
    match SCROLLING.load(Ordering::Relaxed) {
        m if m == ScrollingMode::SystemGlide as u8 => ScrollingMode::SystemGlide,
        m if m == ScrollingMode::Platform as u8 => ScrollingMode::Platform,
        m if m == ScrollingMode::MacList as u8 => ScrollingMode::MacList,
        _ => ScrollingMode::Own,
    }
}

fn on_scroll_event(_: &mut Host, ev: &WindowEvent, tx: &mut Tx) -> bool {
    let mode = scrolling();
    #[cfg(target_os = "macos")]
    let os_momentum = os_momentum(ev);
    #[cfg(not(target_os = "macos"))]
    let os_momentum = false;
    scroll_record::event(ev, os_momentum, mode);
    crate::rows::note_button(ev);
    // Ours (with either physics) drops the system's momentum; the other two hand it to the
    // renderer, which follows it.
    let drop = os_momentum && matches!(mode, ScrollingMode::Own | ScrollingMode::MacList);
    if drop {
        tx.live_only();
    }
    drop
}

/// macOS: how soon after the fingers lift a new "began" counts as the system's momentum, as the
/// renderer itself tells them apart when it follows the system's momentum (its `MOMENTUM_GAP`).
#[cfg(target_os = "macos")]
const MOMENTUM_GAP: std::time::Duration = std::time::Duration::from_millis(50);

#[cfg(target_os = "macos")]
#[derive(Clone, Copy, Default)]
struct Momentum {
    /// When the fingers last lifted (a trackpad scroll that ended outside a momentum run).
    lifted: Option<std::time::Instant>,
    /// Inside the system's momentum run: its events are dropped until it ends.
    running: bool,
}

#[cfg(target_os = "macos")]
thread_local! {
    static MOMENTUM: std::cell::Cell<Momentum> = std::cell::Cell::new(Momentum::default());
}

/// macOS: whether this scroll event belongs to the system's momentum. In our own scrolling those
/// are dropped, so the renderer's own momentum, started when the fingers lift, is the only one.
/// AppKit's event says so itself (its momentum phase); when it cannot be read, a trackpad scroll
/// sequence that begins within `MOMENTUM_GAP` of the fingers lifting, up to its end, is taken
/// for the momentum. (Timing alone misjudges a momentum whose start is dispatched late, behind a
/// long frame: both would then move the list.)
#[cfg(target_os = "macos")]
fn os_momentum(ev: &WindowEvent) -> bool {
    let WindowEvent::Wheel { delta: WheelDelta::Points { .. }, phase, .. } = ev else { return false };
    let told = macos::current_scroll().map(|e| e.momentum != 0);
    let now = std::time::Instant::now();
    MOMENTUM.with(|m| {
        let mut s = m.get();
        let guessed = match phase {
            GesturePhase::Began => {
                s.running = told.unwrap_or_else(|| s.lifted.is_some_and(|t| now.duration_since(t) <= MOMENTUM_GAP));
                s.lifted = None;
                s.running
            }
            GesturePhase::Moved => s.running,
            GesturePhase::Ended => {
                if s.running {
                    s.running = false;
                    true
                } else {
                    s.lifted = Some(now);
                    false
                }
            }
            #[allow(unreachable_patterns)]
            _ => s.running,
        };
        m.set(s);
        told.unwrap_or(guessed)
    })
}

#[cfg(target_os = "macos")]
pub(crate) mod macos {
    use objc2::runtime::{AnyObject, Sel};
    use objc2::{class, msg_send};

    /// The scroll event AppKit is dispatching, as AppKit recorded it.
    pub(crate) struct Scroll {
        /// How long ago that was, in seconds.
        pub age: f64,
        /// NSEventPhase and momentum phase (bit flags; 0: none).
        pub phase: u64,
        pub momentum: u64,
        /// Its scrolling delta, in points.
        pub dy: f64,
    }

    /// The event being dispatched, if it is a scroll (`NSEventTypeScrollWheel`).
    pub(crate) fn current_scroll() -> Option<Scroll> {
        // SAFETY: plain AppKit and Foundation getters, on the main thread during event dispatch;
        // a null object is checked before use.
        unsafe {
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            if app.is_null() {
                return None;
            }
            let ev: *mut AnyObject = msg_send![app, currentEvent];
            if ev.is_null() {
                return None;
            }
            // `-[NSEvent type]` (`type` is a Rust keyword, so the selector is named at run time).
            let get: unsafe extern "C-unwind" fn(*mut AnyObject, Sel) -> u64 =
                std::mem::transmute(objc2::ffi::objc_msgSend as unsafe extern "C-unwind" fn());
            if get(ev, Sel::register(c"type")) != 22 {
                return None;
            }
            let at: f64 = msg_send![ev, timestamp];
            let info: *mut AnyObject = msg_send![class!(NSProcessInfo), processInfo];
            let up: f64 = msg_send![info, systemUptime];
            Some(Scroll {
                age: (up - at).max(0.0),
                phase: msg_send![ev, phase],
                momentum: msg_send![ev, momentumPhase],
                dy: msg_send![ev, scrollingDeltaY],
            })
        }
    }
}

/// The renderer's physics for the framework's setting.
pub(crate) fn scroll_physics(p: ScrollPhysics) -> rune::ScrollPhysics {
    match p {
        ScrollPhysics::MacList => rune::ScrollPhysics::APPKIT_NATIVE,
        ScrollPhysics::Classic => classic_scrolling(),
        ScrollPhysics::Renderer => rune::ScrollPhysics::RUNE,
    }
}

/// The first fit of the framework's own scrolling physics to classic macOS (AppKit's `NSScrollView`):
/// the model WebKit published for it (`ScrollAnimatorMac.mm`, 2011: a stretch proportional to the
/// overscroll, and a return `(x0 + 0.31 v0 t) e^(-12.5 t)` that starts at once and never
/// overshoots), with the stretch, the return's rate and the momentum deceleration measured
/// against an NSScrollView in a macOS virtual machine fed the same gestures (kit/docs/scrolling.md;
/// the replay fixtures in tests/data/scroll and the scroll-replay check hold them).
pub(crate) fn classic_scrolling() -> rune::ScrollPhysics {
    let mut p = rune::ScrollPhysics::APPKIT;
    p.rubber_coeff = CLASSIC_STRETCH;
    p.rubber_dim = CLASSIC_STRETCH_LIMIT;
    p.momentum_decay = CLASSIC_DECAY;
    p.release = rune::Release::Average { weight: CLASSIC_RELEASE_WEIGHT, min_gap: 0.002, reset: 0.2 };
    p.release_gain = CLASSIC_RELEASE_GAIN;
    p.max_glide_speed = CLASSIC_MAX_GLIDE;
    p.rebound_rate = CLASSIC_RETURN_RATE;
    p.rebound_carry = CLASSIC_CARRY;
    p
}

/// How much of a glide's speed carries into the stretch where it crosses an end: the motion past
/// it is `carry v t e^(-rate t)`, deepest `carry v / (rate e)`. An NSScrollView whose glide
/// reaches its top at about 1000 pt/s stretches 8 whole points (tests/data/scroll
/// glide-into-top.json): 0.26 to 0.29 at the return's rate; WebKit's published 0.31 stretches 10.
/// An earlier fit on traces sampled every 2 ms pointed nearer 0.31 (docs/backend.md): a real
/// trackpad's glide into an end decides.
const CLASSIC_CARRY: f32 = 0.27;

/// The stretch while dragging past an end: `c x / (1 + c x / D)` for `x` points of finger travel
/// past it. AppKit draws, in whole points, 9 for 120 pt (tests/data/scroll/regrab-bounce.json),
/// 17 for 240 (drag-past-top.json) and 33 for 480 (an earlier trace): c 0.077 to 0.082 with D
/// 200 to 450 fit all three, and no straight line does (WebKit's published c is 1/20).
const CLASSIC_STRETCH: f64 = 0.079;
const CLASSIC_STRETCH_LIMIT: f64 = 290.0;
/// The return to the edge after the fingers lift past it, `x0 e^(-rate t)` (WebKit's model, which
/// starts moving at once). Measured against an NSScrollView released 17 and 9 points past its
/// top (tests/data/scroll), with its drawing 20 ms behind its events (measured on a drag) and its
/// offsets in whole points: every frame fits rates 11 to 11.75, none fits WebKit's 12.5, and no
/// return from rest fits at any rate.
const CLASSIC_RETURN_RATE: f64 = 11.25;
/// Points one mouse-wheel line scrolls (NSScrollView's line scroll).
pub(crate) const CLASSIC_WHEEL_LINE: f32 = 10.0;
/// Momentum deceleration (1/s): speed falls by e^(-rate t) once the fingers lift. First fitted to
/// synthetic momentum; on recordings of a real trackpad (docs/scrolling.md, "The glide after a
/// flick") it keeps the glide's time to slow within a fifth of macOS's and its distance within a
/// tenth, once the start is right (below). macOS holds its speed for about 0.1 s and then falls
/// faster (about 5 per second); an exponential cannot do both, and 4 sits between.
const CLASSIC_DECAY: f32 = 4.0;
/// The finger's speed at lift: an average of each movement's speed, the newest weighted 0.8
/// (an average of the last two or three finger events at a trackpad's 60 per second).
const CLASSIC_RELEASE_WEIGHT: f32 = 0.8;
/// The glide starts at that speed times this. macOS's own glide starts at about 1.75 times what
/// its finger events show (1.6 times the fastest of them), measured on 842 flicks of a real
/// trackpad; the finger events, 60 a second, do not carry what the system knows (per flick the
/// ratio spreads by a quarter either way, whatever the average), so the gain is fitted on the
/// median. 1.9 puts our glide's start at macOS's on the replayed flicks (it loses a little to
/// the first frames of decay). Without it the glide started at a third to a half of macOS's.
const CLASSIC_RELEASE_GAIN: f32 = 1.9;
/// The fastest a glide starts (points per second): macOS's reached 12,900 in the recordings.
const CLASSIC_MAX_GLIDE: f32 = 20000.0;
