//! The smallest animation layer that works on Masonry: a damped spring stepped from
//! `Widget::on_anim_frame`, which Masonry calls once per frame while a widget keeps
//! requesting animation frames.

/// A damped harmonic spring moving `value` toward `target`.
#[derive(Clone, Debug)]
pub struct Spring {
    pub value: f64,
    pub velocity: f64,
    pub target: f64,
    /// Stiffness (k) and damping (c) for unit mass.
    pub stiffness: f64,
    pub damping: f64,
}

impl Spring {
    /// A slightly underdamped spring that settles in about half a second.
    pub fn new(value: f64) -> Self {
        Self { value, velocity: 0.0, target: value, stiffness: 170.0, damping: 18.0 }
    }

    pub fn set_target(&mut self, target: f64) {
        self.target = target;
    }

    pub fn is_settled(&self) -> bool {
        (self.value - self.target).abs() < 1e-3 && self.velocity.abs() < 1e-3
    }

    /// Advance by `dt` seconds. Sub-steps keep it stable when a frame is late.
    /// Returns true while still moving.
    pub fn step(&mut self, dt: f64) -> bool {
        let dt = dt.min(0.1);
        let steps = (dt / (1.0 / 240.0)).ceil().max(1.0) as usize;
        let h = dt / steps as f64;
        for _ in 0..steps {
            let force = -self.stiffness * (self.value - self.target) - self.damping * self.velocity;
            self.velocity += force * h;
            self.value += self.velocity * h;
        }
        if self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
            false
        } else {
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settles() {
        let mut s = Spring::new(0.0);
        s.set_target(1.0);
        let mut t = 0.0;
        while s.step(1.0 / 60.0) {
            t += 1.0 / 60.0;
            assert!(t < 3.0);
        }
        assert_eq!(s.value, 1.0);
    }
}
