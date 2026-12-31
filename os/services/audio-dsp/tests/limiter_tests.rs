// SPDX-License-Identifier: GPL-3.0-only
//! Deterministic unit and adversarial verification suite for Stage 1
//! `rouge_audio_dsp::limiter` (`T600`, `S1`).
//! Pure library tests only — zero `/dev/snd` or OS device access.

use std::f64::consts::PI;

use rouge_audio_dsp::limiter::{
    cdb_to_linear, max_sample_for_cdb, BiquadCoeffs, LimiterConfig, LimiterError, SpeakerLimiter,
    MAX_CEILING_CDB,
};
use rouge_audio_dsp::profiles::{SignalPathProfile, J313_MODEL_BOUNDS};

fn j313_limiter_cfg() -> LimiterConfig {
    LimiterConfig {
        sample_rate_hz: J313_MODEL_BOUNDS.sample_rate_hz,
        channels: J313_MODEL_BOUNDS.channels,
        period_frames: J313_MODEL_BOUNDS.period_frames,
        ceiling_cdb: J313_MODEL_BOUNDS.max_ceiling_cdb,
        dc_blocker_hz: J313_MODEL_BOUNDS.dc_blocker_hz,
        idle_release_ms: J313_MODEL_BOUNDS.idle_release_ms,
        dsp: None,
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
