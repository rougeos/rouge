// SPDX-License-Identifier: GPL-3.0-only
//! Deterministic unit and adversarial verification suite for Stage 1
//! `rouge_audio_dsp::limiter` (`T600`, `S1`).
//! Pure library tests only — zero `/dev/snd` or OS device access.

use std::f64::consts::{FRAC_1_SQRT_2, PI};

use rouge_audio_dsp::dsp::{DspConfig, EqBandConfig, EqBandKind};
use rouge_audio_dsp::limiter::{
    cdb_to_linear, max_sample_for_cdb, BiquadCoeffs, LimiterConfig, LimiterError, SpeakerLimiter,
    MAX_CEILING_CDB,
};
use rouge_audio_dsp::profiles::{SignalPathProfile, J313_MODEL_BOUNDS};
use rouge_audio_dsp::protection::ProtectionConfig;

fn j313_limiter_cfg() -> LimiterConfig {
    LimiterConfig {
        sample_rate_hz: J313_MODEL_BOUNDS.sample_rate_hz,
        channels: J313_MODEL_BOUNDS.channels,
        period_frames: J313_MODEL_BOUNDS.period_frames,
        ceiling_cdb: J313_MODEL_BOUNDS.max_ceiling_cdb,
        dc_blocker_hz: J313_MODEL_BOUNDS.dc_blocker_hz,
        idle_release_ms: J313_MODEL_BOUNDS.idle_release_ms,
        dsp: None,
        protection: None,
        thermal_sense: None,
    }
}

fn fill_sine(buf: &mut [i32], channels: usize, sample_rate_hz: u32, freq_hz: f64, start_frame: u64) {
    let omega = 2.0 * PI * freq_hz / f64::from(sample_rate_hz);
    for (f, frame) in buf.chunks_exact_mut(channels).enumerate() {
        let frame_f = (start_frame + f as u64) as f64;
        let phase = omega * frame_f;
        let sample = (phase.sin() * f64::from(i32::MAX)).round() as i32;
        frame.fill(sample);
    }
}

fn fill_xorshift_noise(buf: &mut [i32], state: &mut u64) {
    for sample in buf.iter_mut() {
        let mut x = *state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        *state = x;
        *sample = (x >> 32) as i32;
    }
}

fn verify_block_ceiling(out: &[i32], max_allowed: u32) {
    for (idx, &sample) in out.iter().enumerate() {
        assert!(
            sample.unsigned_abs() <= max_allowed,
            "sample[{idx}]={sample} (abs={}) exceeded ceiling {max_allowed}",
            sample.unsigned_abs()
        );
    }
}

#[test]
fn j313_stage1_config_is_strictly_bounded_at_minus_30_db() {
    let cfg = j313_limiter_cfg();
    assert_eq!(cfg.sample_rate_hz, 48_000);
    assert_eq!(cfg.channels, 2);
    assert_eq!(cfg.period_frames, 256);
    assert_eq!(cfg.ceiling_cdb, -3000);
    assert_eq!(cfg.dc_blocker_hz, 20);
    assert_eq!(cfg.idle_release_ms, 500);
    cfg.validate().expect("j313 config must validate");

    let mut limiter = SpeakerLimiter::new(cfg.clone()).expect("construct limiter");
    let max_allowed = max_sample_for_cdb(-3000);
    assert_eq!(limiter.max_allowed_sample_u32(), max_allowed);
    assert!((cdb_to_linear(-3000) - 0.03162277660168379).abs() < 1e-12);

    let n = cfg.block_samples();
    let mut input = vec![0_i32; n];
    let mut output = vec![0_i32; n];

    // 1. Full-scale i32::MAX and i32::MIN blocks.
    input.fill(i32::MAX);
    let b = limiter
        .process_block(&input, &mut output)
        .expect("process i32::MAX");
    assert!(b.peak_abs() <= max_allowed);
    verify_block_ceiling(&output, max_allowed);

    input.fill(i32::MIN);
    let b = limiter
        .process_block(&input, &mut output)
        .expect("process i32::MIN");
    assert!(b.peak_abs() <= max_allowed);
    verify_block_ceiling(&output, max_allowed);

    // 2. Full-scale 1 kHz sine wave reaches near -30 dB and never exceeds.
    let mut max_sine_peak = 0_u32;
    for blk in 0..40_u64 {
        fill_sine(
            &mut input,
            cfg.channels,
            cfg.sample_rate_hz,
            1_000.0,
            blk * cfg.period_frames as u64,
        );
        let b = limiter
            .process_block(&input, &mut output)
            .expect("process sine");
        assert!(b.peak_abs() <= max_allowed);
        verify_block_ceiling(b.samples(), max_allowed);
        max_sine_peak = max_sine_peak.max(b.peak_abs());
    }
    assert!(
        u64::from(max_sine_peak) > (u64::from(max_allowed) * 95) / 100,
        "1 kHz sine should reach near -30 dB ceiling, got {max_sine_peak} vs {max_allowed}"
    );

    // 3. Deterministic full-scale white noise.
    let mut rng = 0x9e37_79b9_7f4a_7c15_u64;
    for _ in 0..40 {
        fill_xorshift_noise(&mut input, &mut rng);
        let b = limiter
            .process_block(&input, &mut output)
            .expect("process noise");
        assert!(b.peak_abs() <= max_allowed);
        verify_block_ceiling(&output, max_allowed);
    }

    // 4. Full-scale positive and negative impulses.
    for &imp in &[i32::MAX, i32::MIN] {
        input.fill(0);
        input[0] = imp;
        input[1] = imp;
        let b = limiter
            .process_block(&input, &mut output)
            .expect("process impulse");
        assert!(b.peak_abs() <= max_allowed);
        verify_block_ceiling(&output, max_allowed);
    }
}

