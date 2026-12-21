//! The edge fade of any element (`edge-fade-*`, kit_core::edge_fade) as the renderer's soft clip:
//! a fade width per side, the clip's inset from the box, and the bands a side applies within.
//! The sides go start, top, end, bottom to the renderer's left, top, right, bottom; the renderer
//! mirrors them in a right-to-left element.

use kit_core::edge_fade::{EdgeFade, Side};
use rune::El;

pub fn apply(e: El, f: &EdgeFade) -> El {
    let [s, t, end, b] = f.sides();
    let mut e = e.clip_fade(s.length, t.length, end.length, b.length).clip_inset(s.inset, t.inset, end.inset, b.inset);
    let band = |side: &Side| side.band.map(|b| rune::ClipBand { from_end: b.from_end, length: b.length });
    if f.sides().iter().any(|side| side.band.is_some()) {
        e = e.clip_band([band(&s), band(&t), band(&end), band(&b)])
    }
    e
}
