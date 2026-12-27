//! Reduce Motion, where the renderer's own rule is not enough (docs/motion.md, "Reduced motion
//! and travel"), and the setting as the app is told it (`motionreduced`, docs/protocol.md; the
//! React client's `useIsMotionReduced`).
//!
//! The renderer lands travel at once and starts no fade. So a travel element (`motion-move`,
//! `kit_core::motion::Plan::travels`) whose place an animated batch changes is drawn unseen at the
//! new one, and the next commit gives it its opacity on its spring, which the renderer turns into
//! the short fade. Its place is its `abs` edges and its `off`: what a neighbor's layout or a
//! finger moves is not one.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use kit_core::NodeId;
use kit_core::motion::Plan;
use kit_core::protocol::Event;
use kit_core::style::{Insets, Style};
use rune::{Anim, El, Tx};

use crate::drawers::Drawer;
use crate::host::{Host, OWN_WINDOW, Slot};

/// The renderer's longest fade under Reduce Motion.
const FADE: Duration = Duration::from_millis(180);

/// Longer than a travel spring takes (`motion-move`): a place that has been still for this long
/// has nothing under way.
const TRAVEL: Duration = Duration::from_secs(1);

/// What a state has to remember from one view to the next.
#[derive(Default)]
pub(crate) struct State {
    /// A batch that animates was applied since the last view.
    pub(crate) was_asked: Cell<bool>,
    /// The view that runs now draws one.
    is_animated: Cell<bool>,
    /// The setting as the last view read it.
    is_reduced: Cell<Option<bool>>,
    /// Reduce Motion was just turned on: what is under way lands.
    is_landing: Cell<bool>,
    /// How often what was built has to be built again (`revision`).
    released: Cell<u64>,
}

/// An element that moves on a spring of its own, as it was last drawn.
pub(crate) struct Seen {
    slot: Slot,
    place: (Option<Insets>, Option<[f32; 2]>),
    born: Instant,
    moved: Option<Instant>,
    /// Drawn unseen until the next commit.
    is_hidden: bool,
}

impl Seen {
    fn new(slot: Slot, st: &Style, now: Instant) -> Seen {
        Seen { slot, place: (st.abs, st.off), born: now, moved: None, is_hidden: false }
    }

    /// The element is drawn with `st`. True when it is to be drawn unseen.
    ///
    /// A fade starts only for a place that has been still for as long as one takes: a place that
    /// goes on changing is seen to follow, and is never held at nothing. Nor does one start while
    /// the element's entrance, itself a fade, is under way.
    fn drawn(&mut self, st: &Style, plan: &Plan, is_reduced: bool, is_animated: bool, now: Instant) -> bool {
        let place = (st.abs, st.off);
        if place != self.place {
            let is_still_fading = self.moved.is_some_and(|at| now.duration_since(at) < FADE);
            let is_entering = plan.enter.is_some() && now.duration_since(self.born) < FADE + Duration::from_secs_f32(plan.enter_delay);
            self.place = place;
            self.moved = Some(now);
            self.is_hidden |= plan.travels && is_reduced && is_animated && !is_still_fading && !is_entering;
        }
        self.is_hidden &= is_reduced;
        self.is_hidden
    }
}

/// Part of what a built subtree is kept by (view.rs): one drawn unseen, or a point off, changes
/// in no other way when it is put right, and would be kept as it was.
pub(crate) fn revision(h: &Host) -> u64 {
    h.motion.released.get()
}

/// The app is told what the setting is when it changes. It takes it to be off until told.
static TOLD: Mutex<bool> = Mutex::new(false);

/// The view of `h` begins, with the setting at `is_reduced`.
pub(crate) fn before_view(h: &Host, is_reduced: bool) {
    let state = &h.motion;
    state.is_animated.set(state.was_asked.replace(false));
    let was = state.is_reduced.replace(Some(is_reduced));
    // Kept until released, however often the view runs before that.
    let is_coming_on = is_reduced && was == Some(false);
    state.is_landing.set(is_reduced && (state.is_landing.get() || is_coming_on));
    if is_coming_on {
        // What travels is built again, to be drawn a point off (`element`).
        state.released.set(state.released.get() + 1);
    }
    // Held while it is sent, so that an older one cannot pass it (`connected`).
    let mut told = TOLD.lock().unwrap();
    if *told != is_reduced {
        *told = is_reduced;
        crate::emit(Event::MotionReduced { on: is_reduced });
    }
}

/// The app's thread has connected: it is told a setting seen before.
pub(crate) fn connected() {
    let told = TOLD.lock().unwrap();
    if *told {
        crate::emit(Event::MotionReduced { on: true });
    }
}

