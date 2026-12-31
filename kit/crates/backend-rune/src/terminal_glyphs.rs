//! The characters that a terminal draws itself, so that they join from cell to cell in any font:
//! box drawing, blocks, shades, braille, the prompts' wedges and half rounds, and sextants. None
//! is taken from the font (T2933; docs/terminal.md, "Lines and blocks").
//!
//! Each is made for one cell size in whole device pixels, kept while that size lasts. Straight
//! parts are rectangles on whole pixels; arcs, diagonals and wedges are smooth polygons.

use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI};
use std::rc::Rc;

use rune::{Color, Shape};

/// Whether this character is drawn here.
pub(crate) fn is_ours(c: char) -> bool {
    matches!(u32::from(c), 0x2500..=0x259F | 0x2800..=0x28FF | 0xE0B0..=0xE0B7 | 0x1FB00..=0x1FB3B)
}

/// A cell in device pixels, and the thickness of a light line in it.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct CellPixels {
    width: i32,
    height: i32,
    light: i32,
}

impl CellPixels {
    /// `size` is the font's, in points. A light line is a thirteenth of it in device pixels, one
    /// pixel at least; a heavy one is twice that, a double one two light ones a light one apart.
    pub(crate) fn new(width: f32, height: f32, size: f32, scale: f32) -> CellPixels {
        let width = (width * scale).round().max(1.0) as i32;
        let height = (height * scale).round().max(1.0) as i32;
        let light = ((size * scale / 13.0).round() as i32).min(width / 3).max(1);
        CellPixels { width, height, light }
    }
}

/// `[left, top, right, bottom]` in a cell's device pixels.
type Rect = [i32; 4];

#[derive(Default)]
struct Glyph {
    /// Rectangles that do not lie over one another.
    rects: Vec<Rect>,
    /// How much of the text's color they have, in quarters: the shades have less than four.
    quarters: u8,
    polygons: Vec<Vec<[f32; 2]>>,
}

/// The characters made so far, and the cell that they were made for.
type Kept = (Option<CellPixels>, HashMap<char, Rc<Glyph>>);

thread_local! {
    static KEPT: RefCell<Kept> = RefCell::default();
}

fn glyph(c: char, cell: CellPixels) -> Rc<Glyph> {
    KEPT.with_borrow_mut(|(of, kept)| {
        if *of != Some(cell) {
            (*of, *kept) = (Some(cell), HashMap::new());
        }
        kept.entry(c).or_insert_with(|| Rc::new(make(c, cell))).clone()
    })
}

/// The characters of one row, as they are met from left to right.
#[derive(Default)]
pub(crate) struct Glyphs {
    rects: Vec<(Rect, Color)>,
    polygons: Vec<(Vec<[f32; 2]>, Color)>,
}

impl Glyphs {
    pub(crate) fn push(&mut self, c: char, column: u16, cell: CellPixels, ink: Color) {
        let glyph = glyph(c, cell);
        let x = i32::from(column) * cell.width;
        let ink = if glyph.quarters == 4 { ink } else { ink.alpha(ink.a * f32::from(glyph.quarters) / 4.0) };
        self.rects.extend(glyph.rects.iter().map(|&[l, t, r, b]| ([x + l, t, x + r, b], ink)));
        self.polygons.extend(glyph.polygons.iter().map(|p| (p.iter().map(|&[px, py]| [px + x as f32, py]).collect(), ink)));
    }

    /// The row's shape, in points. Rectangles that continue one another are one, so that a line
    /// across the screen is one rectangle.
    pub(crate) fn shape(mut self, scale: f32) -> Shape {
        self.rects.sort_unstable_by_key(|(r, _)| (r[1], r[3], r[0]));
        self.rects.dedup_by(|(next, ink), (last, of)| {
            let goes_on = (last[1], last[3], last[2]) == (next[1], next[3], next[0]) && ink == of;
            if goes_on {
                last[2] = next[2];
            }
            goes_on
        });
        let mut shape = Shape::with_capacity(self.rects.len() + self.polygons.len());
        let pt = |v: i32| v as f32 / scale;
        for ([l, t, r, b], ink) in self.rects {
            shape = shape.rect([pt(l), pt(t), pt(r - l), pt(b - t)], ink);
        }
        for (points, ink) in self.polygons {
            shape = shape.fill(points.into_iter().map(|[x, y]| [x / scale, y / scale]).collect::<Vec<_>>(), ink);
        }
        shape
    }
}