#[test]
fn dc_blocker_removes_full_scale_dc_offset() {
    let cfg = j313_limiter_cfg();
    let max_allowed = max_sample_for_cdb(-3000);
    let n = cfg.block_samples();
    let mut output = vec![0_i32; n];

    for &dc_val in &[i32::MAX, i32::MIN] {
        let mut limiter = SpeakerLimiter::new(cfg.clone()).expect("construct limiter");
        let input = vec![dc_val; n];
        let mut first_peak = 0_u32;
        let mut last_peak = u32::MAX;

        // 1.0 second (~188 blocks) of full-scale constant DC.
        for blk in 0..188 {
            let b = limiter
                .process_block(&input, &mut output)
                .expect("dc block");
            verify_block_ceiling(b.samples(), max_allowed);
            if blk == 0 {
                first_peak = b.peak_abs();
            }
            last_peak = b.peak_abs();
        }
        assert!(first_peak > 1_000, "initial step transient should be non-zero");
        assert!(
            last_peak <= 1,
            "DC offset ({dc_val}) should decay to ~0 after 1s, got {last_peak}"
        );
    }
}

#[test]
fn silence_detection_triggers_lease_release_after_idle_window() {
    let cfg = j313_limiter_cfg();
    let mut limiter = SpeakerLimiter::new(cfg.clone()).expect("construct limiter");
    let n = cfg.block_samples();
    let mut input = vec![0_i32; n];
    let mut output = vec![0_i32; n];

    // 500 ms at 48 kHz = 24_000 frames; 93 * 256 = 23_808 (< 24_000), 94 * 256 = 24_064 (>= 24_000).
    for blk in 0..93 {
        let lsb = match blk % 3 {
            0 => 0,
            1 => 1,
            _ => -1,
        };
        input.fill(lsb);
        let b = limiter
            .process_block(&input, &mut output)
            .expect("silent block");
        assert!(b.is_silent());
        assert!(!b.should_release_for_silence());
    }

    input.fill(0);
    let release_blk = limiter
        .process_block(&input, &mut output)
        .expect("94th silent block");
    assert!(release_blk.is_silent());
    assert!(release_blk.should_release_for_silence());

    // Any sample with |s| > 1 LSB resets the silence window immediately.
    input.fill(0);
    input[10] = 2;
    let active_blk = limiter
        .process_block(&input, &mut output)
        .expect("wake block");
    assert!(!active_blk.is_silent());
    assert!(!active_blk.should_release_for_silence());
}

#[test]
fn config_and_biquad_validation_rejects_unsafe_inputs() {
    let base = j313_limiter_cfg();

    // Ceiling above MAX_CEILING_CDB (-600 = -6.00 dB), including 0 dB and positive dB, refused.
    for bad_cdb in [MAX_CEILING_CDB + 1, 0, 100, -9601] {
        let cfg = LimiterConfig {
            ceiling_cdb: bad_cdb,
            ..base.clone()
        };
        assert!(matches!(cfg.validate(), Err(LimiterError::InvalidConfig(_))));
    }

    // DC blocker disabled (0 Hz) or out of range refused in Stage 1.
    for bad_hz in [0, 4, 501] {
        let cfg = LimiterConfig {
            dc_blocker_hz: bad_hz,
            ..base.clone()
        };
        assert!(matches!(cfg.validate(), Err(LimiterError::InvalidConfig(_))));
    }

    // Bad geometry and idle release bounds refused.
    assert!(LimiterConfig {
        sample_rate_hz: 4000,
        ..base.clone()
    }
    .validate()
    .is_err());
    assert!(LimiterConfig {
        channels: 0,
        ..base.clone()
    }
    .validate()
    .is_err());
    assert!(LimiterConfig {
        period_frames: 8,
        ..base.clone()
    }
    .validate()
    .is_err());
    assert!(LimiterConfig {
        idle_release_ms: 10,
        ..base.clone()
    }
    .validate()
    .is_err());

    // Unstable or non-finite biquads rejected.
    let unstable = BiquadCoeffs {
        b0: 1.0,
        b1: 0.0,
        b2: 0.0,
        a1: 0.0,
        a2: 1.0,
    };
    assert!(unstable.validate().is_err());

    let nan_bq = BiquadCoeffs {
        b0: f64::NAN,
        b1: 0.0,
        b2: 0.0,
        a1: 0.0,
        a2: 0.0,
    };
    assert!(nan_bq.validate().is_err());

    // Wrong buffer length zeroes output and returns error.
    let mut lim = SpeakerLimiter::new(base).expect("construct");
    let bad_in = vec![i32::MAX; 10];
    let mut out = vec![12345_i32; 10];
    assert!(matches!(
        lim.process_block(&bad_in, &mut out),
        Err(LimiterError::InvalidBufferLength { .. })
    ));
    assert!(out.iter().all(|&s| s == 0));
}

