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

/// How strong a glyph's faint parts are drawn, against the rest (the owner's choice, T676). The
/// drawings' SVG files (kit/design/icons/overrides) show it as the same `opacity`.
const FAINT: f32 = 0.3;

thread_local! {
    static DRAWINGS: RefCell<HashMap<(Glyph, u32, bool), OwnedIcon>> = RefCell::new(HashMap::new());
}

fn escape(d: &str) -> String {
    d.chars().filter(|c| !matches!(c, '"' | '<' | '>' | '&')).collect()
}

/// The runtime icon that draws `g`: its outline stroked `stroke` grid units wide with round caps
/// and joins, or its filled form when it is `filled` or has no outline; under it, its faint parts.
pub fn drawing(g: &Glyph, stroke: f32, filled: bool) -> OwnedIcon {
    let filled = g.is_drawn_filled(filled);
    let key = (g.clone(), (stroke * 1000.0).round() as u32, filled);
    DRAWINGS.with(|t| {
        let mut t = t.borrow_mut();
        if let Some(i) = t.get(&key) {
            return i.clone();
        }
        if t.len() >= MAX_DRAWINGS {
            t.clear()
        }
        let fill = |d: &str, opacity: f32| match d {
            "" => String::new(), // nothing lit
            d => format!("<path d=\"{}\" fill=\"currentColor\" fill-opacity=\"{opacity}\" fill-rule=\"nonzero\"/>", escape(d)),
        };
        let faint = fill(g.faint.as_deref().unwrap_or(""), FAINT);
        let drawn = match (&g.f, filled) {
            (Some(f), true) => fill(f, 1.0),
            _ => format!(
                "<path d=\"{}\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
                escape(&g.o),
                stroke
            ),
        };
        let body = faint + &drawn;
        let icon = OwnedIcon::from_parts("glyph", g.v as f32, body);
        t.insert(key, icon.clone());
        icon
    })
}
