//! The `icon` element on Rune: a glyph's path data becomes one of Rune's runtime icons, drawn
//! as a monochrome mask in its atlas (rasterised at the device size from a snapped origin, so a
//! 14 or 16 point glyph lands on whole device pixels) and tinted with the element's colour.
//! A mask is one layer, so a translucent colour fades the glyph as a whole: crossing strokes do
//! not darken where they overlap.
//!
//! Rune keys its rasters by the icon's identity, so each distinct drawing (path, stroke width,
//! filled or not) is made once and kept.
//!
//! On a display at scale 1 an icon of up to 16 pixels, at its own size, is drawn fitted to whole
//! pixels (kit_core::icon_fit): Rune asks the drawing for it when it first rasterises a size there.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

use kit_core::icon_fit::{self, Layer};
use kit_core::props::Glyph;
use rune::OwnedIcon;

/// Distinct drawings kept; past this the table starts again (each costs a few hundred bytes).
const MAX_DRAWINGS: usize = 4096;

/// How strong a glyph's faint parts are drawn, against the rest (the owner's choice, T676). The
/// drawings' SVG files (kit/design/icons/overrides) show it as the same `opacity`.
const FAINT: f32 = 0.3;

/// How a fitted stroke of one pixel is written. Rune draws a stroke up to 1 + 1/256 of a pixel wide
/// as a hairline: soft along a curve, and a dot (a line with no length) not at all. Just past
/// that it covers its pixels, and the rest is less than one level of 255.
const ONE_PIXEL: f64 = 1.004;

thread_local! {
    static DRAWINGS: RefCell<HashMap<(Glyph, u32, bool), OwnedIcon>> = RefCell::new(HashMap::new());
}

/// The largest icon that is fitted to whole pixels at scale 1, in pixels: `KIT_ICON_FIT` where it is
/// set, for a comparison on a real display (0: none). Read once.
fn largest_fitted() -> f32 {
    static LARGEST: OnceLock<f32> = OnceLock::new();
    *LARGEST.get_or_init(|| std::env::var("KIT_ICON_FIT").ok().and_then(|v| v.parse().ok()).unwrap_or(icon_fit::LARGEST))
}

fn filled_path(d: &str, opacity: f32) -> String {
    match d {
        "" => String::new(), // nothing lit
        d => format!("<path d=\"{}\" fill=\"currentColor\" fill-opacity=\"{opacity}\" fill-rule=\"nonzero\"/>", escape(d)),
    }
}

fn stroked_path(d: &str, width: impl std::fmt::Display) -> String {
    format!(
        "<path d=\"{}\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"{width}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
        escape(d)
    )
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
        let faint = filled_path(g.faint.as_deref().unwrap_or(""), FAINT);
        let drawn = match (&g.f, filled) {
            (Some(f), true) => filled_path(f, 1.0),
            _ => stroked_path(&g.o, stroke),
        };
        let (view, body) = (g.v as f32, faint + &drawn);
        let largest = largest_fitted();
        let icon = if largest > 0.0 {
            let g = g.clone();
            OwnedIcon::from_parts_fitted("glyph", view, body, move |size| {
                let path = |l: &Layer| match l.stroke {
                    Some(width) => stroked_path(&l.path, if width == 1.0 { ONE_PIXEL } else { width }),
                    None => filled_path(&l.path, 1.0),
                };
                Some(icon_fit::fit(&g, size, largest, stroke, filled)?.iter().map(path).collect())
            })
        } else {
            OwnedIcon::from_parts("glyph", view, body)
        };
        t.insert(key, icon.clone());
        icon
    })
}