#[test]
fn profile_without_dsp_matches_stage1_formula_bit_for_bit() {
    let cfg = j313_limiter_cfg();
    assert!(cfg.dsp.is_none());
    let mut lim = SpeakerLimiter::new(cfg.clone()).expect("construct stage1 limiter");

    let dc = BiquadCoeffs::butterworth_highpass(cfg.sample_rate_hz, cfg.dc_blocker_hz).unwrap();
    let gain_lin = cdb_to_linear(cfg.ceiling_cdb).clamp(0.0, 1.0);
    let max_i32 = max_sample_for_cdb(cfg.ceiling_cdb).min(i32::MAX as u32) as i32;
    let max_f = f64::from(max_i32);
    let mut z1 = [0.0_f64; 2];
    let mut z2 = [0.0_f64; 2];

    let n = cfg.block_samples();
    let mut input = vec![0_i32; n];
    let mut out_actual = vec![0_i32; n];
    let mut out_expected = vec![0_i32; n];

    let mut rng = 0x517c_c1b7_2722_0a95_u64;
    for blk in 0..32_u64 {
        match blk % 4 {
            0 => fill_sine(&mut input, 2, cfg.sample_rate_hz, 50.0, blk * 256),
            1 => fill_sine(&mut input, 2, cfg.sample_rate_hz, 1_000.0, blk * 256),
            2 => fill_xorshift_noise(&mut input, &mut rng),
            _ => input.fill(if blk % 8 == 3 { i32::MAX } else { 0 }),
        }
        lim.process_block(&input, &mut out_actual)
            .expect("process_block");
        for (in_f, out_f) in input
            .chunks_exact(cfg.channels)
            .zip(out_expected.chunks_exact_mut(cfg.channels))
        {
            for ch in 0..2 {
                let x = f64::from(in_f[ch]) / 2_147_483_648.0;
                let y = dc.b0 * x + z1[ch];
                z1[ch] = dc.b1 * x - dc.a1 * y + z2[ch];
                z2[ch] = dc.b2 * x - dc.a2 * y;
                out_f[ch] = ((y * gain_lin) * f64::from(i32::MAX))
                    .trunc()
                    .clamp(-max_f, max_f) as i32;
            }
        }
        assert_eq!(out_actual, out_expected, "block {blk} diverged from Stage 1");
    }
}

fn measure_j313_gain_db(cfg: &LimiterConfig, freq_hz: f64, amplitude: f64, settle_blocks: usize) -> f64 {
    let mut lim = SpeakerLimiter::new(cfg.clone()).expect("construct limiter");
    let n = cfg.block_samples();
    let mut input = vec![0_i32; n];
    let mut output = vec![0_i32; n];
    let gain_lin = cdb_to_linear(cfg.ceiling_cdb);
    let omega = 2.0 * PI * freq_hz / f64::from(cfg.sample_rate_hz);

    for blk in 0..settle_blocks {
        for (f, frame) in input.chunks_exact_mut(cfg.channels).enumerate() {
            let phase = omega * ((blk * cfg.period_frames + f) as f64);
            let s = (phase.sin() * amplitude * f64::from(i32::MAX)).round() as i32;
            frame.fill(s);
        }
        lim.process_block(&input, &mut output).expect("settle");
    }

    let measure_blocks = 40;
    let mut sum_in_sq = 0.0_f64;
    let mut sum_out_sq = 0.0_f64;
    for blk in settle_blocks..(settle_blocks + measure_blocks) {
        for (f, frame) in input.chunks_exact_mut(cfg.channels).enumerate() {
            let phase = omega * ((blk * cfg.period_frames + f) as f64);
            let s = (phase.sin() * amplitude * f64::from(i32::MAX)).round() as i32;
            frame.fill(s);
        }
        lim.process_block(&input, &mut output).expect("measure");
        for (&i, &o) in input.iter().zip(output.iter()) {
            let xi = f64::from(i) / 2_147_483_648.0;
            let xo = f64::from(o) / f64::from(i32::MAX);
            sum_in_sq += xi * xi;
            sum_out_sq += xo * xo;
        }
    }
    let rms_in = (sum_in_sq / (measure_blocks * n) as f64).sqrt();
    let rms_out = (sum_out_sq / (measure_blocks * n) as f64).sqrt();
    20.0 * (rms_out / (rms_in * gain_lin)).log10()
}

