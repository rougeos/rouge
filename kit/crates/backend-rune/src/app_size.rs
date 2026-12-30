//! The size an app gives a window (`<Window size>`, T2309): taken at its first showing
//! (first_content.rs), and again whenever the value changes. The top edge and the horizontal middle
//! stay where the platform lets an app say where its window is; on Wayland the desktop places it
//! (ours: desktop/compositor/src/dialogs.rs, rule 7).
//!
//! It is not the person's size: nothing tells it (resized.rs), and their resize is left alone until
//! the app gives another value.
//!
//! A maximized, tiled or full-screen window is not the app's to size. What it gives meanwhile is
//! taken once the window floats again, if it is still the last.
//!
//! The height may be that of the content (`height: "content"`): the window's `<WindowFit>`, laid
//! out at its own height, and what the window draws around it (content_size.rs). It is asked again
//! whenever that height changes. It is only known once the content is laid out, so two frames on
//! Linux (one on macOS) show the new content in the window as it was: the one that lays it out, and
//! the one the layout is reported to. (macOS shows one such frame for a size in numbers too.)

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use rune::{Cx, ResizeAnchor, Tx};

use crate::host::{Host, Slot};

/// The size an app says its window is to have.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Given {
    Size(f32, f32),
    /// This width, and the content's height.
    Content(f32),
}

/// An open window moves on the same spring as a layout change in it. On Wayland the client
/// commits a buffer of each size. The desktop draws the frame and the shadow around that buffer.
/// Keep the unrounded size and speed when the app changes its mind between frames.
#[derive(Clone, Copy)]
struct Resize {
    at: (f32, f32),
    speed: (f32, f32),
    to: (f32, f32),
    clock: Option<f64>,
}

impl Resize {
    fn step(&mut self, now: f64, scale: f32) -> bool {
        // Start at the first poll. Before it the frame clock may still be that of a long idle.
        let dt = (now - self.clock.replace(now).unwrap_or(now)).max(0.0) as f32 * scale;
        let spring = crate::paint::spring(kit_core::theme::LAYOUT_SPRING);
        let (w, dw) = spring.sample(self.at.0, self.speed.0, self.to.0, dt);
        let (h, dh) = spring.sample(self.at.1, self.speed.1, self.to.1, dt);
        self.at = (w, h);
        self.speed = (dw, dh);
        // At rest within a quarter point, as for a movement of the desktop's (spring.rs).
        let left = (w - self.to.0).abs().max((h - self.to.1).abs());
        left.max(dw.abs().max(dh.abs()) / spring.omega()) >= 0.25
    }
}

#[derive(Default)]
struct State {
    /// The value as last told: the same one again is no change.
    given: Option<Given>,
    should_animate: bool,
    is_reduced: bool,
    is_held: bool,
    resize: Option<Resize>,
    /// The size last asked of the platform for a height that follows the content: the same one
    /// again is not asked for, so that a person's resize stays until the content changes.
    asked: Option<(f32, f32)>,
    /// The window's size, as its view last saw.
    window: (f32, f32),
    pixels_per_point: f32,
    /// Views still to be built before a height that follows the content is asked for a value just
    /// given: what was laid out before it is another content's.
    due: u8,
    /// The app runs in development, which says what it gives wrongly.
    is_told: bool,
    /// It was said that there is no `<WindowFit>` to take a height from.
    said_no_fit: bool,
    /// The window is maximized, tiled or full screen, as its view last saw.
    is_filling: bool,
    /// `given` came while it was, and is to be taken when it floats again.
    waits: bool,
    /// The room its screen gives it, where the renderer has said (at its first showing).
    room: Option<(f32, f32)>,
}

static STATES: Mutex<BTreeMap<Slot, State>> = Mutex::new(BTreeMap::new());

fn states() -> MutexGuard<'static, BTreeMap<Slot, State>> {
    STATES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A further window's goes with it.
pub(crate) fn forget(slot: Slot) {
    states().remove(&slot);
}

/// The room the window's screen gives it.
pub(crate) fn room(slot: Slot, room: Option<(f32, f32)>) {
    states().entry(slot).or_default().room = room;
}

