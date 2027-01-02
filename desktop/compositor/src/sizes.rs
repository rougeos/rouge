//! The sizes a screen is offered (D285, T3204): resolutions that real screens have, of the screen's
//! own shape, drawn the shrink way at exactly that many points (scale.rs, "An exact size").
//!
//! - **Which.** Those of `COMMON` that have the screen's shape (the two ratios the same), are no
//!   larger than its pixels, can be composed (`scale::sized_plan`) and have usable points an inch on
//!   it: 100 to 180 on a laptop's own panel, 75 to 150 on any other screen (which is looked at from
//!   farther off). The two targets of the default, 125 and 110, are inside them.
//! - **`MOST` at the most**, from larger text (the fewest points) to more space. Where there are
//!   more, those farthest from the default go.
//! - **The default** is marked. It is always in the list, so that a choice can be taken back, also
//!   where it is no size of `COMMON` (a 2256x1504 screen at 2 is 1128x752).
//! - **None** for a screen whose shape no size here has (a panel with a notch, an odd one), and for
//!   one whose physical size is not known or cannot be a screen's: it has the scale's steps alone.

use crate::scale::{Panel, density, sized_plan};

/// Resolutions that screens are sold with, by shape.
const COMMON: &[(i32, i32)] = &[
    // 16:10
    (1280, 800), (1440, 900), (1680, 1050), (1920, 1200), (2560, 1600), (2880, 1800), (3072, 1920), (3840, 2400),
    // 16:9
    (1280, 720), (1600, 900), (1920, 1080), (2048, 1152), (2560, 1440), (3200, 1800), (3840, 2160), (5120, 2880),
    // 3:2
    (1440, 960), (1920, 1280), (2160, 1440), (2256, 1504), (2400, 1600), (2736, 1824), (2880, 1920), (3000, 2000), (3240, 2160),
    // 4:3
    (1024, 768), (1152, 864), (1280, 960), (1400, 1050), (1600, 1200), (2048, 1536),
    // 5:4
    (1280, 1024),
    // The wide ones: 64:27, 43:18, 12:5, 32:9
    (2560, 1080), (5120, 2160), (3440, 1440), (1920, 800), (3840, 1600), (3840, 1080), (5120, 1440),
    // 683:384
    (1366, 768),
];

const INTERNAL: (f64, f64) = (100.0, 180.0);
const EXTERNAL: (f64, f64) = (75.0, 150.0);

/// The most that a screen is offered.
const MOST: usize = 6;

/// The size in points that a screen starts at with nothing chosen, where that is not its scale's
/// default (D285): the M1 Air's own panel, 13.3 inches and 2560x1600 (227 pixels an inch), is
/// 1440x900. It is told by those figures alone, so another laptop with a panel of the same pixels
/// and size gets it too. Any other screen keeps its default, a 13.4 inch panel (225) also.
pub fn default_size(panel: &Panel) -> Option<(i32, i32)> {
    let ppi = density(panel).ok()?;
    (panel.internal && panel.px == (2560, 1600) && (226.0..=229.0).contains(&ppi)).then_some((1440, 900))
}

/// A size offered, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Offered {
    pub size: (i32, i32),
    pub is_default: bool,
}