#[test]
fn shipped_j313_profile_enables_phase2_dsp_and_enforces_minus_30_db_ceiling() {
    let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let j313_path = manifest_dir.join("../../files/variants/apple/audio-dsp/j313.json");
    let text = std::fs::read_to_string(&j313_path).unwrap_or_else(|e| {
        panic!(
            "shipped j313.json missing at {} ({e}); never silently fall back",
            j313_path.display()
        )
    });
    let profile = SignalPathProfile::from_json_str(&text).expect("parse shipped j313.json");
    assert_eq!(profile.limiter.ceiling_cdb, -3000);
    let dsp = profile
        .limiter
        .dsp
        .as_ref()
        .expect("shipped j313.json must enable Phase 2 limiter.dsp");
    assert_eq!(dsp.excursion_hp_hz, Some(150));
    assert_eq!(dsp.eq.len(), 4);
    let env = dsp
        .envelope
        .expect("shipped j313.json must configure dynamic envelope");
    assert_eq!(env.peak_threshold_cdb, -3050);
    assert_eq!(env.attack_ms, 2);
    assert_eq!(env.release_ms, 80);
    assert_eq!(env.rms_target_cdb, -3300);
    assert_eq!(env.rms_window_ms, 2000);

    let cfg = profile.to_limiter_config().expect("to_limiter_config");
    let max_allowed = max_sample_for_cdb(-3000);

    // 1. Sub-bass attenuation via 150 Hz LR4 excursion HPF + 20 Hz DC blocker,
    //    and acoustic EQ shaping at small-signal level (below envelope threshold).
    let g_30 = measure_j313_gain_db(&cfg, 30.0, 0.20, 200);
    let g_50 = measure_j313_gain_db(&cfg, 50.0, 0.20, 180);
    let g_450 = measure_j313_gain_db(&cfg, 450.0, 0.20, 80);
    let g_1k = measure_j313_gain_db(&cfg, 1_000.0, 0.20, 60);
    let g_12k = measure_j313_gain_db(&cfg, 12_000.0, 0.20, 60);

    assert!(g_30 < -50.0, "30 Hz sub-bass should be strongly attenuated, got {g_30:.2} dB");
    assert!(g_50 < -34.0, "50 Hz sub-bass should be strongly attenuated, got {g_50:.2} dB");
    assert!(g_450 < -1.5, "450 Hz enclosure cut should attenuate mid-bass, got {g_450:.2} dB");
    assert!(g_1k.abs() < 1.0, "1 kHz passband should stay near unity, got {g_1k:.2} dB");
    assert!(g_12k > 1.0 && g_12k < 2.6, "12 kHz high-shelf should gently lift air, got {g_12k:.2} dB");

    // 2. Fast-attack & smooth-release envelope dynamics on shipped j313.json:
    //    full-scale 1 kHz burst triggers attenuation quickly; dropping to a quiet
    //    probe tone shows smooth release recovery back toward small-signal level.
    let mut lim = SpeakerLimiter::new(cfg.clone()).expect("construct j313 limiter");
    let n = cfg.block_samples();
    let mut input = vec![0_i32; n];
    let mut output = vec![0_i32; n];
    let omega_1k = 2.0 * PI * 1_000.0 / f64::from(cfg.sample_rate_hz);

    // Measure reference quiet peak (0.10 full scale, well below -30.50/-33.00 dBFS).
    let mut ref_quiet_lim = SpeakerLimiter::new(cfg.clone()).expect("ref quiet limiter");
    let mut ref_quiet_peak = 0_u32;
    for blk in 0..16_u64 {
        for (f, frame) in input.chunks_exact_mut(cfg.channels).enumerate() {
            let s = ((omega_1k * (blk * 256 + f as u64) as f64).sin() * 0.10 * f64::from(i32::MAX))
                .round() as i32;
            frame.fill(s);
        }
        let b = ref_quiet_lim.process_block(&input, &mut output).expect("ref quiet");
        if blk == 15 {
            ref_quiet_peak = b.peak_abs();
        }
    }

    // Drive sustained full-scale 12 kHz burst (+2 dB high-shelf drives both peak & RMS envelope).
    let omega_12k = 2.0 * PI * 12_000.0 / f64::from(cfg.sample_rate_hz);
    let mut burst_settled_peak = 0_u32;
    for blk in 0..120_u64 {
        for (f, frame) in input.chunks_exact_mut(cfg.channels).enumerate() {
            let s = ((omega_12k * (blk * 256 + f as u64) as f64).sin() * f64::from(i32::MAX))
                .round() as i32;
            frame.fill(s);
        }
        let b = lim.process_block(&input, &mut output).expect("burst");
        assert!(b.peak_abs() <= max_allowed);
        verify_block_ceiling(b.samples(), max_allowed);
        if blk == 119 {
            burst_settled_peak = b.peak_abs();
        }
    }
    assert!(
        burst_settled_peak <= max_allowed,
        "burst peak must never exceed -30 dB hard ceiling"
    );

    // Drop immediately to quiet 0.10 full-scale 1 kHz tone: first block is still attenuated
    // by the envelope's release/RMS memory, and later blocks recover smoothly toward ref_quiet_peak.
    let mut early_release_peak = 0_u32;
    let mut late_release_peak = 0_u32;
    for blk in 0..1_200_u64 {
        for (f, frame) in input.chunks_exact_mut(cfg.channels).enumerate() {
            let s = ((omega_1k * (blk * 256 + f as u64) as f64).sin() * 0.10 * f64::from(i32::MAX))
                .round() as i32;
            frame.fill(s);
        }
        let b = lim.process_block(&input, &mut output).expect("release");
        assert!(b.peak_abs() <= max_allowed);
        if blk == 1 {
            early_release_peak = b.peak_abs();
        }
        if blk == 1_199 {
            late_release_peak = b.peak_abs();
        }
    }
    assert!(
        early_release_peak < (ref_quiet_peak * 95) / 100,
        "early post-burst quiet probe should still be attenuated by envelope release ({early_release_peak} vs ref {ref_quiet_peak})"
    );
    assert!(
        late_release_peak > early_release_peak
            && late_release_peak >= (ref_quiet_peak * 95) / 100,
        "envelope should smoothly recover toward unity ({early_release_peak} -> {late_release_peak}, ref {ref_quiet_peak})"
    );

    // 3. Hard ceiling invariant across full-scale sweeps, noise, DC, and impulses.
    let mut stress = SpeakerLimiter::new(cfg.clone()).expect("stress limiter");
    let mut rng = 0x517c_c1b7_2722_0a95_u64;
    for blk in 0..80_u64 {
        match blk % 5 {
            0 => fill_sine(&mut input, 2, cfg.sample_rate_hz, 150.0, blk * 256),
            1 => fill_sine(&mut input, 2, cfg.sample_rate_hz, 1_000.0, blk * 256),
            2 => fill_sine(&mut input, 2, cfg.sample_rate_hz, 12_000.0, blk * 256),
            3 => fill_xorshift_noise(&mut input, &mut rng),
            _ => {
                input.fill(if blk % 10 == 4 { i32::MAX } else { i32::MIN });
            }
        }
        let b = stress.process_block(&input, &mut output).expect("stress");
        assert!(b.peak_abs() <= max_allowed);
        verify_block_ceiling(b.samples(), max_allowed);
    }

    for &imp in &[i32::MAX, i32::MIN] {
        input.fill(0);
        input[0] = imp;
        input[1] = imp;
        let b = stress.process_block(&input, &mut output).expect("impulse");
        assert!(b.peak_abs() <= max_allowed);
        verify_block_ceiling(b.samples(), max_allowed);
    }
}

