//! An icon's drawing fitted to whole pixels, for a display at scale 1 (docs/icons-at-1x.md, the
//! owner's choice "Centered lines kept, soft", T041). There a 14 or 16 point icon has as many
//! device pixels, and the edges of its strokes fall between them and show soft. [`fit`] draws
//! the glyph anew for one size, in device pixels:
//!
//! - A stroke is a whole number of pixels wide, at least one.
//! - Every coordinate where a straight stem runs, a curve turns back or a line ends is moved to
//!   the nearest place where the stroke's edges fall on pixel edges (a 1 px stroke's center on
//!   a half pixel, a filled shape's edge on a whole one). Every other point moves in proportion
//!   between the two moved coordinates around it, one axis at a time, as a font's hinting does.
//! - A straight run on the glyph's center line stays there, at its own width: a 1 px line has no
//!   sharp place in the middle of an even number of pixels, so a plus stays centered and soft.
//! - Stems are placed from the center outward, and a glyph whose pixels mirror each other has one
//!   side placed and the other mirrored, so it stays symmetric.
//!
//! An outline without a straight stem (a circle, a check, a star) is not fitted: a whole-pixel
//! stroke only thins it. Nothing here knows a renderer or a scale: the backend asks for a fit
//! where it draws an icon at its own size at scale 1.

use crate::props::Glyph;

/// Past this many pixels a glyph is an illustration, with strokes many pixels wide.
const LARGEST: f32 = 256.0;

/// Path data longer than this is left as it was (renderers bound what they read).
const LONGEST: usize = 64 * 1024;

/// Within this many grid units of the center line, a stem is on it.
const CENTER: f64 = 0.1;

/// The shortest straight run, in pixels, that counts as a stem.
const STEM: f64 = 0.5;

/// Samples a pixel, on each axis, when a drawing's pixels are compared with their mirror's.
const SAMPLES: usize = 8;

/// One path of a fitted drawing, in device pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    /// The stroke's width, with round caps and joins; `None` for a filled path (non-zero winding).
    pub stroke: Option<f64>,
    pub path: String,
}

type Point = [f64; 2];

/// A coordinate, and the place it is moved to.
type Key = [f64; 2];

#[derive(Clone, Debug)]
struct Subpath {
    points: Vec<Point>,
    is_closed: bool,
}

impl Subpath {
    fn open(points: Vec<Point>) -> Self {
        Self { points, is_closed: false }
    }

    /// Its straight pieces, from each point to the next.
    fn segments(&self) -> impl Iterator<Item = (Point, Point)> + '_ {
        let n = self.points.len();
        let count = if self.is_closed { n } else { n.saturating_sub(1) };
        (0..count).map(move |k| (self.points[k], self.points[(k + 1) % n]))
    }
}

/// `glyph` drawn `size` device pixels across at scale 1, stroked `stroke` grid units wide or
/// filled: its paths, the thinnest stroke first. `None` when it is drawn as at any other scale.
pub fn fit(glyph: &Glyph, size: f32, stroke: f32, filled: bool) -> Option<Vec<Layer>> {
    // A drawing that is only filled has parts of two strengths that must stay together (a signal's
    // bars), and is not in the comparison the owner chose from.
    if size.fract() != 0.0 || !(1.0..=LARGEST).contains(&size) || stroke <= 0.0 || glyph.v == 0 || glyph.o.is_empty() {
        return None;
    }
    let is_filled = glyph.is_drawn_filled(filled);
    let data = if is_filled { glyph.f.as_deref()? } else { &glyph.o };
    if data.len() > LONGEST {
        return None;
    }
    let size = size as f64;
    let unit = size / glyph.v as f64;
    let mut subpaths = flatten(data)?;
    for p in subpaths.iter_mut().flat_map(|s| &mut s.points) {
        *p = p.map(|v| v * unit);
    }
    if !is_filled && !subpaths.iter().flat_map(Subpath::segments).any(|(a, b)| run(a, b, 0) || run(a, b, 1)) {
        return None;
    }
    let width = if is_filled { 0.0 } else { stroke as f64 * unit };
    let layers = layers(&fitted(subpaths, size, unit, width), is_filled);
    (layers.iter().map(|l| l.path.len()).sum::<usize>() <= LONGEST).then_some(layers)
}

