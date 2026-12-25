//! An app that covers the screen, shown from its own picture (T1567, step 2). The card can show
//! such a picture without our composing anything, if the app made it in a format and a layout the
//! screen takes: it is told which, by a feedback of linux-dmabuf of its window's own. The library
//! asks the card about each picture before it shows it, and composes the frame if the card says
//! no. Off unless `SWITCH` is set, until the code has had its outside readings.
//!
//! The advice follows the window's state alone (in front and fullscreen), never whether a frame
//! was shown so: what lies over the window for a while (a notice, a popup that leaves) is
//! composed, and the app is told nothing new.

use smithay::{
    backend::{allocator::format::FormatSet, drm::compositor::FrameFlags},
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

use crate::state::Comp;

/// The environment's switch; anything but empty or "0" is on.
pub const SWITCH: &str = "ROUGE_COMPOSITOR_SCANOUT";

/// What is done after the card took a picture at its test and then refused it at the commit:
/// no app's picture is tried again until the advice changes.
#[derive(Debug, Default)]
pub struct Refusal {
    refused: bool,
    /// How often, since the start.
    pub count: u64,
}

impl Refusal {
    /// A frame was refused at its commit; `direct` when it was an app's own picture. Whether to
    /// compose one at once.
    pub fn commit_failed(&mut self, direct: bool) -> bool {
        let ours = direct && !self.refused;
        if ours {
            self.refused = true;
            self.count += 1;
        }
        ours
    }

    pub fn advice_changed(&mut self) {
        self.refused = false;
    }

    /// What the library may put on planes. Off, what it always might. On, a picture on the
    /// screen's own plane may differ from our buffers in format and layout: an app cannot be
    /// expected to hit ours, and the card is asked about each.
    pub fn flags(&self, is_on: bool) -> FrameFlags {
        match (is_on, self.refused) {
            (false, _) => FrameFlags::DEFAULT,
            (true, false) => FrameFlags::DEFAULT | FrameFlags::ALLOW_PRIMARY_PLANE_SCANOUT_ANY,
            (true, true) => FrameFlags::DEFAULT - FrameFlags::ALLOW_PRIMARY_PLANE_SCANOUT,
        }
    }
}

/// Smithay compares a feedback before it sends it: a surface is told only what differs.
#[derive(Default)]
pub struct Scanout {
    pub is_on: bool,
    /// The screen's advice and the ordinary one, made when first wanted.
    feedbacks: Option<(DmabufFeedback, DmabufFeedback)>,
    /// Whose surfaces have the screen's advice.
    told: Option<Window>,
    pub refusal: Refusal,
}

impl Scanout {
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
    /// Looked at after each pass: the window in front, if fullscreen, has the screen's advice.
    pub fn scanout_advise(&mut self) {
        if !self.scanout.is_on {
            return;
        }
        let now = self.front_fullscreen();
        if now == self.scanout.told {
            return;
        }
        // None yet (no screen set up): looked at again after the next pass.
        let Some((screen, ordinary)) = self.scanout_feedbacks() else { return };
        if let Some(old) = self.scanout.told.take() {
            tell(&old, &ordinary);
        }
        if let Some(w) = &now {
            tell(w, &screen);
        }
        self.scanout.told = now;
        self.scanout.refusal.advice_changed();
    }

    fn scanout_feedbacks(&mut self) -> Option<(DmabufFeedback, DmabufFeedback)> {
        if self.scanout.feedbacks.is_none() {
            let (node, formats) = self.backend.dmabuf_offer()?;
            let device = node.dev_id();
            let screen: FormatSet = self.backend.scanout_formats(&formats)?;
            let builder = || DmabufFeedbackBuilder::new(device, formats.clone());
            let advice = builder().add_preference_tranche(device, TrancheFlags::Scanout, screen, 4..=6).build();
            match (advice, builder().build()) {
                (Ok(a), Ok(o)) => self.scanout.feedbacks = Some((a, o)),
                (Err(e), _) | (_, Err(e)) => tracing::warn!("scanout advice: {e}"),
            }
        }
        self.scanout.feedbacks.clone()
    }

    /// The advice a surface that asks only now is to have, when it is not the ordinary one.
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
    fn a_refused_picture_is_not_tried_again_until_the_advice_changes() {
        let mut r = Refusal::default();
        assert_eq!(r.flags(false), FrameFlags::DEFAULT);
        assert!(r.flags(true).contains(FrameFlags::ALLOW_PRIMARY_PLANE_SCANOUT_ANY));
        assert!(!r.commit_failed(false), "a composed frame's failure is not of this kind");
        assert!(r.commit_failed(true));
        assert!(!r.flags(true).intersects(FrameFlags::ALLOW_PRIMARY_PLANE_SCANOUT | FrameFlags::ALLOW_PRIMARY_PLANE_SCANOUT_ANY));
        assert!(r.flags(true).contains(FrameFlags::ALLOW_CURSOR_PLANE_SCANOUT));
        assert!(!r.commit_failed(true), "once");
        assert_eq!(r.count, 1);
        r.advice_changed();
        assert!(r.flags(true).contains(FrameFlags::ALLOW_PRIMARY_PLANE_SCANOUT));
        assert!(r.commit_failed(true));
        assert_eq!(r.count, 2);
    }
}
