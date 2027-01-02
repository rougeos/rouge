//! A popup that has done its work and is still drawn: `finish` of `rouge_popup_exit_v1`, version 2
//! (protocols/rouge-popup-exit-v1.xml; T1592). A menu shows the row chosen for a moment more, and
//! nothing typed or pressed meanwhile may be lost in it.
//!
//! The named popup's whole chain is finished: the menus its grab holds, and what opened from them.
//! - **The grab ends** and the keyboard goes back, with no `popup_done`. The chain stays in the
//!   popup tree, so it is drawn, and in the grab's list, which Smithay (at the pin) has no way to
//!   leave without dismissing.
//! - **No input.** Each of its surfaces has an empty input region, set here after each commit, so
//!   every hit test passes through it, whatever its client asked for.
//! - **No new place in its parent and no new size.** A reposition is answered with the place it
//!   has, and a commit that changes the rectangle its surfaces cover, its place in its parent or its
//!   window geometry dismisses it. It moves with a parent that moves and is not finished.
//!   A surface that becomes one of its subsurfaces takes no input either.
//! - **Nothing opens from it**, nor from a popup that was told to go: such a popup is dismissed as
//!   it is made, and a popup that is in no tree is given no grab (state.rs, `grab`).
//! - **One second at most** (`KEPT`), and no longer than to the next popup grab that is given, to
//!   anyone: that one is refused while a popup is in the seat's list (`NotTheTopmostPopup`, a
//!   protocol error).
//! - **A press made on it** that is still down ends there: its release goes to nobody.
//! - Whatever else dismisses popups (the lock, a screen's change) takes it at once, on whatever
//!   screen it is.

use std::time::Duration;

use smithay::{
    desktop::{PopupGrab, PopupKeyboardGrab, PopupKind, PopupManager, PopupPointerGrab, PopupUngrabStrategy, utils::bbox_from_surface_tree},
    reexports::{
        calloop::{RegistrationToken, timer::{TimeoutAction, Timer}},
        wayland_server::{backend::ClientId, protocol::wl_surface::WlSurface},
    },
    utils::{Logical, Point, Rectangle},
    wayland::{
        compositor::{RegionAttributes, SurfaceAttributes, TraversalAction, get_parent, with_surface_tree_upward},
        shell::xdg::PopupSurface,
    },
};

use crate::menus::{ClientGrab, popup_parent};
use crate::state::Comp;

/// How long a finished popup stays at most.
const KEPT: Duration = Duration::from_secs(1);

pub struct Finished {
    grab: PopupGrab<Comp>,
    /// The chain, each with where it was when it was finished (`place_of`).
    popups: Vec<(PopupSurface, Place)>,
    timer: RegistrationToken,
}

/// No surface of the tree of `surface` takes input.
fn mute(surface: &WlSurface) {
    with_surface_tree_upward(
        surface,
        (),
        |_, _, _| TraversalAction::DoChildren(()),
        |_, states, _| {
            states.cached_state.get::<SurfaceAttributes>().current().input_region = Some(RegionAttributes { rects: Vec::new() });
        },
        |_, _, _| true,
    );
}

/// What a finished popup may not change.
#[derive(PartialEq)]
struct Place {
    covers: Rectangle<i32, Logical>,
    at: Point<i32, Logical>,
    geometry: Rectangle<i32, Logical>,
}

fn place_of(popup: &PopupSurface) -> Place {
    Place {
        covers: bbox_from_surface_tree(popup.wl_surface(), (0, 0)),
        at: popup.with_committed_state(|state| state.map(|state| state.geometry.loc).unwrap_or_default()),
        geometry: PopupKind::Xdg(popup.clone()).geometry(),
    }
}