/// Whether `a` to `b` runs straight along the other axis, at one place of `axis`, for a stem's
/// length.
fn run(a: Point, b: Point, axis: usize) -> bool {
    (a[axis] - b[axis]).abs() < 1e-4 && (a[1 - axis] - b[1 - axis]).abs() >= STEM
}

// ----- placing the stems -----

/// The pieces of a drawing `size` pixels across, fitted, each with its stroke's width (0: filled).
fn fitted(subpaths: Vec<Subpath>, size: f64, unit: f64, width: f64) -> Vec<(Subpath, f64)> {
    let center = size / 2.0;
    let near = CENTER * unit;
    let whole = if width == 0.0 { 0.0 } else { js_round(width).max(1.0) };
    let is_mirrored = mirrored(&subpaths, size as usize, width);
    let mut pieces: Vec<(Subpath, f64)> = Vec::new();
    for s in subpaths {
        if width == 0.0 {
            pieces.push((s, 0.0));
        } else {
            cut_at_center(s, center, near, &mut |s, is_center| pieces.push((s, if is_center { width } else { whole })));
        }
    }
    let keys = [0, 1].map(|axis| {
        // Where a straight run lies, its own stroke says which places are sharp: the end of a
        // wider piece at the height of a thinner edge must not move that edge.
        let runs: Vec<Key> = pieces
            .iter()
            .flat_map(|(s, w)| s.segments().filter(|(a, b)| run(*a, *b, axis)).map(|(a, _)| [a[axis], offset(*w)]))
            .collect();
        let stems: Vec<Key> = pieces
            .iter()
            .flat_map(|(s, w)| stems(s, axis).into_iter().map(|x| (x, offset(*w))))
            .map(|(x, own)| [x, runs.iter().find(|r| (r[0] - x).abs() < 0.05).map_or(own, |r| r[1])])
            .collect();
        keys(&stems, center, near, is_mirrored[axis])
    });
    for p in pieces.iter_mut().flat_map(|(s, _)| &mut s.points) {
        *p = [warp(&keys[0], p[0]), warp(&keys[1], p[1])];
    }
    pieces
}

/// How far past a whole pixel a stem lies when its stroke's edges are sharp.
fn offset(width: f64) -> f64 {
    if js_round(width) % 2.0 == 1.0 { 0.5 } else { 0.0 }
}

/// Half away from zero for what is above it, as the comparison's model rounds.
fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// Where stems run, curves turn back and lines end, along `axis`.
fn stems(s: &Subpath, axis: usize) -> Vec<f64> {
    let (points, n) = (&s.points, s.points.len());
    let mut out = Vec::new();
    for k in 0..n {
        let at = points[k][axis];
        let previous = if k > 0 { Some(points[k - 1]) } else { s.is_closed.then(|| points[n - 1]) };
        let next = if k + 1 < n { Some(points[k + 1]) } else { s.is_closed.then(|| points[0]) };
        if next.is_some_and(|next| run(points[k], next, axis)) {
            out.push(at);
        }
        match (previous, next) {
            (Some(p), Some(q)) => {
                if (at - p[axis]) * (q[axis] - at) < -1e-9 {
                    out.push(at);
                }
            }
            _ => out.push(at),
        }
    }
    out
}

