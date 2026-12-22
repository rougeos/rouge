# rouge-audio-dsp

Hardware-agnostic speaker thermal and cone-excursion protection service for Rouge (Stage C1a; [os/docs/service.md](../../docs/service.md)).

## Scope

This service is **strictly speaker protection only** (no digital playback path, no acoustic tuning):

1. **IV-sense thermal & excursion modelling (`src/safety.rs`)**: reads live interleaved V-sense/I-sense capture frames from smart-amplifier capture PCMs, integrates a dual-time-constant voice-coil + magnet thermal ODE per driver with copper-tempco impedance anomaly detection, evaluates a 2nd-order electromechanical cone-displacement filter, cools passively during idle (`cool_idle`), and re-initializes the excursion filter cleanly on sample-rate changes (`set_sample_rate`). All hardware attenuation targets are finite and `<= 0.0 dB` (never boost).
2. **Zero-dependency Linux ALSA ioctl backend (`src/alsa.rs`)**: communicates directly with `/dev/snd/controlC<N>` and `/dev/snd/pcmC<N>D<M>c` via Linux 64-bit `uapi/sound/asound.h` ioctls (no `amixer` subprocesses, no external crates, no C headers). All kernel-driver control names, keepalive magic words, and watchdog timings live in the matched profile's `kernel_guard` block rather than being compiled into the binary.
3. **No maker profiles shipped here**: hardware variants install their own declarative profiles under `/usr/share/rouge/variants/<variant>/audio-dsp/*.json` (with `/usr/share/rouge-audio-dsp/profiles/*.json` as secondary search path). On any machine with no matching profile, `rouge-audio-dsp` logs one line and exits `0` immediately without opening `/dev/snd/*`, `/sys/class/sound`, or `/sys/class/hwmon`.

Future acoustic tuning (hinge-angle EQ, loudness contour, virtual bass, crosstalk cancellation, multi-way acoustic crossovers; D192/Q178) is explicitly out of scope for this service.

## Fail-Safe Kernel Guard (`kernel_guard`)

Every profile **must** declare a `kernel_guard` object with `kind = "alsa_volume_lock"`. Profiles for hardware whose kernel audio driver does not hold speaker amplifiers in a safe low-power state by default (for example, `"none"`) are refused at load time.

- **Mechanism**: designed for platforms whose kernel audio driver caps hardware speaker amplifier volume at a safe low-power level unless a protection daemon periodically renews a kernel watchdog control (for example, a platform smart-amp driver exposing an integer unlock control with a sub-second lease timeout).
- **Profile-supplied ABI parameters**: each profile specifies `unlock_control`, optional `activity_control`, `unlock_magic` (non-zero, non-1 `u32`), `ping_interval_ms` (`10..=5000`), `lease_timeout_ms` (`ping_interval_ms < lease_timeout_ms <= 5000`), and `poll_timeout_ms` (`ping_interval_ms <= poll_timeout_ms < lease_timeout_ms`).
- **Startup and locking**: `rouge-audio-dsp` verifies `unlock_control`, optional `activity_control`, and every driver's `mixer_volume_control` exist on the matched ALSA card, locks `unlock_control` and every driver volume control with `SNDRV_CTL_IOCTL_ELEM_LOCK`, and subscribes to ALSA control events (`SNDRV_CTL_IOCTL_SUBSCRIBE_EVENTS`).
- **Active protection**: while speakers are active, the service opens the sense PCM at the active sample rate (`S32_LE` with `S16_LE` fallback), sends an initial unlock write, refreshes each driver's `[min, max]` volume range via `SNDRV_CTL_IOCTL_ELEM_INFO`, starts clamped at `safe_gain_db <= 0.0`, renews `unlock_control` at `<= ping_interval_ms` **only** while healthy IV-sense frames arrive within `poll_timeout_ms`, and applies `hw_gain_target_db <= 0.0`.
- **Clean shutdown and crash safety**: on `SIGTERM`, `SIGINT`, active sense stall, or PCM/control error, the service immediately clamps all driver volumes to `safe_gain_db`, drops the sense PCM, unlocks controls, and stops pinging. On abrupt termination (`SIGKILL` or `panic = "abort"`), the kernel watchdog expires within `lease_timeout_ms` and re-clamps hardware gain automatically.

## Idle Behavior and Bounded Restarts

