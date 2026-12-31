//! A new screen is lit by a thread, with a black picture and the mode change it needs, and one
//! that went is switched off by it, so that the thread that draws is not held (T985). Only the
//! screen's own connector, CRTC and planes are named: the kernel locks no other CRTC, so their
//! page flips go on.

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

/// Whether the card would show `mode` on this screen without setting a mode, asked of the kernel:
/// a test, which changes nothing. An error is its "no", or that it cannot be asked.
pub fn is_lit(card: &DrmDeviceFd, connector: connector::Handle, crtc: crtc::Handle, mode: &Mode) -> Result<(), String> {
    use property::Value;
    let blob = card.create_property_blob(mode).map_err(|e| format!("the mode: {e}"))?;
    let asked = || -> Result<(), String> {
        let mut req = AtomicModeReq::new();
        req.add_property(connector, named(card, connector, c"CRTC_ID")?, Value::CRTC(Some(crtc)));
        req.add_property(crtc, named(card, crtc, c"MODE_ID")?, blob);
        req.add_property(crtc, named(card, crtc, c"ACTIVE")?, Value::Boolean(true));
        // Without the leave to set a mode, one that is needed is refused.
        card.atomic_commit(AtomicCommitFlags::TEST_ONLY, req).map_err(|e| e.to_string())
    };
    let answer = asked();
    if let Value::Blob(id) = blob {
        let _ = card.destroy_property_blob(id);
    }
    answer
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
    planes_off(card, &mut req, crtc, Some(plane))?;
    let done = card.atomic_commit(AtomicCommitFlags::ALLOW_MODESET, req).map_err(|e| format!("the mode cannot be set: {e}"));
    // (The kernel keeps what it uses of it.)
    if let Value::Blob(id) = blob {
        let _ = card.destroy_property_blob(id);
    }
    done
}

/// Switch off the screen that went; returns once it is.
pub fn dark(card: &DrmDeviceFd, connector: connector::Handle, crtc: crtc::Handle) -> Result<(), String> {
    use property::Value;
    let mut req = AtomicModeReq::new();
    req.add_property(connector, named(card, connector, c"CRTC_ID")?, Value::CRTC(None));
    req.add_property(crtc, named(card, crtc, c"ACTIVE")?, Value::Boolean(false));
    req.add_property(crtc, named(card, crtc, c"MODE_ID")?, Value::Unknown(0));
    planes_off(card, &mut req, crtc, None)?;
    card.atomic_commit(AtomicCommitFlags::ALLOW_MODESET, req).map_err(|e| format!("a screen that went cannot be switched off: {e}"))
}

/// The CRTCs stop scanning out, all in one commit, and keep their mode, connector and planes.
/// Not waited for where the card takes that (it does not with a flip in flight); a commit that
/// comes while it is at work waits for it, if it is one that may wait. Each is made active again
/// by the commit of its next picture (udev.rs, `set_screens_on`).
pub fn inactive(card: &DrmDeviceFd, crtcs: &[crtc::Handle]) -> Result<(), String> {
    let asked = || -> Result<AtomicModeReq, String> {
        let mut req = AtomicModeReq::new();
        for &crtc in crtcs {
            req.add_property(crtc, named(card, crtc, c"ACTIVE")?, property::Value::Boolean(false));
        }
        Ok(req)
    };
    if card.atomic_commit(AtomicCommitFlags::ALLOW_MODESET | AtomicCommitFlags::NONBLOCK, asked()?).is_ok() {
        return Ok(());
    }
    card.atomic_commit(AtomicCommitFlags::ALLOW_MODESET, asked()?).map_err(|e| e.to_string())
}

/// Every plane on the CRTC but `kept`.
fn planes_off(card: &DrmDeviceFd, req: &mut AtomicModeReq, crtc: crtc::Handle, kept: Option<plane::Handle>) -> Result<(), String> {
    use property::Value;
    for plane in card.plane_handles().map_err(|e| format!("planes: {e}"))? {
        if Some(plane) != kept && card.get_plane(plane).is_ok_and(|p| p.crtc() == Some(crtc)) {
            req.add_property(plane, named(card, plane, c"FB_ID")?, Value::Framebuffer(None));
            req.add_property(plane, named(card, plane, c"CRTC_ID")?, Value::CRTC(None));
        }
    }
    Ok(())
}