/// The place of each stem (`[coordinate, offset]`), from the center outward. A stem on the center
/// stays. When the drawing `is_mirrored`, both sides' stems are placed as one and mirrored: the
/// two halves of a symmetric glyph are often drawn with different commands.
fn keys(stems: &[Key], center: f64, near: f64, is_mirrored: bool) -> Vec<Key> {
    let is_held = stems.iter().any(|s| (s[0] - center).abs() <= near);
    let (left, right) = if is_mirrored {
        let folded: Vec<Key> = stems.iter().map(|&[x, o]| [if x < center { 2.0 * center - x } else { x }, o]).collect();
        let right = side(&folded, center, near, is_held, 1.0);
        (right.iter().map(|k| k.map(|v| 2.0 * center - v)).collect(), right)
    } else {
        (side(stems, center, near, is_held, -1.0), side(stems, center, near, is_held, 1.0))
    };
    left.into_iter().rev().chain(is_held.then_some([center, center])).chain(right).collect()
}

/// The stems on one side of the center (`way` 1: past it, -1: before it), placed outward, in order
/// and never two on one place that were most of a pixel apart.
fn side(stems: &[Key], center: f64, near: f64, is_held: bool, way: f64) -> Vec<Key> {
    let mut stems: Vec<Key> = stems.iter().copied().filter(|s| way * (s[0] - center) > near).collect();
    stems.sort_by(|a, b| (way * (a[0] - b[0])).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut keys = Vec::new();
    let mut last = is_held.then_some([center, center]);
    for [x, offset] in stems {
        let mut place = sharp(x, offset, center);
        if let Some([from, to]) = last {
            if way * (x - from) < 0.05 {
                continue;
            }
            if way * (place - to) <= 0.0 {
                place = if way * (x - from) >= 0.75 { to + way } else { to };
            }
        }
        last = Some([x, place]);
        keys.push([x, place]);
    }
    keys
}

/// The nearest place `offset` past a whole pixel. Between two, the one further from the center:
/// toward it, two stems on either side would become one.
fn sharp(x: f64, offset: f64, center: f64) -> f64 {
    let low = (x - offset).floor() + offset;
    let high = low + 1.0;
    let is_low = if ((x - low) - (high - x)).abs() < 1e-6 {
        (low - center).abs() >= (high - center).abs()
    } else {
        x - low < high - x
    };
    if is_low { low } else { high }
}

/// Where a coordinate goes: in proportion between the two keys around it, and past the last one
/// as far as that one moved.
fn warp(keys: &[Key], v: f64) -> f64 {
    let (Some(first), Some(last)) = (keys.first(), keys.last()) else { return v };
    if v <= first[0] {
        return v + first[1] - first[0];
    }
    if v >= last[0] {
        return v + last[1] - last[0];
    }
    let above = keys.partition_point(|k| k[0] < v).max(1);
    let ([from, to], [from_next, to_next]) = (keys[above - 1], keys[above]);
    to + (v - from) * (to_next - to) / (from_next - from)
}

/// A subpath cut where it enters and leaves a straight run on a center line, so that only the run
/// keeps its own width. The pieces meet end to end, with round ends.
fn cut_at_center(s: Subpath, center: f64, near: f64, piece: &mut impl FnMut(Subpath, bool)) {
    let on: Vec<bool> = s
        .segments()
        .map(|(a, b)| (0..2).any(|axis| run(a, b, axis) && (a[axis] - center).abs() <= near))
        .collect();
    if on.iter().all(|&o| o == on[0]) {
        let is_center = on.first().copied().unwrap_or(false);
        return piece(s, is_center);
    }
    let count = on.len();
    // A closed subpath is cut from a place where it changes.
    let start = if s.is_closed { (0..count).find(|&k| on[k] != on[(k + count - 1) % count]).unwrap_or(0) } else { 0 };
    let mut points: Vec<Point> = Vec::new();
    for j in 0..count {
        let k = (start + j) % count;
        if j > 0 && on[k] != on[(k + count - 1) % count] {
            piece(Subpath::open(std::mem::take(&mut points)), !on[k]);
        }
        if points.is_empty() {
            points.push(s.points[k]);
        }
        points.push(s.points[(k + 1) % s.points.len()]);
    }
    piece(Subpath::open(points), on[(start + count - 1) % count]);
}

/// The pieces as path data, one path a width.
fn layers(pieces: &[(Subpath, f64)], is_filled: bool) -> Vec<Layer> {
    let mut widths: Vec<f64> = pieces.iter().map(|p| p.1).collect();
    widths.sort_by(f64::total_cmp);
    widths.dedup();
    let round = |v: f64| js_round(v * 1000.0) / 1000.0 + 0.0;
    widths
        .into_iter()
        .map(|width| {
            let mut path = String::new();
            for (s, _) in pieces.iter().filter(|p| p.1 == width) {
                for (k, p) in s.points.iter().enumerate() {
                    path += match k {
                        0 if path.is_empty() => "M",
                        0 => " M",
                        _ => "L",
                    };
                    path += &format!("{} {}", round(p[0]), round(p[1]));
                }
                if s.is_closed {
                    path.push('Z');
                }
            }
            Layer { stroke: (!is_filled).then_some(width), path }
        })
        .collect()
}

// ----- whether a drawing mirrors itself -----

/// Whether the drawing's pixels mirror each other left to right, and top to bottom: every pixel's
/// coverage within one sample of its mirror's. The pixels decide, not the path: a symmetric
/// glyph's two halves are often drawn with different commands.
fn mirrored(subpaths: &[Subpath], size: usize, width: f64) -> [bool; 2] {
    let covered = coverage(subpaths, size, width);
    let same = |other: fn(usize, usize, usize) -> usize| {
        (0..size * size).all(|i| covered[i].abs_diff(covered[other(i % size, i / size, size)]) <= 1)
    };
    [same(|x, y, n| y * n + n - 1 - x), same(|x, y, n| (n - 1 - y) * n + x)]
}

/// How many of each pixel's samples the drawing covers, row by row.
fn coverage(subpaths: &[Subpath], size: usize, width: f64) -> Vec<u32> {
    let mut hits = Samples::new(size);
    if width == 0.0 {
        fill(subpaths, &mut hits);
    } else {
        for s in subpaths {
            if let [only] = s.points[..] {
                stroke_segment(only, only, width / 2.0, &mut hits);
            }
            for (a, b) in s.segments() {
                stroke_segment(a, b, width / 2.0, &mut hits);
            }
        }
    }
    hits.per_pixel(size)
}

/// A bit a sample, a whole number of words a row.
struct Samples {
    side: usize,
    words: usize,
    bits: Vec<u64>,
}

impl Samples {
    fn new(size: usize) -> Self {
        let side = size * SAMPLES;
        let words = side.div_ceil(64);
        Self { side, words, bits: vec![0; words * side] }
    }

    /// Covers `from` to `to`, both included, of a row; what lies outside the drawing is dropped.
    fn cover(&mut self, row: usize, from: f64, to: f64) {
        let (from, to) = (from.max(0.0), to.min(self.side as f64 - 1.0));
        if from > to {
            return;
        }
        let (from, to) = (from as usize, to as usize);
        for word in from / 64..=to / 64 {
            let low = if word == from / 64 { from % 64 } else { 0 };
            let high = if word == to / 64 { to % 64 } else { 63 };
            self.bits[row * self.words + word] |= (u64::MAX >> (63 - (high - low))) << low;
        }
    }

    fn per_pixel(&self, size: usize) -> Vec<u32> {
        let mut out = vec![0; size * size];
        for row in 0..self.side {
            for x in 0..size {
                let at = x * SAMPLES;
                let bits = (self.bits[row * self.words + at / 64] >> (at % 64)) & ((1 << SAMPLES) - 1);
                out[row / SAMPLES * size + x] += bits.count_ones();
            }
        }
        out
    }
}

/// The samples within `radius` of the line from `a` to `b`: on each row, one run of them.
fn stroke_segment(a: Point, b: Point, radius: f64, hits: &mut Samples) {
    let scale = SAMPLES as f64;
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length = dx * dx + dy * dy;
    let is_hit = |column: f64, y: f64| {
        let x = (column + 0.5) / scale;
        let t = if length > 0.0 { (((x - a[0]) * dx + (y - a[1]) * dy) / length).clamp(0.0, 1.0) } else { 0.0 };
        let (ex, ey) = (a[0] + t * dx - x, a[1] + t * dy - y);
        ex * ex + ey * ey <= radius * radius
    };
    let side = if length > 0.0 { radius / length.sqrt() } else { 0.0 };
    let (nx, ny) = (-dy * side, dx * side);
    let corners = [[a[0] + nx, a[1] + ny], [b[0] + nx, b[1] + ny], [b[0] - nx, b[1] - ny], [a[0] - nx, a[1] - ny]];
    let first = ((a[1].min(b[1]) - radius) * scale).floor().max(0.0) as usize;
    let last = ((a[1].max(b[1]) + radius) * scale).ceil().clamp(0.0, hits.side as f64 - 1.0) as usize;
    for row in first..=last {
        let y = (row as f64 + 0.5) / scale;
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        let mut reach = |x: f64| (low, high) = (low.min(x), high.max(x));
        for end in [a, b] {
            let half = radius * radius - (y - end[1]) * (y - end[1]);
            if half >= 0.0 {
                reach(end[0] - half.sqrt());
                reach(end[0] + half.sqrt());
            }
        }
        for k in 0..4 {
            let (p, q) = (corners[k], corners[(k + 1) % 4]);
            if (p[1] <= y) != (q[1] <= y) {
                reach(p[0] + (y - p[1]) * (q[0] - p[0]) / (q[1] - p[1]));
            }
        }
        if low > high {
            continue;
        }
        // The run's ends to the sample: rounding may put an end on either side of one.
        let (mut from, mut to) = ((low * scale - 0.5).ceil() - 1.0, (high * scale - 0.5).floor() + 1.0);
        while from <= to && !is_hit(from, y) {
            from += 1.0;
        }
        while to >= from && !is_hit(to, y) {
            to -= 1.0;
        }
        hits.cover(row, from, to);
    }
}

/// The samples inside the subpaths, by non-zero winding.
fn fill(subpaths: &[Subpath], hits: &mut Samples) {
    let scale = SAMPLES as f64;
    let mut crossings: Vec<(f64, i32)> = Vec::new();
    for row in 0..hits.side {
        let y = (row as f64 + 0.5) / scale;
        crossings.clear();
        for s in subpaths {
            let n = s.points.len();
            for k in 0..n {
                let (a, b) = (s.points[k], s.points[(k + 1) % n]);
                if (a[1] <= y) != (b[1] <= y) {
                    crossings.push((a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1]), if b[1] > a[1] { 1 } else { -1 }));
                }
            }
        }
        crossings.sort_by(|p, q| p.0.partial_cmp(&q.0).unwrap_or(std::cmp::Ordering::Equal));
        let mut winding = 0;
        for pair in crossings.windows(2) {
            winding += pair[0].1;
            if winding != 0 {
                hits.cover(row, (pair[0].0 * scale - 0.5).ceil(), (pair[1].0 * scale - 0.5).floor());
            }
        }
    }
}

