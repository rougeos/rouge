//! Where the host platform would substitute its own behaviour for ours
//! (kit_core::backend::PlatformBehavior), mapped onto the renderer's switches.
//!
//! On Linux the renderer's defaults are already ours, so `Own` changes nothing there; the calls
//! are made on every platform so the choice is explicit. On macOS, `Own` gives what the window
//! would do on our OS. Scrolling is always ours, on every platform:
//! - scrolling: the renderer's own glide and elastic edges, computed from the raw finger deltas
//!   (`App::trackpad_momentum(true)`) with a native Mac list's physics (core
//!   `ScrollPhysics::MacList`, the default), and macOS's momentum-phase events dropped here
//!   (`os_momentum`). The renderer does not drop them itself: its windowing library folds
//!   `momentumPhase` into the ordinary began/moved/ended phase, and with its own momentum on the
//!   renderer takes the momentum's "began" for a new touch, which stops its own coast and lets
//!   macOS's momentum pan the view 1:1 instead (read from the renderer's source; see
//!   kit/apps/canvas/README.md, "On the Mac"). Its macOS host also chooses the system's
//!   momentum over its own glide unless the physics has its own (`own_glide`, set in
//!   `scroll_physics` below; T457);
//! - text: the renderer's own rasteriser with the weights it uses on Linux
//!   (`FontSmoothing::WindfoilChromium`), not its reproduction of CoreText's smoothing;
//! - menus: menus the renderer would open by itself (a text field's context menu) are routed to
//!   a hook that dismisses them, as on Linux, where the renderer opens none; not where the system
//!   shows our own menus (system_menus.rs).
//!
//! The window's frame (an ordinary titled window, or one without its title bar that the app asked
//! for) is window.rs's.

use kit_core::backend::{Behavior, GlideLaunch, PlatformBehavior, ScrollPhysics};
use std::sync::atomic::{AtomicBool, Ordering};

use rune::{App, FontSmoothing, KeyboardDispatch, PointerDispatch, PopupMenuRequest, Tx, WindowEvent};
#[cfg(target_os = "macos")]
use rune::{GesturePhase, WheelDelta};

use crate::host::Slot;
use crate::probe_log;
use crate::scroll_record;
use crate::view::Host;

/// A key, committed text and a press or release go to the app when they arrive, not with the
/// window's next frame. While anything moves (a spinner, a scroll bar fading) that frame is up to
/// a refresh away and leaves without the app's answer, which then goes in the one after (T908;
/// docs/threads.md, "Input at once"). Drawing keeps the display's pace. Not on macOS yet: it has
/// not been measured there.
pub(crate) const INPUT_AT_ONCE: (KeyboardDispatch, PointerDispatch) = if cfg!(target_os = "macos") {
    (KeyboardDispatch::Batched, PointerDispatch::Batched)
} else {
    (KeyboardDispatch::Immediate, PointerDispatch::Immediate)
};

