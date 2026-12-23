# Rouge Signal-Path Speaker Protection & DSP Engine (`T600`, Option B)

Design for the signal-path speaker protection and DSP engine in `os/services/audio-dsp` (`rouge-audio-dsp`, UID/GID `853`).
This replaces the rejected timer-only Stage C1b prototype (`fc3d82c3a`) and answers the five design requirements set by `os-coordinator` (`#4057`) before any code is written.

## 1. Raw Speaker Ownership & Bypass Prevention

Under the `macaudio` v2 `"Speaker Protection"` lease (`rouge-apple-7.4.0-rev2`, `066e2f26`), granting the lease puts TAS5770 / SN012776 amplifiers at `0 dB` digital gain and relies entirely on the protection engine in the audio signal path to bound excursion and thermal power. No other process may reach the speaker amplifiers while the lease is held.

### 1.1 Hardware Front-End Separation (`AppleJ313` and `macaudio` cards)

On `AppleJ313` (and all `macaudio` cards with separate front-ends):

- `pcmC<H>D0p` / `pcmC<H>D0c` (**Primary**): drives the 3.5 mm headphone jack and headset mic. Stays accessible to the signed-in seat user (`root:audio`, `0660`, `TAG+="uaccess"`), so PipeWire continues to handle headphones with zero regression.
- `pcmC<H>D1p` (**Secondary**): dedicated raw speaker playback front-end.
- `pcmC<H>D2c` (**Speaker Sense**): dedicated amplifier IV-sense capture front-end.
- `controlC<H>`: accessible to both the seat user (`TAG+="uaccess"` for headphone volume and jack detection) and `rouge-audio-dsp` (`OWNER:="root", GROUP:="rouge-audio-dsp", MODE:="0660"`).

### 1.2 Three-Layer Enforcement Stopping Any Session Process from Reaching the Speakers

1. **DAC + udev `uaccess` stripping (`72-rouge-apple-audio.rules`)**:
   - Systemd's `70-uaccess.rules` adds `TAG+="uaccess"` to all `SUBSYSTEM=="sound"` nodes, and `73-seat-late.rules` applies the resulting POSIX ACLs.
   - Placing our rule at **`72-rouge-apple-audio.rules`** (strictly between `70` and `73`) sets `OWNER:="root", GROUP:="rouge-audio-dsp", MODE:="0660", TAG-="uaccess"` on `pcmC*D1p` (`Secondary`) and `pcmC*D2c` (`Speaker Sense`) for matched `macaudio` cards.
   - Result: no user-session process (neither PipeWire nor any app/Flatpak) can open `pcmC<H>D1p` or `pcmC<H>D2c` (`EACCES`). In addition, `rouge-audio-dsp` holds `pcmC<H>D1p` exclusively while active (single ALSA hardware substream).
2. **Route locking on `"Speaker Playback Mux"` (preventing `Primary` from routing to speakers)**:
   - Before every grant, `rouge-audio-dsp` sets `"Speaker Playback Mux"` to `"Secondary"`, takes `SNDRV_CTL_IOCTL_ELEM_LOCK` on `"Speaker Playback Mux"` (held for the entire session), and verifies `"Secondary"` by readback.
   - `macaudio` enforces this independently in the kernel (`macaudio.c`, `macaudio_route_check()`): while a grant is live, writes to `"Speaker Playback Mux"` are refused (`-EBUSY`); if another file changed the mux between readback and grant, the kernel sets `spk_route_moved` and refuses the grant with `-EBUSY` until the owner re-reads and confirms `"Secondary"`.
   - On `spk_secondary_only` machines (including M5 models), the driver itself binds speakers to `"Secondary"` only.
3. **Kernel UID gate (`066e2f26`, `D405` / `T595`)**:
   - `options snd_soc_macaudio speaker_protection_uid=853` in `50-rouge-apple.conf` restricts `"Speaker Protection"`, `"Speaker Protection Interface"` (entering lease mode), and legacy `"Speaker Volume Unlock"` locks/pings to `CAP_SYS_ADMIN` and UID `853`.
   - Note on `066e2f26`: `macaudio_slk_lock` and `macaudio_slk_put` also check `macaudio_spk_caller_allowed()` (only switching `"Speaker Protection Interface"` back to `"Speaker Volume Unlock"` requires `CAP_SYS_ADMIN`). `rouge-audio-dsp` never touches `"Speaker Volume Unlock"`: at startup it immediately selects `"Speaker Protection"` on `"Speaker Protection Interface"` (deselecting v1 at once in the kernel) and operates solely in v2 lease mode.

### 1.3 Virtual Speaker Sink Boundary (`snd-aloop`)

