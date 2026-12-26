//! A new screen is lit by a thread, with a black picture and the mode change it needs, so that
//! the thread that draws is not held by it (T985). Only the screen's own connector, CRTC and
//! planes are named: the kernel locks no other CRTC, so their page flips go on.

use std::ffi::CStr;

use smithay::{
    backend::{drm::DrmDeviceFd, renderer::sync::SyncPoint},
    reexports::drm::control::{
        AtomicCommitFlags, Device as _, Mode, ResourceHandle, atomic::AtomicModeReq, connector, crtc, framebuffer, plane, property,
    },
};

pub struct Light {
    pub connector: connector::Handle,
    pub crtc: crtc::Handle,
    pub plane: plane::Handle,
    pub mode: Mode,
    /// A black picture of the mode's size.
    pub picture: framebuffer::Handle,
    /// When the renderer has made it black.
    pub drawn: Option<SyncPoint>,
}

fn named<T: ResourceHandle>(card: &DrmDeviceFd, object: T, name: &CStr) -> Result<property::Handle, String> {
    let set = card.get_properties(object).map_err(|e| format!("properties: {e}"))?;
    let (handles, _) = set.as_props_and_values();
    let found = handles.iter().copied().find(|&h| card.get_property(h).is_ok_and(|p| p.name() == name));
    found.ok_or_else(|| format!("no property {name:?}"))
}

/// Set the mode with the picture; returns once it is on the screen.
pub fn light(card: &DrmDeviceFd, screen: &Light) -> Result<(), String> {
    use property::Value;
    let Light { connector, crtc, plane, mode, picture, ref drawn } = *screen;
    if let Some(drawn) = drawn
        && drawn.wait().is_err()
    {
        return Err("waiting for the first picture was interrupted".into());
    }
    let (w, h) = mode.size();
    let (w, h) = (u64::from(w), u64::from(h));
    let blob = card.create_property_blob(&mode).map_err(|e| format!("the mode: {e}"))?;
    let mut req = AtomicModeReq::new();
    req.add_property(connector, named(card, connector, c"CRTC_ID")?, Value::CRTC(Some(crtc)));
    req.add_property(crtc, named(card, crtc, c"MODE_ID")?, blob);
    req.add_property(crtc, named(card, crtc, c"ACTIVE")?, Value::Boolean(true));
    req.add_property(plane, named(card, plane, c"FB_ID")?, Value::Framebuffer(Some(picture)));
    req.add_property(plane, named(card, plane, c"CRTC_ID")?, Value::CRTC(Some(crtc)));
    // The source in 16.16 fixed point.
    for (name, value) in [(c"SRC_X", 0), (c"SRC_Y", 0), (c"SRC_W", w << 16), (c"SRC_H", h << 16), (c"CRTC_W", w), (c"CRTC_H", h)] {
        req.add_property(plane, named(card, plane, name)?, Value::UnsignedRange(value));
    }
    for name in [c"CRTC_X", c"CRTC_Y"] {
        req.add_property(plane, named(card, plane, name)?, Value::SignedRange(0));
    }
    // A cursor or an overlay that whoever had the card last left on this CRTC goes off.
    for other in card.plane_handles().map_err(|e| format!("planes: {e}"))? {
        if other != plane && card.get_plane(other).is_ok_and(|p| p.crtc() == Some(crtc)) {
            req.add_property(other, named(card, other, c"FB_ID")?, Value::Framebuffer(None));
            req.add_property(other, named(card, other, c"CRTC_ID")?, Value::CRTC(None));
        }
    }
    let done = card.atomic_commit(AtomicCommitFlags::ALLOW_MODESET, req).map_err(|e| format!("the mode cannot be set: {e}"));
    // (The kernel keeps what it uses of it.)
    if let Value::Blob(id) = blob {
        let _ = card.destroy_property_blob(id);
    }
    done
}