#[test]
fn dsp_profile_schema_rejects_nyquist_nonpositive_q_and_excessive_gain() {
    const FALLBACK_J313_JSON: &str = r#"{
  "id": "j313",
  "compatibles": ["apple,j313"],
  "model_name": "MacBook Air (M1, 2020)",
  "kernel_guard": {
    "kind": "alsa_signal_path_lease",
    "hw_card_id": "AppleJ313",
    "hw_playback_device": 1,
    "loopback_card_id": "RougeSpkLoop",
    "loopback_capture_device": 1,
    "interface_control": "Speaker Protection Interface",
    "interface_value": "Speaker Protection",
    "lease_control": "Speaker Protection",
    "sleeps_control": "Speaker Protection Sleeps",
    "lease_ms": 100,
    "refresh_interval_ms": 30,
    "route_control": "Speaker Playback Mux",
    "route_value": "Secondary",
    "crossover_control": "Speaker Protection Crossover",
    "speaker_switch": "Speaker Switch",
    "volume_controls": [
      "Left Speaker Playback Volume",
      "Right Speaker Playback Volume"
    ],
    "amp_gain_controls": [
      "Left Amp Gain Volume",
      "Right Amp Gain Volume"
    ],
    "sense_switches": [
      "Left ISENSE Switch",
      "Left VSENSE Switch",
      "Right ISENSE Switch",
      "Right VSENSE Switch"
    ]
  },
  "limiter": {
    "sample_rate_hz": 48000,
    "channels": 2,
    "period_frames": 256,
    "hw_buffer_frames": 2048,
    "ceiling_db": "-30.00",
    "dc_blocker_hz": 20,
    "idle_release_ms": 500,
    "dsp": {
      "excursion_hp_hz": 150,
      "eq": [
        {
          "kind": "low_shelf",
          "freq_hz": 220.0,
          "q": 0.7071,
          "gain_db": 2.0
        },
        {
          "kind": "peaking",
          "freq_hz": 450.0,
          "q": 1.4,
          "gain_db": -2.5
        },
        {
          "kind": "peaking",
          "freq_hz": 2800.0,
          "q": 1.6,
          "gain_db": -1.5
        },
        {
          "kind": "high_shelf",
          "freq_hz": 7500.0,
          "q": 0.7071,
          "gain_db": 2.0
        }
      ],
      "envelope": {
        "peak_threshold_db": "-30.50",
        "attack_ms": 2,
        "release_ms": 80,
        "rms_target_db": "-33.00",
        "rms_window_ms": 2000
      }
    }
  }
}
"#;
    let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let j313_path = manifest_dir.join("../../files/variants/apple/audio-dsp/j313.json");
    let raw = if let Ok(on_disk) = std::fs::read_to_string(&j313_path) {
        assert_eq!(on_disk.trim(), FALLBACK_J313_JSON.trim());
        on_disk
    } else {
        FALLBACK_J313_JSON.to_string()
    };
    assert!(SignalPathProfile::from_json_str(&raw).is_ok());

    for (label, needle, replacement) in [
        ("freq_hz at nyquist", "\"freq_hz\": 450.0", "\"freq_hz\": 24000.0"),
        ("freq_hz above nyquist", "\"freq_hz\": 450.0", "\"freq_hz\": 30000.0"),
        ("q zero", "\"q\": 1.4", "\"q\": 0.0"),
        ("q negative", "\"q\": 1.4", "\"q\": -1.0"),
        ("excessive positive gain", "\"gain_db\": 2.0", "\"gain_db\": 15.0"),
        ("unknown filter kind", "\"kind\": \"peaking\"", "\"kind\": \"allpass\""),
    ] {
        let mutated = raw.replacen(needle, replacement, 1);
        assert_ne!(mutated, raw, "mutation '{label}' did not change input");
        assert!(
            SignalPathProfile::from_json_str(&mutated).is_err(),
            "must reject invalid j313 DSP mutation: {label}"
        );
    }
}

// --- Stage 2a Signal-Path Speaker Protection Verification Suite ---

const BLOCK_NS_48K: u64 = 5_333_333;

fn stage2a_j313_cap_cfg(dsp: Option<DspConfig>) -> LimiterConfig {
    LimiterConfig {
        sample_rate_hz: 48_000,
        channels: 2,
        period_frames: 256,
        ceiling_cdb: -1500, // -15.00 dBFS peak cap
        dc_blocker_hz: 20,
        idle_release_ms: 500,
        dsp,
        protection: Some(ProtectionConfig {
            excursion_hp_hz: 150,
            rms_ceiling_cdb: -1800, // -18.00 dBFS continuous per-channel RMS cap
            thermal_tau_ms: 3_000,
            lookahead_frames: 96, // 2.0 ms @ 48 kHz
            lookahead_release_ms: 60,
            verifier_headroom_cdb: 50, // 0.50 dB governor-to-verifier headroom
            sub_hp_ceiling_cdb: -2200, // -22.00 dBFS sub-HP band cap
        }),
        thermal_sense: None,
    }
}

fn fill_6khz_square(buf: &mut [i32], left_on: bool, right_on: bool) {
    for (f, frame) in buf.as_chunks_mut::<2>().0.iter_mut().enumerate() {
        let v = if (f / 4).is_multiple_of(2) {
            i32::MAX
        } else {
            -i32::MAX
        };
        frame[0] = if left_on { v } else { 0 };
        frame[1] = if right_on { v } else { 0 };
    }
}