fn make(c: char, cell: CellPixels) -> Glyph {
    let n = u32::from(c);
    let mut rects = Vec::new();
    let mut polygons = Vec::new();
    let mut quarters = 4;
    match n {
        0x2504..=0x250B | 0x254C..=0x254F => dashes(n, cell, &mut rects),
        0x256D..=0x2570 => arc(n, cell, &mut rects, &mut polygons),
        0x2571..=0x2573 => diagonals(n, cell, &mut polygons),
        0x2500..=0x257F => lines(ARMS[(n - 0x2500) as usize], cell, &mut rects),
        0x2591..=0x2593 => {
            quarters = (n - 0x2590) as u8;
            rects.push([0, 0, cell.width, cell.height]);
        }
        0x2580..=0x259F => blocks(n, cell, &mut rects),
        0x2800..=0x28FF => braille(n - 0x2800, cell, &mut rects),
        0xE0B0..=0xE0B7 => prompt(n, cell, &mut polygons),
        _ => sextant(n - 0x1FB00, cell, &mut rects),
    }
    Glyph { rects: apart(rects, cell), quarters, polygons }
}

/// The same pixels as rectangles that do not lie over one another, so that none is painted twice.
fn apart(rects: Vec<Rect>, cell: CellPixels) -> Vec<Rect> {
    if rects.len() < 2 {
        return rects;
    }
    let (w, h) = (cell.width as usize, cell.height as usize);
    let mut is_on = vec![false; w * h];
    for [l, t, r, b] in rects {
        for y in t.max(0)..b.min(cell.height) {
            for x in l.max(0)..r.min(cell.width) {
                is_on[y as usize * w + x as usize] = true;
            }
        }
    }
    let mut done: Vec<Rect> = Vec::new();
    // Runs of the last line of pixels that the next may make taller.
    let mut open: Vec<Rect> = Vec::new();
    for y in 0..h {
        let line = &is_on[y * w..(y + 1) * w];
        let mut runs = Vec::new();
        let mut x = 0;
        while x < w {
            let from = x;
            while x < w && line[x] == line[from] {
                x += 1;
            }
            if line[from] {
                runs.push([from as i32, y as i32, x as i32, y as i32 + 1]);
            }
        }
        for run in &mut runs {
            if let Some(at) = open.iter().position(|o| (o[0], o[2]) == (run[0], run[2])) {
                run[1] = open.swap_remove(at)[1];
            }
        }
        done.append(&mut open);
        open = runs;
    }
    done.append(&mut open);
    done
}

/// The arms of U+2500 to U+257F, up, right, down and left: 0 none, 1 light, 2 heavy, 3 double.
/// Dashes, arcs and diagonals have their own drawing and only hold their place here.
#[rustfmt::skip]
#[allow(clippy::zero_prefixed_literal, reason = "a digit for each of the four arms")]
const ARMS: [u16; 128] = [
    0101, 0202, 1010, 2020, 0,    0,    0,    0,    0,    0,    0,    0,    0110, 0210, 0120, 0220,
    0011, 0012, 0021, 0022, 1100, 1200, 2100, 2200, 1001, 1002, 2001, 2002, 1110, 1210, 2110, 1120,
    2120, 2210, 1220, 2220, 1011, 1012, 2011, 1021, 2021, 2012, 1022, 2022, 0111, 0112, 0211, 0212,
    0121, 0122, 0221, 0222, 1101, 1102, 1201, 1202, 2101, 2102, 2201, 2202, 1111, 1112, 1211, 1212,
    2111, 1121, 2121, 2112, 2211, 1122, 1221, 2212, 1222, 2122, 2221, 2222, 0,    0,    0,    0,
    0303, 3030, 0310, 0130, 0330, 0013, 0031, 0033, 1300, 3100, 3300, 1003, 3001, 3003, 1310, 3130,
    3330, 1013, 3031, 3033, 0313, 0131, 0333, 1303, 3101, 3303, 1313, 3131, 3333, 0,    0,    0,
    0,    0,    0,    0,    0001, 1000, 0100, 0010, 0002, 2000, 0200, 0020, 0201, 1020, 0102, 2010,
];

/// Where a line of this weight lies across its axis, and where its two rails do if double. `at`
/// is where a light one starts.
fn across(weight: u16, at: i32, light: i32) -> [Option<(i32, i32)>; 2] {
    match weight {
        1 => [Some((at, at + light)), None],
        2 => [Some((at - light / 2, at - light / 2 + 2 * light)), None],
        3 => [Some((at - light, at)), Some((at + light, at + 2 * light))],
        _ => [None, None],
    }
}

/// How far an arm reaches from its edge into the cell: the far end of one that comes from the
/// top or the left (`is_from_start`), the near end of one that comes from the bottom or right.
/// `same` and `other` are the crossing arms on the side of the rail that is drawn and on the other
/// side, `at` where a light crossing line starts.
fn reach(weight: u16, same: u16, other: u16, has_opposite: bool, is_from_start: bool, at: i32, light: i32) -> i32 {
    let pick = |start: i32, end: i32| if is_from_start { end } else { start };
    // Through the rail that is met first, or through the one behind it too.
    let near = pick(at + light, at);
    let far = pick(at - light, at + 2 * light);
    let middle = pick(at, at + light);
    let is_crossing_double = same == 3 || other == 3;
    let thickest = same.max(other);
    let through_single = || across(thickest, at, light)[0].map_or(middle, |(start, end)| pick(start, end));
    if weight == 3 {
        match (same == 3, other == 3) {
            (true, _) => near,
            (false, true) => far,
            _ => through_single(),
        }
    } else if is_crossing_double {
        match (has_opposite, same == 3 && other == 3) {
            (true, _) => middle,
            (false, true) => near,
            (false, false) => far,
        }
    } else {
        through_single()
    }
}