- **Idle behavior (no restart storm)**: when speakers are silent (no active playback / no sense frames), `rouge-audio-dsp` stays in an idle wait state rather than exiting or restarting:
  - When `activity_control` is configured and reads `0`, the service keeps the sense PCM closed (allowing playback to select any sample rate and letting amplifiers stay power-gated), stops renewing `unlock_control` so the kernel holds speakers at the safe ceiling, waits on `poll(ctl_fd, POLLIN, 1000 ms)`, and cools the thermal model passively toward ambient. When `activity_control` transitions to a positive rate (`8000..=192000`, or boolean `1` using the profile's nominal `sample_rate`), the service immediately enters the active protection loop.
  - When `activity_control` is `null` and a sense poll times out with no frames, the service treats the silence as idle: it clamps hardware volumes to `safe_gain_db`, stops renewing `unlock_control`, cools the thermal model passively, and keeps waiting cleanly without exiting.
- **Bounded restarts**: `[Unit]` sets `StartLimitIntervalSec=60` and `StartLimitBurst=5` alongside `Restart=on-failure` and `RestartSec=1`. If repeated hardware or sense-PCM failures hit the start limit, systemd stops restarting the service and speakers remain safely clamped at the kernel's low-power safe level until the service is started again or the next boot.

## Threat List (`os/docs/service.md`)

- **Service user and device permissions**: dedicated fixed-UID system user `rouge-audio-dsp` (UID/GID `851`, registered in `os/files/services/users`), `NoNewPrivileges=yes`, `CapabilityBoundingSet=` (empty), `AmbientCapabilities=` (empty), `UMask=0077`, `LimitCORE=0`.
  - The generic unit grants **no** `SupplementaryGroups=audio` membership, so the service cannot open microphones or unrelated capture devices.
  - A hardware variant grants the `rouge-audio-dsp` group access to only the matched card's control and sense PCM nodes via udev; if those nodes are not accessible, the service exits with a plain error message.
- **Who can reach it**: no listening socket and no network access (`PrivateNetwork=yes`, `IPAddressDeny=any`, `RestrictAddressFamilies=AF_UNIX`, `PrivateIPC=yes`, `RemoveIPC=yes`, `KeyringMode=private`). No external process can send RPCs to it.
- **What it opens**:
  - Read-only profile JSON files (`<= 64 KiB`, regular files only, `symlink_metadata` + `O_NOFOLLOW`, strict RFC 8259 parser with deny-unknown-fields and duplicate-key rejection) under `/usr/share/rouge/variants/*/audio-dsp` and `/usr/share/rouge-audio-dsp/profiles` (or `--profiles-dir`).
  - Read-only sysfs identity: `/sys/firmware/devicetree/base/compatible` (`<= 64 KiB`) and `/sys/class/dmi/id/product_name` (`<= 4 KiB`). If no profile matches, nothing else is opened and the process exits `0`.
  - Only when a valid `alsa_volume_lock` profile matches: `/sys/class/sound/card*/id` (read-only), optional `/sys/class/hwmon/hwmon*` matching `amp_hwmon_name` (read-only), and `/dev/snd/controlC<N>` + `/dev/snd/pcmC<N>D<M>c` (`O_NOFOLLOW`, confined by `DevicePolicy=closed` + `DeviceAllow=char-alsa rw` and per-variant udev permissions). Never opens `hidraw`, `/home`, `/var`, `/etc`, or caller-supplied paths.
- **Untrusted inputs**:
  - Live IV-sense PCM frames: non-finite `NaN`/`Inf` values are zeroed before entering filter or thermal ODE state; all temperatures and attenuation targets (`<= 0.0 dB`) are clamped to finite physical bounds.
  - Profile JSON files: oversized, symlinked, duplicate-ID, non-finite, unguarded (`kind != "alsa_volume_lock"`), invalid-timing, or unknown-field profiles fail closed with exit status `1` without touching any audio device.
- **Systemd hardening and `systemd-analyze security` score**:
  - Uses `ProtectSystem=strict`, `ProtectHome=yes`, `PrivateTmp=yes`, `ProtectKernelTunables=yes`, `ProtectKernelModules=yes`, `ProtectKernelLogs=yes`, `ProtectControlGroups=yes`, `ProtectClock=yes`, `ProtectHostname=yes`, `ProcSubset=pid`, `RestrictNamespaces=yes`, `RestrictRealtime=yes`, `LockPersonality=yes`, `MemoryDenyWriteExecute=yes`, `SystemCallArchitectures=native`, `SystemCallFilter=@system-service`, `SystemCallFilter=~@privileged @resources`, `SystemCallErrorNumber=EPERM`.
  - `PrivateDevices=no` is required alongside `DevicePolicy=closed` and `DeviceAllow=char-alsa rw` so the service can open the matched card's `/dev/snd/*` nodes granted by a variant's udev rule. Per `os/docs/service.md`, the unit scores `<= 1.0` (`0.9 SAFE`) in `systemd-analyze security` on RougeOS.
- **Resource limits**: `MemoryMax=32M`, `TasksMax=8` (single-process, single-threaded protection loop with zero external crates and pre-allocated buffers), `StartLimitIntervalSec=60`, `StartLimitBurst=5`, `Restart=on-failure`, `RestartSec=1`. No `[Install]` section: enabled only by hardware variants that require it.
