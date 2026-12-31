// SPDX-License-Identifier: GPL-3.0-only
//! Cohere log-mel spectrogram frontend: 16 kHz mono signed 16-bit PCM input,
//! deterministic dither, pre-emphasis (0.97), centered zero-padded STFT
//! (n_fft=512, win_length=400, hop_length=160, symmetric Hann), 128 Slaney
//! mel bins with Slaney area normalization, natural log with 2^-24 guard, and
//! per-feature unbiased mean/std normalization.

use std::f64::consts::PI;

pub const SAMPLE_RATE: u32 = 16_000;
pub const N_FFT: usize = 512;
pub const WIN_LENGTH: usize = 400;
pub const HOP_LENGTH: usize = 160;
pub const N_MELS: usize = 128;
pub const N_FREQ_BINS: usize = N_FFT / 2 + 1;
pub const PREEMPHASIS: f32 = 0.97;
pub const DEFAULT_DITHER: f32 = 1e-5;
pub const LOG_ZERO_GUARD_VALUE: f32 = 5.960_464_5e-8;
pub const NORM_EPSILON: f32 = 1e-5;

/// Maximum PCM16 sample count that fits within `mel_frames` without truncating
/// any trailing audio past the model's compiled frame capacity.
pub fn max_samples_for_frames(mel_frames: usize) -> usize {
    mel_frames.saturating_mul(HOP_LENGTH)
}

#[derive(Debug, Clone)]
pub struct MelOutput {
    /// Row-major `[frames, 128]` FP32 log-mel features.
    pub data: Vec<f32>,
    pub frames: usize,
    pub valid_frames: usize,
}

