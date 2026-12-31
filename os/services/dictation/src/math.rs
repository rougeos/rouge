// SPDX-License-Identifier: GPL-3.0-only
//! Numerical primitives for FP16/FP32 transformer decoding with aarch64 NEON
//! vectorization and portable scalar fallback.

use std::thread;

/// IEEE-754 FP32 -> FP16 (round-to-nearest-even).
#[inline]
pub fn f32_to_f16(v: f32) -> u16 {
    let bits = v.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff) as i32;
    let mant = bits & 0x007f_ffff;

    if exp == 255 {
        if mant != 0 {
            return sign | 0x7e00 | ((mant >> 13) as u16).max(1);
        }
        return sign | 0x7c00;
    }

    let new_exp = exp - 127 + 15;
    if new_exp >= 31 {
        return sign | 0x7c00;
    }
    if new_exp <= 0 {
        if new_exp < -10 {
            return sign;
        }
        let shift = (1 - new_exp) as u32;
        let full = mant | 0x0080_0000;
        let dropped = full & ((1u32 << shift) - 1);
        let m = full >> shift;
        let round = (m >> 12) & 1;
        let sticky = (m & 0xfff) != 0 || dropped != 0;
        let res = (m >> 13) + u32::from(round != 0 && (sticky || ((m >> 13) & 1) != 0));
        return sign | (res as u16);
    }

    let round = (mant >> 12) & 1;
    let sticky = (mant & 0xfff) != 0;
    let mut frac = mant >> 13;
    if round != 0 && (sticky || (frac & 1) != 0) {
        frac += 1;
        if frac == 0x400 {
            let e = new_exp + 1;
            if e >= 31 {
                return sign | 0x7c00;
            }
            return sign | ((e as u16) << 10);
        }
    }
    sign | ((new_exp as u16) << 10) | (frac as u16)
}

/// IEEE-754 FP16 -> FP32.
#[inline]
pub fn f16_to_f32(h: u16) -> f32 {
    let sign = u32::from(h & 0x8000) << 16;
    let exp = u32::from((h >> 10) & 0x1f);
    let mant = u32::from(h & 0x03ff);

    if exp == 0 {
        if mant == 0 {
            return f32::from_bits(sign);
        }
        let mut m = mant;
        let mut e = 127i32 - 14;
        while (m & 0x0400) == 0 {
            m <<= 1;
            e -= 1;
        }
        m &= 0x03ff;
        return f32::from_bits(sign | ((e as u32) << 23) | (m << 13));
    }
    if exp == 31 {
        return f32::from_bits(sign | 0x7f80_0000 | (mant << 13));
    }
    let e = exp + (127 - 15);
    f32::from_bits(sign | (e << 23) | (mant << 13))
}

#[inline]
pub fn dot_f32_f16(a: &[f32], b: &[u16]) -> f32 {
    assert_eq!(a.len(), b.len(), "dot_f32_f16 length mismatch");
    #[cfg(target_arch = "aarch64")]
    {
        // SAFETY: ARMv8.0-A AdvSIMD is mandatory on all aarch64 targets and
        // `a.len() == b.len()` was just verified above.
        unsafe { dot_f32_f16_neon(a, b) }
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        dot_f32_f16_scalar(a, b)
    }
}

#[cfg(not(target_arch = "aarch64"))]
#[inline]
fn dot_f32_f16_scalar(a: &[f32], b: &[u16]) -> f32 {
    let mut s0 = 0.0f32;
    let mut s1 = 0.0f32;
    let mut s2 = 0.0f32;
    let mut s3 = 0.0f32;
    let n = a.len();
    let mut i = 0;
    while i + 4 <= n {
        s0 += a[i] * f16_to_f32(b[i]);
        s1 += a[i + 1] * f16_to_f32(b[i + 1]);
        s2 += a[i + 2] * f16_to_f32(b[i + 2]);
        s3 += a[i + 3] * f16_to_f32(b[i + 3]);
        i += 4;
    }
    let mut sum = (s0 + s1) + (s2 + s3);
    while i < n {
        sum += a[i] * f16_to_f32(b[i]);
        i += 1;
    }
    sum
}

