//! The interface's own drawings as pixels (docs/images.md, "Our own drawings"): an icon in colors, from
//! an SVG that our code wrote. Drawn at once, on the thread that asks, so that a row which shows it is
//! whole in its first frame.
//!
//! For nothing that came from outside: a file, or bytes of one, is decoded by the confined helper
//! (packages/pictures) and never here.

use std::sync::Arc;

use kit_core::image::{Pixels, put_pixels};

/// The longest text that is drawn, in bytes. Our largest drawing is 7 KB (a folder with its sign); a
/// picture from a file is seldom this short, so handing one over is found out early.
const MAX_TEXT: usize = 32 << 10;

/// The pixels of a drawing that is as wide as it is high, `side` pixels a side, held as [`put_pixels`]
/// holds any; or why there are none.
pub fn draw_own_svg(svg: &str, side: u32) -> Result<Arc<Pixels>, String> {
    if svg.len() > MAX_TEXT {
        return Err(format!("a text of {} bytes is none of our own drawings, which have {MAX_TEXT} at most", svg.len()));
    }
    let (width, height, rgba) = rune_image::svg_rgba(svg.as_bytes(), side).map_err(|e| e.to_string())?;
    if [width, height] != [side; 2] {
        return Err(format!("a drawing of {width} by {height} pixels, where {side} by {side} were asked for"));
    }
    put_pixels(width.into(), height.into(), &rgba).map_err(|kind| format!("its pixels are {}", kind.name()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn svg(width: u32, inside: &str) -> String {
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} 8">{inside}</svg>"#)
    }

    #[test]
    fn a_drawing_is_its_pixels_at_the_side_asked_for() {
        // The left half red, the right one blue at a half.
        let two = svg(8, r##"<path d="M0 0H4V8H0Z" fill="#ff0000"/><path d="M4 0H8V8H4Z" fill="#0000ff" fill-opacity="0.5"/>"##);
        let p = draw_own_svg(&two, 4).unwrap();
        assert_eq!(p.size, [4, 4]);
        let at = |x: usize| &p.rgba[x * 4..x * 4 + 4];
        assert_eq!(at(0), [255, 0, 0, 255]);
        // Straight alpha: the blue is whole.
        assert!(at(3)[..3] == [0, 0, 255] && (127..=128).contains(&at(3)[3]), "{:?}", at(3));
    }

    #[test]
    fn what_is_no_drawing_of_ours_is_refused() {
        let long = svg(8, &format!("<!--{}-->", "x".repeat(MAX_TEXT)));
        assert!(draw_own_svg(&long, 4).unwrap_err().contains("none of our own drawings"));
        assert!(draw_own_svg(&svg(16, r#"<path d="M0 0H16V8H0Z"/>"#), 4).unwrap_err().contains("4 by 2"), "it is not square");
        assert!(draw_own_svg("a folder", 4).is_err());
        assert!(draw_own_svg(&svg(8, r#"<path d="M0 0H8V8H0Z"/>"#), 0).is_err());
    }
}
