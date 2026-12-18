//! Range controls (a slider): the core's `range` prop and the `adjust` and `track` events
//! (docs/protocol.md) mapped onto the renderer's range semantics, step keys and drag gesture.

use kit_core::NodeId;
use kit_core::props::Props;
use kit_core::protocol::{Event, listen};
use rune::{Drag, El, Phase, Tx};

use crate::emit;
use crate::view::Host;

/// Adds a node's range value, its adjust keys and its pointer tracking, when it asks for them.
/// `follower`: the element around it that follows its drags (follow.rs), when one does.
pub(crate) fn range_control(mut e: El, id: NodeId, p: &Props, follower: Option<NodeId>) -> El {
    if let Some(r) = p.range {
        e = e.range_value(r.v, r.min, r.max);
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
    if p.listens(listen::TRACK) && !p.disabled {
        let key = p.id.clone();
        e = e.on_drag_any(move |d: &mut Drag, tx: &mut Tx| {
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
            // What follows this drag is drawn where the app will put it, in this frame.
            crate::follow::input(id, key.as_deref(), follower, input, d);
            emit(Event::Track { id, phase, x, y: d.y, w: d.w, h: d.h, dx, dy: d.dy, canceled, input });
            tx.live_only();
        });
    }
    e
}