#[cfg(target_arch = "aarch64")]
#[inline]
unsafe fn dot_f32_f16_neon(a: &[f32], b: &[u16]) -> f32 {
    use core::arch::aarch64::*;
    use core::arch::asm;

    let n = a.len();
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    let mut acc0 = vdupq_n_f32(0.0);
    let mut acc1 = vdupq_n_f32(0.0);
    let mut acc2 = vdupq_n_f32(0.0);
    let mut acc3 = vdupq_n_f32(0.0);

    let mut i = 0usize;
    while i + 16 <= n {
        let h0 = vld1q_u16(bp.add(i));
        let h1 = vld1q_u16(bp.add(i + 8));
        let f0: float32x4_t;
        let f1: float32x4_t;
        let f2: float32x4_t;
        let f3: float32x4_t;
        asm!(
            "fcvtl  {f0:v}.4s, {h0:v}.4h",
            "fcvtl2 {f1:v}.4s, {h0:v}.8h",
            "fcvtl  {f2:v}.4s, {h1:v}.4h",
            "fcvtl2 {f3:v}.4s, {h1:v}.8h",
            h0 = in(vreg) h0,
            h1 = in(vreg) h1,
            f0 = out(vreg) f0,
            f1 = out(vreg) f1,
            f2 = out(vreg) f2,
            f3 = out(vreg) f3,
            options(pure, nomem, nostack),
        );
        let a0 = vld1q_f32(ap.add(i));
        let a1 = vld1q_f32(ap.add(i + 4));
        let a2 = vld1q_f32(ap.add(i + 8));
        let a3 = vld1q_f32(ap.add(i + 12));
        acc0 = vfmaq_f32(acc0, a0, f0);
        acc1 = vfmaq_f32(acc1, a1, f1);
        acc2 = vfmaq_f32(acc2, a2, f2);
        acc3 = vfmaq_f32(acc3, a3, f3);
        i += 16;
    }

    while i + 8 <= n {
        let h0 = vld1q_u16(bp.add(i));
        let f0: float32x4_t;
        let f1: float32x4_t;
        asm!(
            "fcvtl  {f0:v}.4s, {h0:v}.4h",
            "fcvtl2 {f1:v}.4s, {h0:v}.8h",
            h0 = in(vreg) h0,
            f0 = out(vreg) f0,
            f1 = out(vreg) f1,
            options(pure, nomem, nostack),
        );
        let a0 = vld1q_f32(ap.add(i));
        let a1 = vld1q_f32(ap.add(i + 4));
        acc0 = vfmaq_f32(acc0, a0, f0);
        acc1 = vfmaq_f32(acc1, a1, f1);
        i += 8;
    }

    let sum_v = vaddq_f32(vaddq_f32(acc0, acc1), vaddq_f32(acc2, acc3));
    let mut sum = vaddvq_f32(sum_v);
    while i < n {
        sum += *ap.add(i) * f16_to_f32(*bp.add(i));
        i += 1;
    }
    sum
}

#[inline]
pub fn dot_f32(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len(), "dot_f32 length mismatch");
    #[cfg(target_arch = "aarch64")]
    {
        // SAFETY: ARMv8.0-A AdvSIMD is mandatory on all aarch64 targets and
        // `a.len() == b.len()` was just verified above.
        unsafe { dot_f32_neon(a, b) }
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        a.iter().zip(b.iter()).map(|(&x, &y)| x * y).sum()
    }
}

#[cfg(target_arch = "aarch64")]
#[inline]
unsafe fn dot_f32_neon(a: &[f32], b: &[f32]) -> f32 {
    use core::arch::aarch64::*;
    let n = a.len();
    let ap = a.as_ptr();
    let bp = b.as_ptr();
    let mut acc0 = vdupq_n_f32(0.0);
    let mut acc1 = vdupq_n_f32(0.0);
    let mut acc2 = vdupq_n_f32(0.0);
    let mut acc3 = vdupq_n_f32(0.0);
    let mut i = 0usize;
    while i + 16 <= n {
        acc0 = vfmaq_f32(acc0, vld1q_f32(ap.add(i)), vld1q_f32(bp.add(i)));
        acc1 = vfmaq_f32(acc1, vld1q_f32(ap.add(i + 4)), vld1q_f32(bp.add(i + 4)));
        acc2 = vfmaq_f32(acc2, vld1q_f32(ap.add(i + 8)), vld1q_f32(bp.add(i + 8)));
        acc3 = vfmaq_f32(acc3, vld1q_f32(ap.add(i + 12)), vld1q_f32(bp.add(i + 12)));
        i += 16;
    }
    while i + 4 <= n {
        acc0 = vfmaq_f32(acc0, vld1q_f32(ap.add(i)), vld1q_f32(bp.add(i)));
        i += 4;
    }
    let mut sum = vaddvq_f32(vaddq_f32(vaddq_f32(acc0, acc1), vaddq_f32(acc2, acc3)));
    while i < n {
        sum += *ap.add(i) * *bp.add(i);
        i += 1;
    }
    sum
}

