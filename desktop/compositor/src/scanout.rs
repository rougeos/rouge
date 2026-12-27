//! An app that covers the screen, shown from its own picture (T1567, step 2). The card can show
//! such a picture without our composing anything, if the app made it in a format and a layout the
//! screen takes: it is told which, by a feedback of linux-dmabuf of its window's own. The library
//! asks the card about each picture before it shows it, and composes the frame if the card says
//! no. Off unless `SWITCH` is set, until the code has had its outside readings.
//!
//! The advice follows the window's state alone (in front and fullscreen), never whether a frame
//! was shown so: what lies over the window for a while (a notice, a popup that leaves) is
//! composed, and the app is told nothing new.

use std::cell::Cell;

use smithay::{
    backend::{
        allocator::{Fourcc, format::FormatSet},
        drm::compositor::FrameFlags,
    },
    desktop::Window,
    reexports::{
        wayland_protocols::wp::linux_dmabuf::zv1::server::zwp_linux_dmabuf_feedback_v1::TrancheFlags,
        wayland_server::protocol::wl_surface::WlSurface,
    },
    wayland::{
        compositor::{TraversalAction, get_parent, with_surface_tree_downward},
        dmabuf::{DmabufFeedback, DmabufFeedbackBuilder, SurfaceDmabufFeedbackState},
    },
};

use crate::{screens::ScreenId, state::Comp};

/// The environment's switch; anything but empty or "0" is on.
pub const SWITCH: &str = "ROUGE_COMPOSITOR_SCANOUT";

/// Whether a picture of this format, shown as it is, looks as our own drawing of it would: 8 bits
/// a color, as our buffers have. A float, a wide-color or a 10-bit picture is always composed
/// (colors are not handled yet, T531).
pub fn shown_alike(code: Fourcc) -> bool {
    matches!(code, Fourcc::Argb8888 | Fourcc::Xrgb8888 | Fourcc::Abgr8888 | Fourcc::Xbgr8888)
}

/// What the library may put on planes. Off, what it always might. On, the screen's own plane
/// takes an app's picture only while the way is `open` (`Comp::scanout_flags`), and no other plane
/// takes one at all: with its device told, a window's could go to one, which is not this step.
///
/// Open, the picture may differ from our buffers in format and layout, as an app cannot be
/// expected to hit ours. The library does not ask the card again about a picture that equals the
/// last in what it compares; the kernel checks every commit in full, and a refused one is met
/// there (`refuse`).
pub fn flags(is_on: bool, open: bool) -> FrameFlags {
    let ours = FrameFlags::DEFAULT - FrameFlags::ALLOW_OVERLAY_PLANE_SCANOUT;
    match (is_on, open) {
        (false, _) => FrameFlags::DEFAULT,
        (true, true) => ours | FrameFlags::ALLOW_PRIMARY_PLANE_SCANOUT_ANY,
        (true, false) => ours - FrameFlags::ALLOW_PRIMARY_PLANE_SCANOUT,
    }
}

/// On a window: the screen's generation in which the card refused its picture at a commit. It is
/// composed from then on, until the screen is set up anew.
#[derive(Default)]
struct RefusedIn(Cell<Option<u64>>);

/// Smithay compares a feedback before it sends it: a surface is told only what differs.
///
/// All of it but the switch and the count is one screen's (T985): with two, the advice, whose
/// window has it and the screen's generation would be each screen's own, so no app's picture is
/// shown as it is then.
#[derive(Default)]
pub struct Scanout {
    pub is_on: bool,
    /// The screen's advice and the ordinary one, made when first wanted.
    feedbacks: Option<(DmabufFeedback, DmabufFeedback)>,
    /// Whose surfaces have the screen's advice.
    told: Option<Window>,
    /// The advice is to be made and told again.
    remade: bool,
    /// How often the screen was set up or taken back.
    generation: u64,
    /// Pictures the card took at their test and refused at the commit, since the start.
    pub refused_pictures: u64,
    #[cfg(feature = "scanout-check")]
    pub check: crate::scanout_check::Check,
}

impl Scanout {
    /// The screen was set up or taken back: its planes may take other formats, so the advice is
    /// made anew, and a window refused before may be tried again.
    pub fn screen_changed(&mut self) {
        self.feedbacks = None;
        self.remade = true;
        self.generation += 1;
    }

    fn is_refused(&self, w: &Window) -> bool {
        w.user_data().get::<RefusedIn>().is_some_and(|r| r.0.get() == Some(self.generation))
    }

    pub fn from_environment() -> Scanout {
        Scanout { is_on: std::env::var(SWITCH).is_ok_and(|v| !v.is_empty() && v != "0"), ..Default::default() }
    }
}

fn tell(w: &Window, feedback: &DmabufFeedback) {
    let Some(tl) = w.toplevel() else { return };
    with_surface_tree_downward(
        tl.wl_surface(),
        (),
        |_, _, _| TraversalAction::DoChildren(()),
        |_, states, _| {
            if let Some(s) = SurfaceDmabufFeedbackState::from_states(states) {
                s.set_feedback(feedback);
            }
        },
        |_, _, _| true,
    );
}

impl Comp {
    /// The window that has the screen's advice.
    #[cfg(feature = "scanout-check")]
    pub fn scanout_told(&self) -> Option<Window> {
        self.scanout.told.clone()
    }

