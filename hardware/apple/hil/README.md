# `rouge-hil` — Apple Silicon Hardware-in-the-Loop Regression Runner

Host-side Python 3 (stdlib-only) regression harness for tethered bare-metal EL2
qualification over USB CDC-ACM serial against external per-board JSON baselines.

**Warning**: tethered boot and `--reboot-after` force-reboot the target, and the
`sleep_s2r` gate runs real suspend-to-RAM cycles; never point this runner at a
machine with open or unsaved work.

Hardware observation baselines (measured power budgets, per-board DART/PMGR
lists, PCI IDs, and panel modes) are **not** stored in this public repository;
operators supply them at runtime via `--baseline`, `--baselines-dir`, or
`ROUGE_HIL_BASELINES_DIR` (for example from a private baseline checkout).

## Gates

1. **`boot`**: EL2 boot confirmation, `uname -r` matching `min_kernel_prefix`,
   `tainted == 0`, zero kernel `WARNING`/`BUG`/`Oops`/`Call Trace`/`Kernel panic`,
   expected online CPU mask, and host-side `os/tools/kernel-check` when `--bundle`
   is supplied.
2. **`usb_gadget`**: USB CDC-ACM serial enumeration latency within
   `usb_gadget_max_boot_s`, optional DWC3 `int_ep_as_bulk=1` quirk check, and
   minimum `thunderbolt_apple` USB4 domains.
3. **`peripherals`**: `macsmc-battery` capacity, thermal zone sanity,
   `macsmc_input`, expected `/proc/bus/input/devices` entries, expected PCI
   vendor:device IDs, NVMe block device presence, and expected `/proc/asound/cards`
   entries (`snd-soc-macaudio`).
4. **`idle_power`**: `schedutil` governor across cpufreq policies, expected
   `apple-dart` IOMMUs runtime-suspended, expected `pm_genpd` domains off,
   display-on and DPMS-blanked (`fb0/blank=4`) hwmon wattage budgets, and
   optional `apple-pmgr-misc` `tier=idle` check.
5. **`display_gpu`**: `aurora` DRM initialization, `apple-panel-bl` backlight,
   `native_panel_mode` presence, and optional `--expect-5k` external mode check.
6. **`sep_security`**: Non-destructive SEP keystore open, clean xART log,
   `applesep` trusted-keys source, `/dev/hwrng` entropy, and `machine-secret`
   `probe` / `describe` contract checks.
7. **`sleep_s2r`**: `/sys/power/mem_sleep` `deep` availability, `s2idle` wake
   via `apple-pmu-rtc`, and configurable `mem_sleep=deep` suspend-to-RAM cycles
   with post-wake CPU, PCI, RNG, and taint checks.

## Host-Side Unit Tests

Run the synthetic offline test suite (no hardware or external baselines needed):

```sh
python3 -IB -m unittest discover -s hardware/apple/hil -v
```

## Validating an External Baseline Offline

Validate any external baseline JSON file against `baseline.schema.json` rules
and non-destructive safety invariants without attached hardware:

```sh
python3 -IB hardware/apple/hil/rouge-hil.py --validate-baseline /path/to/board.json
```

`validate_baseline` enforces that `bootargs` contains both
`apple_sep.keystore_only=1` and `apple_sep.xart_guard=1` and that
`dpms_off_system_max < display_on_system_max`.

## Running Against Hardware

Attach to an already-booted `ROUGEEL2` target without rebooting:

```sh
python3 -IB hardware/apple/hil/rouge-hil.py \
  --baseline /path/to/board.json \
  --no-boot \
  --gates boot,idle_power,sep_security,peripherals
```

Or resolve `<board>.json` from an external baselines directory via
`ROUGE_HIL_BASELINES_DIR` (or `--baselines-dir`) for a full tethered boot run:

