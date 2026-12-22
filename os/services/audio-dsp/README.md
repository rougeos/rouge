# rouge-audio-dsp

Hardware-agnostic speaker thermal and cone-excursion protection service for Rouge (Stage C1a; [os/docs/service.md](../../docs/service.md)).

## Scope

This service is **strictly speaker protection only** (no digital playback path, no acoustic tuning):

1. **IV-sense thermal & excursion modelling (`src/safety.rs`)**: reads live interleaved V-sense/I-sense capture frames from smart-amplifier capture PCMs, integrates a dual-time-constant voice-coil + magnet thermal ODE per driver via unconditionally stable single-step Backward (Implicit) Euler with copper-tempco impedance anomaly detection, evaluates a 2nd-order electromechanical cone-displacement filter, starts clamped at `safe_gain_db` with each voice coil initialized at the warning temperature (`warn_coil_temp_c`) so modeled cooling is required before lifting, fails closed on any non-finite input or arithmetic state (latching a safety fault that blocks lease renewal), cools passively only on confirmed idle intervals (`cool_idle`), and re-initializes the excursion filter cleanly on sample-rate changes (`set_sample_rate`). All hardware attenuation targets are finite and strictly bounded to `safe_gain_db..=max_gain_db` (`<= 0.0 dB`, never boost).
2. **Zero-dependency Linux ALSA ioctl backend (`src/alsa.rs`)**: communicates directly with `/dev/snd/controlC<N>` and `/dev/snd/pcmC<N>D<M>c` via Linux 64-bit `uapi/sound/asound.h` ioctls (no `amixer` subprocesses, no external crates, no C headers). All kernel-driver control names, keepalive magic words, continuous-safe ceiling (`max_gain_db`), and watchdog timings live in the matched profile rather than being compiled into the binary.
3. **No maker profiles shipped here**: hardware variants install their own declarative profiles under `/usr/share/rouge/variants/<variant>/audio-dsp/*.json` (with `/usr/share/rouge-audio-dsp/profiles/*.json` as secondary search path). On any machine with no matching profile, `rouge-audio-dsp` logs one line and exits `0` immediately without opening `/dev/snd/*`, `/sys/class/sound`, or `/sys/class/hwmon`.

Future acoustic tuning (hinge-angle EQ, loudness contour, virtual bass, crosstalk cancellation, multi-way acoustic crossovers; D192/Q178) is explicitly out of scope for this service.

## Fail-Safe Kernel Guard (`kernel_guard`)

Every profile **must** declare a `kernel_guard` object with `kind = "alsa_volume_lock"` and an explicit continuous-safe ceiling `max_gain_db` (`safe_gain_db < max_gain_db <= 0.0`, with `safe_gain_db` in `-60.0..=-6.0`). Profiles missing `max_gain_db` or targeting hardware whose kernel audio driver does not hold speaker amplifiers in a safe low-power state by default (for example, `"none"`) are refused at load time.

- **Mechanism**: designed for platforms whose kernel audio driver caps hardware speaker amplifier volume at a safe low-power level unless a protection daemon periodically renews a kernel watchdog control.
- **Profile-supplied ABI parameters**: each profile specifies `unlock_control`, optional `activity_control`, `unlock_magic` (non-zero, non-1 `u32`), `ping_interval_ms` (`10..=5000`), `lease_timeout_ms` (`ping_interval_ms < lease_timeout_ms <= 5000`), and `poll_timeout_ms` (`ping_interval_ms <= poll_timeout_ms < lease_timeout_ms`).
- **Startup and locking**: `rouge-audio-dsp` matches the card ID strictly (exact match only, rejecting ambiguity), resolves `unlock_control`, optional `activity_control`, and every driver's `mixer_volume_control` uniquely with disjoint `numid` roles, locks `unlock_control` and every driver volume control with `SNDRV_CTL_IOCTL_ELEM_LOCK`, and subscribes to ALSA control events (`SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS`).
- **Active protection**: on every session start, `rouge-audio-dsp` writes `safe_gain_db` while the kernel lock is still engaged, opens non-blocking sense PCM capture (`S32_LE` with `S16_LE` fallback and two-stage `HW_REFINE`), and withholds the first `unlock_control` write until fresh valid sense frames arrive. After fresh valid frames arrive, it unlocks, refreshes each driver's `[min, max]` volume range (verifying `safe_gain_db` representability), and applies protective gain through a single gain-write point enforcing `max_gain_db` with conservative `.ceil()` attenuation rounding and complete multi-control writes. Every subsequent renewal occurs strictly after all gain writes succeed and only when no stop signal or safety fault is active, under an absolute `poll_timeout_ms` freshness deadline.
- **In-service XRUN and suspend recovery**: `EPIPE` overruns and `ESTRPIPE` suspends enter an `Unknown` clamped state (applying `safe_gain_db`, invalidating cached raw values, halting lease renewals, and preserving thermal state with zero passive cooling), recover in-service (`PREPARE`+`START` or `RESUME` with bounded backoff), and require fresh valid sense frames before renewing again.
- **Clean shutdown and crash safety**: on `SIGTERM`, `SIGINT`, or fatal device error, an idempotent shutdown routine clamps all driver volumes to `safe_gain_db`, best-effort revokes the unlock control when `0` is in range, drops the sense PCM, unlocks controls once, and stops pinging. On abrupt termination (`SIGKILL` or `panic = "abort"`), the kernel watchdog expires within `lease_timeout_ms` and re-clamps hardware gain automatically.