/// For the app's window `slot`. What is the renderer's for the whole process is said again for each.
pub(crate) fn apply(mut app: App<Host>, p: PlatformBehavior, slot: Slot) -> App<Host> {
    app = scrolling(app, p.scroll_physics);
    app = app.keyboard_dispatch(INPUT_AT_ONCE.0).pointer_dispatch(INPUT_AT_ONCE.1);
    // A discrete input waits for the app's answer to the input before it (busy.rs, the input hold).
    if crate::busy::hold_on() {
        rune::set_input_hold(crate::busy::hold_verdict);
    }
    // Our scrolling on macOS (the system's momentum is dropped), a view that zooms (zoom_view.rs,
    // when the fingers lift) and the scroll recorder (scroll_record.rs) all see each scroll event
    // here; so does the hold trace (busy.rs, `KIT_HOLD_TRACE`), each discrete input, and the probe
    // log (probe_log.rs, `KIT_PROBE_RECORD`).
    app = app.on_window_event(on_scroll_event);
    let records_first_rows = crate::first_rows::is_on();
    if scroll_record::enabled() {
        app = app.on_visibility(scroll_record::visibility);
    }
    // One hook for both: a second one would replace it. Asked for only when one of them is on, as the
    // renderer then asks the display system about every frame.
    if scroll_record::enabled() || records_first_rows {
        app = app.on_frame_presented(move |p: &rune::FramePresented| {
            scroll_record::presented(p);
            if records_first_rows {
                crate::first_rows::presented(slot, p);
            }
        });
    }
    // After each frame: where the fields' carets are (caret.rs). Frames recorded for checks
    // (rows.rs, `KIT_WATCH_DRAWN`) and for scrolling; the window's shape and its material told to
    // our compositor (shape.rs, material.rs): on Linux every window's, as one in the compositor's
    // own frame may have something to tell later (shape.rs, `HAS_WORD`). One hook: a second one
    // would replace it.
    let is_watched = cfg!(target_os = "linux") || scroll_record::enabled() || crate::rows::watches_drawn();
    app = app.on_frame_drawn(move |rt: &rune::Runtime<crate::view::Host>| {
        crate::caret::drawn(rt);
        crate::view::keys_drawn(rt);
        if records_first_rows {
            crate::first_rows::drawn(slot, rt);
        }
        if is_watched {
            scroll_record::frame(rt);
            crate::rows::frame_drawn(rt);
            crate::shape::frame_drawn(slot);
            crate::material::frame_drawn(slot);
            crate::capture::frame_drawn(slot);
            #[cfg(target_os = "linux")]
            {
                crate::window_names::frame_drawn(slot);
                crate::menu_address::frame_drawn(slot, &rt.state);
            }
        }
        // After the recorder, which tells what was drawn: the next frame of a zoom on its way.
        crate::zoom_view::step();
    });
    // Just before a frame is handed over: the window's shape as that frame draws it (shape.rs), for
    // every window on Linux, as above. And when each drawing began, for a surface's timings.
    if cfg!(target_os = "linux") {
        app = app.on_frame_stage(move |e: &rune::FrameStageEvent| {
            crate::surface::frame_stage(e);
            if e.stage() == rune::FrameStage::Present && e.boundary() == rune::StageBoundary::Begin {
                crate::shape::frame_ready(slot);
                crate::capture::frame_ready(slot);
            }
        });
    }
    let is_text_ours = p.text == Behavior::Own;
    OWN_TEXT.store(is_text_ours, Ordering::Relaxed);
    if is_text_ours {
        app = app.font_smoothing(FontSmoothing::WindfoilChromium);
    }
    // Where the system shows our menus (system_menus.rs), the renderer must open every menu itself:
    // the hook would take ours too, and dismiss it.
    if p.menus == Behavior::Own && !crate::system_menus::enabled() {
        app = app.in_window_popup_menus(true).on_popup_menu(dismiss_menu);
    }
    app
}

/// Whether the windows' text is ours ([`apply`]), for their popups.
static OWN_TEXT: AtomicBool = AtomicBool::new(false);

/// What a popup's runtime is given: a menu in a surface of its own (popups.rs) runs in a runtime of
/// its own, which has none of what our windows set on theirs (lib.rs, `app_for`; [`apply`]). The
/// renderer's popups keep their wheel without a glide.
#[cfg(feature = "overlay-surfaces")]
pub(crate) fn popup_settings() -> rune::popup::PopupSettings {
    rune::popup::PopupSettings {
        presence_opt_in: true,
        trackpad_momentum: Some(true),
        font_smoothing: OWN_TEXT.load(Ordering::Relaxed).then_some(FontSmoothing::WindfoilChromium),
    }
}

