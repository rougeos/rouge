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
python3 -I -m unittest discover -s hardware/apple/hil -v
```

## Validating an External Baseline Offline

Validate any external baseline JSON file against `baseline.schema.json` rules
and non-destructive safety invariants without attached hardware:

```sh
python3 -I hardware/apple/hil/rouge-hil.py --validate-baseline /path/to/board.json
```

`validate_baseline` enforces that `bootargs` contains both
`apple_sep.keystore_only=1` and `apple_sep.xart_guard=1` and that
`dpms_off_system_max < display_on_system_max`.

## Running Against Hardware

Attach to an already-booted `ROUGEEL2` target without rebooting:

```sh
python3 -I hardware/apple/hil/rouge-hil.py \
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

python3 -I hardware/apple/hil/rouge-hil.py \
  --board <board-id> \
  --bundle /path/to/kernel-bundle \
  --report /path/to/hil-report.json \
  --reboot-after
```
