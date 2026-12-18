//! Timing functions as our motion: a spring's bounce for an overshoot or a CSS curve, and the
//! curves that play exactly as tweens.

use super::*;

/// A spring's bounce for an overshoot (0.05 = 5% past the target), as resolve.mjs computes it.
pub fn bounce_for_overshoot(o: f64) -> f64 {
    if o <= 0.0 { return 0.0 }
    let l = o.ln();
    let z = -l / (std::f64::consts::PI.powi(2) + l * l).sqrt();
    round3(1.0 - z)
}

/// A CSS timing function as the control points of a cubic Bézier, or `None` (steps); see
/// `bezierForEase`. Enter and exit transitions are tweens, so any such curve plays exactly there.
pub fn bezier_for_ease(e: &str) -> Option<[f64; 4]> {
    let t = e.trim();
    if t == "linear" {
        return Some([0.0, 0.0, 1.0, 1.0]);
    }
    let body = t.strip_prefix("cubic-bezier(")?.strip_suffix(')')?;
    let p: Vec<f64> = body.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    (p.len() == 4 && p.iter().all(|x| x.is_finite())).then(|| [p[0], p[1], p[2], p[3]])
}

/// The control points of a `cubic-bezier()` whose progress leaves 0..1 (a y control point
/// outside it), or `None`: such a curve plays exactly, on its duration (see `timedEase`).
pub fn timed_ease(e: &str) -> Option<[f64; 4]> {
    let p = if e.trim().starts_with("cubic-bezier(") { bezier_for_ease(e)? } else { return None };
    (p[1] < 0.0 || p[1] > 1.0 || p[3] < 0.0 || p[3] > 1.0).then_some(p)
}

/// A CSS timing function as a spring bounce, or why it has none (see `springForEase`).
pub fn spring_for_ease(e: &str) -> Result<f64, String> {
    let t = e.trim();
    let Some(body) = t.strip_prefix("cubic-bezier(").and_then(|r| r.strip_suffix(')')) else {
        return Err(format!("the timing function {t} ends at speed; a spring always settles (use an ease-out or overshooting curve)"));
    };
    let p: Vec<f64> = body.split(',').filter_map(|x| x.trim().parse().ok()).collect();
    if p.len() != 4 { return Err(format!("timing function {t}")) }
    let (x1, y1, x2, y2) = (p[0], p[1], p[2], p[3]);
    let _ = x1;
    if !(x2 < 1.0 && y2 >= 1.0 - 1e-9) {
        return Err(format!("the curve {t} ends at speed; a spring always settles (use an ease-out or overshooting curve)"));
    }
    let mut peak: f64 = 1.0;
    for i in 0..=1000 {
        let t = i as f64 / 1000.0;
        let u = 1.0 - t;
        let y = 3.0 * u * u * t * y1 + 3.0 * u * t * t * y2 + t * t * t;
        if y > peak { peak = y }
    }
    Ok(bounce_for_overshoot(peak - 1.0))
}
