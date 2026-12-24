//! How long ago the person or a motion was last at the app's windows (T1086; docs/protocol.md,
//! `rest`). The app's JavaScript cannot tell it alone: a scroll, a spinner and a video are drawn
//! without it, and a key or a move that nothing listens to is not sent to it.
//!
//! Nothing is watched meanwhile: the renderer keeps when it last took an input, and a frame that
//! moved something leaves the time.

use std::sync::Mutex;
use std::time::Instant;

use kit_core::protocol::Event;

use crate::HANDLE;
use crate::view::Host;

/// When something last moved. A surface's frames come on their producer's thread.
static MOVED: Mutex<Option<Instant>> = Mutex::new(None);

/// Something moved: a frame of a motion, or a surface's new frame.
pub(crate) fn moved() {
    *MOVED.lock().unwrap() = Some(Instant::now());
}

/// After each drawn frame of a window or a shell surface. A caret that blinks is no motion for the
/// renderer (it draws its steps on a timer), so an app whose field has the focus can be at rest.
pub(crate) fn frame_drawn(rt: &rune::Runtime<Host>) {
    if rt.animating() {
        moved();
    }
}

/// Answers `req` with one [`Event::Rest`], sent after every event the interface thread had for the
/// app. Asks for no frame.
pub(crate) fn ask(req: u64) -> Result<(), String> {
    let h = HANDLE.get().ok_or("not running")?;
    h.update_if(move |_: &mut Host, _: &mut rune::Tx| {
        // The renderer keeps the last input of the thread that takes them, this one, whichever of the
        // app's windows took it; so does `MOVED` (each window's frames, platform.rs).
        let last = rune::last_input().max(*MOVED.lock().unwrap());
        // An open popup is drawn by a host of its own, which does not say what moves in it, and a
        // menu waits for its next key or press.
        #[cfg(feature = "overlay-surfaces")]
        let is_open = crate::popups::any_open();
        #[cfg(not(feature = "overlay-surfaces"))]
        let is_open = false;
        let quiet = if is_open { Some(0.0) } else { last.map(|at| at.elapsed().as_secs_f64() * 1000.0) };
        crate::emit(Event::Rest { req, quiet });
        false
    });
    Ok(())
}