/// What a screen is offered (above). `default`: the size in points that it starts at with nothing
/// chosen. `max_side`: the renderer's limit on the picture composed.
pub fn offered(panel: &Panel, default: (i32, i32), max_side: i64) -> Vec<Offered> {
    let Ok(ppi) = density(panel) else { return Vec::new() };
    let (pw, ph) = panel.px;
    let (least, most) = if panel.internal { INTERNAL } else { EXTERNAL };
    let has_shape = |(w, h): (i32, i32)| i64::from(pw) * i64::from(h) == i64::from(ph) * i64::from(w);
    let is_usable = |(w, h): (i32, i32)| {
        let points_an_inch = ppi * f64::from(w) / f64::from(pw);
        has_shape((w, h)) && (least..=most).contains(&points_an_inch) && sized_plan(panel.px, (w, h), max_side).is_some()
    };
    let mut sizes: Vec<(i32, i32)> = COMMON.iter().copied().filter(|s| is_usable(*s)).collect();
    if sizes.is_empty() {
        return Vec::new();
    }
    if has_shape(default) && !sizes.contains(&default) {
        sizes.push(default);
    }
    sizes.sort();
    while sizes.len() > MOST {
        // (The list is in order: the farthest from the default is at one end.)
        let far = |w: i32| (f64::from(w) / f64::from(default.0)).ln().abs();
        if far(sizes[0].0) >= far(sizes[sizes.len() - 1].0) {
            sizes.remove(0);
        } else {
            sizes.pop();
        }
    }
    sizes.into_iter().map(|size| Offered { size, is_default: size == default }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAX: i64 = 16384;

    fn panel(w: i32, h: i32, mm: (u32, u32), internal: bool) -> Panel {
        Panel { px: (w, h), mm: Some(mm), internal }
    }

    fn sizes(p: Panel, default: (i32, i32)) -> Vec<(i32, i32)> {
        offered(&p, default, MAX).iter().map(|o| o.size).collect()
    }

    fn marked(p: Panel, default: (i32, i32)) -> Vec<(i32, i32)> {
        offered(&p, default, MAX).iter().filter(|o| o.is_default).map(|o| o.size).collect()
    }

    #[test]
    fn a_laptop_of_2560x1600_and_13_inches() {
        let p = panel(2560, 1600, (286, 179), true);
        assert_eq!(sizes(p, (1440, 900)), [(1280, 800), (1440, 900), (1680, 1050), (1920, 1200)]);
        assert_eq!(marked(p, (1440, 900)), [(1440, 900)]);
        assert_eq!(marked(p, (1280, 800)), [(1280, 800)]);
    }

    #[test]
    fn the_default_size_of_a_panel() {
        let is_met = |p| default_size(&p) == Some((1440, 900));
        assert!(is_met(panel(2560, 1600, (286, 179), true)), "13.3 inches");
        // 13.4 inches is another screen.
        assert_eq!(default_size(&panel(2560, 1600, (289, 180), true)), None);
        // Not built in, another density, other pixels, no physical size.
        assert_eq!(default_size(&panel(2560, 1600, (286, 179), false)), None);
        assert_eq!(default_size(&panel(2560, 1600, (280, 175), true)), None);
        assert_eq!(default_size(&panel(2560, 1600, (302, 189), true)), None);
        assert_eq!(default_size(&panel(2560, 1600, (345, 215), true)), None);
        assert_eq!(default_size(&panel(2560, 1664, (290, 188), true)), None);
        assert_eq!(default_size(&panel(2256, 1504, (285, 190), true)), None);
        assert_eq!(default_size(&Panel { px: (2560, 1600), mm: None, internal: true }), None);
    }

    #[test]
    fn other_screens_of_common_shapes() {
        // 27 inch 4K and 2560x1440, a 24 inch 1920x1080: none larger than its pixels.
        assert_eq!(sizes(panel(3840, 2160, (597, 336), false), (1920, 1080)), [(1920, 1080), (2048, 1152), (2560, 1440), (3200, 1800)]);
        assert_eq!(sizes(panel(2560, 1440, (597, 336), false), (2560, 1440)), [(1920, 1080), (2048, 1152), (2560, 1440)]);
        assert_eq!(sizes(panel(1920, 1080, (531, 299), false), (1920, 1080)), [(1600, 900), (1920, 1080)]);
        assert_eq!(sizes(panel(3440, 1440, (800, 335), false), (3440, 1440)), [(3440, 1440)]);
        assert_eq!(sizes(panel(1366, 768, (344, 194), true), (1366, 768)), [(1366, 768)]);
    }

    #[test]
    fn a_default_that_no_screen_has_is_offered_too() {
        let p = panel(2256, 1504, (285, 190), true);
        assert_eq!(sizes(p, (1128, 752)), [(1128, 752), (1440, 960), (1920, 1280)]);
        assert_eq!(marked(p, (1128, 752)), [(1128, 752)]);
    }

    #[test]
    fn six_at_the_most_and_the_default_stays() {
        // A screen dense enough and large enough for many of 16:10.
        let p = panel(3840, 2400, (900, 563), false);
        let got = sizes(p, (3840, 2400));
        assert!(got.len() <= MOST && got.contains(&(3840, 2400)), "{got:?}");
        let p = panel(5120, 2880, (940, 529), false);
        let got = sizes(p, (2560, 1440));
        assert!(got.len() <= MOST && got.contains(&(2560, 1440)), "{got:?}");
    }

    #[test]
    fn no_list_for_an_odd_shape_or_no_physical_size() {
        // A panel with a notch.
        assert!(sizes(panel(2560, 1664, (290, 188), true), (1280, 832)).is_empty());
        assert!(sizes(panel(3024, 1964, (302, 196), true), (1512, 982)).is_empty());
        assert!(sizes(Panel { px: (2560, 1600), mm: None, internal: true }, (2560, 1600)).is_empty());
        assert!(sizes(panel(1920, 1080, (16, 9), false), (1920, 1080)).is_empty());
    }

    #[test]
    fn only_what_can_be_composed() {
        // The renderer takes a picture of 2880 a side at the most: 1920x1200 would need 3840.
        let p = panel(2560, 1600, (286, 179), true);
        let got: Vec<_> = offered(&p, (1440, 900), 2880).iter().map(|o| o.size).collect();
        assert_eq!(got, [(1280, 800), (1440, 900)]);
    }
}