/// The size the window takes for `size`: within the room on its screen, never under its minimum.
fn held(slot: Slot, size: (f32, f32), room: Option<(f32, f32)>) -> (f32, f32) {
    crate::first_content::leaves_a_size(slot);
    crate::content_size::held_size(slot, size, room)
}

/// `given` as a size for a window `window` points high; none while there is no content to take a
/// height from.
pub(crate) fn resolve(slot: Slot, given: Given, window: f32) -> Option<(f32, f32)> {
    match given {
        Given::Size(width, height) => Some((width, height)),
        Given::Content(width) => Some((width, crate::content_size::fit_height(slot, window)?)),
    }
}

/// Whether [`give`] is about to ask the platform for `size`.
pub(crate) fn is_about_to_give(slot: Slot, size: Option<Given>) -> bool {
    let all = states();
    let s = all.get(&slot);
    size.is_some() && s.and_then(|s| s.given) != size && !s.is_some_and(|s| s.is_filling || s.is_held) && crate::first_content::is_shown(slot)
}

/// The app gives the window this size, or none any more. After `min_size::give` for the same batch:
/// its minimum may have changed with it. True when the platform was asked for a size.
pub(crate) fn give(slot: Slot, size: Option<Given>, should_animate: bool, tx: &mut Tx) -> bool {
    let (size, room, window) = {
        let mut all = states();
        let s = all.entry(slot).or_default();
        s.should_animate = should_animate;
        if s.given == size {
            return false;
        }
        s.given = size;
        s.asked = None;
        s.waits = false;
        s.due = 0;
        // A window not shown yet takes it at its first showing.
        let Some(size) = size.filter(|_| crate::first_content::is_shown(slot)) else {
            s.resize = None;
            return false;
        };
        tx.set_resize_anchor(ResizeAnchor::Top);
        if s.is_filling {
            s.waits = true;
            return false;
        }
        (size, s.room, s.window)
    };
    // A height that follows the content is asked once this batch is laid out: as its elements are
    // reported ([`fitted`]), and, where none changes size, two views on ([`seen`]).
    if matches!(size, Given::Content(_)) {
        states().entry(slot).or_default().due = 2;
        return true;
    }
    let Some(to) = resolve(slot, size, window.1) else { return false };
    ask(slot, size, held(slot, to, room), tx);
    true
}

fn ask(slot: Slot, given: Given, to: (f32, f32), tx: &mut Tx) {
    let mut all = states();
    let s = all.entry(slot).or_default();
    if matches!(given, Given::Content(_)) {
        s.asked = Some(to);
    }
    if s.is_held {
        return;
    }
    if s.should_animate && !s.is_reduced && (s.resize.is_some() || s.window != to) {
        let resize = s.resize.get_or_insert(Resize { at: s.window, speed: (0.0, 0.0), to, clock: None });
        resize.to = to;
        tx.wake_after(Duration::ZERO);
    } else {
        s.resize = None;
        tx.resize_window_instant(to);
    }
}

/// Called by the renderer's frame clock. A zero wake from poll means the next refresh, even
/// when two steps round to the same pixel. The last step asks for the exact size and no wake.
pub(crate) fn poll(h: &Host, now: f64, tx: &mut Tx) -> bool {
    let mut all = states();
    let Some(s) = all.get_mut(&h.slot) else { return false };
    let Some(mut resize) = s.resize.take() else { return false };
    if !crate::first_content::is_shown(h.slot) {
        return false;
    }
    #[cfg(feature = "test-hooks")]
    let scale = h.program.motion_scale.get().unwrap_or(1.0);
    #[cfg(not(feature = "test-hooks"))]
    let scale = 1.0;
    let was = resize.at;
    let size = if s.should_animate && !s.is_reduced && resize.step(now, scale) {
        s.resize = Some(resize);
        tx.wake_after(Duration::ZERO);
        // A resize itself can wake the host before the next display frame. Avoid requesting
        // another buffer if neither edge has moved a pixel. Always give the exact final size.
        let pixels = |(w, h): (f32, f32)| ((w * s.pixels_per_point).round(), (h * s.pixels_per_point).round());
        if pixels(resize.at) == pixels(was) {
            return false;
        }
        resize.at
    } else {
        resize.to
    };
    tx.resize_window_instant(size);
    true
}