/// `e`, the element of node `id`, as it is drawn.
pub(crate) fn element(h: &Host, id: NodeId, st: &Style, plan: &Plan, e: El) -> El {
    // One that moves on no spring of its own has no travel to replace.
    if plan.change.is_none() {
        return e;
    }
    let is_reduced = h.motion.is_reduced.get() == Some(true);
    let now = Instant::now();
    let mut all = h.program.moving.borrow_mut();
    let seen = all.entry(id).or_insert_with(|| Seen::new(h.slot, st, now));
    seen.slot = h.slot;
    let is_hidden = seen.drawn(st, plan, is_reduced, h.motion.is_animated.get(), now);
    if !is_reduced || !plan.travels {
        return e;
    }
    let is_under_way = h.motion.is_landing.get() && seen.moved.is_some_and(|at| now.duration_since(at) < TRAVEL);
    let e = if is_hidden {
        e.opacity(0.0).opacity_motion(Anim::INSTANT)
    } else {
        // Said even where the style says none, so that there is an end for the fade to go to.
        e.opacity(st.opacity.unwrap_or(1.0))
    };
    if !is_under_way {
        return e;
    }
    // What is under way as the setting comes on lands: a new place, which the renderer goes to at
    // once, for this one commit. Both what it is laid out at and its offset, whichever moved it.
    // Not `Tx::settle_keep_scroll`, which lands the whole window: it halts a glide, and until the
    // window's next frame a finger's movement is taken for a wheel's (T1724).
    let [x, y] = st.off.unwrap_or_default();
    e.offset(x, y + 1.0).mt(st.mt.unwrap_or(0.0) + 1.0)
}

/// The view of `h` has run. What it drew unseen, and what is to land, takes another commit, which
/// an update of the state asks for: it runs once this view's commit is made. (A wake asked from a
/// view for a time that has come is not one the renderer keeps.)
/// Not `after_presented`: an update runs with no window shown, so nothing can stay unseen for
/// want of a frame that is presented.
pub(crate) fn after_view(h: &Host) {
    let is_hiding = h.program.moving.borrow().values().any(|s| s.slot == h.slot && s.is_hidden);
    if !is_hiding && !h.motion.is_landing.get() {
        return;
    }
    let own = || crate::HANDLE.get().filter(|_| h.slot == OWN_WINDOW).map(|handle| Drawer::Window(handle.app.clone()));
    if let Some(state) = crate::drawers::of_slot(h.slot).or_else(own) {
        state.update_if(release);
    }
}

/// Puts back what was drawn a point off to land it, and lets what was drawn unseen fade in.
/// Whether the view must run again.
fn release(h: &mut Host, tx: &mut Tx) -> bool {
    let is_landed = h.motion.is_landing.replace(false);
    let mut is_shown = false;
    for seen in h.program.moving.borrow_mut().values_mut().filter(|s| s.slot == h.slot) {
        is_shown |= std::mem::take(&mut seen.is_hidden);
    }
    if is_shown {
        tx.animated();
    }
    if is_shown || is_landed {
        h.motion.released.set(h.motion.released.get() + 1);
    }
    is_shown || is_landed
}

/// Nodes that are gone take theirs with them (host.rs).
pub(crate) fn forget_deleted(moving: &mut HashMap<NodeId, Seen>, gone: &[NodeId]) {
    for id in gone {
        moving.remove(id);
    }
}

#[cfg(test)]
mod tests {
    use kit_core::style::Style;
    use serde_json::json;

    use super::*;

    fn at(top: f32) -> Style {
        Style::from_json(&json!({"abs": [null, top, null, null]}).to_string()).unwrap()
    }

    fn travel() -> Plan {
        Plan { travels: true, ..Plan::default() }
    }

    /// Draws `top` at `ms` with Reduce Motion on and an animated batch; unseen or not.
    fn drawn(seen: &mut Seen, top: f32, start: Instant, ms: u64) -> bool {
        seen.drawn(&at(top), &travel(), true, true, start + Duration::from_millis(ms))
    }

    #[test]
    fn a_place_that_changes_is_unseen_until_released() {
        let start = Instant::now();
        let mut seen = Seen::new(0, &at(-28.0), start);
        assert!(!drawn(&mut seen, -28.0, start, 500));
        assert!(drawn(&mut seen, 0.0, start, 1000));
        assert!(drawn(&mut seen, 0.0, start, 1001), "a view run again changes nothing");
        seen.is_hidden = false;
        assert!(!drawn(&mut seen, 0.0, start, 1016));
    }

    #[test]
    fn a_place_that_goes_on_changing_starts_one_fade() {
        let start = Instant::now();
        let mut seen = Seen::new(0, &at(0.0), start);
        let mut unseen = 0;
        for frame in 0..30 {
            unseen += u32::from(drawn(&mut seen, frame as f32 + 1.0, start, 1000 + 16 * frame));
            // The release before the next one.
            seen.is_hidden = false;
        }
        assert_eq!(unseen, 1);
        assert!(drawn(&mut seen, 0.0, start, 2000), "still long enough, it fades again");
    }

    #[test]
    fn no_fade_without_the_setting_the_batch_or_travel() {
        let start = Instant::now();
        let now = start + Duration::from_secs(1);
        for (plan, is_reduced, is_animated) in [(travel(), false, true), (travel(), true, false), (Plan::default(), true, true)] {
            assert!(!Seen::new(0, &at(0.0), start).drawn(&at(5.0), &plan, is_reduced, is_animated, now));
        }
    }
}