fn channel_rms_db(samples: &[i32], ch: usize) -> f64 {
    let mut sum_sq = 0.0_f64;
    let mut count = 0_usize;
    for frame in samples.as_chunks::<2>().0 {
        let s = f64::from(frame[ch]) / f64::from(i32::MAX);
        sum_sq += s * s;
        count += 1;
    }
    if sum_sq <= 0.0 || count == 0 {
        return -120.0;
    }
    10.0 * (sum_sq / count as f64).log10()
}

#[test]
fn stage2a_compulsory_above_minus_30_db_and_exact_minus_15_peak_minus_18_rms() {
    // Any ceiling above -30.00 dBFS without Stage 2a protection MUST fail closed!
    for louder in [-2999, -2000, -1500] {
        let bad = LimiterConfig {
            ceiling_cdb: louder,
            protection: None,
            ..j313_limiter_cfg()
        };
        assert!(
            matches!(bad.validate(), Err(LimiterError::InvalidConfig(_))),
            "ceiling {louder} cdB without Stage 2a protection must be refused"
        );
    }

    // Valid -15.00 dBFS peak / -18.00 dBFS RMS Stage 2a limiter.
    let cfg = stage2a_j313_cap_cfg(None);
    let mut lim = SpeakerLimiter::new(cfg.clone()).expect("construct Stage 2a limiter");
    let hard_max = max_sample_for_cdb(-1500);
    let gov_peak_upper = max_sample_for_cdb(-1545);
    let n = cfg.block_samples();
    let mut input = vec![0_i32; n];
    let mut output = vec![0_i32; n];
    let mut now_ns = 1_000_000_000_u64;

    // Full-scale 1 kHz sine wave: smooth, unclipped, strictly within peak & RMS bounds.
    let mut max_peak = 0_u32;
    let mut rms_acc = 0.0_f64;
    let mut rms_samples = 0_usize;
    for blk in 0..200_u64 {
        fill_sine(&mut input, 2, 48_000, 1_000.0, blk * 256);
        let b = lim
            .process_block_at(&input, &mut output, now_ns)
            .expect("1 kHz sine");
        assert!(b.peak_abs() <= gov_peak_upper && b.peak_abs() < hard_max);
        max_peak = max_peak.max(b.peak_abs());
        if blk >= 40 {
            for frame in b.samples().as_chunks::<2>().0 {
                let s = f64::from(frame[0]) / f64::from(i32::MAX);
                rms_acc += s * s;
                rms_samples += 1;
            }
        }
        now_ns += BLOCK_NS_48K;
    }
    let sine_rms_db = 10.0 * (rms_acc / rms_samples as f64).log10();
    assert!(
        (-19.2..=-18.0).contains(&sine_rms_db),
        "1 kHz full-scale sine settled RMS {sine_rms_db:.2} dBFS expected ~-18.5 dBFS"
    );
    assert!(max_peak > max_sample_for_cdb(-1800), "sine should use peak headroom above -18 dBFS");
}

#[test]
fn stage2a_mono_single_channel_bounded_identically_to_stereo() {
    let cfg = stage2a_j313_cap_cfg(None);
    let n = cfg.block_samples();
    let mut out = vec![0_i32; n];

    let mut measure_settled_rms = |left_on: bool, right_on: bool, ch: usize| -> f64 {
        let mut lim = SpeakerLimiter::new(cfg.clone()).expect("construct");
        let mut input = vec![0_i32; n];
        fill_6khz_square(&mut input, left_on, right_on);
        let mut now_ns = 1_000_000_000_u64;
        let mut sum_sq = 0.0_f64;
        let mut cnt = 0_usize;
        for blk in 0..400_u64 {
            let b = lim
                .process_block_at(&input, &mut out, now_ns)
                .expect("square wave must stay within bounds");
            if blk >= 100 {
                for frame in b.samples().as_chunks::<2>().0 {
                    let s = f64::from(frame[ch]) / f64::from(i32::MAX);
                    sum_sq += s * s;
                    cnt += 1;
                }
            }
            now_ns += BLOCK_NS_48K;
        }
        10.0 * (sum_sq / cnt as f64).log10()
    };

    let stereo_l = measure_settled_rms(true, true, 0);
    let mono_l = measure_settled_rms(true, false, 0);
    let mono_r = measure_settled_rms(false, true, 1);

    assert!((-19.0..=-18.0).contains(&stereo_l), "stereo L={stereo_l:.2} dBFS");
    assert!((-19.0..=-18.0).contains(&mono_l), "mono L={mono_l:.2} dBFS");
    assert!((-19.0..=-18.0).contains(&mono_r), "mono R={mono_r:.2} dBFS");
    assert!(
        (mono_l - stereo_l).abs() < 0.15 && (mono_r - stereo_l).abs() < 0.15,
        "mono single-channel MUST match stereo cap (no 2x coil loophole): stereo={stereo_l:.2} mono_l={mono_l:.2} mono_r={mono_r:.2}"
    );
}

