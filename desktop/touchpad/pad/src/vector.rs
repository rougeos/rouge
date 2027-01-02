//! Plain arithmetic on (right, down). Only `+ - * /` and square roots, which
//! every machine rounds the same way; `hypot` and `atan2` do not.

pub type Vector = [f64; 2];

pub fn add(a: Vector, b: Vector) -> Vector {
    [a[0] + b[0], a[1] + b[1]]
}

pub fn sub(a: Vector, b: Vector) -> Vector {
    [a[0] - b[0], a[1] - b[1]]
}

pub fn times(a: Vector, k: f64) -> Vector {
    [a[0] * k, a[1] * k]
}

pub fn dot(a: Vector, b: Vector) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// Positive where `b` is clockwise from `a` on the screen.
pub fn cross(a: Vector, b: Vector) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

pub fn length(a: Vector) -> f64 {
    dot(a, a).sqrt()
}

/// The mean of some, or nothing of none.
pub fn mean(all: impl Iterator<Item = Vector>) -> Vector {
    let (sum, n) = all.fold(([0.0; 2], 0u32), |(sum, n), v| (add(sum, v), n + 1));
    times(sum, 1.0 / f64::from(n.max(1)))
}

/// Degrees clockwise from `a` to `b`, from -180 to 180.
pub fn turn(a: Vector, b: Vector) -> f64 {
    let (x, y) = (dot(a, b), cross(a, b));
    let beside = (x * x + y * y).sqrt() + x;
    if beside <= 0.0 {
        return if x < 0.0 { 180.0 } else { 0.0 };
    }
    // atan z = 2 atan(z / (1 + sqrt(1 + z^2))): three halvings leave so small an
    // angle that six terms of its series are exact to a billionth.
    let mut z = y / beside;
    for _ in 0..3 {
        z /= 1.0 + (1.0 + z * z).sqrt();
    }
    let s = z * z;
    let series = z * (1.0 - s * (1.0 / 3.0 - s * (1.0 / 5.0 - s * (1.0 / 7.0 - s * (1.0 / 9.0 - s / 11.0)))));
    16.0 * series * (180.0 / std::f64::consts::PI)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turn_is_the_angle_between() {
        for degrees in [-179.0f64, -90.0, -30.0, -0.5, 0.0, 0.001, 1.0, 45.0, 90.0, 135.0, 179.9] {
            let r = degrees.to_radians();
            let got = turn([2.0, 0.0], [3.0 * r.cos(), 3.0 * r.sin()]);
            assert!((got - degrees).abs() < 1e-7, "{degrees} {got}");
        }
        assert_eq!(turn([1.0, 0.0], [-1.0, 0.0]), 180.0);
        assert_eq!(turn([0.0, 0.0], [0.0, 0.0]), 0.0);
    }
}
