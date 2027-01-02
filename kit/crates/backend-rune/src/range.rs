//! Range controls (a slider) and pointer tracking: the core's `range` prop, the `adjust` and
//! `track` events and the handles of `draggable` elements (docs/protocol.md) mapped onto the
//! renderer's range semantics, step keys and drag gesture.

use kit_core::NodeId;
use kit_core::props::{Axis, Props};
use kit_core::protocol::{Event, listen};
use rune::{Drag, El, Phase, Tx};

use crate::emit;
use crate::view::Host;

/// Adds a node's range value, its adjust keys, its pointer tracking and what it is the handle of,
/// when it has them.
pub(crate) fn range_control(mut e: El, id: NodeId, p: &Props) -> El {
    if let Some(r) = &p.range {
        e = e.range_value(r.v, r.min, r.max);
        if let Some(text) = &r.text {
            e = e.a11y_value(text.clone());
        }
        if let Some(s) = r.step {
            e = e.range_step(s);
        }
    }
    if p.listens(listen::ADJUST) && !p.disabled {
        // The renderer's slider keys (NSSlider's): Left and Down -1, Right and Up +1 (mirrored
        // right to left), Page Down -10, Page Up +10, Home and End; and assistive technology's
        // increment, decrement and set value.
        e = e
            .on_step(move |_h: &mut Host, by: i32, tx: &mut Tx| {
                emit(Event::Adjust { id, step: Some(by), limit: None, value: None });
                tx.live_only();
            })
            .on_step_limit(move |_h: &mut Host, end: bool, tx: &mut Tx| {
                emit(Event::Adjust { id, step: None, limit: Some(if end { "max" } else { "min" }), value: None });
                tx.live_only();
            })
            .on_set_value(move |_h: &mut Host, v: f64, tx: &mut Tx| {
                emit(Event::Adjust { id, step: None, limit: None, value: Some(v) });
                tx.live_only();
            });
    }
    let (is_tracked, dragged) = (p.listens(listen::TRACK), p.handle_of);
    if (is_tracked || dragged.is_some()) && !p.disabled {
        #[cfg(feature = "overlay-surfaces")]
        let opens_popup = p.popup.is_some() && crate::popups::enabled();
        e = e.on_drag(move |h: &mut Host, d: &mut Drag, tx: &mut Tx| {
            // Its popup's grab takes the keyboard from the window while the button is still down:
            // the press goes on, for the drag into the popup (menu-hold.ts).
            #[cfg(feature = "overlay-surfaces")]
            if opens_popup && d.phase == Phase::Down {
                tx.keep_press_through_blur();
            }
            let phase = match d.phase {
                Phase::Down => "down",
                Phase::Move => "move",
                Phase::Up => "up",
            };
            let canceled = d.phase == Phase::Up && d.cancelled();
            // From the start edge: the left, or the right when the element reads right to left.
            let x = if d.direction() == rune::Direction::Rtl { d.w - d.x } else { d.x };
            // The travel is in window points, mirrored like x when right to left.
            let dx = if d.direction() == rune::Direction::Rtl { -d.dx } else { d.dx };
            // Numbered, so the commit the app makes for it can be matched to it (drags.rs).
            let input = crate::drags::input(id, phase, d.time());
            // What this drags is drawn at the place its constraints give, in this frame, and the
            // app is told that place. Before `track`, which has the same number: the commit that
            // answers the number must not leave before the place has been handled.
            if let Some(event) = dragged.and_then(|dragged| crate::draggable::input(dragged, id, phase, input, d)) {
                emit(event);
            }
            if is_tracked {
                // Let go: a menu held open chooses by it.
                let early = if phase == "up" { crate::signals::early(h, tx, 1) } else { None };
                let activating = phase != "move" && crate::signals::is_activating(tx) && !crate::shell::active();
                let mods = tx.mods();
                emit(Event::Track { id, phase, x, y: d.y, w: d.w, h: d.h, dx, dy: d.dy, canceled, input, shift: mods.shift, cmd: mods.cmd, early, activating });
            }
            tx.live_only();
        });
        if let Some(axis) = p.claims_drag {
            e = e.claims_drag_axis(axis == Axis::X).drag_threshold(crate::reorder::THRESHOLD);
        }
    }
    e
}
