//! The scale of the display the app's window is on, told to the app when it changes
//! (`displayscale`, docs/protocol.md; the React client's `useDisplayScale`).
//!
//! It is read at each run of the window's view, which runs again when the scale changes, whether
//! or not the window's size in points does: a window moved to another display, or its display's
//! scale changed. The same view draws a shell surface, whose own scale it then is. An off-screen
//! picture has a view of its own and tells nothing: its scale is its spec's.

use std::sync::Mutex;

use kit_core::protocol::Event;

/// The scale last seen. An app takes it to be 1 until told, so 1 at the start is not sent.
static LAST: Mutex<f64> = Mutex::new(1.0);

/// The view runs at `scale` pixels a point.
pub(crate) fn seen(scale: f32) {
    let scale = exact(scale);
    // Held while it is sent, so that an older one cannot pass it (`connected`).
    let mut last = LAST.lock().unwrap();
    if *last != scale {
        *last = scale;
        crate::emit(Event::DisplayScale { scale });
    }
}

/// The app's thread has connected: it is told the scale seen before, if any.
pub(crate) fn connected() {
    let last = LAST.lock().unwrap();
    if *last != 1.0 {
        crate::emit(Event::DisplayScale { scale: *last });
    }
}

/// The scale as the display gives it. Displays give theirs in 120ths where it is not a whole
/// number, and the renderer keeps it in single precision: 4/3 comes as 1.3333334, and 864 points
/// at that are a little over 1152 pixels, one more once rounded up.
fn exact(scale: f32) -> f64 {
    let scale = f64::from(scale);
    let near = (scale * 120.0).round() / 120.0;
    if (near - scale).abs() < 1e-6 { near } else { scale }
}

#[cfg(test)]
mod tests {
    use super::exact;

    #[test]
    fn a_scale_in_120ths_is_exact_and_any_other_is_kept() {
        for n in 30..=960 {
            let scale = f64::from(n) / 120.0;
            assert_eq!(exact(scale as f32), scale, "{n}/120");
        }
        assert_eq!((864.0 * exact(4.0_f32 / 3.0)).ceil(), 1152.0);
        assert_eq!(exact(1.0833), f64::from(1.0833_f32));
    }
}