```sh
export ROUGE_HIL_BASELINES_DIR=/path/to/external-baselines
export ROUGE_HIL_AURA_BIN=/path/to/aura.bin
export ROUGE_HIL_PROXY_PYTHON=/path/to/proxy-venv/bin/python
export ROUGE_HIL_AURA_TOOLS=/path/to/aura/proxyclient/tools

python3 -IB hardware/apple/hil/rouge-hil.py \
  --board <board-id> \
  --bundle /path/to/kernel-bundle \
  --report /path/to/hil-report.json \
  --reboot-after
```

## Hardware Validation Matrix & Support Scorecard

In addition to tethered regression gates, `rouge-hil.py` maintains a declarative
pin-tracked hardware support matrix under `matrix/` targeting 100% hardware
support across M1 (`j313`, 58 applicable features) and M5 (`j813`, 69 applicable
features), rendered deterministically into [`SUPPORT.md`](SUPPORT.md):

- `matrix/features.json`: catalog of all 69 Apple Silicon hardware features across
  11 categories (60 automated read-only probes + 9 manual checks), their owning
  task ID, and uncompromising verification criterion.
- `matrix/boards.json`: target board definitions, Device Tree compatible strings
  for auto-detection, and applicable feature sets.
- `matrix/status/<board>.json`: per-board pinned kernel/image status, evidence
  receipts, and task mapping for every remaining gap.

### Validate the Matrix & Scorecard Offline

```sh
python3 -IB hardware/apple/hil/rouge-hil.py validate-matrix
python3 -IB hardware/apple/hil/rouge-hil.py render-support --check
```

### Run an Automated Read-Only Matrix Sweep on a Target

On a running Rouge Apple Silicon machine (strictly read-only — never modifies
NVRAM, speaker unlock state, or triggers sleep):

```sh
python3 -IB hardware/apple/hil/rouge-hil.py matrix \
  --kernel-release "$(uname -r)" \
  --receipt /tmp/matrix-receipt.json
```

Board detection reads `/sys/firmware/devicetree/base/compatible` automatically
(or pass `--board j313` / `--board j813`).

### Apply a Sweep Receipt or Manual Check & Render `SUPPORT.md`

```sh
python3 -IB hardware/apple/hil/rouge-hil.py matrix-update \
  --receipt /tmp/matrix-receipt.json \
  --image-commit <commit-sha> \
  --render-support

# Record a manual physical check (e.g. reboot, lid-close mic/Touch ID):
python3 -IB hardware/apple/hil/rouge-hil.py matrix-update \
  --board j313 \
  --feature reboot \
  --state pass \
  --evidence "Clean SMC reboot verified on bare-metal M1." \
  --render-support
```

## Power & Battery Benchmarking (`power-bench.py`)

Pure Python 3 stdlib (`python3 -IB`) Apple Silicon power, battery-life, and
idle-wakeup harness covering M1 through M5+ targets by auto-discovering
`macsmc_hwmon` power/temp rails, `macsmc-battery`, `/proc/interrupts`
(GPU/DCP/mailbox/AVD), per-process context-switch wakeups + cgroup units, and
`cpufreq`/`cpuidle` cluster residency. Runs locally on the target or remotely
from the host over SSH (`--ssh user@host`, streaming itself to `python3 -IB -`
with zero files installed on the target).

Store measurement JSON and JSONL history artifacts outside tracked paths (for
example under untracked `build/`).

### Standardized Workloads, Duration Profiles & Built-In Drivers

Supported workloads: `dpms-off`, `static-idle`, `idle-audit`, `light-desktop`,
`windowed-video`, `browser-video`, `scroll`, and `wkdm-zram`. Any temporary
DPMS blank (`fb0/blank=4`), panel/keyboard backlight override, external `--cmd`,
virtual `/dev/uinput` device, temporary synthetic video, temporary browser
profile, or temporary `/dev/zram*` device is always restored/released in
`finally`.

Measurement duration presets (`--profile`) standardize sampling windows across
quick checks and steady-state runs (explicit `--duration` or `--settle` always
overrides the profile default):

- `quick`: 15 s duration, 3 s settle
- `standard`: 60 s duration, 5 s settle
- `steady`: 300 s duration, 10 s settle