// ----- path data to straight pieces -----

/// SVG path data as points joined by straight lines, in its own units. `None` for data that does
/// not read.
fn flatten(data: &str) -> Option<Vec<Subpath>> {
    let mut read = Reader { data: data.as_bytes(), at: 0 };
    let mut out: Vec<Subpath> = Vec::new();
    // Whether the last subpath is still being drawn; after it is closed, the next line starts one.
    let mut is_drawing = false;
    let (mut p, mut start): (Point, Point) = ([0.0; 2], [0.0; 2]);
    // The last curve's control point and its kind, which a smooth curve goes on from.
    let mut control: Option<(char, Point)> = None;
    let mut command = ' ';
    while read.more() {
        match read.command() {
            Some(c) => command = c,
            None => match command {
                'M' => command = 'L',
                'm' => command = 'l',
                ' ' | 'Z' | 'z' => return None,
                _ => {}
            },
        }
        let from = if command.is_ascii_lowercase() { p } else { [0.0; 2] };
        let kind = command.to_ascii_uppercase();
        if !is_drawing && !matches!(kind, 'M' | 'Z') {
            out.push(Subpath::open(vec![p]));
            is_drawing = true;
        }
        let mut next_control = None;
        match kind {
            'M' => {
                p = read.point(from)?;
                start = p;
                out.push(Subpath::open(vec![p]));
                is_drawing = true;
            }
            'Z' => {
                if is_drawing {
                    out.last_mut()?.is_closed = true;
                }
                is_drawing = false;
                p = start;
            }
            'L' | 'H' | 'V' => {
                p = match kind {
                    'L' => read.point(from)?,
                    'H' => [from[0] + read.number()?, p[1]],
                    _ => [p[0], from[1] + read.number()?],
                };
                out.last_mut()?.points.push(p);
            }
            'C' | 'S' | 'Q' | 'T' => {
                let family = if matches!(kind, 'C' | 'S') { 'C' } else { 'Q' };
                let first = match (kind, control) {
                    ('C' | 'Q', _) => read.point(from)?,
                    (_, Some((of, c))) if of == family => [2.0 * p[0] - c[0], 2.0 * p[1] - c[1]],
                    _ => p,
                };
                let second = if family == 'C' { read.point(from)? } else { first };
                let end = read.point(from)?;
                let points = &mut out.last_mut()?.points;
                if family == 'C' {
                    cubic(points, p, first, second, end);
                } else {
                    let toward = |of: Point| [0, 1].map(|k| of[k] + 2.0 / 3.0 * (first[k] - of[k]));
                    cubic(points, p, toward(p), toward(end), end);
                }
                next_control = Some((family, second));
                p = end;
            }
            'A' => {
                let (radii, turn) = ([read.number()?, read.number()?], read.number()?);
                let (is_large, is_sweep) = (read.flag()?, read.flag()?);
                let end = read.point(from)?;
                arc(&mut out.last_mut()?.points, p, radii, turn, is_large, is_sweep, end);
                p = end;
            }
            _ => return None,
        }
        control = next_control;
    }
    out.iter().flat_map(|s| &s.points).flatten().all(|v| v.abs() < 1e6).then_some(out)
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    /// Whether anything is left after the separators here.
    fn more(&mut self) -> bool {
        while self.data.get(self.at).is_some_and(|c| c.is_ascii_whitespace() || *c == b',') {
            self.at += 1;
        }
        self.at < self.data.len()
    }

    fn command(&mut self) -> Option<char> {
        let c = *self.data.get(self.at)?;
        c.is_ascii_alphabetic().then(|| {
            self.at += 1;
            c as char
        })
    }

    fn number(&mut self) -> Option<f64> {
        self.more();
        let start = self.at;
        let digits = |r: &mut Self| {
            let from = r.at;
            while r.data.get(r.at).is_some_and(u8::is_ascii_digit) {
                r.at += 1;
            }
            r.at > from
        };
        let sign = |r: &mut Self| r.at += usize::from(matches!(r.data.get(r.at), Some(b'+' | b'-')));
        sign(self);
        digits(self);
        if self.data.get(self.at) == Some(&b'.') {
            self.at += 1;
            digits(self);
        }
        if matches!(self.data.get(self.at), Some(b'e' | b'E')) {
            let before = self.at;
            self.at += 1;
            sign(self);
            if !digits(self) {
                self.at = before;
            }
        }
        std::str::from_utf8(&self.data[start..self.at]).ok()?.parse().ok()
    }

    /// An arc's flag: one digit, which the next number may follow at once.
    fn flag(&mut self) -> Option<bool> {
        self.more();
        let c = *self.data.get(self.at)?;
        self.at += 1;
        matches!(c, b'0' | b'1').then_some(c == b'1')
    }

    fn point(&mut self, from: Point) -> Option<Point> {
        Some([from[0] + self.number()?, from[1] + self.number()?])
    }
}

