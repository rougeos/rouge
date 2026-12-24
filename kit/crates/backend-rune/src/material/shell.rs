//! The material of a shell surface (docs/shell-surfaces.md, "The material"), in the words a window
//! has: the elements marked `is_window_material` in it.
//!
//! What differs from the window's (material.rs):
//! - Its corners are the element's own, told with its rectangle: no outline of a window cuts them.
//!   Where the compositor does not draw such corners ([`super::corner_of`]) the surface keeps the
//!   opaque form, and one line says so.
//! - There is no ground of ours under it to leave out, and no opaque region: a shell surface is
//!   transparent wherever its elements paint nothing, and the renderer declares none of it opaque.
//! - The surfaces of a program share one connection, with one reading thread. Each is told by the
//!   renderer's number of it (`OverlayHandle::wayland_surface`): one that goes to another display is
//!   shown by another surface, maybe at the same address, and one of the display's size has nothing
//!   built between the two. To tell anything of a surface that is gone would end the connection.
//!
//! A frame may be built before its surface is there. It has the opaque form, and once it is drawn
//! the view runs again ([`frame_drawn`]).

use std::collections::HashMap;

use kit_core::NodeId;
use kit_core::style::Env;
use rune::{Cx, OverlayHandle, Tx};

use super::{Mark, PARTS, current, fill_of, is_near, lay, marked, rounded, wl};
use crate::host::Slot;
use crate::shape::Held;
use crate::view::Host;

/// What the compositor is told of the program's surfaces.
struct Surfaces {
    link: wl::Link,
    told: HashMap<Slot, Placed>,
}

impl Surfaces {
    /// Whether the compositor draws the blur, and whether it paints a background.
    fn offered(&self) -> (bool, bool) {
        (self.link.draws(), self.link.takes_fill())
    }
}

/// One surface's.
struct Placed {
    /// The renderer's, which knows whether the surface is still there.
    handle: OverlayHandle<Host>,
    /// The renderer's number of the surface it is told for.
    number: u64,
    told: wl::Told,
    /// The last frame built has its material from the compositor: its blur, its background or both.
    is_used: bool,
}

impl Placed {
    fn is_there(&self) -> bool {
        self.handle.wayland_surface().is_some_and(|(_, _, number)| number == self.number)
    }
}

