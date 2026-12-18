//! The edge fade a scrolling element asks for (`scroll-fade-*`; [`kit_core::scroll_fade`]): the
//! core's rule handed to the renderer's reveal fade, which evaluates it in each frame from the
//! viewport's own scroll offset, on the thread that scrolls, as a soft alpha clip of the
//! viewport's content. The overlay scroll bar is the viewport's sibling in the area it wraps it
//! in (scroll_bar.rs), so the clip never reaches it.

use kit_core::scroll_fade::{FadeEnd, ScrollFade};
use rune::El;

fn fade(f: &ScrollFade, end: &FadeEnd) -> rune::ScrollFade {
    rune::ScrollFade::reveal(end.length, end.min, end.reveal).share(f.share).inset(end.inset)
}

/// `viewport`, a scrolling element, with the fade `f`: the start's fade on the start edge (the
/// top, or a horizontal scroller's start, mirrored in right-to-left) and the end's on the end.
/// Rows brought into view (the keyboard moving a selection) stop clear of the full fade.
pub fn apply(viewport: El, f: &ScrollFade) -> El {
    viewport.scroll_fade(fade(f, &f.start).with_end(fade(f, &f.end))).scroll_margin(f.clearance())
}
