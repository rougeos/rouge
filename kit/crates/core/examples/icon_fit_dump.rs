//! T041, a trial: the fit of each line of standard input (size, stroke, filled, v, o, f, by tabs), for the comparison
//! with the model.
use kit_core::{icon_fit::fit, props::Glyph};
use std::io::BufRead;

fn main() {
    let lines: Vec<String> = std::io::stdin().lock().lines().map(Result::unwrap).collect();
    let is_timing = std::env::args().any(|a| a == "time");
    let cases: Vec<(Glyph, f32, f32, bool)> = lines
        .iter()
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            let f = (!c[5].is_empty()).then(|| c[5].to_string());
            (Glyph { v: c[3].parse().unwrap(), o: c[4].into(), f, faint: None }, c[0].parse().unwrap(), c[1].parse().unwrap(), c[2] == "1")
        })
        .collect();
    if is_timing {
        for size in [12.0, 14.0, 16.0, 24.0, 48.0] {
            let of: Vec<_> = cases.iter().filter(|c| c.1 == 16.0 && c.2 == 1.75).collect();
            let start = std::time::Instant::now();
            let mut n = 0;
            for c in &of {
                n += usize::from(std::hint::black_box(fit(&c.0, size, c.2, c.3)).is_some());
            }
            let each = start.elapsed().as_secs_f64() * 1e6 / of.len() as f64;
            println!("{size} px: {} glyphs, {n} fitted, {each:.1} us each", of.len());
        }
        return;
    }
    for (g, size, stroke, filled) in &cases {
        match fit(g, *size, *stroke, *filled) {
            None => println!("-"),
            Some(layers) => println!("{}", layers.iter().map(|l| format!("{}:{}", l.stroke.unwrap_or(0.0), l.path)).collect::<Vec<_>>().join("|")),
        }
    }
}