fn lines(arms: u16, cell: CellPixels, rects: &mut Vec<Rect>) {
    let CellPixels { width, height, light } = cell;
    let [up, right, down, left] = [arms / 1000, arms / 100 % 10, arms / 10 % 10, arms % 10];
    let (x, y) = ((width - light) / 2, (height - light) / 2);
    // The rails of a double arm, each with the crossing arm on its own side first.
    let rails = |weight: u16, at: i32, a: u16, b: u16| {
        let [first, second] = across(weight, at, light);
        [first.map(|r| (r, a, b)), second.map(|r| (r, b, a))].into_iter().flatten()
    };
    for ((l, r), same, other) in rails(up, x, left, right) {
        rects.push([l, 0, r, reach(up, same, other, down != 0, true, y, light)]);
    }
    for ((l, r), same, other) in rails(down, x, left, right) {
        rects.push([l, reach(down, same, other, up != 0, false, y, light), r, height]);
    }
    for ((t, b), same, other) in rails(left, y, up, down) {
        rects.push([0, t, reach(left, same, other, right != 0, true, x, light), b]);
    }
    for ((t, b), same, other) in rails(right, y, up, down) {
        rects.push([reach(right, same, other, left != 0, false, x, light), t, width, b]);
    }
}

/// Two, three or four dashes a cell, half a gap at each end so that cells go on evenly.
fn dashes(n: u32, cell: CellPixels, rects: &mut Vec<Rect>) {
    let (count, at) = match n {
        0x2504..=0x2507 => (3, n - 0x2504),
        0x2508..=0x250B => (4, n - 0x2508),
        _ => (2, n - 0x254C),
    };
    let weight = if at % 2 == 1 { 2 } else { 1 };
    let is_upright = at >= 2;
    let (long, short) = if is_upright { (cell.height, cell.width) } else { (cell.width, cell.height) };
    let Some((a, b)) = across(weight, (short - cell.light) / 2, cell.light)[0] else { return };
    // Half of a dash and its gap, so that a gap shows at every size.
    let gap = (long / (count * 2)).max(1);
    for i in 0..count {
        let from = i * long / count + gap / 2;
        let to = ((i + 1) * long / count - (gap - gap / 2)).max(from + 1);
        rects.push(if is_upright { [a, from, b, to] } else { [from, a, to, b] });
    }
}

/// A rounded corner: a quarter ring between two straight ends, which meet the lines of the cells
/// around.
fn arc(n: u32, cell: CellPixels, rects: &mut Vec<Rect>, polygons: &mut Vec<Vec<[f32; 2]>>) {
    let CellPixels { width, height, light } = cell;
    // Which way the two ends go: ╭ right and down, ╮ left and down, ╯ left and up, ╰ right and up.
    let (dx, dy) = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)][(n - 0x256D) as usize];
    let (x, y) = ((width - light) / 2, (height - light) / 2);
    let half = light as f32 / 2.0;
    let (cx, cy) = (x as f32 + half, y as f32 + half);
    // The ring's middle radius, such that both of its ends are on a whole pixel.
    let room = (width.min(height) / 2) as f32;
    let end_x = (cx + dx * room).round().clamp(0.0, width as f32);
    let radius = (end_x - cx).abs();
    let end_y = (cy + dy * radius).round();
    let (ox, oy) = (cx + dx * radius, cy + dy * radius);
    const STEPS: u32 = 12;
    let point = |r: f32, step: u32| {
        let a = step as f32 / STEPS as f32 * FRAC_PI_2;
        [ox - dx * r * a.cos(), oy - dy * r * a.sin()]
    };
    let inner = (radius - half).max(0.0);
    let ring = (0..=STEPS).map(|s| point(radius + half, s)).chain((0..=STEPS).rev().map(|s| point(inner, s)));
    let mut ring: Vec<[f32; 2]> = ring.collect();
    ring.dedup();
    polygons.push(ring);
    let (end_x, end_y) = (end_x as i32, end_y as i32);
    let (top, bottom) = if dy > 0.0 { (end_y, height) } else { (0, end_y) };
    let (start, end) = if dx > 0.0 { (end_x, width) } else { (0, end_x) };
    rects.push([x, top, x + light, bottom]);
    rects.push([start, y, end, y + light]);
}