Every workload result records `"profile"` and `"backlight_pct"` (derived from
`/sys/class/backlight/*/brightness` / `max_brightness` when present).

For the four active daily workloads (`light-desktop`, `scroll`,
`windowed-video`, `browser-video`), passing `--cmd` runs your explicit shell
command identically as before. When `--cmd` is omitted, `power-bench.py` invokes
deterministic built-in drivers and cleanly reports `status="unsupported"` with
an actionable reason if required kernel devices or binaries are unavailable:

- `light-desktop`: Linux `/dev/uinput` synthetic light-activity driver injecting
  gentle periodic `+1/-1 px` pointer micro-nudges while keeping the display
  active.
- `scroll`: Linux `/dev/uinput` smooth-scroll driver emitting `REL_WHEEL_HI_RES`
  and `REL_WHEEL` at `--scroll-hz` (default `60`, supports `120`), alternating
  down/up every 2 s so pages never hit a dead end and recording configured
  `scroll_hz` plus `actual_events_per_sec`.
- `windowed-video`: plays `--video-file PATH` (or generates a temporary
  deterministic 1080p60 synthetic H.264/HEVC MP4 via `ffmpeg` and cleans it up
  in `finally`) windowed in `mpv` (preferring `--hwdec=vaapi --vo=gpu-next`,
  falling back to `--hwdec=auto-safe`) or `gst-launch-1.0`, recording player,
  hwdec mode, `avd_irq_per_sec`, and `gpu_irq_per_sec`.
- `browser-video`: serves a deterministic loopback-only (`127.0.0.1`, ephemeral
  port, zero external network) HTML5 `<video loop muted autoplay>` page backed
  by `--video-file` (or synthetic `ffmpeg` clip) and launches the first
  available installed browser (`chromium`, `google-chrome`, `firefox`, or
  `--browser-bin`) in an isolated temporary profile directory cleaned up in
  `finally`.

```sh
# Measure remotely over SSH with a duration profile and built-in drivers:
python3 -IB hardware/apple/hil/power-bench.py measure \
  --ssh root@<target-host> \
  --profile standard \
  --workload dpms-off,static-idle,light-desktop,windowed-video,browser-video,scroll \
  --scroll-hz 120 \
  --video-file /path/to/sample-1080p60.mp4 \
  --browser-bin chromium \
  --backlight 200 \
  --kbd-backlight 0 \
  --label rev8-check \
  --commit "$(git rev-parse --short HEAD)" \
  --out build/power-after.json \
  --append-history build/power-history.jsonl

# Dedicated 30 s idle daemon wakeup audit:
python3 -IB hardware/apple/hil/power-bench.py idle-audit \
  --ssh root@<target-host> \
  --max-idle-wakes-per-min 5.0
```

### Comparing Runs & Catching Regressions / Brightness Mismatch / Load Creep

When comparing any screen-on workload (`static-idle`, `idle-audit`,
`light-desktop`, `windowed-video`, `browser-video`, `scroll`), `compare` checks
`before` vs `after` `backlight_pct`. If both reports record `backlight_pct` and
`abs(after - before) > 2.0`, `compare` always emits a prominent Markdown warning
and sets `"brightness_mismatch": true` in JSON with the exact `% -> %` delta;
pass `--fail-on-brightness-mismatch` to enforce it as a hard non-zero exit gate.

```sh
# Compare two runs with power, brightness-calibration, idle-wakeup, and GPU IRQ gates:
python3 -IB hardware/apple/hil/power-bench.py compare \
  build/power-before.json build/power-after.json \
  --fail-on-regression-pct 5.0 \
  --fail-on-brightness-mismatch \
  --max-idle-wakes-per-min 5.0 \
  --max-gpu-irq-per-sec 1.0 \
  --allow-daemon rouge-updater.service

# View chronological delta vs baseline and vs previous run across releases:
python3 -IB hardware/apple/hil/power-bench.py history \
  build/power-history.jsonl \
  --workload static-idle
```
