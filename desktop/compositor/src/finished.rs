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
//! - **No new place and no new size.** A reposition is answered with the place it has, and a commit
//!   that changes what its surfaces cover dismisses it.
//! - **One second at most** (`KEPT`), and no longer than to the next popup grab, by anyone: that one
//!   is refused while a popup is in the seat's list (`NotTheTopmostPopup`, a protocol error).
//! - Whatever else dismisses popups (the lock, a screen's change) takes it at once.

use std::time::Duration;

use smithay::{
    desktop::{PopupGrab, PopupKeyboardGrab, PopupKind, PopupManager, PopupPointerGrab, PopupUngrabStrategy, utils::bbox_from_surface_tree},
    reexports::{
        calloop::{RegistrationToken, timer::{TimeoutAction, Timer}},
        wayland_server::{backend::ClientId, protocol::wl_surface::WlSurface},
    },
    utils::{Logical, Rectangle, SERIAL_COUNTER},
    wayland::{
        compositor::{RegionAttributes, SurfaceAttributes, TraversalAction, get_parent, with_states, with_surface_tree_upward},
        shell::xdg::PopupSurface,
    },
};

use crate::state::{ClientGrab, Comp};

/// How long a finished popup stays at most.
const KEPT: Duration = Duration::from_secs(1);

pub struct Finished {
    grab: PopupGrab<Comp>,
    /// The chain, each with what its surfaces covered when it was finished.
    popups: Vec<(PopupSurface, Rectangle<i32, Logical>)>,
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

/// The mark of a popup asked for from a finished one, dismissed as it was made.
struct Refused;

pub fn refuse(surface: &WlSurface) {
    with_states(surface, |states| states.data_map.insert_if_missing_threadsafe(|| Refused));
}

pub fn is_refused(surface: &WlSurface) -> bool {
    with_states(surface, |states| states.data_map.get::<Refused>().is_some())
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
        let parent = |s: &WlSurface| match self.popups.find_popup(s) {
            Some(PopupKind::Xdg(p)) => p.get_parent_surface(),
            _ => None,
        };
        let up = |from: Option<WlSurface>| std::iter::successors(from, |s| parent(s)).take_while(|s| *s != root);
        // The popups that hold the grab, the topmost first.
        let held: Vec<WlSurface> = up(grab.current_grab()).collect();
        let Some(first) = held.last() else { return };
        if !up(Some(surface.clone())).any(|s| held.contains(&s)) {
            return;
        }
        let popups: Vec<(PopupSurface, Rectangle<i32, Logical>)> = PopupManager::popups_for_surface(&root)
            .filter_map(|(k, _)| if let PopupKind::Xdg(p) = k { Some(p) } else { None })
            .filter(|p| up(Some(p.wl_surface().clone())).any(|s| s == *first))
            .map(|p| {
                let covers = bbox_from_surface_tree(p.wl_surface(), (0, 0));
                (p, covers)
            })
            .collect();

        let keyboard = self.seat.get_keyboard().unwrap();
        let pointer = self.seat.get_pointer().unwrap();
        let holds_keyboard = keyboard.with_grab(|s, g| s == serial && g.is::<PopupKeyboardGrab<Comp>>()).unwrap_or(false);
        let holds_pointer = pointer.with_grab(|s, g| s == serial && g.is::<PopupPointerGrab<Comp>>()).unwrap_or(false);
        if !holds_keyboard && !holds_pointer {
            return;
        }
        let Ok(timer) = self.handle.insert_source(Timer::from_duration(KEPT), |_, _, state: &mut Comp| {
            state.finished_goes();
            TimeoutAction::Drop
        }) else {
            tracing::warn!("a finished popup stays with its grab: no timer");
            return;
        };
        popups.iter().for_each(|(p, _)| mute(p.wl_surface()));
        let Some(g) = self.client_grab.take() else { return };
        self.menu_grabs_end(serial, g.popup_root, g.had, None);
        let pointer = self.seat.get_pointer().unwrap();
        // A drag from inside the menu goes on: it is the client's grab now (`popup_gone`).
        self.client_grab = g.drag.filter(|s| pointer.has_grab(*s)).map(|serial| ClientGrab { client: g.client, serial, popup_root: None, popup: None, had: None, drag: None });
        self.finished = Some(Finished { grab, popups, timer });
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

    /// After a commit of `surface`: one of a finished popup's tree takes no input still, and may
    /// not cover other ground than before.
    pub fn finished_commit(&mut self, surface: &WlSurface) {
        if self.finished.is_none() {
            return;
        }
        let mut of = surface.clone();
        while let Some(parent) = get_parent(&of) {
            of = parent;
        }
        let Some(covers) = self.finished.as_ref().and_then(|f| f.popups.iter().find(|(p, _)| *p.wl_surface() == of).map(|(_, c)| *c)) else { return };
        mute(&of);
        if bbox_from_surface_tree(&of, (0, 0)) != covers {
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