/// Corner to corner, a little past each so that one meets the next.
fn diagonals(n: u32, cell: CellPixels, polygons: &mut Vec<Vec<[f32; 2]>>) {
    let (w, h, t) = (cell.width as f32, cell.height as f32, cell.light as f32);
    let long = w.hypot(h);
    let mut line = |a: [f32; 2], b: [f32; 2]| {
        let (ux, uy) = ((b[0] - a[0]) / long, (b[1] - a[1]) / long);
        let (nx, ny) = (-uy * t / 2.0, ux * t / 2.0);
        let (a, b) = ([a[0] - ux * t / 2.0, a[1] - uy * t / 2.0], [b[0] + ux * t / 2.0, b[1] + uy * t / 2.0]);
        polygons.push(vec![[a[0] + nx, a[1] + ny], [b[0] + nx, b[1] + ny], [b[0] - nx, b[1] - ny], [a[0] - nx, a[1] - ny]]);
    };
    if n != 0x2572 {
        line([0.0, h], [w, 0.0]);
    }
    if n != 0x2571 {
        line([0.0, 0.0], [w, h]);
    }
}

fn blocks(n: u32, cell: CellPixels, rects: &mut Vec<Rect>) {
    let CellPixels { width: w, height: h, .. } = cell;
    // Where an eighth ends, from the left and from the top. Both halves of a cell use the same
    // place, so that they neither lap nor leave a gap.
    let x = |eighths: u32| (w * eighths as i32 + 4) / 8;
    let y = |eighths: u32| (h * eighths as i32 + 4) / 8;
    let (mx, my) = (x(4), y(4));
    match n {
        0x2580 => rects.push([0, 0, w, my]),
        0x2581..=0x2588 => rects.push([0, y(0x2588 - n).min(h - 1), w, h]),
        0x2589..=0x258F => rects.push([0, 0, x(0x2590 - n).max(1), h]),
        0x2590 => rects.push([mx, 0, w, h]),
        0x2594 => rects.push([0, 0, w, y(1).max(1)]),
        0x2595 => rects.push([x(7).min(w - 1), 0, w, h]),
        _ => {
            // Quadrants from U+2596: upper left 1, upper right 2, lower left 4, lower right 8.
            let which: u32 = [4, 8, 1, 13, 9, 7, 11, 2, 6, 14][(n - 0x2596) as usize];
            let quadrants = [[0, 0, mx, my], [mx, 0, w, my], [0, my, mx, h], [mx, my, w, h]];
            rects.extend(quadrants.into_iter().enumerate().filter(|(i, _)| which >> i & 1 == 1).map(|(_, r)| r));
        }
    }
}

/// Eight square dots, two across and four down, spaced evenly over the cells around too.
fn braille(dots: u32, cell: CellPixels, rects: &mut Vec<Rect>) {
    let CellPixels { width: w, height: h, .. } = cell;
    let side = ((w / 2).min(h / 4) / 2).max(1);
    let place = |i: i32, count: i32, long: i32| ((2 * i + 1) * long - side * 2 * count + count) / (2 * count);
    // The column and row of each bit.
    const AT: [(i32, i32); 8] = [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2), (0, 3), (1, 3)];
    for (bit, (column, row)) in AT.into_iter().enumerate() {
        if dots >> bit & 1 == 1 {
            let (x, y) = (place(column, 2, w), place(row, 4, h));
            rects.push([x, y, x + side, y + side]);
        }
    }
}

/// Two across and three down. The sixty codes leave out none, all, the left half and the right
/// half, which are other characters.
fn sextant(code: u32, cell: CellPixels, rects: &mut Vec<Rect>) {
    let CellPixels { width: w, height: h, .. } = cell;
    let mut which = code + 1;
    which += u32::from(which >= 21);
    which += u32::from(which >= 42);
    let (x, ys) = ((w + 1) / 2, [0, (h + 1) / 3, (2 * h + 1) / 3, h]);
    for i in 0..6 {
        if which >> i & 1 == 1 {
            let (left, right) = if i % 2 == 0 { (0, x) } else { (x, w) };
            rects.push([left, ys[i / 2], right, ys[i / 2 + 1]]);
        }
    }
}

