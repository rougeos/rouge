//! Springs, advanced on the UI thread each frame (no JavaScript per frame).
//!
//! Parameters follow the SwiftUI convention the protocol uses: a perceptual duration in seconds
//! and a bounce (0 = critically damped). Mass 1, stiffness (2π/d)², damping 4π(1-b)/d.

#[derive(Clone, Copy, Debug)]
pub struct SpringSpec {
    pub k: f32,
    pub c: f32,
}

impl SpringSpec {
    pub fn new(duration: f32, bounce: f32) -> SpringSpec {
        let d = duration.max(0.05);
        let w = std::f32::consts::TAU / d;
        SpringSpec { k: w * w, c: 4.0 * std::f32::consts::PI * (1.0 - bounce.clamp(-1.0, 0.95)) / d }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Spring {
    pub v: f32,
    pub vel: f32,
    pub target: f32,
}

impl Spring {
    pub fn at(v: f32) -> Spring {
        Spring { v, vel: 0.0, target: v }
    }
    pub fn settled(&self) -> bool {
        (self.v - self.target).abs() < 0.002 * (1.0 + self.target.abs()) && self.vel.abs() < 0.01 * (1.0 + self.target.abs())
    }
    /// Semi-implicit Euler in small sub-steps (stable for the stiffnesses used here).
    pub fn step(&mut self, dt: f32, s: SpringSpec) -> bool {
        if self.settled() {
            self.v = self.target;
            self.vel = 0.0;
            return false;
        }
        let n = ((dt / 0.004).ceil() as usize).clamp(1, 64);
        let h = dt / n as f32;
        for _ in 0..n {
            let a = -s.k * (self.v - self.target) - s.c * self.vel;
            self.vel += a * h;
            self.v += self.vel * h;
        }
        true
    }
    pub fn snap(&mut self, v: f32) {
        *self = Spring::at(v);
    }
}

/// The animated values of one node. Layout channels are relative to the parent (so a moving
/// parent carries its children); paint channels are multipliers or offsets.
#[derive(Clone, Debug, Default)]
pub struct Anim {
    pub on: bool,
    pub spec: Option<SpringSpec>,
    pub x: Spring,
    pub y: Spring,
    pub w: Spring,
    pub h: Spring,
    pub opacity: Spring,
    pub scale: Spring,
    pub dx: Spring,
    pub dy: Spring,
    pub blur: Spring,
    pub fill: Option<[Spring; 4]>,
    pub has_layout: bool,
}

impl Anim {
    pub fn new() -> Anim {
        Anim { opacity: Spring::at(1.0), scale: Spring::at(1.0), ..Default::default() }
    }
    pub fn step(&mut self, dt: f32) -> bool {
        let s = self.spec.unwrap_or(SpringSpec::new(0.35, 0.0));
        let mut busy = false;
        for sp in [&mut self.x, &mut self.y, &mut self.w, &mut self.h, &mut self.opacity, &mut self.scale, &mut self.dx, &mut self.dy, &mut self.blur] {
            busy |= sp.step(dt, s);
        }
        if let Some(f) = &mut self.fill {
            for sp in f.iter_mut() {
                busy |= sp.step(dt, s);
            }
        }
        busy
    }
}
