//! Icons fitted to whole pixels at scale 1 (docs/icons-at-1x.md), on glyphs of the icon set.

use kit_core::icon_fit::{LARGEST, Layer, fit};
use kit_core::props::Glyph;

const PLUS: &str = "M4 12h16m-8 -8v16";
const CALENDAR: &str = "M8 2v3 M16 2v3 M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2Z M3 9h18";
const FOLDER: &str = "M20 21a2 2 0 0 0 2 -2V8a2 2 0 0 0 -2 -2h-7.9a2 2 0 0 1 -1.69 -0.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0 -2 2v14a2 2 0 0 0 2 2Z";
const FOLDER_FILLED: &str = "M4 22L20 22Q23 22 23 19L23 8Q23 5 20 5L12.1 5Q11.545 5.005 11.245 4.55L10.429 3.341Q9.546 2 7.93 2L4 2Q1 2 1 5L1 19Q1 22 4 22Z";
const HOUSE: &str = "M15 21v-8a1 1 0 0 0 -1 -1h-4a1 1 0 0 0 -1 1v8 M3 10a2 2 0 0 1 0.709 -1.528l7 -6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10v9a2 2 0 0 1 -2 2H5a2 2 0 0 1 -2 -2z";
const TEXT_CURSOR: &str = "M17 22h-1a4 4 0 0 1 -4 -4V6a4 4 0 0 1 4 -4h1 M7 22h1a4 4 0 0 0 4 -4 M7 2h1a4 4 0 0 1 4 4";
const CIRCLE: &str = "M2 12a10 10 0 1 0 20 0a10 10 0 1 0 -20 0";
const CHECK: &str = "M20 6L9 17l-5 -5";

/// The stroke most controls draw icons with, in grid units.
const STROKE: f32 = 1.75;

fn glyph(o: &str, f: Option<&str>) -> Glyph {
    Glyph { v: 24, o: o.into(), f: f.map(Into::into), faint: None }
}

fn outline(o: &str, size: f32) -> Option<Vec<Layer>> {
    fit(&glyph(o, None), size, LARGEST, STROKE, false)
}

/// The subpaths of a layer, as points.
fn points(layer: &Layer) -> Vec<Vec<[f64; 2]>> {
    let one = |s: &str| {
        let point = |p: &str| {
            let (x, y) = p.split_once(' ').unwrap();
            [x.parse().unwrap(), y.parse().unwrap()]
        };
        let mut points: Vec<[f64; 2]> = s.trim_end().trim_end_matches('Z').split('L').map(point).collect();
        if s.trim_end().ends_with('Z') {
            points.push(points[0]);
        }
        points
    };
    layer.path.split('M').skip(1).map(one).collect()
}

/// The edges of every straight run at least a pixel long, off the center line.
fn edges(layers: &[Layer], center: f64) -> Vec<f64> {
    let mut out = Vec::new();
    for layer in layers {
        let half = layer.stroke.unwrap_or(0.0) / 2.0;
        for subpath in points(layer) {
            for pair in subpath.windows(2) {
                for axis in 0..2 {
                    let at = pair[0][axis];
                    let is_straight = (at - pair[1][axis]).abs() < 1e-3 && (pair[0][1 - axis] - pair[1][1 - axis]).abs() >= 1.0;
                    if is_straight && (at - center).abs() > 0.1 {
                        out.extend([at - half, at + half]);
                    }
                }
            }
        }
    }
    out
}

#[test]
fn a_plus_stays_centered_at_its_own_width() {
    for (size, path) in [
        (16.0, "M2.5 8L13.5 8 M8 2.5L8 13.5"),
        (14.0, "M2.5 7L11.5 7 M7 2.5L7 11.5"),
        (12.0, "M1.5 6L10.5 6 M6 1.5L6 10.5"),
    ] {
        let own = f64::from(STROKE) * (f64::from(size) / 24.0);
        assert_eq!(outline(PLUS, size), Some(vec![Layer { stroke: Some(own), path: path.into() }]), "{size} px");
    }
}

#[test]
fn stems_have_their_edges_on_whole_pixels() {
    for size in [16.0, 14.0, 12.0] {
        for (name, drawn) in [
            ("calendar", outline(CALENDAR, size)),
            ("folder", outline(FOLDER, size)),
            ("folder, filled", fit(&glyph(FOLDER, Some(FOLDER_FILLED)), size, LARGEST, STROKE, true)),
        ] {
            let edges = edges(&drawn.unwrap(), f64::from(size) / 2.0);
            assert!(edges.len() >= 8, "{name} at {size} px: {edges:?}");
            assert!(edges.iter().all(|e| (e - e.round()).abs() < 0.002), "{name} at {size} px: {edges:?}");
        }
    }
}