/// The window's content, or the area around it, was laid out at another height. True when the
/// platform was asked for a size.
pub(crate) fn fitted(slot: Slot, tx: &mut Tx) -> bool {
    if !crate::first_content::is_shown(slot) {
        return false;
    }
    let (given, window, room, asked) = {
        let mut all = states();
        let s = all.entry(slot).or_default();
        let Some(given @ Given::Content(_)) = s.given else { return false };
        if s.is_filling {
            s.waits = true;
            return false;
        }
        (given, s.window, s.room, s.asked)
    };
    let Some(to) = resolve(slot, given, window.1).map(|to| held(slot, to, room)) else { return false };
    if asked == Some(to) {
        return false;
    }
    tx.set_resize_anchor(ResizeAnchor::Top);
    ask(slot, given, to, tx);
    true
}

/// The app runs in development.
pub(crate) fn told(slot: Slot, is_told: bool) {
    states().entry(slot).or_default().is_told = is_told;
}

/// In development, a height that follows the content, of which it was not yet said that it has
/// nothing to follow.
pub(crate) fn wants_fit(slot: Slot) -> bool {
    states().get(&slot).is_some_and(|s| s.is_told && !s.said_no_fit && matches!(s.given, Some(Given::Content(_))))
}

/// It was said.
pub(crate) fn said_no_fit(slot: Slot) {
    states().entry(slot).or_default().said_no_fit = true;
}

/// The view of the window `slot` runs.
pub(crate) fn seen(slot: Slot, cx: &Cx<Host>) {
    let is_filling = cx.is_maximized() || cx.is_full_screen() || cx.tiled_edges().is_some_and(|e| e.any());
    let (due, canceled) = {
        let mut all = states();
        let s = all.entry(slot).or_default();
        s.is_filling = is_filling;
        s.is_reduced = cx.is_reduced_motion();
        s.is_held = cx.is_being_resized();
        // A person's drag wins. A change of mode postpones the app's request until it floats.
        if (is_filling || s.is_held) && s.resize.take().is_some() {
            s.waits = is_filling;
        }
        s.window = cx.window_size();
        s.pixels_per_point = cx.env().scale;
        let due = (!is_filling && std::mem::take(&mut s.waits)).then_some(()).and(s.given).map(|given| (given, s.room, s.window));
        (due, s.is_held || s.given.is_none())
    };
    crate::min_size::seen(slot, cx.window_size(), canceled);
    let content = {
        let mut all = states();
        let s = all.entry(slot).or_default();
        let was = s.due;
        s.due = was.saturating_sub(1);
        was
    };
    if content > 0
        && let Some(app) = crate::windows::of_slot(slot)
    {
        // Another view, so that one comes after this one's layout was reported.
        app.update(move |_, tx| {
            if content == 1 {
                fitted(slot, tx);
            }
        });
    }
    if let Some((given, room, window)) = due
        && let Some(to) = resolve(slot, given, window.1).map(|to| held(slot, to, room))
        && let Some(app) = crate::windows::of_slot(slot)
    {
        app.update(move |_, tx| ask(slot, given, to, tx));
    }
}

#[cfg(test)]
mod tests {
    use super::Resize;

    #[test]
    fn a_row_that_leaves_while_arriving_turns_from_its_current_speed() {
        let mut size = Resize { at: (428.0, 108.0), speed: (0.0, 0.0), to: (428.0, 182.0), clock: None };
        assert!(size.step(100.0, 1.0));
        assert_eq!(size.at, (428.0, 108.0));
        let mut slow = size;
        assert!(size.step(100.060, 1.0));
        assert!(slow.step(100.200, 0.3));
        let height = size.at.1;
        assert!((slow.at.1 - height).abs() < 0.01);
        assert!((130.0..140.0).contains(&height));

        size.to = (428.0, 108.0);
        // The bottom edge is still moving down at first. It turns before reaching the old target.
        assert!(size.step(100.076, 1.0));
        assert!(size.at.1 > height && size.at.1 < 182.0);
        assert!(size.step(100.210, 1.0));
        assert!(size.at.1 < height && size.at.1 > 108.0);
        assert!(!size.step(101.0, 1.0));
        assert!((size.at.1 - 108.0).abs() < 0.01);
        assert_eq!(size.at.0, 428.0);
    }
}
