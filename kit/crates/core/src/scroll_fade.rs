//! The edge fade of a scrolling element (`scroll-fade-*`, off by default): its content fades to
//! transparent toward each end along the scroll axis, an alpha mask on the scrolled content (not
//! a color laid over it, so it is right over a translucent material). The rule, as the reference
//! app's sidebar draws it:
//!
//! - At each end the full fade is `share` of the scroller's length along its axis, at most
//!   `length` points (12% and 40 pt by default, the `--scroll-fade-*` tokens).
//! - It depends on the scroll position: resting at an end, the fade there is `min` (4 pt); scrolled
//!   away from that end it grows to the full length over the first `reveal` points (96 pt),
//!   linear in the offset passed through CSS's `ease-in-out`. The far end mirrors this: full until
//!   the last `reveal` points before it, then shrinking to `min`. A list too short to scroll shows
//!   the two minimums.
//! - `inset` ends the fade that far before the edge (something pinned over that end); the content
//!   between is clear, and the share is of the length left inside the insets.
//!
//! The backend evaluates [`FadeEnd::length`] where the scroll offset lives, in the frame that draws
//! the scroll; nothing is computed while the content is still and nothing reaches the app. This
//! module is the rule's definition: the backend hands its numbers to the renderer, and the checks
//! read drawn frames against [`FadeEnd::length`].

use crate::style::Style;
use crate::theme::scroll_fade as tokens;

/// One end's fade.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FadeEnd {
    /// The full fade's cap, in points.
    pub length: f32,
    /// The fade at rest at this end, in points.
    pub min: f32,
    /// The distance scrolled from this end over which the fade grows to full, in points.
    pub reveal: f32,
    /// Points between the edge and where the fade ends.
    pub inset: f32,
}

/// A scrolling element's edge fade, resolved from its style and the tokens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollFade {
    /// The full fade as a share of the scroller's length (0..=1).
    pub share: f32,
    /// The top, or the start of a horizontal scroller (its right in right-to-left).
    pub start: FadeEnd,
    /// The bottom, or the end of a horizontal scroller.
    pub end: FadeEnd,
}

impl ScrollFade {
    /// The fade a style asks for, with the tokens for what it leaves out; `None` when it asks
    /// for none (`fade` absent or false).
    pub fn of(st: &Style) -> Option<ScrollFade> {
        if st.fade != Some(true) {
            return None;
        }
        let t = tokens();
        let pos = |v: Option<f32>, d: f32| v.filter(|v| v.is_finite()).map_or(d, |v| v.max(0.0));
        let end = |len: Option<f32>, min: Option<f32>, reveal: Option<f32>, inset: Option<f32>| FadeEnd {
            length: pos(len, t.length),
            min: pos(min, t.min),
            reveal: pos(reveal, t.reveal),
            inset: pos(inset, 0.0),
        };
        Some(ScrollFade {
            share: pos(st.fade_share, t.share).min(1.0),
            start: end(st.fade_s, st.fade_min_s, st.fade_reveal_s, st.fade_inset_s),
            end: end(st.fade_e, st.fade_min_e, st.fade_reveal_e, st.fade_inset_e),
        })
    }

    /// The most either end's full fade can be: the room a row brought into view keeps from the
    /// edges (the keyboard moving a selection stops clear of the fade).
    pub fn clearance(&self) -> f32 {
        self.start.clearance().max(self.end.clearance())
    }
}

impl FadeEnd {
    /// The most this end's full fade can be, from the edge: the room a row placed at this end
    /// keeps from it.
    pub fn clearance(&self) -> f32 {
        self.length + self.inset
    }

    /// The fade's length at this end, in points, with `hidden` points of content past this edge
    /// in a scroller `viewport` points long along its axis (less its insets), for a fade of
    /// `share`.
    pub fn length(&self, share: f32, hidden: f32, viewport: f32) -> f32 {
        let full = if share > 0.0 { self.length.min(share * viewport.max(0.0)) } else { self.length }.max(0.0);
        let rest = self.min.clamp(0.0, full);
        let t = if self.reveal > 0.0 { (hidden.max(0.0) / self.reveal).clamp(0.0, 1.0) } else { 1.0 };
        rest + (full - rest) * ease_in_out(t)
    }
}

/// CSS's `ease-in-out`, `cubic-bezier(0.42, 0, 0.58, 1)`, at `t` in `0..=1`.
pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 || t >= 1.0 {
        return t;
    }
    let bez = |u: f32, a: f32, b: f32| {
        let v = 1.0 - u;
        3.0 * v * v * u * a + 3.0 * v * u * u * b + u * u * u
    };
    // x(u) is monotone: bisect for the u whose x is t, then read y there.
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..24 {
        let mid = 0.5 * (lo + hi);
        if bez(mid, 0.42, 0.58) < t { lo = mid } else { hi = mid }
    }
    bez(0.5 * (lo + hi), 0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on() -> Style {
        Style { fade: Some(true), ..Default::default() }
    }

    #[test]
    fn the_default_is_the_reference_s_rule() {
        let f = ScrollFade::of(&on()).unwrap();
        assert_eq!((f.share, f.start.length, f.start.min, f.start.reveal), (0.12, 40.0, 4.0, 96.0));
        let tall = 500.0;
        // At rest: the minimum. Half way through the reveal: half way (the curve is symmetric).
        assert_eq!(f.start.length(f.share, 0.0, tall), 4.0);
        assert!((f.start.length(f.share, 48.0, tall) - 22.0).abs() < 1e-3);
        assert_eq!(f.start.length(f.share, 96.0, tall), 40.0);
        assert_eq!(f.start.length(f.share, 400.0, tall), 40.0);
        // 12% of a short scroller is under the cap.
        assert!((f.start.length(f.share, 200.0, 250.0) - 30.0).abs() < 1e-3);
        // Eased: a quarter of the way in is well under a quarter of the growth.
        assert!(f.start.length(f.share, 24.0, tall) < 4.0 + 36.0 * 0.25);
        assert!(ScrollFade::of(&Style::default()).is_none());
        assert!(ScrollFade::of(&Style { fade: Some(false), ..Default::default() }).is_none());
    }

    #[test]
    fn each_end_takes_its_own_sizes() {
        let st = Style { fade_e: Some(24.0), fade_min_e: Some(0.0), fade_inset_e: Some(44.0), ..on() };
        let f = ScrollFade::of(&st).unwrap();
        assert_eq!(f.start.length, 40.0);
        assert_eq!((f.end.length, f.end.min, f.end.inset), (24.0, 0.0, 44.0));
        assert_eq!(f.end.length(f.share, 0.0, 600.0), 0.0);
        assert_eq!(f.clearance(), 68.0);
    }

    #[test]
    fn ease_in_out_is_css_s() {
        assert_eq!(ease_in_out(0.0), 0.0);
        assert_eq!(ease_in_out(1.0), 1.0);
        assert!((ease_in_out(0.5) - 0.5).abs() < 1e-4);
        // cubic-bezier(0.42, 0, 0.58, 1) at x = 0.25 is about 0.129.
        assert!((ease_in_out(0.25) - 0.1291).abs() < 2e-3);
    }
}
