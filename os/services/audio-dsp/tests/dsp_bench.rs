// SPDX-License-Identifier: GPL-3.0-only
//! Offline worst-case Phase 2 DSP block benchmarks (`T600`).
//!
//! Run with:
//! `cargo test --release --test dsp_bench -- --ignored --nocapture`

use std::f64::consts::{FRAC_1_SQRT_2, PI};
use std::time::Instant;

use rouge_audio_dsp::dsp::{DspConfig, EnvelopeConfig, EqBandConfig, EqBandKind, MAX_EQ_BANDS};
use rouge_audio_dsp::limiter::{max_sample_for_cdb, LimiterConfig, SpeakerLimiter};
use rouge_audio_dsp::protection::ProtectionConfig;

const BLOCK_COUNT: usize = 10_000;
const WARMUP_BLOCKS: usize = 200;
const SUBNORMAL_DECAY_BLOCKS: usize = 1_800;
const PERIOD_FRAMES: usize = 256;
const CHANNELS: usize = 2;
const SAMPLE_RATE_HZ: u32 = 48_000;
const BLOCK_BUDGET_US: f64 = 5_333.0;

fn worst_case_dsp_config() -> DspConfig {
    let dsp = DspConfig {
        excursion_hp_hz: Some(120),
        eq: vec![
            EqBandConfig {
                kind: EqBandKind::LowShelf,
                freq_hz: 180.0,
                q: FRAC_1_SQRT_2,
                gain_db: 3.0,
            },
            EqBandConfig {
                kind: EqBandKind::Peaking,
                freq_hz: 320.0,
                q: 2.0,
                gain_db: -5.5,
            },
            EqBandConfig {
                kind: EqBandKind::Peaking,
                freq_hz: 680.0,
                q: 1.8,
                gain_db: 3.0,
            },
            EqBandConfig {
                kind: EqBandKind::Peaking,
                freq_hz: 1_450.0,
                q: 2.5,
                gain_db: -3.0,
            },
            EqBandConfig {
                kind: EqBandKind::Peaking,
                freq_hz: 3_200.0,
                q: 1.6,
                gain_db: 3.0,
            },
            EqBandConfig {
                kind: EqBandKind::Peaking,
                freq_hz: 5_800.0,
                q: 2.2,
                gain_db: -2.5,
            },
            EqBandConfig {
                kind: EqBandKind::HighShelf,
                freq_hz: 9_000.0,
                q: FRAC_1_SQRT_2,
                gain_db: 3.0,
            },
            EqBandConfig {
                kind: EqBandKind::LowPass,
                freq_hz: 18_500.0,
                q: FRAC_1_SQRT_2,
                gain_db: 0.0,
            },
        ],
        envelope: Some(EnvelopeConfig {
            peak_threshold_cdb: -3100,
            attack_ms: 2,
            release_ms: 80,
            rms_target_cdb: -3400,
            rms_window_ms: 3_000,
        }),
    };
    assert_eq!(dsp.eq.len(), MAX_EQ_BANDS);
    dsp
}