/// Convert raw little-endian PCM16 mono bytes to normalized `[-1.0, 1.0]` f32 samples.
pub fn pcm16le_to_f32(bytes: &[u8]) -> Result<Vec<f32>, String> {
    if bytes.len() % 2 != 0 {
        return Err("PCM16 byte length must be even".into());
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.chunks_exact(2) {
        let s = i16::from_le_bytes([pair[0], pair[1]]);
        out.push(f32::from(s) / 32768.0);
    }
    Ok(out)
}

fn hertz_to_mel_slaney(freq: f64) -> f64 {
    const MIN_LOG_HZ: f64 = 1000.0;
    const MIN_LOG_MEL: f64 = 15.0;
    let logstep = 27.0 / 6.4f64.ln();
    if freq >= MIN_LOG_HZ {
        MIN_LOG_MEL + (freq / MIN_LOG_HZ).ln() * logstep
    } else {
        3.0 * freq / 200.0
    }
}

fn mel_to_hertz_slaney(mel: f64) -> f64 {
    const MIN_LOG_HZ: f64 = 1000.0;
    const MIN_LOG_MEL: f64 = 15.0;
    let logstep = 6.4f64.ln() / 27.0;
    if mel >= MIN_LOG_MEL {
        MIN_LOG_HZ * (logstep * (mel - MIN_LOG_MEL)).exp()
    } else {
        200.0 * mel / 3.0
    }
}

pub fn build_slaney_mel_filters() -> Vec<f32> {
    let mel_min = hertz_to_mel_slaney(0.0);
    let mel_max = hertz_to_mel_slaney(f64::from(SAMPLE_RATE) / 2.0);

    let mut filter_freqs = [0.0f64; N_MELS + 2];
    for (i, slot) in filter_freqs.iter_mut().enumerate() {
        let m = mel_min + (mel_max - mel_min) * (i as f64) / ((N_MELS + 1) as f64);
        *slot = mel_to_hertz_slaney(m);
    }

    let mut fft_freqs = [0.0f64; N_FREQ_BINS];
    for (k, slot) in fft_freqs.iter_mut().enumerate() {
        *slot = (f64::from(SAMPLE_RATE) / 2.0) * (k as f64) / ((N_FREQ_BINS - 1) as f64);
    }

    let mut filters = vec![0.0f32; N_MELS * N_FREQ_BINS];
    for m in 0..N_MELS {
        let f_left = filter_freqs[m];
        let f_center = filter_freqs[m + 1];
        let f_right = filter_freqs[m + 2];
        let d_left = f_center - f_left;
        let d_right = f_right - f_center;
        let enorm = (2.0 / (f_right - f_left)) as f32;

        let row = &mut filters[m * N_FREQ_BINS..(m + 1) * N_FREQ_BINS];
        for (k, &f) in fft_freqs.iter().enumerate() {
            let down = (f - f_left) / d_left;
            let up = (f_right - f) / d_right;
            let tri = down.min(up).max(0.0) as f32;
            row[k] = tri * enorm;
        }
    }
    filters
}

fn fft_radix2(re: &mut [f64; N_FFT], im: &mut [f64; N_FFT]) {
    let mut j = 0usize;
    for i in 1..N_FFT {
        let mut bit = N_FFT >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }

    let mut len = 2usize;
    while len <= N_FFT {
        let half = len >> 1;
        let ang = -2.0 * PI / (len as f64);
        let wlen_re = ang.cos();
        let wlen_im = ang.sin();
        for start in (0..N_FFT).step_by(len) {
            let mut w_re = 1.0f64;
            let mut w_im = 0.0f64;
            for k in 0..half {
                let u_re = re[start + k];
                let u_im = im[start + k];
                let v_re = re[start + k + half] * w_re - im[start + k + half] * w_im;
                let v_im = re[start + k + half] * w_im + im[start + k + half] * w_re;
                re[start + k] = u_re + v_re;
                im[start + k] = u_im + v_im;
                re[start + k + half] = u_re - v_re;
                im[start + k + half] = u_im - v_im;
                let next_w_re = w_re * wlen_re - w_im * wlen_im;
                w_im = w_re * wlen_im + w_im * wlen_re;
                w_re = next_w_re;
            }
        }
        len <<= 1;
    }
}

fn apply_dither(samples: &mut [f32], dither: f32) {
    if !dither.is_finite() || dither <= 0.0 || samples.is_empty() {
        return;
    }
    let mut state =
        (samples.len() as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0xbf58_476d_1ce4_e5b9;
    let mut next_u01 = || -> f64 {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        (((z >> 11) as f64) + 0.5) * (1.0 / ((1u64 << 53) as f64))
    };

    let mut i = 0;
    while i < samples.len() {
        let u1 = next_u01();
        let u2 = next_u01();
        let r = (-2.0 * u1.ln()).sqrt();
        let theta = 2.0 * PI * u2;
        samples[i] += dither * (r * theta.cos()) as f32;
        if i + 1 < samples.len() {
            samples[i + 1] += dither * (r * theta.sin()) as f32;
        }
        i += 2;
    }
}

pub fn extract_mel_features(
    raw_samples: &[f32],
    target_frames: Option<usize>,
    dither: f32,
) -> Result<MelOutput, String> {
    if raw_samples.len() < HOP_LENGTH * 2 {
        return Err(format!(
            "audio too short: {} samples (need at least {})",
            raw_samples.len(),
            HOP_LENGTH * 2
        ));
    }

    let mut wav = raw_samples.to_vec();
    apply_dither(&mut wav, dither);

    let mut pre = vec![0.0f32; wav.len()];
    pre[0] = wav[0];
    for i in 1..wav.len() {
        pre[i] = wav[i] - PREEMPHASIS * wav[i - 1];
    }

    let pad = N_FFT / 2;
    let mut padded = vec![0.0f32; pre.len() + 2 * pad];
    padded[pad..pad + pre.len()].copy_from_slice(&pre);

    let mut win = [0.0f64; N_FFT];
    let win_left = (N_FFT - WIN_LENGTH) / 2;
    for k in 0..WIN_LENGTH {
        win[win_left + k] = 0.5 - 0.5 * (2.0 * PI * (k as f64) / ((WIN_LENGTH - 1) as f64)).cos();
    }

    let stft_frames = (padded.len() - N_FFT) / HOP_LENGTH + 1;
    let valid_frames = (wav.len() / HOP_LENGTH).min(stft_frames);
    if valid_frames < 2 {
        return Err("audio produces fewer than 2 valid mel frames".into());
    }

    let out_frames = match target_frames {
        Some(t) if t > 0 => t,
        _ => stft_frames,
    };
    if valid_frames > out_frames
        || (target_frames.is_some_and(|t| t > 0) && wav.len() > max_samples_for_frames(out_frames))
    {
        return Err(format!(
            "audio exceeds model frame limit: {} samples ({valid_frames} frames) > {out_frames} frames",
            wav.len()
        ));
    }

    let mel_elems = valid_frames
        .checked_mul(N_MELS)
        .ok_or_else(|| "mel frame buffer size overflow".to_string())?;
    let out_elems = out_frames
        .checked_mul(N_MELS)
        .ok_or_else(|| "output mel buffer size overflow".to_string())?;

    let mel_filters = build_slaney_mel_filters();
    let mut mel = vec![0.0f32; mel_elems];
    let mut re = [0.0f64; N_FFT];
    let mut im = [0.0f64; N_FFT];
    let mut power = [0.0f32; N_FREQ_BINS];

    for t in 0..valid_frames {
        let start = t * HOP_LENGTH;
        for i in 0..N_FFT {
            re[i] = f64::from(padded[start + i]) * win[i];
            im[i] = 0.0;
        }
        fft_radix2(&mut re, &mut im);
        for k in 0..N_FREQ_BINS {
            power[k] = (re[k] * re[k] + im[k] * im[k]) as f32;
        }
        let out_row = &mut mel[t * N_MELS..(t + 1) * N_MELS];
        for m in 0..N_MELS {
            let frow = &mel_filters[m * N_FREQ_BINS..(m + 1) * N_FREQ_BINS];
            let mut acc = 0.0f32;
            for k in 0..N_FREQ_BINS {
                acc += frow[k] * power[k];
            }
            out_row[m] = (acc + LOG_ZERO_GUARD_VALUE).ln();
        }
    }

    let mut mean = [0.0f64; N_MELS];
    for t in 0..valid_frames {
        let row = &mel[t * N_MELS..(t + 1) * N_MELS];
        for m in 0..N_MELS {
            mean[m] += f64::from(row[m]);
        }
    }
    for m in 0..N_MELS {
        mean[m] /= valid_frames as f64;
    }

    let mut var = [0.0f64; N_MELS];
    for t in 0..valid_frames {
        let row = &mel[t * N_MELS..(t + 1) * N_MELS];
        for m in 0..N_MELS {
            let d = f64::from(row[m]) - mean[m];
            var[m] += d * d;
        }
    }
    let mut inv_std = [0.0f32; N_MELS];
    let denom = (valid_frames - 1) as f64;
    for m in 0..N_MELS {
        let std = (var[m] / denom).sqrt() as f32;
        inv_std[m] = 1.0 / (std + NORM_EPSILON);
    }

    let mut out = vec![0.0f32; out_elems];
    for t in 0..valid_frames {
        let src = &mel[t * N_MELS..(t + 1) * N_MELS];
        let dst = &mut out[t * N_MELS..(t + 1) * N_MELS];
        for m in 0..N_MELS {
            dst[m] = (src[m] - mean[m] as f32) * inv_std[m];
        }
    }

    Ok(MelOutput {
        data: out,
        frames: out_frames,
        valid_frames,
    })
}