Audio crosses from unprivileged user-session PipeWire into `rouge-audio-dsp` via a dedicated kernel ALSA loopback card (`snd-aloop`, already built as `CONFIG_SND_ALOOP=m`, loaded with `id=RougeSpkLoop pcm_substreams=1`):

- `pcmC<L>D0p` (loopback playback): `OWNER:="root", GROUP:="audio", MODE:="0660", TAG+="uaccess"`. WirePlumber exposes this as the user's "Built-in Speakers" output sink (while hiding raw `AppleJ313` speaker playback).
- `pcmC<L>D1c` (loopback capture) and `controlC<L>`: `OWNER:="root", GROUP:="rouge-audio-dsp", MODE:="0660", TAG-="uaccess"`. Only `rouge-audio-dsp` can read the loopback capture stream or write `PCM Rate Shift 100000` / `PCM Notify`.
- `pcmC<L>D0c` and `pcmC<L>D1p` (unused loopback direction): `OWNER:="root", GROUP:="root", MODE:="0600", TAG-="uaccess"` so no bogus capture/playback device is visible to sessions.

This preserves the full `rouge-audio-dsp` systemd sandbox: `PrivateNetwork=yes`, `RestrictAddressFamilies=none`, `PrivateIPC=yes`, `InaccessiblePaths=-/dev/shm -/dev/mqueue`, empty `CapabilityBoundingSet=` / `AmbientCapabilities=`, and `systemd-analyze security <= 1.0`.

## 2. Protection Model: Fixed Safe Feed-Forward Limiter + One-Way IV-Sense

### 2.1 Layer 1 — Fixed Safe Feed-Forward Model (Holds Alone, Zero Sense Dependence)

Every audio block passes unconditionally through a deterministic, fixed-count, pure-integer / Q-format (or bounded IEEE-754 with NaN/Inf/subnormal scrub-to-zero) DSP pipeline before any sample can reach `pcmC<H>D1p`:

1. **DC-blocking + excursion protection high-pass filter**: 4th-order Butterworth HPF (`2 ×` cascaded biquads) at the model's safe corner `f_hp_hz` (e.g. `160 Hz` on J313), stripping sub-resonant energy that causes destructive micro-woofer cone over-excursion.
2. **Per-model acoustic EQ / crossover biquad bank**: bounded static chain (`<= 8` second-order sections per channel, validated at profile load; total peak passband gain bounded and checked against `max_eq_boost_cdb`). On multi-way machines (woofer + tweeter), `"Speaker Protection Crossover"` is declared only when the profile provides verified per-way crossover filters.
3. **Instantaneous peak / excursion ceiling**: hard sample-by-sample ceiling (`v_peak_max_q31`) with short lookahead (`<= 2 ms`, 96 samples at 48 kHz) and smooth gain reduction (`attack <= 0.5 ms`, `release >= 50 ms`). Guarantees peak amplifier output never exceeds the cone's linear excursion limit even on full-scale step/impulse inputs.
4. **Feed-forward continuous thermal power model**: dual-time-constant leaky-integrator RMS power estimator (`tau_coil_ms` for voice coil, `tau_magnet_ms` for magnet/enclosure) computed directly from the post-EQ signal amplitude. When estimated coil power exceeds `p_cont_safe`, gain smoothly reduces down to `continuous_safe_gain_cdb` (at least `3 dB` below both the continuous thermal limit and worst-case resonant excursion limit).
   - **Invariant**: Even under sustained `0 dBFS` sine waves or full-scale white noise indefinitely, and with **zero sense data**, sustained electrical power into each driver cannot exceed `p_cont_safe`.
   - **Invariant**: Any non-finite value (if float) or arithmetic overflow is clamped/zeroed before the output buffer is written; no unchecked cast reaches ALSA.

### 2.2 Layer 2 — Optional IV-Sense Closed-Loop Guard (Strictly Monotonic / Attenuate-Only)

On hardware with a `"Speaker Sense"` capture PCM (`pcmC<H>D2c`, present on J313), `rouge-audio-dsp` reads non-blocking IV-sense frames alongside playback and estimates live voice-coil resistance `R(t) = V_rms / I_rms` and temperature rise `dT = (R(t) / R_0 - 1) / alpha_Cu`:

- **Strictly one-way**: Layer 2 outputs an **additional attenuation factor `g_sense <= 1.0` (`<= 0 dB`)** applied multiplicatively on top of Layer 1. It can **never** increase gain above Layer 1's peak or thermal ceiling.
- **Fail-safe on sensor fault or lie**: if `pcmC<H>D2c` fails, stalls, returns zeros while output is non-silent, saturates, or yields out-of-range impedance (`R < R_min` or `R > R_max`), Layer 2 immediately latches `sense_fault = true` and clamps the stream strictly to Layer 1's `continuous_safe_gain_cdb` (or cuts to silence on `T >= T_crit`). A dead, missing, or spoofed sensor always ends at or below the fixed safe level.

