//! PROTOTYPE (T973): the tap of the trackpad at the moment a swipe's pill shows that lifting will
//! count (protocol operation `hp`). The renderer plays it right after the frame is on screen, on
//! macOS through `NSHapticFeedbackManager`'s default performer, which does nothing where there is
//! nothing to tap with or the person has switched it off.

use rune::{Haptic, ImpactStrength, Tx};

/// One tap, with the system's pattern for alignment (the renderer's name: a light impact).
pub(crate) fn tap(tx: &mut Tx) {
    // On Linux the renderer does nothing: the desktop's part comes with its touchpad work.
    tx.haptic(Haptic::Impact(ImpactStrength::Light));
}
