//! PROTOTYPE (T973): one tap of the trackpad under the fingers, asked by the app's batch at the
//! moment a swipe's pill shows that lifting will count (protocol operation `hp`).

/// Taps once, in step with the next drawing of the screen. Where the Mac has nothing to tap with,
/// or the person has switched it off, the system does nothing.
#[cfg(target_os = "macos")]
pub(crate) fn tap() {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    // NSHapticFeedbackPatternAlignment: something reached the place it was dragged to.
    const ALIGNMENT: isize = 1;
    const DRAW_COMPLETED: usize = 2;
    // SAFETY: on the main thread, where batches are applied; the selectors and the argument types
    // are those of AppKit's NSHapticFeedback.h.
    unsafe {
        let performer: *mut AnyObject = msg_send![class!(NSHapticFeedbackManager), defaultPerformer];
        if !performer.is_null() {
            let _: () = msg_send![performer, performFeedbackPattern: ALIGNMENT, performanceTime: DRAW_COMPLETED];
        }
    }
}

/// No tap here yet: the desktop's part comes with its touchpad work.
#[cfg(not(target_os = "macos"))]
pub(crate) fn tap() {}