## Idle Behavior and Bounded Restarts

- **Three-state idle and capture tracking**:
  - `IdleConfirmed`: entered only when `activity_control` is configured and just read `0`. The sense PCM stays closed, `unlock_control` is not renewed, and passive cooling (`cool_idle`) is credited strictly for elapsed time between consecutive confirmed-idle reads.
  - `CaptureValid`: fresh valid IV-sense frames were just read and validated; thermal state evolves from measured power.
  - `Unknown`: startup before first frame, poll timeout without confirmed `activity == 0`, XRUN/suspend recovery, or transient capture error. Hardware is clamped to `safe_gain_db`, renewals stop, and zero passive cooling is credited until confirmed idle or fresh valid capture resumes.
- **Bounded restarts**: `[Unit]` sets `StartLimitIntervalSec=60` and `StartLimitBurst=5` alongside `Restart=on-failure` and `RestartSec=1`. Recoverable XRUNs, suspends, and transient capture glitches are handled in-service while clamped so normal playback does not exhaust the start limit.

## Threat List (`os/docs/service.md`)

- **Service user and device permissions**: dedicated fixed-UID system user `rouge-audio-dsp` (UID/GID `851`, registered in `os/files/services/users`), `NoNewPrivileges=yes`, `CapabilityBoundingSet=` (empty), `AmbientCapabilities=` (empty), `UMask=0077`, `LimitCORE=0`.
  - The generic unit grants **no** `SupplementaryGroups=audio` membership, so the service cannot open microphones or unrelated capture devices.
  - `DevicePolicy=closed` with `DeviceAllow=char-alsa rw` allows the ALSA character device class at the cgroup layer; hardware variants grant the `rouge-audio-dsp` group DAC access to only the matched card's control and sense PCM nodes via udev.
- **Who can reach it**: no listening socket and no network or socket families (`PrivateNetwork=yes`, `IPAddressDeny=any`, `RestrictAddressFamilies=none`, `PrivateIPC=yes` isolating SysV IPC, `RemoveIPC=yes`, `KeyringMode=private`). No external process can send RPCs to it.
- **What it opens**:
  - Read-only profile JSON files (`<= 64 KiB`, regular files only, `symlink_metadata` + `O_NOFOLLOW`, strict RFC 8259 parser with deny-unknown-fields and duplicate-key rejection) under `/usr/share/rouge/variants/*/audio-dsp` and `/usr/share/rouge-audio-dsp/profiles` (or `--profiles-dir`).
  - Read-only sysfs identity: `/sys/firmware/devicetree/base/compatible` (`<= 64 KiB`) and `/sys/class/dmi/id/product_name` (`<= 4 KiB`). If no profile matches, nothing else is opened and the process exits `0`.
  - Only when a valid `alsa_volume_lock` profile matches: `/sys/class/sound/card*/id` (read-only), optional `/sys/class/hwmon/hwmon*` matching `amp_hwmon_name` (read-only), and `/dev/snd/controlC<N>` + `/dev/snd/pcmC<N>D<M>c` (`O_NOFOLLOW | O_NONBLOCK | O_CLOEXEC`). Never opens `hidraw`, `/home`, `/var`, `/etc`, or caller-supplied paths.
- **Untrusted inputs**:
  - Live IV-sense PCM frames: any non-finite input or intermediate arithmetic state latches a fail-closed safety fault (clamping to `safe_gain_db` and blocking lease renewal).
  - Profile JSON files: oversized, symlinked, duplicate-ID, non-finite, unguarded (`kind != "alsa_volume_lock"`), missing `max_gain_db`, out-of-bounds physical calibration, invalid-timing, duplicate-control, or unknown-field profiles fail closed with exit status `1` without touching any audio device.
- **Systemd hardening and `systemd-analyze security` score**:
  - Uses `ProtectSystem=strict`, `ProtectHome=yes`, `PrivateTmp=yes`, `ProtectKernelTunables=yes`, `ProtectKernelModules=yes`, `ProtectKernelLogs=yes`, `ProtectControlGroups=yes`, `ProtectClock=yes`, `ProtectHostname=yes`, `ProtectProc=invisible`, `ProcSubset=pid`, `RestrictNamespaces=yes`, `RestrictRealtime=yes`, `RestrictSUIDSGID=yes`, `LockPersonality=yes`, `MemoryDenyWriteExecute=yes`, `SystemCallArchitectures=native`, `SystemCallFilter=@system-service`, `SystemCallFilter=~@privileged @resources`, `SystemCallErrorNumber=EPERM`.
  - Per `os/docs/service.md`, the unit scores `<= 1.0` in `systemd-analyze security` on RougeOS.
- **Resource limits**: `Nice=-10`, `MemoryMax=32M`, `TasksMax=2` (single-process, single-threaded protection loop with zero external crates and pre-allocated buffers), `StartLimitIntervalSec=60`, `StartLimitBurst=5`, `Restart=on-failure`, `RestartSec=1`. No `[Install]` section: enabled only by hardware variants that require it.