pub fn linear_f16(
    x: &[f32],
    w_t: &[u16],
    seq: usize,
    in_dim: usize,
    out_dim: usize,
    out: &mut [f32],
    threads: usize,
) {
    assert_eq!(
        Some(x.len()),
        seq.checked_mul(in_dim),
        "linear_f16 input length mismatch"
    );
    assert_eq!(
        Some(w_t.len()),
        out_dim.checked_mul(in_dim),
        "linear_f16 weight length mismatch"
    );
    assert_eq!(
        Some(out.len()),
        seq.checked_mul(out_dim),
        "linear_f16 output length mismatch"
    );

    if seq == 0 || out_dim == 0 {
        return;
    }

    let nthreads = threads.clamp(1, 4).min(out_dim);
    if nthreads == 1 || out_dim.saturating_mul(in_dim) < 262_144 {
        for s in 0..seq {
            let xr = &x[s * in_dim..(s + 1) * in_dim];
            let or = &mut out[s * out_dim..(s + 1) * out_dim];
            for o in 0..out_dim {
                or[o] = dot_f32_f16(xr, &w_t[o * in_dim..(o + 1) * in_dim]);
            }
        }
        return;
    }

    if seq == 1 {
        let xr = x;
        let chunk = out_dim.div_ceil(nthreads);
        let mut fallback_ranges: Vec<(usize, usize)> = Vec::new();
        let partials: Vec<(usize, Vec<f32>)> = thread::scope(|sc| {
            let mut handles = Vec::with_capacity(nthreads);
            for tid in 0..nthreads {
                let o0 = tid * chunk;
                if o0 >= out_dim {
                    break;
                }
                let o1 = (o0 + chunk).min(out_dim);
                if tid + 1 == nthreads {
                    fallback_ranges.push((o0, o1));
                    continue;
                }
                match thread::Builder::new().spawn_scoped(sc, move || {
                    let mut buf = vec![0.0f32; o1 - o0];
                    for (j, slot) in buf.iter_mut().enumerate() {
                        let o = o0 + j;
                        *slot = dot_f32_f16(xr, &w_t[o * in_dim..(o + 1) * in_dim]);
                    }
                    (o0, buf)
                }) {
                    Ok(h) => handles.push(h),
                    Err(_) => fallback_ranges.push((o0, o1)),
                }
            }
            for &(o0, o1) in &fallback_ranges {
                for o in o0..o1 {
                    out[o] = dot_f32_f16(xr, &w_t[o * in_dim..(o + 1) * in_dim]);
                }
            }
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        for (o0, buf) in partials {
            out[o0..o0 + buf.len()].copy_from_slice(&buf);
        }
    } else if seq >= nthreads {
        let s_chunk = seq.div_ceil(nthreads);
        let mut fallback_ranges: Vec<(usize, usize)> = Vec::new();
        let partials: Vec<(usize, Vec<f32>)> = thread::scope(|sc| {
            let mut handles = Vec::with_capacity(nthreads);
            for tid in 0..nthreads {
                let s0 = tid * s_chunk;
                if s0 >= seq {
                    break;
                }
                let s1 = (s0 + s_chunk).min(seq);
                if tid + 1 == nthreads {
                    fallback_ranges.push((s0, s1));
                    continue;
                }
                match thread::Builder::new().spawn_scoped(sc, move || {
                    let mut buf = vec![0.0f32; (s1 - s0) * out_dim];
                    for ds in 0..(s1 - s0) {
                        let s = s0 + ds;
                        let xr = &x[s * in_dim..(s + 1) * in_dim];
                        let or = &mut buf[ds * out_dim..(ds + 1) * out_dim];
                        for o in 0..out_dim {
                            or[o] = dot_f32_f16(xr, &w_t[o * in_dim..(o + 1) * in_dim]);
                        }
                    }
                    (s0, buf)
                }) {
                    Ok(h) => handles.push(h),
                    Err(_) => fallback_ranges.push((s0, s1)),
                }
            }
            for &(s0, s1) in &fallback_ranges {
                for s in s0..s1 {
                    let xr = &x[s * in_dim..(s + 1) * in_dim];
                    let or = &mut out[s * out_dim..(s + 1) * out_dim];
                    for o in 0..out_dim {
                        or[o] = dot_f32_f16(xr, &w_t[o * in_dim..(o + 1) * in_dim]);
                    }
                }
            }
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        for (s0, buf) in partials {
            out[s0 * out_dim..s0 * out_dim + buf.len()].copy_from_slice(&buf);
        }
    } else {
        let chunk = out_dim.div_ceil(nthreads);
        let partials: Vec<(usize, Vec<f32>)> = thread::scope(|sc| {
            let mut handles = Vec::with_capacity(nthreads);
            let mut inline_results = Vec::new();
            for tid in 0..nthreads {
                let o0 = tid * chunk;
                if o0 >= out_dim {
                    break;
                }
                let o1 = (o0 + chunk).min(out_dim);
                let run_slice = move || {
                    let len = o1 - o0;
                    let mut buf = vec![0.0f32; seq * len];
                    for s in 0..seq {
                        let xr = &x[s * in_dim..(s + 1) * in_dim];
                        for o in o0..o1 {
                            buf[s * len + (o - o0)] =
                                dot_f32_f16(xr, &w_t[o * in_dim..(o + 1) * in_dim]);
                        }
                    }
                    (o0, buf)
                };
                if tid + 1 == nthreads {
                    inline_results.push(run_slice());
                } else {
                    match thread::Builder::new().spawn_scoped(sc, run_slice) {
                        Ok(h) => handles.push(h),
                        Err(_) => {
                            let len = o1 - o0;
                            let mut buf = vec![0.0f32; seq * len];
                            for s in 0..seq {
                                let xr = &x[s * in_dim..(s + 1) * in_dim];
                                for o in o0..o1 {
                                    buf[s * len + (o - o0)] =
                                        dot_f32_f16(xr, &w_t[o * in_dim..(o + 1) * in_dim]);
                                }
                            }
                            inline_results.push((o0, buf));
                        }
                    }
                }
            }
            for h in handles {
                inline_results.push(h.join().unwrap());
            }
            inline_results
        });
        for (o0, buf) in partials {
            let len = buf.len() / seq;
            for s in 0..seq {
                out[s * out_dim + o0..s * out_dim + o0 + len]
                    .copy_from_slice(&buf[s * len..(s + 1) * len]);
            }
        }
    }
}

#[inline]
pub fn rms_norm_vec(x: &[f32], w: &[f32], eps: f32, out: &mut [f32]) {
    assert_eq!(x.len(), w.len(), "rms_norm_vec weight length mismatch");
    assert_eq!(x.len(), out.len(), "rms_norm_vec output length mismatch");
    let n = x.len();
    if n == 0 {
        return;
    }
    let mut ss = 0.0f32;
    for &v in x {
        ss += v * v;
    }
    let inv = 1.0f32 / (ss / (n as f32) + eps).sqrt();
    for i in 0..n {
        out[i] = x[i] * inv * w[i];
    }
}

#[inline]
pub fn rms_norm_inplace(x: &mut [f32], w: &[f32], eps: f32) {
    assert_eq!(x.len(), w.len(), "rms_norm_inplace weight length mismatch");
    let n = x.len();
    if n == 0 {
        return;
    }
    let mut ss = 0.0f32;
    for &v in x.iter() {
        ss += v * v;
    }
    let inv = 1.0f32 / (ss / (n as f32) + eps).sqrt();
    for i in 0..n {
        x[i] = x[i] * inv * w[i];
    }
}

#[inline]
pub fn apply_rope_vec(v: &mut [f32], pos: usize, theta: f32) {
    let d = v.len();
    let half = d / 2;
    let p = pos as f64;
    let ln_theta = f64::from(theta).ln();
    for i in 0..half {
        let inv_freq = (-ln_theta * (2 * i) as f64 / (d as f64)).exp();
        let ang = p * inv_freq;
        let c = ang.cos() as f32;
        let s = ang.sin() as f32;
        let x0 = v[i];
        let x1 = v[i + half];
        v[i] = x0 * c - x1 * s;
        v[i + half] = x1 * c + x0 * s;
    }
}

#[inline]
pub fn silu(x: f32) -> f32 {
    x / (1.0 + (-x).exp())
}

#[inline]
pub fn softmax_inplace(x: &mut [f32]) {
    if x.is_empty() {
        return;
    }
    let mut max_v = f32::NEG_INFINITY;
    for &v in x.iter() {
        if v.is_nan() {
            x.fill(0.0);
            return;
        }
        if v > max_v {
            max_v = v;
        }
    }
    if !max_v.is_finite() {
        x.fill(0.0);
        return;
    }
    let mut sum = 0.0f32;
    for v in x.iter_mut() {
        let e = (*v - max_v).exp();
        *v = e;
        sum += e;
    }
    if !sum.is_finite() || sum <= 0.0 {
        x.fill(0.0);
        return;
    }
    let inv = 1.0 / sum;
    for v in x.iter_mut() {
        *v *= inv;
    }
}
