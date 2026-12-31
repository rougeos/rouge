//! Which size comes out, and which part of the picture it shows.

/// No side of an answer is longer.
pub const MAX_SIDE: u32 = 8192;
/// No answer has more pixels: 128 MiB of them.
pub const MAX_PIXELS: u64 = 32 << 20;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ask {
    Fit(u32, u32),
    Fill(u32, u32),
    Facts,
    /// The sizes of all pages of a PDF, and no pixels.
    Sizes,
}

/// The answer is `out`, and it shows the middle of the picture.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Plan {
    /// The part of each side that is shown: 1 is all of it.
    pub shown: (f64, f64),
    pub out: (u32, u32),
    /// For a picture that can be drawn at any size: the whole of it, when what is shown is `out`.
    pub drawn: (u32, u32),
}

/// The plan for a picture of `w` by `h`; `None` for `--facts` and `--sizes`. `grows`: it may be drawn larger than
/// its own size to fit.
pub fn plan(ask: Ask, w: f64, h: f64, grows: bool) -> Option<Plan> {
    let side = |v: f64, max: u32| (v.round() as u32).clamp(1, max);
    match ask {
        Ask::Facts | Ask::Sizes => None,
        Ask::Fit(mw, mh) => {
            let mut scale = (mw as f64 / w).min(mh as f64 / h).min((MAX_PIXELS as f64 / (w * h)).sqrt());
            if !grows {
                scale = scale.min(1.0);
            }
            let mut out = (side(w * scale, mw), side(h * scale, mh));
            // Rounding both sides up can pass the limit by a row.
            if out.0 as u64 * out.1 as u64 > MAX_PIXELS {
                out.1 = (MAX_PIXELS / out.0 as u64) as u32;
            }
            Some(Plan { shown: (1.0, 1.0), out, drawn: out })
        }
        Ask::Fill(ow, oh) => {
            let scale = (ow as f64 / w).max(oh as f64 / h);
            let part = |v: f64, o: u32| (o as f64 / (v * scale)).min(1.0);
            // A very long picture would be drawn very long: its short side still covers the box.
            let long = |v: f64, least: u32| ((v * scale).round() as u32).clamp(least, 1 << 16);
            Some(Plan { shown: (part(w, ow), part(h, oh)), out: (ow, oh), drawn: (long(w, ow), long(h, oh)) })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_keeps_the_shape_and_never_enlarges_pixels() {
        let out = |ask, w, h, grows| plan(ask, w, h, grows).unwrap().out;
        assert_eq!(out(Ask::Fit(1040, 650), 6000.0, 4000.0, false), (975, 650));
        assert_eq!(out(Ask::Fit(1040, 650), 100.0, 50.0, false), (100, 50));
        assert_eq!(out(Ask::Fit(1040, 650), 100.0, 50.0, true), (1040, 520));
        assert_eq!(out(Ask::Fit(256, 256), 30000.0, 10.0, false), (256, 1));
        assert_eq!(plan(Ask::Facts, 10.0, 10.0, false), None);
    }

    #[test]
    fn an_answer_stays_within_its_limits() {
        for (w, h) in [(8192.0, 8192.0), (14142.0, 14142.0), (8191.0, 8190.0), (12000.0, 9000.0), (595.3, 841.9)] {
            let (ow, oh) = plan(Ask::Fit(MAX_SIDE, MAX_SIDE), w, h, true).unwrap().out;
            assert!(ow as u64 * oh as u64 <= MAX_PIXELS && ow <= MAX_SIDE && oh <= MAX_SIDE, "{w} {h}: {ow} {oh}");
        }
    }

    #[test]
    fn fill_covers_the_box() {
        let p = plan(Ask::Fill(128, 128), 1200.0, 800.0, false).unwrap();
        assert_eq!((p.drawn, p.out), ((192, 128), (128, 128)));
        let p = plan(Ask::Fill(128, 128), 10.0, 20.0, false).unwrap();
        assert_eq!((p.drawn, p.out), ((128, 256), (128, 128)));
    }
}
