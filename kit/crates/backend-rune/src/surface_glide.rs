//! The momentum after a flick over a surface, where the system sends none (Linux; docs/web-view.md, "The
//! momentum after a flick"). The kit makes it, and gives it to the producer as the system's is given where
//! there is one (surface.rs, `glided`): its start, one movement a frame, its end.
//!
//! Its speed and its path are a list's own: the renderer's tracker of the fingers, its rule for whether a lift
//! glides at all, and its glide, under the physics in effect (docs/scrolling.md). Each axis is let go from its
//! own speed, as a list that pans freely does, since the producer was given both.

use std::cell::{Cell, RefCell};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Weak};
use std::time::Duration;

use kit_core::protocol::Kind;
use kit_core::surface::{self as ks, Input};
use rune::{GesturePhase, Tx, WheelEvent};
use rune_runtime::runtime::scroll::trackpad::VelocityTrack;
use rune_runtime::scroll_physics::{glide_step, scroll_physics};

use crate::host::Slot;
use crate::surface::{RuneSurface, mods};
use crate::view::Host;

/// Where a list's glide stops after the fingers of a touchpad (points per second).
const STOPS: f32 = 1.0;
/// What the first frame of a glide is taken to be long: the lift came between two frames.
const FIRST: f64 = 1.0 / 60.0;

/// The fingers on a surface, as a list follows them: across, then down.
struct Fingers {
    /// The first event's time, from which the others are counted.
    since: Option<rune::time::Instant>,
    began: f64,
    speed: Option<[VelocityTrack; 2]>,
    travel: [f32; 2],
}

struct Glide {
    surface: Weak<RuneSurface>,
    /// The window it is in, whose frames step it.
    slot: Slot,
    /// Which document of the surface's it is for ([`RuneSurface::document`]).
    document: u64,
    x: f32,
    y: f32,
    mods: ks::Mods,
    speed: [f32; 2],
    /// The frame it was last stepped in.
    at: Option<f64>,
    has_begun: bool,
}

thread_local! {
    // The window's hook, the elements' handlers and the frames run on the drawing thread.
    static FINGERS: RefCell<Option<Fingers>> = const { RefCell::new(None) };
    static GLIDE: RefCell<Option<Glide>> = const { RefCell::new(None) };
    /// A test's: the system sends the momentum, as macOS does.
    static IS_SYSTEMS: Cell<bool> = const { Cell::new(false) };
}

/// Whether the momentum is ours to make. macOS sends its own, which stays the only one there.
fn is_ours() -> bool {
    !cfg!(target_os = "macos") && !IS_SYSTEMS.get()
}

#[cfg(test)]
pub(crate) fn leave_to_the_system(on: bool) {
    IS_SYSTEMS.set(on);
}

/// Whether a glide is under way: it is what asks for frames.
#[cfg(all(test, not(target_os = "macos")))]
pub(crate) fn is_gliding() -> bool {
    GLIDE.with_borrow(Option::is_some)
}

/// One event of a stroke of the fingers over `surface`, after the producer was given it. `is_kept`: the stroke
/// is the producer's, not let go to what is around the element.
pub(crate) fn stroked(surface: &Arc<RuneSurface>, slot: Slot, w: &WheelEvent, is_kept: bool, tx: &mut Tx) {
    if !is_ours() {
        return;
    }
    if w.phase == GesturePhase::Began {
        stop();
    }
    let lifts = FINGERS.with_borrow_mut(|fingers| {
        if w.phase == GesturePhase::Began {
            *fingers = Some(Fingers { since: tx.input_time(), began: 0.0, speed: None, travel: [0.0; 2] });
            if let Some(f) = fingers.as_mut().filter(|f| f.since.is_none()) {
                f.began = tx.clock();
            }
        }
        let f = fingers.as_mut()?;
        // When the event happened, by the compositor's own clock where it says.
        let now = match (tx.input_time(), f.since) {
            (Some(at), Some(since)) => at.saturating_duration_since(since).as_secs_f64(),
            _ => tx.clock(),
        };
        let moved = [w.dx, w.dy];
        if moved != [0.0; 2] {
            f.travel = [f.travel[0] + w.dx, f.travel[1] + w.dy];
            match &mut f.speed {
                Some(speed) => (0..2).for_each(|i| speed[i].record(now, moved[i], f.travel[i])),
                None => {
                    let began = f.began;
                    f.speed = Some(std::array::from_fn(|i| {
                        if now - began > 1e-9 {
                            let mut track = VelocityTrack::new(began, 0.0);
                            track.record(now, moved[i], moved[i]);
                            track
                        } else {
                            VelocityTrack::seeded(now, moved[i])
                        }
                    }));
                }
            }
        }
        if w.phase != GesturePhase::Ended {
            return None;
        }
        let speed = fingers.take()?.speed?;
        Some(speed.map(|track| track.release_for(now, scroll_physics().release)))
    });
    let Some(speed) = lifts else { return };
    if !is_kept || w.cancelled || speed.iter().all(|v| v.abs() < STOPS) {
        return;
    }
    GLIDE.set(Some(Glide {
        surface: Arc::downgrade(surface),
        slot,
        document: surface.document.load(Ordering::Relaxed),
        x: w.x,
        y: w.y,
        mods: mods(w.mods),
        speed,
        at: None,
        has_begun: false,
    }));
    tx.wake_after(Duration::ZERO);
}

fn send(glide: &Glide, surface: &RuneSurface, [dx, dy]: [f32; 2], phase: ks::WheelPhase) {
    surface.send(Input::Wheel { x: glide.x, y: glide.y, dx, dy, precise: true, phase, mods: glide.mods });
}

fn end(glide: Glide) {
    if let Some(surface) = glide.surface.upgrade().filter(|_| glide.has_begun) {
        send(&glide, &surface, [0.0; 2], ks::WheelPhase::MomentumEnded);
    }
}

/// The glide is over now, wherever it is: the person did something else.
pub(crate) fn stop() {
    if let Some(glide) = GLIDE.take() {
        end(glide);
    }
}

/// A window's frame: the glide goes on by its time, and asks for the next one until it has ended.
pub(crate) fn poll(h: &Host, now: f64, tx: &mut Tx) {
    let Some(mut glide) = GLIDE.take() else { return };
    if glide.slot != h.slot {
        GLIDE.set(Some(glide));
        return;
    }
    let Some(surface) = glide.surface.upgrade() else { return };
    let is_there = h.tree().nodes.values().any(|n| n.kind == Kind::Surface && n.props.source.as_deref().unwrap_or("") == surface.name());
    if !is_there || surface.document.load(Ordering::Relaxed) != glide.document {
        return end(glide);
    }
    let dt = glide.at.map_or(FIRST, |at| now - at);
    if dt > 0.0 {
        glide.at = Some(now);
        let mut moved = [0.0; 2];
        for (by, speed) in moved.iter_mut().zip(&mut glide.speed) {
            if speed.abs() < STOPS {
                *speed = 0.0;
                continue;
            }
            let (step, after) = glide_step(*speed, dt as f32);
            (*by, *speed) = (step as f32, after);
        }
        if moved != [0.0; 2] {
            let phase = if glide.has_begun { ks::WheelPhase::Momentum } else { ks::WheelPhase::MomentumBegan };
            glide.has_begun = true;
            send(&glide, &surface, moved, phase);
        }
        if glide.speed.iter().all(|v| v.abs() < STOPS) {
            return end(glide);
        }
    }
    GLIDE.set(Some(glide));
    tx.wake_after(Duration::ZERO);
}
