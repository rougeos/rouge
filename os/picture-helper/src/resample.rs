//! Making a picture smaller (each new pixel the average of what it covers) or larger (straight
//! lines between pixels), with the colors weighted by their alpha.

/// The part of the source that is shown, in its pixels.
#[derive(Clone, Copy)]
pub struct Window {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Window {
    /// The middle of a source: the part `shown` of each side.
    pub fn center(source: (u32, u32), shown: (f64, f64)) -> Window {
        let (width, height) = (source.0 as f64 * shown.0, source.1 as f64 * shown.1);
        Window { x: (source.0 as f64 - width) / 2.0, y: (source.1 as f64 - height) / 2.0, width, height }
    }
}

/// The weights of a pixel add up to `ONE`. It is as large as the sums have room for: 65,025, the
/// most of a color times its alpha, times this and a half more is under 2^32.
const BITS: u32 = 16;
const ONE: u32 = 1 << BITS;

/// For each new pixel along one side, the first old one it takes from and the weights from there.
struct Axis {
    first: Vec<usize>,
    weights: Vec<Vec<u32>>,
}

impl Axis {
    fn new(source: usize, from: f64, span: f64, out: usize) -> Axis {
        let step = span / out as f64;
        let mut axis = Axis { first: Vec::with_capacity(out), weights: Vec::with_capacity(out) };
        for i in 0..out {
            // Smaller: what [a, b) covers. Larger: the two nearest centers.
            let (a, b) = match step >= 1.0 {
                true => (from + i as f64 * step, from + (i + 1) as f64 * step),
                false => {
                    let c = from + (i as f64 + 0.5) * step;
                    (c - 0.5, c + 0.5)
                }
            };
            let last = source as i64 - 1;
            let (lo, hi) = ((a + 1e-6).floor() as i64, ((b - 1e-6).ceil() as i64 - 1));
            let first = lo.clamp(0, last);
            let mut w = vec![0u32; (hi.clamp(0, last) - first + 1).max(1) as usize];
            // Each weight is the step between two rounded sums, so that together they are exact.
            let upto = |edge: f64| ((edge.clamp(a, b) - a) / (b - a) * ONE as f64).round() as u32;
            for p in lo..=hi {
                // Past the edge, the edge's own pixel counts again.
                let part = if p == hi { ONE } else { upto(p as f64 + 1.0) } - if p == lo { 0 } else { upto(p as f64) };
                w[(p.clamp(0, last) - first) as usize] += part;
            }
            axis.first.push(first as usize);
            axis.weights.push(w);
        }
        axis
    }
}

/// `source`: rows of `stride` bytes, `width` by `height` pixels of red, green, blue and alpha.
/// `out`: `ow` by `oh` of the same, without gaps.
pub fn resample(source: &[u8], stride: usize, (width, height): (u32, u32), window: Window, out: &mut [u8], (ow, oh): (u32, u32)) {
    let across = Axis::new(width as usize, window.x, window.width, ow as usize);
    let down = Axis::new(height as usize, window.y, window.height, oh as usize);
    // The columns the window needs, and the first byte of them in a row.
    let left = across.first[0];
    let right = across.first.iter().zip(&across.weights).map(|(f, w)| f + w.len()).max().unwrap();
    let mut line = vec![0u16; (right - left) * 4];
    let mut sums = vec![0u32; line.len()];
    for (y, row) in out.chunks_exact_mut(ow as usize * 4).enumerate() {
        sums.fill(ONE / 2);
        for (k, weight) in down.weights[y].iter().enumerate() {
            let from = (down.first[y] + k) * stride;
            // Colors times alpha, and alpha times 255: all on one scale of 0 to 65,025.
            for (v, p) in line.chunks_exact_mut(4).zip(source[from + left * 4..from + right * 4].chunks_exact(4)) {
                let a = p[3] as u16;
                (v[0], v[1], v[2], v[3]) = (p[0] as u16 * a, p[1] as u16 * a, p[2] as u16 * a, a * 255);
            }
            for (s, v) in sums.iter_mut().zip(&line) {
                *s += *v as u32 * weight;
            }
        }
        for (x, pixel) in row.chunks_exact_mut(4).enumerate() {
            let mut p = [ONE / 2; 4];
            let from = (across.first[x] - left) * 4;
            for (weight, s) in across.weights[x].iter().zip(sums[from..].chunks_exact(4)) {
                for c in 0..4 {
                    p[c] += (s[c] >> BITS) * weight;
                }
            }
            let [r, g, b, a] = p.map(|v| v >> BITS);
            let color = match a {
                0 => [0; 3],
                65_025 => [r, g, b].map(|c| ((c + 127) / 255) as u8),
                _ => [r, g, b].map(|c| ((c * 255 + a / 2) / a).min(255) as u8),
            };
            pixel.copy_from_slice(&[color[0], color[1], color[2], ((a + 127) / 255) as u8]);
        }
    }
}

/// Turns `source` (`width` by `height`, without gaps) upright into `out`, by the number a camera
/// writes: 1 is upright, 5 to 8 lie on their side.
pub fn upright(source: &[u8], width: u32, height: u32, orientation: u8, out: &mut [u8]) {
    let (w, h) = (width as usize, height as usize);
    let (ow, oh) = if orientation >= 5 { (h, w) } else { (w, h) };
    for y in 0..oh {
        for x in 0..ow {
            let (sx, sy) = match orientation {
                2 => (w - 1 - x, y),
                3 => (w - 1 - x, h - 1 - y),
                4 => (x, h - 1 - y),
                5 => (y, x),
                6 => (y, h - 1 - x),
                7 => (w - 1 - y, h - 1 - x),
                8 => (w - 1 - y, x),
                _ => (x, y),
            };
            let (to, from) = ((y * ow + x) * 4, (sy * w + sx) * 4);
            out[to..to + 4].copy_from_slice(&source[from..from + 4]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn whole(w: u32, h: u32) -> Window {
        Window::center((w, h), (1.0, 1.0))
    }

    fn noise(n: usize) -> Vec<u8> {
        let mut x = 7u32;
        let next = |_| {
            x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (x >> 16) as u8
        };
        (0..n).map(next).collect()
    }

    #[test]
    fn the_same_size_changes_nothing() {
        let source = noise(31 * 17 * 4);
        let mut out = vec![0; source.len()];
        resample(&source, 31 * 4, (31, 17), whole(31, 17), &mut out, (31, 17));
        for (a, b) in source.chunks(4).zip(out.chunks(4)) {
            // What cannot be seen has no color.
            assert_eq!(if a[3] == 0 { &[0; 4] } else { a }, b);
        }
    }

    #[test]
    fn smaller_is_the_average() {
        // Two rows of four, with a gap after each: black and white columns, then a half-clear red.
        let row = [[0, 0, 0, 255], [255, 255, 255, 255], [200, 0, 0, 255], [0, 250, 0, 0]].concat();
        let source = [row.clone(), vec![9; 8], row, vec![9; 8]].concat();
        let mut out = vec![0; 8];
        resample(&source, 24, (4, 2), whole(4, 2), &mut out, (2, 1));
        assert_eq!(out, [128, 128, 128, 255, 200, 0, 0, 128]);
    }

    #[test]
    fn a_flat_picture_stays_flat_at_any_size() {
        let source = [10, 200, 255, 255].repeat(37 * 23);
        for (ow, oh) in [(1, 1), (5, 3), (36, 22), (37, 23), (100, 100), (3, 200)] {
            for shown in [(1.0, 1.0), (0.5, 1.0 / 3.0)] {
                let mut out = vec![0; (ow * oh * 4) as usize];
                resample(&source, 37 * 4, (37, 23), Window::center((37, 23), shown), &mut out, (ow, oh));
                assert!(out.chunks(4).all(|p| p == [10, 200, 255, 255]), "{ow}x{oh}: {:?}", &out[..4]);
            }
        }
    }

    #[test]
    fn a_very_long_picture_becomes_one_pixel() {
        let source = [10, 200, 255, 255].repeat(32_768);
        let mut out = vec![0; 4];
        resample(&source, source.len(), (32_768, 1), whole(32_768, 1), &mut out, (1, 1));
        assert_eq!(out, [10, 200, 255, 255]);
    }

    #[test]
    fn no_pixel_of_a_long_row_is_lost() {
        for first in [0, 255] {
            let source: Vec<u8> = (0..32_768).flat_map(|x| [if x % 2 == 0 { first } else { 255 - first }; 3].into_iter().chain([255])).collect();
            let mut out = vec![0; 4];
            resample(&source, source.len(), (32_768, 1), whole(32_768, 1), &mut out, (1, 1));
            assert!(out[..3].iter().all(|c| (127..=128).contains(c)) && out[3] == 255, "{first} first: {out:?}");
        }
    }

    #[test]
    fn a_cut_keeps_the_pictures_shape() {
        for (w, h, ask) in [(1024, 8, 1024), (8, 1024, 1024), (3, 2, 1), (32_768, 1, 5792)] {
            let p = crate::size::plan(crate::size::Ask::Fill(ask, ask), w as f64, h as f64, false).unwrap();
            let (cut, square) = (Window::center((w, h), p.shown), w.min(h) as f64);
            assert!((cut.width - square).abs() < 1e-9 && (cut.height - square).abs() < 1e-9, "{w} by {h}");
        }
    }

    #[test]
    fn a_crop_is_taken_from_the_center() {
        let source: Vec<u8> = (0..6).flat_map(|x| [x * 10, 0, 0, 255]).collect();
        let mut out = vec![0; 8];
        resample(&source, 24, (6, 1), Window::center((6, 1), (1.0 / 3.0, 1.0)), &mut out, (2, 1));
        assert_eq!(out, [20, 0, 0, 255, 30, 0, 0, 255]);
    }

    #[test]
    fn every_orientation() {
        // 1 2 3 / 4 5 6, as red.
        let source: Vec<u8> = (1..=6).flat_map(|n| [n, 0, 0, 255]).collect();
        let want: [[u8; 6]; 8] = [
            [1, 2, 3, 4, 5, 6], [3, 2, 1, 6, 5, 4], [6, 5, 4, 3, 2, 1], [4, 5, 6, 1, 2, 3],
            [1, 4, 2, 5, 3, 6], [4, 1, 5, 2, 6, 3], [6, 3, 5, 2, 4, 1], [3, 6, 2, 5, 1, 4],
        ];
        for (i, want) in want.iter().enumerate() {
            let mut out = vec![0; source.len()];
            upright(&source, 3, 2, i as u8 + 1, &mut out);
            assert_eq!(out.chunks(4).map(|p| p[0]).collect::<Vec<_>>(), want, "orientation {}", i + 1);
        }
    }
}
