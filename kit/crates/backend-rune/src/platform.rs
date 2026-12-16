//! Where the host platform would substitute its own behaviour for ours
//! (kit_core::backend::PlatformBehaviour), mapped onto the renderer's switches, and the window
//! frame on macOS.
//!
//! On Linux the renderer's defaults are already ours, so `Own` changes nothing there; the calls
//! are made on every platform so the choice is explicit. On macOS, `Own` gives what the window
//! would do on our OS:
//! - scrolling: the renderer's own momentum and elastic edges, computed from the raw finger
//!   deltas (`App::trackpad_momentum(true)`), and macOS's momentum-phase events dropped here
//!   (`drop_os_momentum`). The renderer does not drop them itself: its windowing library folds
//!   `momentumPhase` into the ordinary began/moved/ended phase, and with its own momentum on the
//!   renderer takes the momentum's "began" for a new touch, which stops its own coast and lets
//!   macOS's momentum pan the view 1:1 instead (read from the renderer's source; see
//!   kit/apps/canvas/README.md, "On the Mac");
//! - text: the renderer's own rasteriser with the weights it uses on Linux
//!   (`FontSmoothing::WindfoilChromium`), not its reproduction of CoreText's smoothing;
//! - menus: menus the renderer would open by itself (a text field's context menu) are routed to
//!   a hook that dismisses them, as on Linux, where the renderer opens none.
//!
//! The window is an ordinary titled macOS window. The renderer's macOS default is a full-size
//! content view under a transparent title bar with the traffic lights over our content; that
//! waits for a frame of our own (`Chrome`, `.window_drag()` and borderless windows exist for it).

use kit_core::backend::{Behaviour, PlatformBehaviour, ScrollPhysics};
use rune::{App, Chrome, FontSmoothing, PopupMenuRequest, Tx};
#[cfg(target_os = "macos")]
use rune::{GesturePhase, WheelDelta, WindowEvent};

use crate::view::Host;

pub(crate) fn apply(mut app: App<Host>, p: PlatformBehaviour) -> App<Host> {
    rune::set_scroll_physics(match p.scroll_physics {
        ScrollPhysics::Classic => classic_scrolling(),
        ScrollPhysics::Renderer => rune::ScrollPhysics::RUNE,
    });
    if p.scrolling == Behaviour::Own {
        app = app.trackpad_momentum(true);
        #[cfg(target_os = "macos")]
        {
            app = app.on_window_event(drop_os_momentum);
        }
    }
    if p.text == Behaviour::Own {
        app = app.font_smoothing(FontSmoothing::WindfoilChromium);
    }
    if p.menus == Behaviour::Own {
        app = app.in_window_popup_menus(true).on_popup_menu(dismiss_menu);
    }
    app.chrome(Chrome { full_size_content: false, ..Chrome::DEFAULT })
}

/// No drawn menus yet: dismiss, as the renderer does on Linux, where it has no native menus.
fn dismiss_menu(_: &mut Host, _: PopupMenuRequest, tx: &mut Tx) {
    tx.resolve_popup_menu(None);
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

/// macOS: drops the system's momentum events (a trackpad scroll sequence that begins within
/// `MOMENTUM_GAP` of the fingers lifting, up to its end), so the renderer's own momentum, started
/// when the fingers lift, is the only one. Every other event goes on as it came. Returns true for
/// an event it drops (and asks for no rebuild).
#[cfg(target_os = "macos")]
fn drop_os_momentum(_: &mut Host, ev: &WindowEvent, tx: &mut Tx) -> bool {
    let WindowEvent::Wheel { delta: WheelDelta::Points { .. }, phase, .. } = ev else { return false };
    let now = std::time::Instant::now();
    MOMENTUM.with(|m| {
        let mut s = m.get();
        let drop = match phase {
            GesturePhase::Began => {
                s.running = s.lifted.is_some_and(|t| now.duration_since(t) <= MOMENTUM_GAP);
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
        if drop {
            tx.live_only();
        }
        drop
    })
}

/// The framework's own scrolling physics, fitted to classic macOS (AppKit's `NSScrollView`):
/// the model WebKit published for it (`ScrollAnimatorMac.mm`, 2011: a stretch proportional to the
/// overscroll, and a return `(x0 + 0.31 v0 t) e^(-12.5 t)` that starts at once and never
/// overshoots), with the stretch and the momentum deceleration measured against AppKit traces
/// recorded in a macOS virtual machine (kit/docs/backend.md, "Scrolling physics").
fn classic_scrolling() -> rune::ScrollPhysics {
    let mut p = rune::ScrollPhysics::APPKIT;
    p.rubber_coeff = CLASSIC_STRETCH;
    p.momentum_decay = CLASSIC_DECAY;
    p
}

/// Fraction of the overscroll shown while dragging past an end (measured: AppKit shows 17 pt of
/// stretch for 240 pt of finger travel, 33 for 480; WebKit's published constant is 1/20).
const CLASSIC_STRETCH: f64 = 0.069;
/// Momentum deceleration (1/s): speed falls by e^(-rate t) once the fingers lift.
const CLASSIC_DECAY: f32 = 4.0;
