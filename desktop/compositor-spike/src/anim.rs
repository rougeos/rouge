//! Open and close animations: scale plus fade, eased.

use std::time::{Duration, Instant};

use smithay::{
    backend::renderer::{element::Id, gles::GlesTexture, pixman::PixmanTexture},
    utils::{Logical, Point, Size},
};

pub const OPEN_DURATION: Duration = Duration::from_millis(260);
pub const CLOSE_DURATION: Duration = Duration::from_millis(200);

/// Slow-motion factor for capturing animations frame by frame (env
/// `SPIKE_ANIM_SLOWMO`, default 1).
pub fn slowmo() -> f64 {
    static V: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *V.get_or_init(|| std::env::var("SPIKE_ANIM_SLOWMO").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0))
}

fn ease_out_cubic(t: f64) -> f64 {
    1.0 - (1.0 - t).powi(3)
}

fn ease_in_cubic(t: f64) -> f64 {
    t * t * t
}

/// (scale, alpha) at open progress `p` in [0, 1].
pub fn open_curve(p: f64) -> (f64, f64) {
    let e = ease_out_cubic(p.clamp(0.0, 1.0));
    (0.88 + 0.12 * e, e)
}

/// (scale, alpha) at close progress `p` in [0, 1].
pub fn close_curve(p: f64) -> (f64, f64) {
    let e = ease_in_cubic(p.clamp(0.0, 1.0));
    (1.0 - 0.12 * e, 1.0 - e)
}

pub enum ClosingTex {
    Gles(GlesTexture),
    Pixman(PixmanTexture),
}

/// A window that is gone, animating out from a snapshot of its last frame.
pub struct Closing {
    pub id: Id,
    pub tex: ClosingTex,
    pub loc: Point<i32, Logical>,
    pub size: Size<i32, Logical>,
    pub started: Instant,
    pub wid: u64,
}

impl Closing {
    pub fn progress(&self) -> f64 {
        (self.started.elapsed().as_secs_f64() / (CLOSE_DURATION.as_secs_f64() * slowmo())).min(1.0)
    }
}