/// Our scrolling's physics and wheel on a window of the renderer's, of any state: every app's
/// window (`apply`), and the macOS flick check's (examples/mac_flick.rs), which adds
/// `on_scroll_event` as `apply` does on macOS.
pub(crate) fn scrolling<S: 'static>(mut app: App<S>, physics: ScrollPhysics) -> App<S> {
    rune::set_scroll_physics(scroll_physics(physics));
    MAC_LIST.store(physics == ScrollPhysics::MacList, Ordering::Relaxed);
    app = app.trackpad_momentum(true);
    if cfg!(target_os = "macos") && physics == ScrollPhysics::MacList {
        // On macOS a mouse-wheel line is AppKit's: 10 points, shown at once (measured against
        // an NSScrollView fed the same notches: 10 pt per line, no easing); the system has
        // already scaled the line count by its wheel acceleration. Elsewhere a notch arrives
        // unaccelerated, so the renderer's own wheel stays (120 points a line on Linux, eased)
        // until the wheel is designed with our compositor.
        app = app.wheel_line(MAC_WHEEL_LINE).wheel_glide(false);
    }
    app
}

/// No drawn menus yet: dismiss, as the renderer does on Linux, where it has no native menus.
fn dismiss_menu(_: &mut Host, _: PopupMenuRequest, tx: &mut Tx) {
    tx.resolve_popup_menu(None);
}

pub(crate) fn on_scroll_event<S>(_: &mut S, ev: &WindowEvent, tx: &mut Tx) -> bool {
    #[cfg(target_os = "macos")]
    let os_momentum = os_momentum(ev);
    #[cfg(not(target_os = "macos"))]
    let os_momentum = false;
    scroll_record::event(ev, os_momentum);
    #[cfg(target_os = "macos")]
    note_direction(ev);
    if !os_momentum {
        crate::zoom_view::fingers(ev);
    }
    probe_log::event(ev, os_momentum, tx.input_time());
    match ev {
        WindowEvent::Wheel { .. } if !os_momentum => crate::moves::scrolled(),
        WindowEvent::PointerButton { pressed: true, .. } => crate::moves::pressed(tx),
        _ => {}
    }
    crate::rows::note_button(ev);
    if crate::busy::hold_trace()
        && let Some(kind) = discrete(ev)
    {
        crate::busy::input_reached(kind, tx.input_time().map_or(0.0, |t| t.elapsed().as_secs_f64() * 1000.0));
    }
    // A surface has no glide of ours: the system's momentum is its, when the stroke was (surface.rs,
    // `glided`).
    if let WindowEvent::Wheel { delta, phase, .. } = ev {
        match delta {
            rune::WheelDelta::Points { dx, dy } if os_momentum => crate::surface::glided(*dx, *dy, *phase),
            _ if *phase == rune::GesturePhase::Began => {
                crate::surface::fingers_began();
                crate::swipe::fingers_began();
            }
            _ => {}
        }
    }
    // What stops the glide that we make for a surface: a new touch of the fingers, a press, a key, a wheel's
    // click.
    let stops_glide = match ev {
        // Any that moves: a wheel's click comes as lines or as points. The end of a stroke moves nothing.
        WindowEvent::Wheel { delta, phase, .. } => {
            *phase == rune::GesturePhase::Began
                || match delta {
                    rune::WheelDelta::Lines { dx, dy } | rune::WheelDelta::Points { dx, dy } => *dx != 0.0 || *dy != 0.0,
                    _ => true,
                }
        }
        WindowEvent::PointerButton { pressed, .. } => *pressed,
        WindowEvent::Key(k) => k.pressed,
        WindowEvent::Touch { .. } => true,
        _ => false,
    };
    if stops_glide {
        crate::surface_glide::stop();
    }
    // Our scrolling drops the system's momentum: the renderer's own glide, started when the
    // fingers lift, is the only one.
    if os_momentum {
        tx.live_only();
    }
    os_momentum
}

#[cfg(target_os = "macos")]
thread_local! {
    static IS_NATURAL: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// macOS: whether natural scrolling was on for the last scroll event, which its handlers hear later.
#[cfg(target_os = "macos")]
fn note_direction(ev: &WindowEvent) {
    if matches!(ev, WindowEvent::Wheel { .. })
        && let Some(e) = macos::current_scroll()
    {
        IS_NATURAL.set(e.is_natural);
    }
}

/// Whether what scrolls goes the fingers' way (swipe.rs turns it back when not).
#[cfg(target_os = "macos")]
pub(crate) fn is_scroll_natural() -> bool {
    IS_NATURAL.get()
}

/// What kind of discrete input an event is, for the hold trace (busy.rs): the ones strict order
/// holds (docs/proposals/held-input.md).
fn discrete(ev: &WindowEvent) -> Option<&'static str> {
    Some(match ev {
        WindowEvent::Key(k) if k.pressed && k.repeat => "repeat",
        WindowEvent::Key(k) if k.pressed => "key",
        WindowEvent::Key(_) => "key-up",
        WindowEvent::PointerButton { pressed: true, .. } => "press",
        WindowEvent::PointerButton { .. } => "release",
        WindowEvent::Ime(_) => "ime",
        _ => return None,
    })
}

