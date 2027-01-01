//! Overlays (`kit_core::overlay`, `docs/overlays.md`) on Rune: a portal into one overlay layer
//! above the window's content, placed by Rune's anchored placement in the same layout pass, so an
//! overlay is complete and in place in the first frame it is drawn (D70).
//!
//! An overlay that fades out (a menu) is gone from the window's input and from assistive tools in
//! the frame that removes it, as every leaving element is. The layer adds three rules, for what is
//! still seen of it (`Opened`): overlays are drawn in the order they opened; a menu that opens
//! takes the place of the ones its batch closes at once; and an overlay that goes with the page it
//! was in goes at once.
use std::collections::HashMap;

use kit_core::NodeId;
use kit_core::overlay::{Align, Overlay, Side};
use kit_core::props::Props;
use kit_core::protocol::Event;
use kit_core::role::Role;
use rune::{Anim, El, OverlayTarget, Tx, el};

use crate::emit;

/// The window's one overlay layer, mounted after the content.
pub(crate) const LAYER: OverlayTarget = OverlayTarget::new("kit-overlays");

/// The layer itself: the whole window, out of flow, drawn above the content.
pub(crate) fn layer() -> El {
    el().key("kit-overlays").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).overlay_target(LAYER)
}

/// The layer of the window, or the surface, that `h` draws.
pub(crate) fn window_layer(h: &crate::Host) -> El {
    // Over whatever exit the closed menu has of its own; one that was already leaving goes on.
    let is_at_once = h.program.overlays.borrow_mut().drawn(|root| h.draws(root));
    if is_at_once { layer().child_exit_motion(Anim::INSTANT) } else { layer() }
}

/// The program's open overlays, by when they opened.
#[derive(Default)]
pub struct Opened {
    /// Each one's place in the drawing order, and the root it opened in: a later one is over an
    /// earlier one. Without it the renderer draws a leaving element after its siblings when none
    /// that follows it is left, so a menu would fade over the dialog that its choice opened.
    order: HashMap<NodeId, (i16, NodeId)>,
    last: i16,
    /// The roots where what the batches since their view last ran closed goes with no exit, and
    /// whether that view has run. The batches opened a menu or a select's list there: along a menu
    /// bar, two menus would be seen together otherwise. Or they removed what an overlay was in, a
    /// page: an element plays its exit only when it is itself what is removed, and the renderer sees
    /// an overlay as the layer's child, which stays.
    closes_at_once: HashMap<NodeId, bool>,
}

impl Opened {
    /// Whether anything is open over a window: a menu, a popover, a dialog.
    pub(crate) fn is_any_open(&self) -> bool {
        !self.order.is_empty()
    }

    /// A batch is applied.
    pub(crate) fn batch(&mut self) {
        self.closes_at_once.retain(|_, is_drawn| !*is_drawn);
    }

    /// The batch created the overlay `id`, in `root`.
    pub(crate) fn created(&mut self, id: NodeId, root: NodeId, p: &Props) {
        // Back to the start with nothing open, long before the numbers run out.
        self.last = if self.order.is_empty() && self.last > i16::MAX / 2 { 1 } else { self.last.saturating_add(1) };
        self.order.insert(id, (self.last, root));
        crate::surface::overlays_changed();
        if matches!(p.role, Some(Role::Menu | Role::ListBox)) {
            self.closes_at_once.insert(root, false);
        }
    }

    /// The batch removed a node, the first of `gone`, with every node in it. A submenu goes with
    /// its menu, an overlay itself, and keeps its exit.
    pub(crate) fn deleted(&mut self, gone: &[NodeId]) {
        let is_overlay = gone.first().is_some_and(|id| self.order.contains_key(id));
        if gone.iter().any(|id| self.order.contains_key(id)) {
            crate::surface::overlays_changed();
        }
        for id in gone {
            if let Some((_, root)) = self.order.remove(id) && !is_overlay {
                self.closes_at_once.insert(root, false);
            }
        }
        // A root that is gone is not drawn again.
        for id in gone {
            self.closes_at_once.remove(id);
        }
    }

    /// The view of the roots that `is_drawn` names runs: whether what closed there goes at once.
    pub(crate) fn drawn(&mut self, is_drawn: impl Fn(NodeId) -> bool) -> bool {
        let mut is_at_once = false;
        for (_, was_drawn) in self.closes_at_once.iter_mut().filter(|(root, _)| is_drawn(**root)) {
            *was_drawn = true;
            is_at_once = true;
        }
        is_at_once
    }

    /// Whether what a view of the roots that `is_drawn` names no longer has goes with no exit.
    #[cfg(all(feature = "overlay-surfaces", target_os = "linux"))]
    pub(crate) fn closes_at_once(&self, is_drawn: impl Fn(NodeId) -> bool) -> bool {
        self.closes_at_once.keys().any(|root| is_drawn(*root))
    }