#[test]
fn only_the_run_on_the_center_line_keeps_its_own_width() {
    // The door's lintel is on the center line, and its two sides are in the same subpath.
    let house = outline(HOUSE, 16.0).unwrap();
    assert_eq!(house.iter().map(|l| l.stroke.unwrap()).collect::<Vec<_>>(), [1.0, 1.75 * (16.0 / 24.0)]);
    let [lintel] = &points(&house[1])[..] else { panic!("{:?}", house[1]) };
    assert!(lintel.iter().all(|p| p[1] == 8.0), "{lintel:?}");
}

#[test]
fn a_symmetric_glyph_stays_symmetric() {
    // Its two halves are drawn with different commands: one holds the whole stem.
    for size in [16.0, 14.0, 12.0] {
        let layers = outline(TEXT_CURSOR, size).unwrap();
        let mut ends: Vec<f64> = layers.iter().flat_map(points).flat_map(|s| [s[0][0], s[s.len() - 1][0]]).collect();
        ends.sort_by(f64::total_cmp);
        let (first, last) = (ends[0], ends[ends.len() - 1]);
        assert!((first + last - f64::from(size)).abs() < 0.002, "{size} px: {ends:?}");
    }
}

#[test]
fn some_drawings_are_left_as_they_are() {
    // Curves and diagonals only: a whole-pixel stroke would only thin them.
    assert_eq!(outline(CIRCLE, 16.0), None);
    assert_eq!(outline(CHECK, 16.0), None);
    // Only filled, with parts of two strengths.
    let bars = Glyph { v: 24, o: String::new(), f: Some(FOLDER_FILLED.into()), faint: Some(FOLDER_FILLED.into()) };
    assert_eq!(fit(&bars, 16.0, LARGEST, STROKE, true), None);
    // An outline over faint parts, which a fit would leave behind.
    let shaded = Glyph { v: 24, o: FOLDER.into(), f: None, faint: Some(FOLDER_FILLED.into()) };
    assert_eq!(fit(&shaded, 16.0, LARGEST, STROKE, false), None);
    // Larger than the owner chose from, not a whole number of pixels, and none.
    for size in [17.0, 20.0, 24.0, 1024.0, 14.5, 0.0, -16.0, f32::NAN, f32::INFINITY] {
        assert_eq!(outline(PLUS, size), None, "{size} px");
    }
    // A comparison may ask for another limit, or for none fitted.
    assert!(fit(&glyph(FOLDER, None), 24.0, 24.0, STROKE, false).is_some());
    assert_eq!(fit(&glyph(FOLDER, None), 16.0, 0.0, STROKE, false), None);
    // Data that does not read, which is an app's own.
    for data in ["", "M", "M4", "4 12h16", "M4 12h16 Z 3", "M4 12x3", "M4 12hé", "M0 0H1e400", "M4 12h16a1 1 0 2 0 1 1"] {
        assert_eq!(outline(data, 16.0), None, "{data:?}");
    }
}

#[test]
fn path_data_is_read_as_svg_writes_it() {
    let spaced = outline("M3 5h14a2 2 0 0 1 2 2v10", 16.0);
    assert!(spaced.is_some());
    // An arc's flags may touch what follows, and a number may end where the next one's sign or point begins.
    assert_eq!(outline("M3,5h14a2,2,0,012,2v10", 16.0), spaced);
    assert_eq!(outline("M3 5H17A2 2 0 0 1 19 7V17", 16.0), spaced);
    assert_eq!(outline("m3 5 14 0a2 2 0 0 1 2 2l0 10", 16.0), spaced);
    assert_eq!(outline("M.5.5h4", 16.0), outline("M0.5 0.5H4.5", 16.0));
    // A smooth curve goes on from the last one's control point.
    assert_eq!(outline("M2 4h4c2 0 4 2 4 4s2 4 4 4h2", 16.0), outline("M2 4h4c2 0 4 2 4 4c0 2 2 4 4 4h2", 16.0));
    assert_eq!(outline("M2 4h4q4 0 4 4t4 4h2", 16.0), outline("M2 4h4q4 0 4 4q0 4 4 4h2", 16.0));
}