/// U+E0B0 to U+E0B7: a wedge and a half round, filled or as a line, to the right and to the left.
fn prompt(n: u32, cell: CellPixels, polygons: &mut Vec<Vec<[f32; 2]>>) {
    let (w, h, t) = (cell.width as f32, cell.height as f32, cell.light as f32);
    let which = n - 0xE0B0;
    let is_round = which >= 4;
    let is_line = which % 2 == 1;
    let mut points: Vec<[f32; 2]> = if is_round {
        const STEPS: u32 = 24;
        let half = |rx: f32, ry: f32, step: u32| {
            let a = step as f32 / STEPS as f32 * PI;
            [rx * a.sin(), h / 2.0 - ry * a.cos()]
        };
        let outer = (0..=STEPS).map(|s| half(w, h / 2.0, s));
        if is_line {
            outer.chain((0..=STEPS).rev().map(|s| half(w - t, h / 2.0 - t, s))).collect()
        } else {
            outer.collect()
        }
    } else if is_line {
        let slope = w.hypot(h / 2.0);
        // How far the inner side is from the outer one, down the edge and back from the tip.
        let (dy, dx) = ((t * slope / w).min(h / 2.0), (t * slope / (h / 2.0)).min(w));
        vec![[0.0, 0.0], [w, h / 2.0], [0.0, h], [0.0, h - dy], [w - dx, h / 2.0], [0.0, dy]]
    } else {
        vec![[0.0, 0.0], [w, h / 2.0], [0.0, h]]
    };
    if which / 2 % 2 == 1 {
        points.iter_mut().for_each(|p| p[0] = w - p[0]);
    }
    polygons.push(points);
}

/// The rows as the terminal builds them, painted off screen by the renderer's CPU painter and
/// read by pixels.
#[cfg(test)]
mod pictures {
    use kit_core::terminal::engine::{CellStyle, CursorState, Row};
    use rune::render::cpu_boot::CpuPainter;
    use rune::{App, AppSpec, Env, GridRow, RendererKind, el, grid};

    use crate::terminal::{Metrics, metrics, row};

    use super::*;

    const SCALES: [f32; 4] = [1.0, 1.25, 1.5, 2.0];
    const SIZES: [f32; 3] = [9.0, 13.0, 24.0];

    #[derive(Default)]
    struct Shown {
        rows: Vec<Rc<GridRow>>,
        cell: [f32; 2],
        columns: u16,
    }

    fn view(s: &Shown, _cx: &mut rune::Cx<Shown>) -> rune::El {
        let ground = crate::paint::color(kit_core::terminal::palette::background(false));
        el().fill(ground).child(grid(s.columns, s.cell[0], s.cell[1], s.rows.clone()))
    }

    struct Picture {
        pixels: Vec<u8>,
        width: usize,
        /// A cell in device pixels.
        cell: (usize, usize),
    }

    impl Picture {
        fn at(&self, x: usize, y: usize) -> [u8; 4] {
            self.pixels[(y * self.width + x) * 4..][..4].try_into().unwrap()
        }
    }

    fn built(lines: &[&str], m: Metrics, cursor: Option<CursorState>) -> Vec<Rc<GridRow>> {
        lines
            .iter()
            .enumerate()
            .map(|(at, line)| {
                let mut cells = Row::default();
                line.chars().for_each(|c| cells.push((c != ' ').then_some(c), 1, CellStyle::default()));
                row(&cells, cursor.filter(|c| usize::from(c.row) == at), m, false, true)
            })
            .collect()
    }