#[test]
fn stage2a_burst_500ms_silence_burst_and_repeated_restarts_stay_strictly_bounded() {
    let cfg = stage2a_j313_cap_cfg(None);
    let n = cfg.block_samples();
    let mut sq = vec![0_i32; n];
    fill_6khz_square(&mut sq, true, true);
    let silence = vec![0_i32; n];
    let mut out = vec![0_i32; n];

    // 1. 10 cycles of (250 ms full-scale burst + 500 ms silence release):
    //    NEVER trips verifier, and independent thermal integration over emitted samples
    //    stays strictly <= -18.00 dBFS across all bursts!
    let mut lim = SpeakerLimiter::new(cfg.clone()).expect("construct");
    let mut now_ns = 1_000_000_000_u64;
    let mut silence_releases = 0_u32;
    let alpha = 1.0 - (-1.0 / (3.0 * 48_000.0_f64)).exp();
    let mut indep_e = cdb_to_linear(-1850).powi(2);
    let cap_e = cdb_to_linear(-1800).powi(2);

    for _cycle in 0..10 {
        for _ in 0..47 {
            let b = lim
                .process_block_at(&sq, &mut out, now_ns)
                .expect("burst block");
            for frame in b.samples().as_chunks::<2>().0 {
                let s = f64::from(frame[0]) / f64::from(i32::MAX);
                indep_e = (1.0 - alpha) * indep_e + alpha * s * s;
                assert!(indep_e <= cap_e, "burst cycle exceeded -18.00 dBFS thermal cap");
            }
            now_ns += BLOCK_NS_48K;
        }
        // M3: Stage 2a flushes the 96-frame lookahead + HPF tail cleanly before counting
        // 500 ms (94 blocks) of silent output toward silence release.
        let mut released_this_cycle = false;
        for sblk in 0..120 {
            let b = lim
                .process_block_at(&silence, &mut out, now_ns)
                .expect("silence block");
            if sblk == 0 {
                assert!(
                    !b.is_silent(),
                    "first silent input block must NOT report is_silent while flushing lookahead tail"
                );
            }
            for frame in b.samples().as_chunks::<2>().0 {
                let s = f64::from(frame[0]) / f64::from(i32::MAX);
                indep_e = (1.0 - alpha) * indep_e + alpha * s * s;
            }
            now_ns += BLOCK_NS_48K;
            if b.should_release_for_silence() {
                silence_releases += 1;
                released_this_cycle = true;
                break;
            }
        }
        assert!(released_this_cycle, "expected silence release after lookahead tail flushed");
    }
    assert_eq!(silence_releases, 10, "expected 10 silence releases");

    // 2. Repeated process restarts (10 fresh SpeakerLimiter::new() in a row playing full-scale
    //    6 kHz square bursts): hot-start ensures EVERY burst stays strictly <= -18.00 dBFS RMS!
    for restart in 0..10 {
        let mut fresh = SpeakerLimiter::new(cfg.clone()).expect("fresh restart");
        let mut ts = 5_000_000_000_u64 + restart * 1_000_000_000;
        let mut sum_sq = 0.0_f64;
        let mut samples = 0_usize;
        for blk in 0..60 {
            let b = fresh
                .process_block_at(&sq, &mut out, ts)
                .expect("restarted burst");
            if blk >= 1 {
                for frame in b.samples().as_chunks::<2>().0 {
                    let s = f64::from(frame[0]) / f64::from(i32::MAX);
                    sum_sq += s * s;
                    samples += 1;
                }
            }
            ts += BLOCK_NS_48K;
        }
        let burst_rms_db = 10.0 * (sum_sq / samples as f64).log10();
        assert!(
            burst_rms_db <= -18.0,
            "restart #{restart} burst RMS {burst_rms_db:.2} dBFS bypassed thermal limit!"
        );
    }
}

#[test]
fn stage2a_lookahead_zero_replay_and_oldest_frame_timestamp_tracking() {
    let cfg = stage2a_j313_cap_cfg(None);
    let n = cfg.block_samples();
    let mut sq = vec![0_i32; n];
    fill_6khz_square(&mut sq, true, true);
    let silence = vec![0_i32; n];
    let mut out = vec![0_i32; n];

    let mut lim = SpeakerLimiter::new(cfg).expect("construct");
    let t1 = 1_000_000_000_u64;
    let t2 = t1 + BLOCK_NS_48K;
    let t3 = t2 + BLOCK_NS_48K;

    // Block 1 after fresh start: first 96 frames are lookahead startup zeros, oldest frame = t1.
    let b1 = lim.process_block_at(&sq, &mut out, t1).expect("block 1");
    assert_eq!(b1.oldest_frame_t_capture_ns(), Some(t1));
    assert!(
        b1.samples()[..96 * 2].iter().all(|&s| s == 0),
        "first 96 frames after reset must be digital zeros"
    );
    assert!(
        b1.samples()[96 * 2..].iter().any(|&s| s != 0),
        "remaining 160 frames of block 1 must carry audio"
    );

    // Block 2: first 96 frames come from block 1 (t1), so oldest_frame_t_capture_ns == Some(t1)!
    let b2 = lim.process_block_at(&sq, &mut out, t2).expect("block 2");
    assert_eq!(b2.oldest_frame_t_capture_ns(), Some(t1));

    // Reset (lease release / stall / capture re-prepare) MUST zero the lookahead delay buffer:
    // feeding silence next emits pure digital zeros (ZERO replay of block 2's buffered tail!).
    lim.reset();
    let b3 = lim.process_block_at(&silence, &mut out, t3).expect("post-reset silence");
    assert!(
        b3.samples().iter().all(|&s| s == 0),
        "zero-replay violation: pre-reset lookahead frames emerged after reset()!"
    );
    assert_eq!(b3.oldest_frame_t_capture_ns(), Some(t3));

    // Backward timestamp tracking (M5): if block B has t_b < t_a while lookahead holds
    // frames from t_a, oldest_frame_t_capture_ns surfaces Some(u64::MAX) so frames_are_fresh
    // ALWAYS fails closed even if `now` advances past `t_a` before the check!
    let t_a = 2_000_000_000_u64;
    let t_b = 1_500_000_000_u64; // backward jump!
    lim.process_block_at(&sq, &mut out, t_a).expect("block A");
    let b_back = lim.process_block_at(&sq, &mut out, t_b).expect("block B");
    assert_eq!(
        b_back.oldest_frame_t_capture_ns(),
        Some(u64::MAX),
        "M5: backward timestamp must surface Some(u64::MAX) for fail-closed engine rejection"
    );
}