/// How many straight pieces draw a curve about `length` units long: no piece strays from it by
/// more than a hundredth of a unit.
fn pieces(length: f64) -> usize {
    (length * 4.0).ceil().clamp(4.0, 64.0) as usize
}

fn cubic(out: &mut Vec<Point>, a: Point, b: Point, c: Point, d: Point) {
    let far = |p: Point, q: Point| (q[0] - p[0]).hypot(q[1] - p[1]);
    let n = pieces(far(a, b) + far(b, c) + far(c, d));
    out.extend((1..=n).map(|k| {
        let t = k as f64 / n as f64;
        let u = 1.0 - t;
        [0, 1].map(|i| u * u * u * a[i] + 3.0 * u * u * t * b[i] + 3.0 * u * t * t * c[i] + t * t * t * d[i])
    }));
}

/// An arc as SVG's implementation notes turn it from its ends to its center, with a point at every
/// quarter turn, so that a circle's sides are points.
fn arc(out: &mut Vec<Point>, a: Point, radii: Point, turn: f64, is_large: bool, is_sweep: bool, b: Point) {
    use std::f64::consts::{FRAC_PI_2, PI};
    let [mut rx, mut ry] = radii.map(f64::abs);
    if rx == 0.0 || ry == 0.0 || a == b {
        return out.push(b);
    }
    let (sin, cos) = (turn * PI / 180.0).sin_cos();
    let (dx, dy) = ((a[0] - b[0]) / 2.0, (a[1] - b[1]) / 2.0);
    let (x, y) = (cos * dx + sin * dy, -sin * dx + cos * dy);
    let short = x * x / (rx * rx) + y * y / (ry * ry);
    if short > 1.0 {
        (rx, ry) = (rx * short.sqrt(), ry * short.sqrt());
    }
    let over = rx * rx * ry * ry - rx * rx * y * y - ry * ry * x * x;
    let under = rx * rx * y * y + ry * ry * x * x;
    let k = (if is_large == is_sweep { -1.0 } else { 1.0 }) * (over / under).max(0.0).sqrt();
    let (mx, my) = (k * rx * y / ry, -k * ry * x / rx);
    let center = [cos * mx - sin * my + (a[0] + b[0]) / 2.0, sin * mx + cos * my + (a[1] + b[1]) / 2.0];
    let angle = |ux: f64, uy: f64, vx: f64, vy: f64| (ux * vy - uy * vx).atan2(ux * vx + uy * vy);
    let (ux, uy) = ((x - mx) / rx, (y - my) / ry);
    let from = angle(1.0, 0.0, ux, uy);
    let mut by = angle(ux, uy, (-x - mx) / rx, (-y - my) / ry);
    if !is_sweep && by > 0.0 {
        by -= 2.0 * PI;
    }
    if is_sweep && by < 0.0 {
        by += 2.0 * PI;
    }
    let n = pieces(by.abs() * rx.max(ry));
    let mut parts: Vec<f64> = (1..n).map(|k| k as f64 / n as f64).collect();
    let (low, high) = (from.min(from + by), from.max(from + by));
    let mut quarter = (low / FRAC_PI_2).ceil();
    while quarter * FRAC_PI_2 < high {
        let part = (quarter * FRAC_PI_2 - from) / by;
        if part > 1e-6 && part < 1.0 - 1e-6 {
            parts.push(part);
        }
        quarter += 1.0;
    }
    parts.sort_by(f64::total_cmp);
    parts.dedup();
    out.extend(parts.into_iter().map(|part| {
        let (sin_t, cos_t) = (from + part * by).sin_cos();
        let (ex, ey) = (rx * cos_t, ry * sin_t);
        [cos * ex - sin * ey + center[0], sin * ex + cos * ey + center[1]]
    }));
    out.push(b);
}