    /// Where overlay `id` is drawn among the others; 0 (under them) for one made an overlay after
    /// it was created.
    pub(crate) fn place(&self, id: NodeId) -> i16 {
        self.order.get(&id).map_or(0, |(place, _)| *place)
    }
}

pub(crate) fn side(s: Side) -> rune::Side {
    // Start and end are left and right while text runs left to right (D75; right to left is Q86).
    match s {
        Side::Top => rune::Side::Top,
        Side::Bottom => rune::Side::Bottom,
        Side::Start => rune::Side::Left,
        Side::End => rune::Side::Right,
    }
}

pub(crate) fn align(a: Align) -> rune::Align {
    match a {
        Align::Start => rune::Align::Start,
        Align::Center => rune::Align::Center,
        Align::End => rune::Align::End,
    }
}

/// The window, or the surface, stopped being the focused one, having been it (T560): every open
/// overlay in it that a press outside closes (a menu, a popover, a select, a context menu) is asked
/// to close, as on the Mac, whatever took the focus: a press on the desktop, another window, a
/// shell piece, a key. A dialog (Escape only), a tooltip (passive) and an overlay without a
/// dismissal (a held menu, a submenu: its menu's own goes) are left. A window that never had the
/// focus (the pictures, an off-screen snapshot) never gets here.
pub(crate) fn window_left(h: &crate::Host) {
    let mut ids: Vec<NodeId> = closed_outside(h).into_iter().filter(|(_, root)| *root == h.root).map(|(id, _)| id).collect();
    // In the tree's order of creation, so that the events come the same way each time.
    ids.sort_unstable();
    for id in ids {
        emit(Event::Dismiss { id });
    }
}

/// The open overlays that a press outside closes, in no order, each with the root that draws it.
pub(crate) fn closed_outside(h: &crate::Host) -> Vec<(NodeId, NodeId)> {
    let tree = h.tree();
    let overlays = tree.nodes.iter().filter(|(_, n)| n.props.overlay.as_ref().is_some_and(|o| o.modal && o.outside && !o.passive));
    overlays.filter_map(|(id, _)| Some((*id, tree.root_of(*id)?))).collect()
}

/// Whether an overlay that a press outside closes is open (a menu, a popover), in the window or in
/// any shell surface.
pub(crate) fn closes_outside(h: &crate::Host) -> bool {
    !closed_outside(h).is_empty()
}

/// A list shortened to `height` ends on a whole row: the largest `fixed + n * step` it holds, for
/// `[fixed, step]` (a step of zero: any height).
pub(crate) fn step_down(height: f32, [fixed, step]: [f32; 2]) -> f32 {
    if step <= 0.0 || height < fixed {
        return height;
    }
    fixed + ((height - fixed) / step).floor() * step
}