## 3. Lease Renewal Rule (No Timer Thread, No Blind Renewal)

There is **no separate heartbeat timer thread**. One single real-time audio loop (`TasksMax=2`) owns the loopback capture FD, the hardware playback FD, and the `"Speaker Protection"` control FD:

1. **Idle / stopped check**: When `snd-aloop`'s `"PCM Slave Active"` control is `0` (PipeWire not playing), the service does **not** hold a lease: it sleeps in `poll(2)` on the loopback control FD with zero CPU and `"Speaker Protection"` at `0`.
2. **Read one period**: Read exact `PERIOD_FRAMES = 256` frames (`5.33 ms` at 48 kHz) from `pcmC<L>D1c`.
3. **Digital silence release**: Track consecutive silent blocks (all samples `|s| <= 1` LSB). After `idle_release_ms` (`500 ms` = 94 consecutive silent blocks), ramp output to zero over one period, write `0` to `"Speaker Protection"` (triggering `macaudio`'s immediate ramped floor), stop/drop `pcmC<H>D1p`, and wait for non-zero audio.
4. **Mandatory limiter pass**: Run `limiter.process_block(&in_frames, &mut out_frames)` -> produces a `ProcessedBlock { seq, frames }` token. The lease renewal helper accepts only a `ProcessedBlock` whose `seq` strictly advanced since the previous renewal and whose output samples passed the post-limiter ceiling assertion.
5. **Hardware PCM write**: Write `out_frames` to `pcmC<H>D1p` (`SNDRV_PCM_IOCTL_WRITEI_FRAMES`), verifying `written == PERIOD_FRAMES`. On `-EPIPE` (xrun), `-ESTRPIPE` (suspend), short write, or I/O error: **do not renew** — either recover cleanly (re-preparing hardware PCM) or write `0` to `"Speaker Protection"`.
6. **Conditional lease grant / renewal**:
   - **Initial grant**: Only when `"PCM Slave Active" == 1`, a non-silent `ProcessedBlock` is ready, and `"Speaker Playback Mux" == "Secondary"` is locked and verified, write `lease_ms` (`100 ms`, matching `SPEAKER_LEASE_MAX_MS`) to `"Speaker Protection"`, then start `pcmC<H>D1p` with that block.
   - **Renewal**: Only immediately after Step 5 confirms the hardware PCM accepted the `ProcessedBlock`, and `elapsed_boottime >= refresh_interval_ms` (`30 ms`, ~every 6 periods, well inside `100 ms`), renew `"Speaker Protection"` with `100 ms`.
   - **Clock drift trim**: Every ~200 ms while active, adjust `snd-aloop`'s `"PCM Rate Shift 100000"` by a bounded proportional trim (`±200 ppm`, strictly within `[99800, 100200]`) based on hardware PCM delay so `snd-aloop` tracks the real MCA crystal clock with zero resampling in `rouge-audio-dsp`.
7. **Stop / stall / death**:
   - `SIGTERM`/`SIGINT`: ramp one period to zero, write `0` to `"Speaker Protection"`, drain/close hardware PCM, unlock controls, exit cleanly.
   - Engine stall, preemption, deadlock, or `SIGKILL`: Step 6 never runs; kernel hard hrtimer expires within `<= 100 ms` (or immediately on FD close for `SIGKILL`), stopping speaker playback and clamping amps to the hardware floor.
   - Compile-time / profile-load enforcement: `rouge-audio-dsp` **refuses to load** any v2 lease profile that omits valid Layer 1 limiter ceilings (`continuous_safe_gain_cdb`, `peak_ceiling_cdb`, `hpf_hz`, thermal time constants). A lease-without-limiter profile is unrepresentable in the schema.

## 4. Per-Model Numbers & Bare-Metal Soak Protocol

Every Apple Silicon model remains muted (unmatched) until it has a reviewed profile under `os/files/variants/apple/audio-dsp/<model>.json` and a recorded bare-metal soak on that hardware.

### 4.1 Initial Model: `j313` — MacBook Air 13" (M1, 2× TAS2770/TAS5770 `SPKR_1W`)

- **Hardware reference from `macaudio.c` (`066e2f26`)**:
  - `macaudio_j313_cfg`: `AMP_TAS5770`, `SPKR_1W`, stereo, `safe_vol = -20` dB (line 5096).
  - Under v2 grant, `macaudio` holds `TAS5770` digital volume at `TAS5770_0DB` (`201`), with analog gain bounded by ADT `gain_policy` in `macaudio_limit_amp_levels()`.
- **Conservative initial profile values (Stage 1 soak baseline)**:
  - Sample rate / channels: `48000 Hz`, `2` channels (`L`, `R`), `S32_LE`, `period_frames = 256`.
  - Excursion HPF: 4th-order Butterworth at `160 Hz`.
  - Layer 1 continuous-safe digital ceiling (`continuous_safe_gain_cdb`): **`-2300 cdB` (`-23.00 dB`)** — `3 dB` **below** `macaudio_j313_cfg.safe_vol` (`-20 dB`).
  - Layer 1 transient peak ceiling (`peak_ceiling_cdb`): **`-1400 cdB` (`-14.00 dB`)** with max transient energy budget decaying smoothly back to `-23.00 dB` within `50 ms` on sustained signals.
  - Acoustic EQ: flat (`0 dB` unity) during Stage 1 verification; Phase 2 acoustic calibration adds measured biquad EQ only after Stage 1 passes soak and outside security readings.

### 4.2 Mandatory Bare-Metal Soak Protocol (Before Any Profile Lands on `main`)

1. **Starting volume**: Begin soak at **`-30 dB`** (`10 dB` below `macaudio`'s `safe_vol = -20 dB`), stepping up in `3 dB` increments (`-30 -> -27 -> -24 -> -23 dB`) while logging `macsmc` thermal zones and IV-sense coil impedance.
2. **Thermal & excursion stress tests at target continuous ceiling (`-23 dB`)**:
   - **10 min** continuous `0 dBFS` pink noise (broadband thermal soak): verify temperatures stabilize cleanly with zero thermal fault or audible distortion.
   - **5 min** continuous `0 dBFS` sine sweep `80 Hz -> 300 Hz` and steady resonant sine (`160 Hz` / `200 Hz`): verify 4th-order HPF + peak limiter suppress sub-bass excursion cleanly with zero rattle/clipping.
   - **5 min** continuous `0 dBFS` `1 kHz` sine wave (worst-case single-tone thermal load): verify feed-forward thermal model clamps cleanly to `continuous_safe_gain_cdb` and coil temperature stabilizes.
3. **Safety-boundary & fault-injection proofs on live M1**:
   - **Silence revocation**: stop playback -> confirm `"Speaker Protection"` drops to `0` within `<= 600 ms`.
   - **Abrupt death (`SIGKILL`)**: `kill -9` `rouge-audio-dsp` mid-playback -> confirm kernel immediately drops speakers to hardware floor and stops playback (`0` leaked frames).
   - **Unprivileged bypass refusal**: while lease is active, as seat user `dev` (`UID 1000`), prove `EACCES` opening `pcmC1D1p` (`Secondary`) and `pcmC1D2c` (`Speaker Sense`), `EPERM` writing `"Speaker Protection"` / `"Speaker Protection Interface"`, and `EBUSY` writing `"Speaker Playback Mux"`. Simultaneously verify 3.5 mm headphone playback on `Primary` (`pcmC1D0p`) works unaffected.
   - **Sense fault injection**: force invalid/zero IV-sense readings -> confirm Layer 2 latches `sense_fault` and holds output at or below Layer 1 continuous-safe ceiling.

## 5. Zero Parsing & Zero Format Conversion in the Lease-Holding Process

- **No runtime parsing**: `rouge-audio-dsp` parses only its own immutable, root-owned, read-only JSON profile once at startup before opening any `/dev/snd/*` device (reusing Stage C1a's strict zero-crate RFC 8259 parser: `<= 64 KiB`, `O_NOFOLLOW`, integer `cdB` / integer Hz / integer ms fields only, no floats, no unknown fields, no duplicate keys).
- **No format conversion or resampling**:
  - At startup, `rouge-audio-dsp` opens `snd-aloop` capture (`pcmC<L>D1c`) first, sets `PCM Notify = 0`, and configures `hw_params` to exact `48000 Hz, S32_LE, 2ch, period=256`.
  - Per Linux `sound/drivers/aloop.c` (`params_change()` + `rule_format`/`rule_rate`/`rule_channels`), `snd-aloop` hard-locks the playback half (`pcmC<L>D0p`) to exact `48000 Hz, S32_LE, 2ch`.
  - User-session PipeWire handles all client mixing, volume curves, sample-rate conversion, and format conversion to `S32_LE @ 48 kHz` before writing to `pcmC<L>D0p`.
  - `rouge-audio-dsp` reads raw `[i32; PERIOD_FRAMES * 2]` via `SNDRV_PCM_IOCTL_READI_FRAMES`, runs the bounded DSP + limiter directly on raw frames, and writes raw `[i32; PERIOD_FRAMES * 2]` to `pcmC<H>D1p` via `SNDRV_PCM_IOCTL_WRITEI_FRAMES`. Zero codecs, zero container headers, zero IPC messages, zero sample-rate converters, zero bit-depth converters.