#[test]
fn stage2a_adversarial_waveforms_asymmetric_stepped_40hz_and_plus_12db_eq() {
    let dsp = DspConfig {
        excursion_hp_hz: Some(150),
        eq: vec![
            EqBandConfig {
                kind: EqBandKind::LowShelf,
                freq_hz: 220.0,
                q: FRAC_1_SQRT_2,
                gain_db: 4.0,
            },
            EqBandConfig {
                kind: EqBandKind::Peaking,
                freq_hz: 1_000.0,
                q: 2.0,
                gain_db: 4.0,
            },
            EqBandConfig {
                kind: EqBandKind::HighShelf,
                freq_hz: 7_500.0,
                q: FRAC_1_SQRT_2,
                gain_db: 4.0,
            },
        ],
        envelope: None,
    };
    let cfg = stage2a_j313_cap_cfg(Some(dsp));
    let n = cfg.block_samples();
    let hard_max = max_sample_for_cdb(-1500);
    let gov_upper = max_sample_for_cdb(-1545);
    let mut input = vec![0_i32; n];
    let mut output = vec![0_i32; n];
    let mut lim = SpeakerLimiter::new(cfg).expect("construct");
    let mut now_ns = 1_000_000_000_u64;

    // 1. Stepped DC + HF tone bursts (sudden +FS / -FS DC steps every 20 ms).
    for blk in 0..150_u64 {
        let dc_sign = if (blk / 4).is_multiple_of(2) { 0.5 } else { -0.5 };
        for (f, frame) in input.as_chunks_mut::<2>().0.iter_mut().enumerate() {
            let t = (blk * 256 + f as u64) as f64 / 48_000.0;
            let v = (dc_sign + 0.5 * (2.0 * PI * 1_500.0 * t).sin()) * f64::from(i32::MAX);
            frame.fill(v.round() as i32);
        }
        let b = lim
            .process_block_at(&input, &mut output, now_ns)
            .expect("stepped DC burst");
        assert!(b.peak_abs() <= gov_upper && b.peak_abs() < hard_max);
        now_ns += BLOCK_NS_48K;
    }

    // 2. Half-wave rectified asymmetric 300 Hz pulses (heavy DC + sub-HP content).
    for blk in 0..150_u64 {
        for (f, frame) in input.as_chunks_mut::<2>().0.iter_mut().enumerate() {
            let t = (blk * 256 + f as u64) as f64 / 48_000.0;
            let raw = (2.0 * PI * 300.0 * t).sin().max(0.0);
            frame.fill((raw * f64::from(i32::MAX)).round() as i32);
        }
        let b = lim
            .process_block_at(&input, &mut output, now_ns)
            .expect("rectified asymmetric pulse");
        assert!(b.peak_abs() <= gov_upper && b.peak_abs() < hard_max);
        now_ns += BLOCK_NS_48K;
    }

    // 3. Full-scale white noise with +12 dB EQ boost.
    let mut rng = 0xfeed_face_cafe_beef_u64;
    for _ in 0..150 {
        fill_xorshift_noise(&mut input, &mut rng);
        let b = lim
            .process_block_at(&input, &mut output, now_ns)
            .expect("white noise +12 dB EQ");
        assert!(b.peak_abs() <= gov_upper && b.peak_abs() < hard_max);
        assert!(channel_rms_db(b.samples(), 0) <= -17.5);
        now_ns += BLOCK_NS_48K;
    }
}

#[test]
fn m3_stage2a_is_silent_reflects_output_and_m5_backward_clock_after_reset_surfaces_u64_max() {
    let cfg = stage2a_j313_cap_cfg(None);
    let n = cfg.block_samples();
    let mut sq = vec![0_i32; n];
    fill_6khz_square(&mut sq, true, true);
    let silence = vec![0_i32; n];
    let mut out = vec![0_i32; n];

    // M3: after loud audio, the first silent input block flushes the 96-frame loud lookahead
    // tail. ProcessedBlock::is_silent() MUST be false while peak_abs() > 1 LSB!
    let mut lim = SpeakerLimiter::new(cfg).expect("construct");
    let t1 = 1_000_000_000_u64;
    let t2 = t1 + BLOCK_NS_48K;
    lim.process_block_at(&sq, &mut out, t1).expect("loud block");
    let b_tail = lim.process_block_at(&silence, &mut out, t2).expect("tail block");
    assert!(b_tail.peak_abs() > 1000, "expected loud lookahead tail");
    assert!(
        !b_tail.is_silent(),
        "M3 FAIL: ProcessedBlock::is_silent() must be false while flushing loud lookahead tail"
    );

    // M5: strictly backward timestamp after reset() (empty ts_ring) MUST still surface Some(u64::MAX).
    let t_a = 2_000_000_000_u64;
    let t_b = 1_500_000_000_u64;
    lim.process_block_at(&sq, &mut out, t_a).expect("block A");
    lim.reset();
    let b_back = lim.process_block_at(&sq, &mut out, t_b).expect("block B");
    assert_eq!(
        b_back.oldest_frame_t_capture_ns(),
        Some(u64::MAX),
        "M5 FAIL: backward clock after reset() must surface Some(u64::MAX)"
    );
}