#[test]
#[ignore = "offline worst-case release DSP benchmark; run with --release -- --ignored --nocapture"]
fn worst_case_full_dsp_chain_block_timing() {
    let cfg = LimiterConfig {
        sample_rate_hz: SAMPLE_RATE_HZ,
        channels: CHANNELS,
        period_frames: PERIOD_FRAMES,
        ceiling_cdb: -3000,
        dc_blocker_hz: 20,
        idle_release_ms: 500,
        dsp: Some(worst_case_dsp_config()),
        protection: None,
    };
    let max_allowed = max_sample_for_cdb(cfg.ceiling_cdb);
    let mut limiter = SpeakerLimiter::new(cfg.clone()).expect("construct worst-case limiter");

    let n = cfg.block_samples();
    let mut inputs: Vec<Vec<i32>> = Vec::with_capacity(4);
    let mut tone = vec![0_i32; n];
    for f in 0..PERIOD_FRAMES {
        let t = f as f64 / f64::from(SAMPLE_RATE_HZ);
        let s = 0.5 * (2.0 * PI * 180.0 * t).sin()
            + 0.35 * (2.0 * PI * 1_000.0 * t).sin()
            + 0.15 * (2.0 * PI * 6_500.0 * t).sin();
        let q = (s * f64::from(i32::MAX)).round() as i32;
        tone[2 * f] = q;
        tone[2 * f + 1] = -q;
    }
    inputs.push(tone);

    let mut noise = vec![0_i32; n];
    let mut rng = 0x9e37_79b9_7f4a_7c15_u64;
    for s in &mut noise {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        *s = (rng >> 32) as i32;
    }
    inputs.push(noise);

    let mut imp = vec![0_i32; n];
    imp[0] = i32::MAX;
    imp[1] = i32::MIN;
    inputs.push(imp);

    inputs.push(vec![i32::MAX; n]);

    let mut out = vec![0_i32; n];
    for blk in 0..WARMUP_BLOCKS {
        let b = limiter
            .process_block(&inputs[blk & 3], &mut out)
            .expect("warmup block");
        assert!(b.peak_abs() <= max_allowed);
    }

    let mut block_ns: Vec<u64> = Vec::with_capacity(BLOCK_COUNT);
    let mut violations: u64 = 0;
    for blk in 0..BLOCK_COUNT {
        let input = &inputs[blk & 3];
        let t0 = Instant::now();
        let res = limiter.process_block(input, &mut out);
        let elapsed_ns = t0.elapsed().as_nanos() as u64;
        block_ns.push(elapsed_ns);
        match res {
            Ok(b) => {
                if b.peak_abs() > max_allowed {
                    violations += 1;
                }
            }
            Err(_) => {
                violations += 1;
            }
        }
    }

    block_ns.sort_unstable();
    let median_us = block_ns[BLOCK_COUNT / 2] as f64 / 1_000.0;
    let p99_us = block_ns[(BLOCK_COUNT * 99) / 100] as f64 / 1_000.0;
    let max_us = *block_ns.last().unwrap() as f64 / 1_000.0;

    println!(
        "dsp_bench ({BLOCK_COUNT} blocks x {PERIOD_FRAMES}f stereo @ {SAMPLE_RATE_HZ} Hz, LR4 HP + 8 EQ + peak/RMS envelope + Stage 1 hard ceiling): median={median_us:.2} us, p99={p99_us:.2} us, max={max_us:.2} us (block budget={BLOCK_BUDGET_US:.0} us), violations={violations}"
    );

    assert_eq!(violations, 0, "detected ceiling violations");
    assert!(
        max_us < BLOCK_BUDGET_US,
        "worst single block {max_us:.2} us exceeded {BLOCK_BUDGET_US:.0} us block budget"
    );
}

#[test]
#[ignore = "offline subnormal-decay release DSP benchmark; run with --release -- --ignored --nocapture"]
fn subnormal_decay_block_timing() {
    let cfg = LimiterConfig {
        sample_rate_hz: SAMPLE_RATE_HZ,
        channels: CHANNELS,
        period_frames: PERIOD_FRAMES,
        ceiling_cdb: -3000,
        dc_blocker_hz: 20,
        idle_release_ms: 10_000,
        dsp: Some(worst_case_dsp_config()),
        protection: None,
    };
    let max_allowed = max_sample_for_cdb(cfg.ceiling_cdb);
    let mut limiter = SpeakerLimiter::new(cfg.clone()).expect("construct decay limiter");

    let n = cfg.block_samples();
    let mut impulse = vec![0_i32; n];
    impulse[0] = 1;
    impulse[1] = -1;
    let silence = vec![0_i32; n];
    let mut out = vec![0_i32; n];

    let b0 = limiter
        .process_block(&impulse, &mut out)
        .expect("1-LSB impulse block");
    assert!(b0.peak_abs() <= max_allowed);

    let mut block_ns: Vec<u64> = Vec::with_capacity(SUBNORMAL_DECAY_BLOCKS);
    let mut violations: u64 = 0;
    for _ in 0..SUBNORMAL_DECAY_BLOCKS {
        let t0 = Instant::now();
        let res = limiter.process_block(&silence, &mut out);
        let elapsed_ns = t0.elapsed().as_nanos() as u64;
        block_ns.push(elapsed_ns);
        match res {
            Ok(b) => {
                if b.peak_abs() > max_allowed {
                    violations += 1;
                }
            }
            Err(_) => {
                violations += 1;
            }
        }
    }

    block_ns.sort_unstable();
    let median_us = block_ns[SUBNORMAL_DECAY_BLOCKS / 2] as f64 / 1_000.0;
    let p99_us = block_ns[(SUBNORMAL_DECAY_BLOCKS * 99) / 100] as f64 / 1_000.0;
    let max_us = *block_ns.last().unwrap() as f64 / 1_000.0;

    println!(
        "subnormal_decay ({SUBNORMAL_DECAY_BLOCKS} silent blocks after 1-LSB impulse @ {SAMPLE_RATE_HZ} Hz, idle_release_ms=10000): median={median_us:.2} us, p99={p99_us:.2} us, max={max_us:.2} us (block budget={BLOCK_BUDGET_US:.0} us), violations={violations}"
    );

    assert_eq!(violations, 0, "detected ceiling violations");
    assert!(
        max_us < BLOCK_BUDGET_US,
        "worst subnormal decay block {max_us:.2} us exceeded {BLOCK_BUDGET_US:.0} us block budget"
    );
}