/// macOS: how soon after the fingers lift a new "began" counts as the system's momentum (the
/// renderer's own `MOMENTUM_GAP`).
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

/// macOS: whether this scroll event belongs to the system's momentum. Those are dropped, so the renderer's own momentum, started when the fingers lift, is the only one.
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
        /// `isDirectionInvertedFromDevice`: natural scrolling.
        pub is_natural: bool,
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
                is_natural: msg_send![ev, isDirectionInvertedFromDevice],
            })
        }
    }
}

/// The renderer's physics for the framework's setting, with the default launch. A lift past an end
/// carries the preset's 0.273 of the fingers' speed into the return, a native list's (T331).
/// The glide after a lift is the physics' own on every platform (`with_own_glide`): on macOS the
/// renderer's host would otherwise leave it to the system's momentum, which `on_scroll_event`
/// drops, and a flick would stop where the fingers left it (T457). Under the system's Reduce
/// Motion the motion a person's own gesture gives (the stretch, the glide, the return, a settle
/// onto a snap point) runs as usual (`with_glide_under_reduced_motion`; the owner, 2026-12-22:
/// "Glide as usual: the glide is the person's own gesture, not an animation we start"; T469).
pub(crate) fn scroll_physics(p: ScrollPhysics) -> rune::ScrollPhysics {
    let physics = match p {
        ScrollPhysics::MacList => with_launch(rune::ScrollPhysics::APPKIT_NATIVE, GlideLaunch::default()),
        ScrollPhysics::Renderer => rune::ScrollPhysics::RUNE,
    };
    physics.with_own_glide(true).with_glide_under_reduced_motion(true).with_snap_on_glide(true)
}

/// Whether the window scrolls with a native list's physics, whose launch `set_launch` changes.
static MAC_LIST: AtomicBool = AtomicBool::new(false);

/// A native list's physics with a flick's glide launched as `launch` says: an exponential
/// average of the finger's speed over its movements, the newest weighted
/// - 0.2 (`Native`, the default, the owner's choice in T080): fitted on 22 flicks of a real
///   trackpad on a native list, drawn by the list itself: its glide started at 1.00 times this
///   average (p10 0.99, p90 1.04), and at 0.51 times the 0.8 one (kit/docs/scrolling.md, "As a
///   native Mac list");
/// - 0.8 (`Chosen`): the renderer's preset, as the system's code was first read, and what the
///   owner first felt when choosing this scrolling (T020); kept as the canvas's switch.
pub(crate) fn with_launch(mut p: rune::ScrollPhysics, launch: GlideLaunch) -> rune::ScrollPhysics {
    let weight = match launch {
        GlideLaunch::Chosen => 0.8,
        GlideLaunch::Native => 0.2,
    };
    p.release = rune::Release::Average { weight, min_gap: 0.002, reset: 0.2 };
    p
}

/// Sets how fast a flick's glide starts, for the whole process (`Request::Launch`); nothing
/// changes under the renderer's own physics.
pub(crate) fn set_launch(launch: GlideLaunch) {
    if MAC_LIST.load(Ordering::Relaxed) {
        rune::set_scroll_physics(with_launch(rune::scroll_physics(), launch));
    }
}

/// Points one mouse-wheel line scrolls on macOS (NSScrollView's line scroll), shown at once. The
/// system has already scaled the line count by its wheel acceleration.
pub(crate) const MAC_WHEEL_LINE: f32 = 10.0;