thread_local! {
    static SURFACES: Held<Surfaces> = const { Held::new() };
    /// The connection gave us no such objects: every surface keeps its opaque form.
    static GAVE_UP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// It was said that a material's corners are not drawn by the compositor.
    static CORNERS_SAID: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The material of the frame of a shell surface being built: whether it is translucent and whether
/// the compositor paints its background, put in `env`; both are told for that frame's own commit.
pub(crate) fn before_build(h: &Host, cx: &Cx<Host>, env: &mut Env) {
    let Some(slot) = h.slot else { return };
    let ids: Vec<NodeId> = {
        let tree = h.tree();
        marked(&tree).map(|(id, _)| *id).filter(|id| tree.root_of(*id) == Some(h.root)).collect()
    };
    PARTS.with(|m| m.borrow_mut().retain(|id, p| p.slot != Some(slot) || ids.contains(id)));
    if ids.is_empty() {
        return tell(slot, Some(Vec::new()), None, false);
    }
    let Some((is_blurred, can_fill)) = offer(slot) else { return };
    let mut own = Env { translucent: is_blurred, ..*env };
    let marks: Vec<Mark> = {
        let tree = h.tree();
        ids.iter().filter_map(|id| Mark::of(h, cx, &own, *id, tree.nodes.get(id)?)).collect()
    };
    if marks.iter().any(|m| m.corner.is_none()) {
        if !CORNERS_SAID.replace(true) {
            eprintln!(
                "kit: shell surface {}: its material keeps its opaque form: the corners the compositor draws are continuous, with one radius of at most {} whole points",
                crate::shell::name_of(slot).unwrap_or_default(),
                super::CORNER_MAX
            );
        }
        return tell(slot, Some(Vec::new()), None, false);
    }
    let is_known = lay(&marks, |m| m.corner.unwrap_or(0));
    let fill = if can_fill && is_known { fill_of(&marks) } else { None };
    // Not laid out yet, or on its way on a curve: told as drawn, after the frame (`frame_drawn`).
    let rects = (is_known && !marks.is_empty()).then(|| rounded(marks.iter().map(|m| (m.to, m.corner.unwrap_or(0)))));
    tell(slot, rects, fill, is_blurred || can_fill);
    own.material_filled = fill.is_some();
    *env = own;
}

/// What the compositor offers for surface `slot` ([`Surfaces::offered`]); our object for the surface
/// is made when there is none. None: the surface is not there yet, or nothing is offered.
fn offer(slot: Slot) -> Option<(bool, bool)> {
    SURFACES.with(|s| {
        let mut s = s.borrow_mut();
        if let Some(s) = s.as_mut() {
            s.told.retain(|_, p| p.is_there());
            if s.told.contains_key(&slot) {
                // Also of one that is closing, to its last frame.
                return Some(s.offered());
            }
        }
        let handle = crate::shell::of_slot(slot)?;
        let (display, surface, number) = handle.wayland_surface().filter(|_| !GAVE_UP.get())?;
        if s.is_none() {
            *s = wl::Link::open(display, answered).map(|link| Surfaces { link, told: HashMap::new() });
        }
        let offered = s.as_mut().and_then(|s| {
            // SAFETY: the surface is live, as the renderer has just said, and this is the thread that
            // draws it. Before each later use the renderer is asked again (`is_there`).
            let told = unsafe { wl::Told::at(&s.link, surface) }?;
            s.told.insert(slot, Placed { handle, number, told, is_used: false });
            Some(s.offered())
        });
        if offered.is_none() {
            GAVE_UP.set(true);
            eprintln!("kit: the material of shell surfaces could not be told to the compositor; it keeps its opaque form");
        }
        offered
    })
}

/// For the frame being built: where the material is, when that is known, and the background the
/// compositor paints there. `is_used`: the frame has its material from the compositor.
fn tell(slot: Slot, rects: Option<Vec<[i32; 5]>>, fill: Option<u32>, is_used: bool) {
    let is_filled = SURFACES.with(|s| {
        let mut s = s.borrow_mut();
        let Some(p) = s.as_mut().and_then(|s| s.told.get_mut(&slot)).filter(|p| p.is_there()) else { return false };
        p.is_used = is_used;
        let is_moved = rects.is_some_and(|r| p.told.tell(r));
        let is_filled = p.told.tell_fill(fill);
        if is_moved || is_filled {
            p.told.flush();
        }
        is_filled
    });
    if is_filled {
        // It may be all that changes, and the renderer draws no frame for what it does not paint.
        another_frame(slot);
    }
}

/// After each drawn frame of a shell surface: its material told as drawn, when that is not what was
/// told for the frame; and the view run again when the surface was not there as it ran.
pub(crate) fn frame_drawn(h: &Host) {
    let Some(slot) = h.slot else { return };
    let has_some = PARTS.with(|m| {
        let mut m = m.borrow_mut();
        let ours = m.values_mut().filter(|p| p.slot == Some(slot));
        ours.map(|p| p.at_rest = is_near(&p.drawn.get(), &p.laid)).count() > 0
    });
    if !has_some || GAVE_UP.get() {
        return;
    }
    enum Then {
        Nothing,
        Commit,
        Build,
    }
    let then = SURFACES.with(|s| {
        let mut s = s.borrow_mut();
        let Some(p) = s.as_mut().and_then(|s| s.told.get_mut(&slot)).filter(|p| p.is_there()) else { return Then::Build };
        if !p.is_used || !p.told.tell(current(Some(slot))) {
            return Then::Nothing;
        }
        p.told.late += 1;
        p.told.flush();
        Then::Commit
    });
    match then {
        Then::Nothing => {}
        Then::Commit => another_frame(slot),
        Then::Build => {
            if let Some(o) = crate::shell::of_slot(slot).filter(|o| o.wayland_surface().is_some()) {
                o.update_if(|_h: &mut Host, tx: &mut Tx| {
                    tx.instant();
                    true
                });
            }
        }
    }
}

/// One more frame of the surface, whose commit carries what was told.
fn another_frame(slot: Slot) {
    let Some(o) = crate::shell::of_slot(slot) else { return };
    o.update_if(|_h: &mut Host, tx: &mut Tx| {
        tx.after_presented(|_h: &mut Host, _o, _tx: &mut Tx| {});
        true
    });
}

/// The compositor's answer changed (the reading thread): the surfaces that have some of the
/// material are built again.
fn answered() {
    let Some(h) = crate::HANDLE.get() else { return };
    h.update_each(|h: &mut Host, tx: &mut Tx| {
        let has_some = PARTS.with(|m| m.borrow().values().any(|p| p.slot.is_some() && p.slot == h.slot));
        if has_some {
            tx.instant();
        }
        has_some
    });
}

/// The inspect interface's `window` request: what was last told of each surface, by its name.
pub(crate) fn report() -> serde_json::Value {
    SURFACES.with(|s| {
        let s = s.borrow();
        let Some(s) = s.as_ref() else { return serde_json::Value::Null };
        let of = |(slot, p): (&Slot, &Placed)| {
            let fill = p.told.fill().map(|f| format!("#{f:08x}"));
            Some((crate::shell::name_of(*slot)?, serde_json::json!({ "rects": p.told.rects(), "drawn": s.link.draws(), "late": p.told.late, "fill": fill, "surface": p.number })))
        };
        serde_json::Value::Object(s.told.iter().filter(|(_, p)| p.is_there()).filter_map(of).collect())
    })
}