    /// The monospace families that the lines are checked beside: the one of today, and Commit
    /// Mono (D492) where its file is in kit/fonts (T2934).
    fn fonts() -> &'static [String] {
        static FONTS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
        FONTS.get_or_init(|| {
            let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fonts/files");
            ["FiraCode-VF.ttf", "CommitMono-VF.ttf"]
                .iter()
                .filter_map(|file| std::fs::read(folder.join(file)).ok())
                .filter_map(|bytes| rune::text::add_font(bytes).into_iter().next().map(|f| f.to_string()))
                .collect()
        })
    }

    /// The lines at this size and scale, the rows made taller by `taller`, as with a font whose
    /// own lines are shorter than the row.
    fn paint(lines: &[&str], size: f32, scale: f32, taller: f32) -> Picture {
        paint_in(&fonts()[0], lines, size, scale, taller)
    }

    fn paint_in(font: &str, lines: &[&str], size: f32, scale: f32, taller: f32) -> Picture {
        rune::credentials::scoped_headless(|| {
            crate::paint::text_look();
            let columns = lines.iter().map(|l| l.chars().count()).max().unwrap() as u16;
            let mut spec = AppSpec::<Shown>::new("glyphs", (100.0, 100.0), Shown::default, view);
            spec.families.1 = Box::leak(format!("{font}, monospace").into_boxed_str());
            let mut rt = App::new(spec).presence_opt_in(true).headless_runtime((100.0, 100.0), Env::new(false, scale));
            rt.set_renderer_kind(RendererKind::Cpu);
            // A first frame, so that the font is measured as the runtime will draw it.
            rt.frame(0.0);
            let mut m = metrics(scale, Some(size));
            m.height = (m.height * scale * taller).round() / scale;
            let cell = ((m.width * scale).round() as usize, (m.height * scale).round() as usize);
            let (width, height) = (cell.0 * usize::from(columns), cell.1 * lines.len());
            let points = (width as f32 / scale, height as f32 / scale);
            rt.set_viewport(points, scale);
            let rows = built(lines, m, None);
            rt.update(move |s, _tx| *s = Shown { rows, cell: [m.width, m.height], columns });
            rt.frame(0.0);
            rt.frame(0.0);
            let mut pixels = vec![0; width * height * 4];
            CpuPainter::new(1).paint_runtime(&mut rt, (width as u32, height as u32), &mut pixels).expect("the CPU painter draws it");
            Picture { pixels, width, cell }
        })
    }

    /// The runs of ink from `from` to `to` along one line of pixels.
    fn runs(is_ink: impl Fn(usize) -> bool, from: usize, to: usize) -> Vec<(usize, usize)> {
        let mut runs: Vec<(usize, usize)> = Vec::new();
        for at in (from..to).filter(|&at| is_ink(at)) {
            match runs.last_mut() {
                Some((_, end)) if *end == at => *end += 1,
                _ => runs.push((at, at + 1)),
            }
        }
        runs
    }

    /// A table of three upright and three flat lines, the last row the full block that says what
    /// ink is.
    fn table(s: &str) -> [String; 6] {
        let c: Vec<char> = s.chars().collect();
        let [flat, up, tl, tm, tr, ml, mm, mr, bl, bm, br] = c[..] else { panic!("eleven characters") };
        let rule = |a: char, b: char, z: char| format!("{a}{flat}{flat}{flat}{b}{flat}{flat}{flat}{z}");
        let text = format!("{up}abc{up}def{up}");
        [rule(tl, tm, tr), text.clone(), rule(ml, mm, mr), text, rule(bl, bm, br), "█".to_owned()]
    }

    #[test]
    fn the_lines_of_a_table_are_unbroken_and_of_one_thickness() {
        for drawn in ["─│┌┬┐├┼┤└┴┘", "━┃┏┳┓┣╋┫┗┻┛", "═║╔╦╗╠╬╣╚╩╝"] {
            let lines = table(drawn);
            let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
            for size in SIZES {
                for scale in SCALES {
                    for (font, taller) in fonts().iter().flat_map(|f| [(f, 1.0), (f, 1.3)]) {
                        let said = format!("{drawn} at {size} points, scale {scale}, rows {taller}, {font}");
                        let p = paint_in(font, &lines, size, scale, taller);
                        let (w, h) = p.cell;
                        let ink = p.at(w / 2, 5 * h + h / 2);
                        let is_ink = |x, y| p.at(x, y) == ink;
                        let rails = if drawn.starts_with('═') { 2 } else { 1 };
                        // Across the upright lines in a row of text, across the flat ones between
                        // two upright lines.
                        let upright = [0, 4, 8].map(|c| runs(|x| is_ink(x, h + h / 2), c * w, (c + 1) * w));
                        let flat = [0, 2, 4].map(|r| runs(|y| is_ink(w + w / 2, y), r * h, (r + 1) * h));
                        let thick = upright[0][0].1 - upright[0][0].0;
                        for runs in upright.iter().chain(&flat) {
                            assert_eq!(runs.len(), rails, "{said}: {runs:?}");
                            for &(a, b) in runs {
                                assert_eq!(b - a, thick, "{said}: thickness");
                            }
                        }
                        // The same place in every cell.
                        for n in 0..3 {
                            assert_eq!(upright[n].iter().map(|r| r.0 % w).collect::<Vec<_>>(), upright[0].iter().map(|r| r.0 % w).collect::<Vec<_>>(), "{said}");
                            assert_eq!(flat[n].iter().map(|r| r.0 % h).collect::<Vec<_>>(), flat[0].iter().map(|r| r.0 % h).collect::<Vec<_>>(), "{said}");
                        }
                        // The outer lines go all the way round, and the inner ones of a single
                        // table go through.
                        let (left, top) = (upright[0][0], flat[0][0]);
                        let (right, bottom) = (*upright[2].last().unwrap(), *flat[2].last().unwrap());
                        for (a, b) in [left, right] {
                            for x in a..b {
                                let broken: Vec<usize> = (top.0..bottom.1).filter(|&y| !is_ink(x, y)).collect();
                                assert!(broken.is_empty(), "{said}: column {x} at {broken:?}");
                            }
                        }
                        for (a, b) in [top, bottom] {
                            for y in a..b {
                                let broken: Vec<usize> = (left.0..right.1).filter(|&x| !is_ink(x, y)).collect();
                                assert!(broken.is_empty(), "{said}: line {y} at {broken:?}");
                            }
                        }
                        if rails == 1 {
                            let (x, y) = (upright[1][0].0, flat[1][0].0);
                            assert!((top.0..bottom.1).all(|y| is_ink(x, y)) && (left.0..right.1).all(|x| is_ink(x, y)), "{said}: inner lines");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_rounded_box_and_its_sides_join() {
        for size in SIZES {
            for scale in SCALES {
                let p = paint(&["╭──╮", "│  │", "╰──╯", "█"], size, scale, 1.3);
                let (w, h) = p.cell;
                let (ink, ground) = (p.at(w / 2, 3 * h + h / 2), p.at(w + w / 2, h + h / 2));
                // Where the upright line is, the corners end in it, with no seam and no doubling.
                let (a, b) = runs(|x| p.at(x, h + h / 2) == ink, 0, w)[0];
                let (t, u) = runs(|y| p.at(w + w / 2, y) == ink, 0, h)[0];
                for x in a..b {
                    assert!((h - 1..=2 * h).all(|y| p.at(x, y) == ink), "{size} at {scale}: the left side");
                }
                for y in t..u {
                    assert!((w - 1..=3 * w).all(|x| p.at(x, y) == ink), "{size} at {scale}: the top");
                }
                // The corner itself is left out.
                assert_eq!(p.at(a, t), ground, "{size} at {scale}");
            }
        }
    }

    #[test]
    fn eighths_grow_shades_are_even_and_braille_is_dots() {
        for size in SIZES {
            for scale in SCALES {
                let p = paint(&["▁▂▃▄▅▆▇█", "▏▎▍▌▋▊▉█", "░░▒▒▓▓██", "⣿⠁⢀"], size, scale, 1.0);
                let (w, h) = p.cell;
                let ink = p.at(7 * w + w / 2, h / 2);
                let tall: Vec<usize> = (0..8).map(|c| (0..h).filter(|&y| p.at(c * w, y) == ink).count()).collect();
                let wide: Vec<usize> = (0..8).map(|c| (0..w).filter(|&x| p.at(c * w + x, h) == ink).count()).collect();
                for bar in [&tall, &wide] {
                    assert!(bar[0] > 0 && bar.windows(2).all(|p| p[0] <= p[1]), "{size} at {scale}: {bar:?}");
                }
                assert_eq!((tall[7], wide[7]), (h, w));
                // One color all over two cells, and each darker than the one before.
                let shade = [0, 2, 4, 6].map(|c| {
                    let first = p.at(c * w, 2 * h);
                    assert!((c * w..(c + 2) * w).all(|x| (2 * h..3 * h).all(|y| p.at(x, y) == first)), "{size} at {scale}: shade {c}");
                    u32::from(first[0]) + u32::from(first[1]) + u32::from(first[2])
                });
                assert!(shade.windows(2).all(|s| s[0] > s[1]), "{shade:?}");
                let dots = |c: usize| (c * w..(c + 1) * w).map(|x| runs(|y| p.at(x, y) == ink, 3 * h, 4 * h).len()).max().unwrap();
                assert_eq!((dots(0), dots(1), dots(2)), (4, 1, 1), "{size} at {scale}");
            }
        }
    }

    #[test]
    fn the_letters_beside_a_line_are_as_they_were() {
        for scale in SCALES {
            // Not a slant: it goes a little past its corners, to meet the next.
            let (with, without) = (paint(&["│Wg│", "▌Wg▒"], 13.0, scale, 1.0), paint(&[" Wg ", " Wg "], 13.0, scale, 1.0));
            let (w, h) = with.cell;
            for y in 0..h {
                for x in w..3 * w {
                    assert_eq!(with.at(x, y), without.at(x, y), "scale {scale}, {x} {y}");
                }
            }
        }
    }

    #[test]
    fn a_screen_reader_hears_the_characters_and_the_block_cursor_covers_one() {
        rune::credentials::scoped_headless(|| {
            let m = metrics(1.0, None);
            let cursor = CursorState { column: 1, row: 0, is_visible: true, ..CursorState::default() };
            let built = built(&["a│⣿"], m, Some(cursor));
            assert_eq!(built[0].reading_line_text(), Some("a│⣿"));
            assert_eq!(built[0].text(), "a  ");
            assert_eq!(built[0].fill_count(), 1);
        });
    }

    /// Every character, at every size and scale a view may have: its rectangles stay in the cell
    /// and never lie over one another, and a line reaches the cell's edges.
    #[test]
    fn every_character_fits_its_cell() {
        for size in 9..=24 {
            for scale in SCALES {
                let m = (size as f32 * 0.6 * scale).round();
                let cell = CellPixels::new(m / scale, (size as f32 * 1.35 * scale).round() / scale, size as f32, scale);
                let all = (0x2500..=0x259F).chain(0x2800..=0x28FF).chain(0xE0B0..=0xE0B7).chain(0x1FB00..=0x1FB3B);
                for c in all.map(|n| char::from_u32(n).unwrap()) {
                    assert!(is_ours(c));
                    let g = make(c, cell);
                    assert!(!g.rects.is_empty() || !g.polygons.is_empty() || c == '\u{2800}', "{c}");
                    for (i, &[l, t, r, b]) in g.rects.iter().enumerate() {
                        assert!(0 <= l && l < r && r <= cell.width && 0 <= t && t < b && b <= cell.height, "{c} at {size}, {scale}");
                        assert!(g.rects[..i].iter().all(|o| o[0] >= r || o[2] <= l || o[1] >= b || o[3] <= t), "{c} laps");
                    }
                }
                let spans = |c, horizontal: bool| {
                    let g = make(c, cell);
                    let (a, b) = if horizontal { (0, 2) } else { (1, 3) };
                    (g.rects.iter().map(|r| r[a]).min(), g.rects.iter().map(|r| r[b]).max())
                };
                assert_eq!(spans('─', true), (Some(0), Some(cell.width)));
                assert_eq!(spans('│', false), (Some(0), Some(cell.height)));
                assert_eq!(spans('┼', true), (Some(0), Some(cell.width)));
                assert_eq!(spans('┼', false), (Some(0), Some(cell.height)));
            }
        }
    }

    /// Not a check: what a screen of 200 by 50 costs on the CPU painter, of letters or of drawn
    /// characters (`KIT_FIGURE`), new at each frame and scrolled by a row.
    #[test]
    #[ignore = "figures, one screen a process"]
    fn figures_for_a_screen() {
        use std::time::Instant;

        let of = std::env::var("KIT_FIGURE").unwrap_or_else(|_| "letters".to_owned());
        let cycle: &str = match of.as_str() {
            "lines" => "─│┌┐└┘├┤┬┴┼╭╮╯╰━┃╋═║╬",
            "blocks" => "▁▂▃▄▅▆▇█▌▐▖▗▘▝▚▞",
            "shades" => "░▒▓",
            "braille" => "⣿⡷⢾⣇⣸⠿",
            "slants" => "╱╲╳╭╮╯╰",
            // Rules, as a program's frames and tables have them: mostly flat lines, some upright.
            "tables" => "───────┬───────│abcdefgh│",
            _ => "abcdefghijklmnopqrstuvwxyzABCDEFGH0123456789",
        };
        let letters: Vec<char> = cycle.chars().collect();
        let line = |at: usize| (0..200).map(|c| letters[(at * 7 + c) % letters.len()]).collect::<String>();
        let memory = || std::fs::read_to_string("/proc/self/statm").ok().and_then(|s| s.split(' ').nth(1)?.parse::<u64>().ok()).unwrap_or(0) * page() / 1024;
        fn page() -> u64 {
            std::process::Command::new("getconf").arg("PAGESIZE").output().ok().and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse().ok()).unwrap_or(4096)
        }
        rune::credentials::scoped_headless(|| {
            let font = fonts()[0].clone();
            crate::paint::text_look();
            let mut spec = AppSpec::<Shown>::new("figures", (100.0, 100.0), Shown::default, view);
            spec.families.1 = Box::leak(format!("{font}, monospace").into_boxed_str());
            let mut rt = App::new(spec).presence_opt_in(true).headless_runtime((100.0, 100.0), Env::new(false, 1.0));
            rt.set_renderer_kind(RendererKind::Cpu);
            rt.frame(0.0);
            let m = metrics(1.0, None);
            let (width, height) = ((m.width * 200.0) as u32, (m.height * 50.0) as u32);
            rt.set_viewport((width as f32, height as f32), 1.0);
            let mut painter = CpuPainter::new(1);
            let mut pixels = vec![0; (width * height * 4) as usize];
            let mut draw = |rt: &mut rune::Runtime<Shown>, rows: Vec<Rc<GridRow>>, at: f64| {
                rt.update(move |s, _tx| *s = Shown { rows, cell: [m.width, m.height], columns: 200 });
                rt.frame(at);
                painter.paint_runtime(rt, (width, height), &mut pixels).expect("drawn");
            };
            let before = memory();
            let screen = |from: usize| {
                let lines: Vec<String> = (from..from + 50).map(line).collect();
                built(&lines.iter().map(String::as_str).collect::<Vec<_>>(), m, None)
            };
            let median = |mut times: Vec<f64>| {
                times.sort_by(f64::total_cmp);
                times[times.len() / 2]
            };
            let new = median(
                (0..60)
                    .map(|n| {
                        let began = Instant::now();
                        draw(&mut rt, screen(n * 50), n as f64);
                        began.elapsed().as_secs_f64() * 1000.0
                    })
                    .collect(),
            );
            let mut rows = screen(0);
            let scrolled = median(
                (0..120)
                    .map(|n| {
                        let began = Instant::now();
                        rows.remove(0);
                        let added = line(50 + n);
                        rows.extend(built(&[added.as_str()], m, None));
                        draw(&mut rt, rows.clone(), 100.0 + n as f64);
                        began.elapsed().as_secs_f64() * 1000.0
                    })
                    .collect(),
            );
            println!("FIGURE {of}: {width}x{height}, new screen {new:.2} ms, scrolled {scrolled:.2} ms, {} KB more memory", memory().saturating_sub(before));
        });
    }

}