impl Comp {
    /// `client` says the popup of `surface` is finished. Counts only for a popup of the grab this
    /// client holds, or one that opened from it; else nothing happens.
    pub fn finish_popup(&mut self, client: &ClientId, surface: &WlSurface) {
        let Some(g) = self.client_grab.as_ref().filter(|g| g.client == *client) else { return };
        let (serial, Some(grab), Some(root)) = (g.serial, g.popup.clone(), g.popup_root.clone()) else { return };
        if grab.has_ended() {
            return;
        }
        // The two grabs before any walk.
        let keyboard = self.seat.get_keyboard().unwrap();
        let pointer = self.seat.get_pointer().unwrap();
        let holds_keyboard = keyboard.with_grab(|s, g| s == serial && g.is::<PopupKeyboardGrab<Comp>>()).unwrap_or(false);
        let holds_pointer = pointer.with_grab(|s, g| s == serial && g.is::<PopupPointerGrab<Comp>>()).unwrap_or(false);
        if !holds_keyboard && !holds_pointer {
            return;
        }
        // The lowest popup the grab was given to: what is under it goes on as it is.
        let Some(first) = g.given.iter().find(|p| p.alive()).map(|p| p.wl_surface().clone()) else { return };
        // The parents are read off each surface: the tree is copied at each look into it.
        let of_first = |from: &WlSurface| std::iter::successors(Some(from.clone()), popup_parent).take_while(|s| *s != root).any(|s| s == first);
        let popups: Vec<(PopupSurface, Place)> = PopupManager::popups_for_surface(&root)
            .filter_map(|(k, _)| if let PopupKind::Xdg(p) = k { Some(p) } else { None })
            .filter(|p| of_first(p.wl_surface()))
            .map(|p| {
                let place = place_of(&p);
                (p, place)
            })
            .collect();
        // The one named is one of them: in the tree still, and under that lowest one.
        if !popups.iter().any(|(p, _)| p.wl_surface() == surface) {
            return;
        }

        let Ok(timer) = self.handle.insert_source(Timer::from_duration(KEPT), |_, _, state: &mut Comp| {
            state.finished_goes();
            TimeoutAction::Drop
        }) else {
            // Nothing would ever take it: the menus end as at the lock.
            tracing::warn!("a finished popup is dismissed at once: no timer");
            self.end_menus(serial, grab);
            return;
        };
        popups.iter().for_each(|(p, _)| mute(p.wl_surface()));
        let Some(g) = self.client_grab.take() else { return };
        let ends = |state: &mut Comp| state.menu_grabs_end(serial, g.popup_root, g.had, None);
        // As in `popup_gone`: a menu that the keyboard was taken from leaves nothing.
        if holds_keyboard {
            self.menu_closes(Some(&root), serial, ends);
        } else {
            ends(self);
        }
        let pointer = self.seat.get_pointer().unwrap();
        // A drag from inside the menu goes on: it is the client's grab now (`popup_gone`).
        self.client_grab = g.drag.filter(|s| pointer.has_grab(*s)).map(|serial| ClientGrab { client: g.client, serial, popup_root: None, popup: None, had: None, drag: None, given: Vec::new() });
        self.finished = Some(Finished { grab, popups, timer });
        // The window under it did not have a press made on it: the release goes to nobody.
        for button in self.buttons_down.clone() {
            if self.menu_presses.contains(&button) {
                self.press_kept(button);
            }
        }
        // At once, not at the loop's pass: a release or a scroll may be read before that. This is
        // a client's request, never inside a grab.
        self.pointer_follow();
    }

    /// Whether `surface` is a finished popup's own.
    pub fn is_finished(&self, surface: &WlSurface) -> bool {
        self.finished.as_ref().is_some_and(|f| f.popups.iter().any(|(p, _)| p.wl_surface() == surface))
    }

    /// The finished popups dismissed (`popup_done`, then they leave as any dismissed popup) and
    /// taken off the seat's grab. It ends nobody else's grab: none began since.
    pub fn finished_goes(&mut self) {
        let Some(mut f) = self.finished.take() else { return };
        self.handle.remove(f.timer);
        let _ = f.grab.ungrab(PopupUngrabStrategy::All);
        self.pointer_recheck = true;
        self.schedule_redraw();
    }

    /// After a commit of `surface`, or a subsurface made of one of its children: one of a finished
    /// popup's tree takes no input still, and stays where and as large as it was.
    pub fn finished_commit(&mut self, surface: &WlSurface) {
        if self.finished.is_none() {
            return;
        }
        let mut of = surface.clone();
        while let Some(parent) = get_parent(&of) {
            of = parent;
        }
        let Some((popup, place)) = self.finished.as_ref().and_then(|f| f.popups.iter().find(|(p, _)| *p.wl_surface() == of)) else { return };
        mute(&of);
        if place_of(popup) != *place {
            self.finished_goes();
        }
    }

    /// A popup was destroyed: with the last of a finished chain, there is nothing to keep.
    pub fn finished_destroyed(&mut self) {
        if self.finished.as_ref().is_some_and(|f| f.popups.iter().all(|(p, _)| !p.alive())) {
            self.finished_goes();
        }
    }
}
