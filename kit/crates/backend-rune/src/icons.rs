//! The `icon` element on Rune: a glyph's path data becomes one of Rune's runtime icons, drawn
//! as a monochrome mask in its atlas (rasterised at the device size from a snapped origin, so a
//! 14 or 16 point glyph lands on whole device pixels) and tinted with the element's colour.
//! A mask is one layer, so a translucent colour fades the glyph as a whole: crossing strokes do
//! not darken where they overlap.
//!
//! Rune keys its rasters by the icon's identity, so each distinct drawing (path, stroke width,
//! filled or not) is made once and kept.

use std::cell::RefCell;
use std::collections::HashMap;

use kit_core::props::Glyph;
use rune::OwnedIcon;

/// Distinct drawings kept; past this the table starts again (each costs a few hundred bytes).
const MAX_DRAWINGS: usize = 4096;

thread_local! {
    static DRAWINGS: RefCell<HashMap<(Glyph, u32, bool), OwnedIcon>> = RefCell::new(HashMap::new());
}

fn escape(d: &str) -> String {
    d.chars().filter(|c| !matches!(c, '"' | '<' | '>' | '&')).collect()
}

/// The runtime icon that draws `g`: its outline stroked `stroke` grid units wide with round caps
/// and joins, or its filled twin when `filled` and it has one.
pub fn drawing(g: &Glyph, stroke: f32, filled: bool) -> OwnedIcon {
    let filled = filled && g.f.is_some();
    let key = (g.clone(), (stroke * 1000.0).round() as u32, filled);
    DRAWINGS.with(|t| {
        let mut t = t.borrow_mut();
        if let Some(i) = t.get(&key) {
            return i.clone();
        }
        if t.len() >= MAX_DRAWINGS {
            t.clear()
        }
        let body = match (&g.f, filled) {
            (Some(f), true) => format!("<path d=\"{}\" fill=\"currentColor\" fill-rule=\"nonzero\"/>", escape(f)),
            _ => format!(
                "<path d=\"{}\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
                escape(&g.o),
                stroke
            ),
        };
        let icon = OwnedIcon::from_parts("glyph", g.v as f32, body);
        t.insert(key, icon.clone());
        icon
    })
}