#[test]
#[ignore = "offline worst-case release Stage 2a benchmark; run with --release -- --ignored --nocapture"]
fn worst_case_stage2a_full_protection_chain_block_timing() {
    let mut dsp = worst_case_dsp_config();
    dsp.excursion_hp_hz = Some(150);
    dsp.envelope = None;
    let cfg = LimiterConfig {
        sample_rate_hz: SAMPLE_RATE_HZ,
        channels: CHANNELS,
        period_frames: PERIOD_FRAMES,
        ceiling_cdb: -1500,
        dc_blocker_hz: 20,
        idle_release_ms: 500,
        dsp: Some(dsp),
        protection: Some(ProtectionConfig {
            excursion_hp_hz: 150,
            rms_ceiling_cdb: -1800,
            thermal_tau_ms: 3_000,
            lookahead_frames: 96,
            lookahead_release_ms: 60,
            verifier_headroom_cdb: 50,
            sub_hp_ceiling_cdb: -2200,
        }),
    };
    let max_allowed = max_sample_for_cdb(cfg.ceiling_cdb);
    let mut limiter = SpeakerLimiter::new(cfg.clone()).expect("construct Stage 2a limiter");

    let n = cfg.block_samples();
    let mut inputs: Vec<Vec<i32>> = Vec::with_capacity(4);
    let mut tone = vec![0_i32; n];
    for f in 0..PERIOD_FRAMES {
        let t = f as f64 / f64::from(SAMPLE_RATE_HZ);
        let s = 0.5 * (2.0 * PI * 180.0 * t).sin()
            + 0.35 * (2.0 * PI * 1_000.0 * t).sin()
            + 0.15 * (2.0 * PI * 6_500.0 * t).sin();
        let q = (s * f64::from(i32::MAX)).round() as i32;
        tone[2 * f] = q;
        tone[2 * f + 1] = -q;
    }
    inputs.push(tone);

    let mut noise = vec![0_i32; n];
    let mut rng = 0x9e37_79b9_7f4a_7c15_u64;
    for s in &mut noise {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        *s = (rng >> 32) as i32;
    }
    inputs.push(noise);

    let mut sq = vec![0_i32; n];
    for f in 0..PERIOD_FRAMES {
        let v = if (f / 4).is_multiple_of(2) { i32::MAX } else { -i32::MAX };
        sq[2 * f] = v;
        sq[2 * f + 1] = v;
    }
    inputs.push(sq);

    let mut asym = vec![0_i32; n];
    for f in 0..PERIOD_FRAMES {
        let v = if f % 32 < 4 { i32::MAX } else { -(i32::MAX / 7) };
        asym[2 * f] = v;
        asym[2 * f + 1] = v;
    }
    inputs.push(asym);

    let mut out = vec![0_i32; n];
    let mut now_ns = 1_000_000_000_u64;
    let block_ns = (PERIOD_FRAMES as u64) * 1_000_000_000 / u64::from(SAMPLE_RATE_HZ);
    for blk in 0..WARMUP_BLOCKS {
        let b = limiter
            .process_block_at(&inputs[blk & 3], &mut out, now_ns)
            .expect("warmup Stage 2a block");
        assert!(b.peak_abs() <= max_allowed);
        now_ns += block_ns;
    }

    let mut block_ns_samples: Vec<u64> = Vec::with_capacity(BLOCK_COUNT);
    let mut violations: u64 = 0;
    for blk in 0..BLOCK_COUNT {
        let input = &inputs[blk & 3];
        let t0 = Instant::now();
        let res = limiter.process_block_at(input, &mut out, now_ns);
        let elapsed_ns = t0.elapsed().as_nanos() as u64;
        block_ns_samples.push(elapsed_ns);
        now_ns += block_ns;
        match res {
            Ok(b) => {
                if b.peak_abs() > max_allowed {
                    violations += 1;
                }
            }
            Err(_) => {
                violations += 1;
            }
        }
    }

    block_ns_samples.sort_unstable();
    let median_us = block_ns_samples[BLOCK_COUNT / 2] as f64 / 1_000.0;
    let p99_us = block_ns_samples[(BLOCK_COUNT * 99) / 100] as f64 / 1_000.0;
    let max_us = *block_ns_samples.last().unwrap() as f64 / 1_000.0;

    println!(
        "stage2a_bench ({BLOCK_COUNT} blocks x {PERIOD_FRAMES}f stereo @ {SAMPLE_RATE_HZ} Hz, -15 dBFS peak / -18 dBFS RMS, 150 Hz LR4 + 8 EQ + 96f split lookahead + post-HP2 + persistent thermal + independent i32 verifier): median={median_us:.2} us, p99={p99_us:.2} us, max={max_us:.2} us (block budget={BLOCK_BUDGET_US:.0} us), violations={violations}"
    );

    assert_eq!(violations, 0, "detected Stage 2a safety violations");
    assert!(
        max_us < BLOCK_BUDGET_US,
        "worst Stage 2a block {max_us:.2} us exceeded {BLOCK_BUDGET_US:.0} us block budget"
    );
}