/// Attaches `content`, the overlay node `id` built as usual, to `owner` (its parent in the tree)
/// as a portal into the overlay layer, placed and behaving as `o` says, and drawn at `place` among
/// the other overlays ([`Opened::place`]). Closing, it gives the focus back to `field`, the text field
/// a menu opened over, or to what it is placed against. `hears_dismiss`: its owner listens for the
/// dismissal.
#[allow(clippy::too_many_arguments)]
pub(crate) fn attach(mut owner: El, mut content: El, o: &Overlay, id: NodeId, field: Option<String>, place: i16, hears_dismiss: bool, list: Option<(f32, [f32; 2])>) -> El {
    // What it is placed against: a node, a point (through a zero-size stand-in at that point in
    // the layer, so the placement flips and shifts at the window's edges as for a node), or
    // nothing (laid out by its own style).
    let anchor = match (&o.anchor, o.at) {
        (Some(k), _) => Some(k.clone()),
        (None, Some([x, y])) => {
            let k = format!("kit-at-{id}");
            owner = owner.portal(LAYER, el().key(k.clone()).pin(Some(x), Some(y), None, None).w(0.0).h(0.0));
            Some(k)
        }
        (None, None) => None,
    };
    // An overlay placed against a node or a point, in a surface of its own (popups.rs): the
    // popup draws the overlay and takes its input; here stays a zero-size watch placed as the
    // overlay would be, which follows the anchor. A point's popup is placed against its stand-in.
    #[cfg(feature = "overlay-surfaces")]
    if let Some(key) = anchor.clone().filter(|_| crate::popups::wants(o)) {
        if o.modal {
            content = content.modal_tx(o.outside, move |_h: &mut crate::Host, tx: &mut Tx| {
                emit(Event::Dismiss { id });
                tx.live_only();
            });
        }
        // Its own name: a layout is told once per element, and an overlay that replaces another
        // in one commit against the same anchor would take the old watch's place and be told
        // nothing (a submenu the pointer opened, handed to the keyboard).
        let watch = el().key(format!("kit-watch-{id}")).w(0.0).h(0.0).anchored(key.clone(), side(o.side), align(o.align), o.gap);
        return owner.portal(LAYER, crate::popups::want(id, o, key, content, watch, list.map(|(_, step)| step)));
    }
    #[cfg(feature = "overlay-surfaces")]
    crate::popups::note_in_window(id);
    content = content.paint_order(place);
    // A list placed to fit is shortened by the placement itself, which knows where its rows end.
    let fits_rows = o.fit && anchor.is_some() && list.is_some_and(|(_, [_, step])| step > 0.0);
    if let Some((room, step)) = list.filter(|_| !fits_rows) {
        content = content.max_h(step_down(room, step));
    }
    if o.passive {
        content = content.inert()
    }
    if o.modal {
        // Escape always asks to close; a press outside only with `outside` (a menu, not a dialog).
        content = content.modal_tx(o.outside, move |_h: &mut crate::Host, tx: &mut Tx| {
            emit(Event::Dismiss { id });
            tx.live_only();
        });
        // The root hears no press made in a modal. A dialog can have a Back of its own.
        content = crate::signals::notes_presses(content, true);
        if !o.outside {
            content = crate::pointer::back_and_forward(content);
        }
    } else if hears_dismiss {
        // A panel beside which the window goes on (Quick Look): Escape is its own before it is the
        // cancel button's under it, and after a menu's or a dialog's over it.
        content = content.on_escape(move |_h: &mut crate::Host, tx: &mut Tx| {
            emit(Event::Dismiss { id });
            tx.live_only();
        });
    }
    if let Some(key) = field.or_else(|| o.opener.clone()).or_else(|| o.anchor.clone()).filter(|_| o.restore) {
        content = content.focus_return(key)
    }
    match anchor {
        Some(key) => {
            let (s, a) = (side(o.side), align(o.align));
            content = if o.fit { content.anchored_fit(key.clone(), s, a, o.gap) } else { content.anchored(key.clone(), s, a, o.gap) };
            content = content.anchored_margin(o.margin);
            if let Some(room) = &o.within {
                content = content.anchored_in(room.clone());
            }
            if let Some((_, [fixed, step])) = list.filter(|_| fits_rows) {
                // Below the last row: the strip, a row high, the padding and the border.
                content = content.anchored_fit_to_snap_areas(step + fixed / 2.0);
            }
            owner.portal(LAYER, content)
        }
        // Laid out in the layer as its style says (a dialog: a full-window scrim around it).
        None => owner.portal(LAYER, content),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn overlay(role: Role) -> Props {
        let mut p = Props { role: Some(role), ..Props::default() };
        p.rare_mut().overlay = Some(Overlay::default());
        p
    }

    /// Whether what closed goes at once in window 100, whose view runs.
    fn drawn(o: &mut Opened) -> bool {
        o.drawn(|root| root == 100)
    }

    #[test]
    fn overlays_are_drawn_in_the_order_they_opened() {
        let mut o = Opened::default();
        o.created(7, 100, &overlay(Role::Menu));
        o.created(3, 100, &overlay(Role::Dialog));
        assert!(o.place(3) > o.place(7) && o.place(7) > 0);
        assert_eq!(o.place(4), 0, "not an overlay");
        // The menu goes, and what opens next is over what is still open.
        o.deleted(&[7]);
        o.created(9, 100, &overlay(Role::ListBox));
        assert!(o.place(9) > o.place(3));
    }

    #[test]
    fn a_menu_that_opens_is_known_until_the_batch_after_the_view() {
        let mut o = Opened::default();
        o.batch();
        o.created(1, 100, &overlay(Role::Menu));
        // A second batch before the view has run: the first one's menu is not forgotten.
        o.batch();
        assert!(drawn(&mut o));
        // The view runs again with no batch between: the same answer.
        assert!(drawn(&mut o));
        o.batch();
        assert!(!drawn(&mut o));
        // A dialog that opens leaves the menu it closes its fade.
        o.created(2, 100, &overlay(Role::Dialog));
        assert!(!drawn(&mut o));
    }

    #[test]
    fn a_menu_that_opens_in_one_surface_leaves_the_others_their_fade() {
        let mut o = Opened::default();
        o.created(1, 200, &overlay(Role::Menu));
        assert!(!drawn(&mut o));
        // Its own surface has not been drawn yet when the next batch comes.
        o.batch();
        assert!(o.drawn(|root| root == 200));
    }

    #[test]
    fn an_overlay_that_goes_with_its_page_goes_at_once() {
        let mut o = Opened::default();
        // A dialog (1) with another in it (2), and a third (3) in a page (9).
        for id in 1..=3 {
            o.created(id, 100, &overlay(Role::Dialog));
        }
        o.deleted(&[1, 5, 2]);
        assert!(!drawn(&mut o), "removed itself, and what was in it leaves with it");
        o.deleted(&[8, 7]);
        assert!(!drawn(&mut o), "a page with no overlay in it");
        o.deleted(&[9, 3]);
        assert!(drawn(&mut o));
        // A surface that goes with its menu leaves nothing behind.
        o.created(4, 200, &overlay(Role::Menu));
        o.deleted(&[200, 4]);
        assert!(!o.drawn(|root| root == 200));
    }
}