    /// What this pass may put on planes. The app's way is open for one window alone: the one that
    /// has the screen's advice, while it is the front fullscreen one and was not refused. In every
    /// other case the screen's plane is ours.
    pub fn scanout_flags(&mut self, screen: ScreenId) -> FrameFlags {
        let open = self.scanout.is_on
            // One screen alone: the advice, whose window has it and the screen's
            // generation are one screen's (`Scanout`).
            && self.screens.is_one()
            && self.scanout.told.as_ref().is_some_and(|w| !self.scanout.is_refused(w) && self.front_fullscreen(screen).as_ref() == Some(w));
        #[cfg(feature = "scanout-check")]
        let open = open || (self.scanout.is_on && crate::scanout_check::is_set(crate::test_hooks::Hook::ScanoutNoAsk));
        flags(self.scanout.is_on, open)
    }

    /// An app's own picture was refused at its commit. Whether that window was not yet marked, so
    /// that a frame is composed at once; else the failure is like any other.
    pub fn scanout_refused(&mut self) -> bool {
        let Some(w) = self.scanout.told.clone().filter(|w| !self.scanout.is_refused(w)) else { return false };
        w.user_data().insert_if_missing(RefusedIn::default);
        if let Some(r) = w.user_data().get::<RefusedIn>() {
            r.0.set(Some(self.scanout.generation));
        }
        self.scanout.refused_pictures += 1;
        true
    }

    /// A window that ends is forgotten.
    pub fn scanout_window_gone(&mut self, surface: &WlSurface) {
        if self.scanout.told.as_ref().and_then(Window::toplevel).is_some_and(|tl| tl.wl_surface() == surface) {
            self.scanout.told = None;
        }
    }

    /// Looked at after each pass: the window in front, if fullscreen, has the screen's advice. It
    /// keeps it while another app's window is in front of it: what comes over a window without the
    /// person asking tells its app nothing.
    pub fn scanout_advise(&mut self, screen: ScreenId) {
        if !self.scanout.is_on || !self.screens.is_one() {
            return;
        }
        let now = self.front_fullscreen(screen).or_else(|| self.scanout.told.clone().filter(|w| self.still_fullscreen(w)));
        if now == self.scanout.told && (!self.scanout.remade || now.is_none()) {
            return;
        }
        // None yet (no screen set up): looked at again after the next pass.
        let Some((screens, ordinary)) = self.scanout_feedbacks() else { return };
        // One feedback a window: the one that keeps the advice is not told the ordinary one first.
        if let Some(old) = self.scanout.told.take().filter(|old| now.as_ref() != Some(old)) {
            tell(&old, &ordinary);
        }
        if let Some(w) = &now {
            tell(w, &screens);
        }
        self.scanout.told = now;
        self.scanout.remade = false;
    }

    fn scanout_feedbacks(&mut self) -> Option<(DmabufFeedback, DmabufFeedback)> {
        if self.scanout.feedbacks.is_none() {
            let (node, formats) = self.backend.dmabuf_offer()?;
            let device = node.dev_id();
            let screen: FormatSet = self.backend.scanout_formats(&formats)?.iter().filter(|f| shown_alike(f.code)).copied().collect();
            let builder = || DmabufFeedbackBuilder::new(device, formats.clone());
            let advice = builder().add_preference_tranche(device, TrancheFlags::Scanout, screen, 4..=6).build();
            match (advice, builder().build()) {
                (Ok(a), Ok(o)) => self.scanout.feedbacks = Some((a, o)),
                (Err(e), _) | (_, Err(e)) => tracing::warn!("scanout advice: {e}"),
            }
        }
        self.scanout.feedbacks.clone()
    }

    /// The advice a surface that asks only now is to have, when it is not the ordinary one. (One
    /// that asks before it is made a subsurface has the ordinary one, and is composed.)
    pub fn scanout_feedback_for(&mut self, surface: &WlSurface) -> Option<DmabufFeedback> {
        let told = self.scanout.told.as_ref()?.toplevel()?.wl_surface().clone();
        let mut root = surface.clone();
        while let Some(parent) = get_parent(&root) {
            root = parent;
        }
        if root != told {
            return None;
        }
        self.scanout_feedbacks().map(|(screen, _)| screen)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_apps_picture_is_the_screens_only_while_the_way_is_open() {
        assert_eq!(flags(false, false), FrameFlags::DEFAULT);
        assert_eq!(flags(false, true), FrameFlags::DEFAULT);
        assert!(flags(true, true).contains(FrameFlags::ALLOW_PRIMARY_PLANE_SCANOUT_ANY));
        assert!(!flags(true, true).contains(FrameFlags::ALLOW_OVERLAY_PLANE_SCANOUT));
        assert!(!flags(true, false).intersects(FrameFlags::ALLOW_PRIMARY_PLANE_SCANOUT | FrameFlags::ALLOW_PRIMARY_PLANE_SCANOUT_ANY));
        assert!(flags(true, false).contains(FrameFlags::ALLOW_CURSOR_PLANE_SCANOUT));
        assert!(shown_alike(Fourcc::Xrgb8888) && !shown_alike(Fourcc::Xrgb2101010) && !shown_alike(Fourcc::Abgr16161616f));
    }
}
