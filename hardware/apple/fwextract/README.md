# Apple Silicon Per-Machine Vendor Firmware Extractor

Pure Python 3 standard-library-only (`GPL-3.0-only`, `D477`), read-only extractor for Apple Silicon
Macs. Stages strictly allowlisted per-machine vendor firmware into
`/run/rouge-apple-firmware/firmware` fresh on every boot without bundling vendor
firmware in the repository or OCI images and without ever opening internal NVMe
partitions for write.

## Staged Targets

| Subsystem | Runtime target(s) under `/run/rouge-apple-firmware/firmware` | Mode |
| --- | --- | --- |
| Wi-Fi (`brcmfmac`) | `brcm/brcmfmac<chip><step>-pcie.apple,<board>*.{bin,txt,clm_blob,txcap_blob,sig}` | `0644` |
| Bluetooth (`hci_bcm4377`) | `brcm/brcmbt<chip><step>-apple,<board>[-<vendor>].{bin,ptb}` | `0644` |
| Touch ID (`apple-sep`) | `apple/mesacal-<board>.bin` (or `apple/mesa_calibration.bin`), optional `apple/msrk-<board>.bin` | `0600` |
| Camera ISP tuning (`apple-isp`) | `apple/isp_<id>_<rev>XX.dat` (staged by `rouge-apple-fwextract-isp.service`) | `0644` |
| Ambient light sensor calibration | `apple/aop-als-cal.bin` (machine-area staged via `--stage-als-cal` after `rouge-machine-area.service`) | `0644` |
| Apple Video Decoder (`apple-avd`) | Excluded from runtime allowlist; uses open-source firmware in sealed `/usr/lib/firmware/apple/` | sealed |

## Trust Boundary

Whoever can write the internal disk can make this program stage bytes of their
choosing under an allowed name; the hashes catch accidents, not an attacker.

- APFS Fletcher-64 checksums and sealed B-tree SHA-256 node hashes detect
  accidental corruption and unsealed tree downgrades, and any integrity,
  permission, or ambiguity failure on a candidate source partition aborts the
  entire run without falling back to another partition.
- APFS B-tree metadata hashes do not cover raw file data blocks, and this
  extractor does not independently anchor the APFS tree root or verify vendor
  cryptographic signatures on factory manifests.
- Protecting extracted firmware against an offline disk writer on Apple Silicon
  depends on verified boot (Q114) and the open decision tracked in Q300.

## Security Invariants

1. **Read-only disk access**: Block devices are opened exclusively with
   `O_RDONLY | O_NOFOLLOW | O_CLOEXEC`. Partition discovery restricts itself to
   internal `nvme-apple` partitions typed by udev as Apple ISC, APFS, or
   Recovery GPT partitions, sorted numerically.
2. **Dedicated non-root confinement**: `rouge-apple-fwextract.service` runs as
   dedicated system user `rouge-apple-fwextract` (UID `852`, registered in
   `os/files/services/users`) with zero Linux capabilities,
   `RestrictAddressFamilies=none`, `DevicePolicy=closed`,
   `DeviceAllow=block-blkext r`, `InaccessiblePaths=-/dev/shm -/dev/mqueue`,
   `After=local-fs.target systemd-udevd.service` (waiting boundedly only for
   internal `nvme-apple` partition udev database entries rather than pulling in
   `systemd-udev-settle.service`), and
   `RuntimeDirectory=rouge-apple-firmware`
   (`ReadWritePaths=/run/rouge-apple-firmware`). Udev rules in
   `70-rouge-apple.rules` assign `GROUP:="rouge-apple-fwextract"` and
   `MODE:="0440"` strictly to internal `nvme-apple` GPT partitions carrying the
   Apple ISC, APFS, or Recovery partition type GUIDs — never to whole disks,
   external drives, or Rouge's own Linux/LUKS partitions (while their GPT
   partition type is untouched).
3. **One source per boot, one candidate, or fail (D302)**: `--source` selects
   `auto` (default), `macos`, or `recovery`, and never mixes sources on a boot.
   In `auto` mode, internal Apple APFS partitions are inspected first; when a
   sealed macOS System volume holds firmware, Wi-Fi, Bluetooth, and camera
   tuning are extracted exclusively from it without opening the Recovery
   partition. Only when no Apple APFS partition holds a sealed macOS System
   volume (a Rouge-only install) does `auto` fall back to the retained internal
   Recovery container (requiring its inner volume to be sealed as well). Every
   candidate partition of the chosen source is inspected; no partition silently
   wins by name order. If more than one container, or more than one matching
   volume in a container, holds firmware, the run fails naming all candidates.
   A candidate partition that returns `EACCES`, is not valid APFS, has a sealed
   System volume lacking firmware, or fails any Fletcher-64, SHA-256,
   unsealed-downgrade, DER, or structure check aborts the entire run with no
   fallback.
4. **Run-level resource budgets**: A single shared `RunBudget` bounds total
   B-tree node visits (`8192`), total media bytes read (`64 MiB`), total
   inflated payload bytes (`32 MiB`, checked before decompression), total
   decompressed chunks (`512`), total staged files (`64`), and block/chunk
   cache memory (`4 MiB`) across the entire run. Only the single newest
   snapshot (highest XID) is inspected per volume, and B-tree cycle/depth
   bounds are enforced on every tree walk.
5. **Strict allowlist, ASCII-only names, and anti-shadowing**: Input filenames
   must be pure ASCII (no Unicode case-folding collisions). Distinct on-disk
   files mapping to the same target relative path are refused. Every target
   must match a compiled allowlist regex and must not exist (raw, `.zst`,
   `.xz`, or symlink) in any of the kernel's four sealed firmware search
   directories under `/usr/lib/firmware` (`<dir>`, `<dir>/updates`,
   `<dir>/<release>`, `<dir>/updates/<release>`). `apple/aop-als-cal.bin` is
   deliberately excluded from `ALLOWED_RELPATH_PATTERNS` so untrusted NVMe APFS
   extraction can never stage it; it can only be staged by `--stage-als-cal`
   from the per-service machine area
   (`/var/lib/rouge/area/services/rouge-apple-fwextract/aop-als-cal.bin`) after
   `rouge-machine-area.service`, bounded to 1–65536 bytes, rejecting symlink
   parents/leaves, non-regular files, and sealed-firmware shadows.
6. **Fail-closed locked atomic publish**: Non-dry-run staging acquires an
   exclusive non-blocking `flock` on `/run/rouge-apple-firmware/.fwextract.lock`,
   validates the manifest path, removes stale temporary dot-entries, and wipes
   any pre-existing `/run/rouge-apple-firmware/firmware` and `manifest.json`
   before parsing begins (so even `SIGTERM`/`SIGKILL`/OOM leaves nothing
   published). Every systemd unit running `fwextract` without `--dry-run` must
   be mutually ordered with `After=`, as the staging lock does not wait. The
   JSON manifest (`/run/rouge-apple-firmware/manifest.json`,
   outside the firmware tree) is validated and staged before swapping
   `/run/rouge-apple-firmware/firmware`. Any error cleans up temporary
   directories, wipes any stale output and manifest, emits a single-line reason
   on stderr, and exits non-zero.
7. **Privilege separation**: `rouge-apple-wireless-load.service` runs in a
   separate unit (`Requires=rouge-apple-fwextract.service`) holding only
   `CAP_SYS_MODULE`, with `PrivateDevices=yes`, `DevicePolicy=closed`,
   `InaccessiblePaths=-/dev/shm -/dev/mqueue`, `RestrictAddressFamilies=none`,
   `ProtectProc=invisible` (leaving `/proc/cmdline` visible to `modprobe` so
   kernel command-line `module_blacklist=` and options remain honored), and
   strict `ExecStart=/usr/bin/modprobe ...` lines (no `-` prefix) so a failed
   module load leaves the unit visibly failed.

## Threat List

- **Who can reach it**: No socket, no IPC, no network listener. Started once at
  boot by systemd as a oneshot unit (`rouge-apple-fwextract.service`).
- **What it can do that an unprivileged user cannot**:
  `rouge-apple-fwextract.service` (UID `852`, zero capabilities) holds
  read-only `0440` group access strictly to internal `nvme-apple` GPT Apple
  ISC, APFS, and Recovery partitions (never whole disks, external drives, or
  Rouge's own partitions while their GPT partition type is untouched) and
  writes only under `/run/rouge-apple-firmware`. In `--stage-als-cal` mode (run
  after `rouge-machine-area.service`), it performs no block-device access or
  APFS parsing; it reads only its own machine-area file
  (`/var/lib/rouge/area/services/rouge-apple-fwextract/aop-als-cal.bin`) and
  stages `apple/aop-als-cal.bin` (`0644`) with its own manifest
  (`/run/rouge-apple-firmware/manifest-als.json`) under `.fwextract.lock`
  without disturbing other subsystems' staged files.
  `rouge-apple-wireless-load.service` holds only `CAP_SYS_MODULE` to invoke
  `/usr/bin/modprobe` for `brcmfmac` and `hci_bcm4377`, with no device access
  and no disk parsing.
- **What it reads that an attacker with disk access controls**: Internal NVMe
  APFS container metadata, B-trees, compressed streams, and DER/IMG4 records
  (all treated as untrusted input); in `--stage-als-cal` mode, only the
  per-service machine-area file `aop-als-cal.bin` (bounded to 64 KiB, regular
  file only, `O_NOFOLLOW` on parent and leaf).
- **What it does when it cannot tell**: Fails closed with a non-zero exit code
  and a single-line error on stderr, cleans up any temporary staging directory,
  wipes any stale `/run/rouge-apple-firmware/firmware` and `manifest.json`, and
  prevents `rouge-apple-wireless-load.service` from loading wireless drivers.
  In `--stage-als-cal` mode, an absent source file cleans any stale
  `manifest-als.json` and exits `0` (`skipped`) so boots before one-time
  capture succeed; any validation or write error cleans up temporary files and
  any stale `manifest-als.json` and exits non-zero without touching other
  subsystems' firmware files.
- **Resource bounds (`T473`, resolved)**:
  - Internal B-tree node lookups (`_iter_fext_extents` and `iter_obj_records`)
    binary-search separator keys in `O(log N)` per node, and the shared block
    cache is capped at `4 MiB` so worst-case high-fanout and resource-fork
    inputs stay well inside `TimeoutStartSec=30s` and `MemoryMax=128M`. Because
    pre-existing output and `manifest.json` are cleared under `.fwextract.lock`
    before parsing begins, any timeout or OOM still fails closed with nothing
    published.

## Boot Integration

Packaged by `os/elements/variants/apple/fwextract.bst` and
`os/elements/variants/apple/config.bst`:

- `os/files/variants/apple/kargs.d/50-rouge-apple.toml`:
  `firmware_class.path=/run/rouge-apple-firmware/firmware`
- `os/files/variants/apple/modprobe.d/50-rouge-apple.conf`:
  blacklists `brcmfmac` and `hci_bcm4377` until extraction completes
- `os/files/variants/apple/sysusers/rouge-apple-fwextract.conf`:
  creates system user `rouge-apple-fwextract` (UID `852`)
- `os/files/variants/apple/udev/70-rouge-apple.rules`:
  sets `GROUP:="rouge-apple-fwextract"`, `MODE:="0440"` strictly on internal
  `nvme-apple` GPT Apple ISC, APFS, and Recovery partitions
- `os/files/variants/apple/systemd/rouge-apple-fwextract.service` (core run:
  `--exclude isp`, `MemoryMax=128M`, `MemorySwapMax=0`, `SuccessExitStatus=2`),
  `os/files/variants/apple/systemd/rouge-apple-wireless-load.service`, and
  `os/files/variants/apple/systemd/rouge-apple-fwextract-isp.service` (camera
  run: `--only isp`, runs after wireless load, merges only ISP files into
  `/run/rouge-apple-firmware/firmware` with its own
  `/run/rouge-apple-firmware/manifest-isp.json`, `MemoryMax=128M`,
  `MemorySwapMax=0`)

### Start Timing

Measured on an Apple Silicon laptop (`TimeoutStartSec=30s` for each unit):

- **macOS System volume source** (dual-boot): ~0.51 s for the core run
  (`rouge-apple-fwextract.service`) and ~0.50 s for the camera tuning run
  (`rouge-apple-fwextract-isp.service`).
- **Recovery source** (Rouge-only, D302): ~0.49 s for the core run and ~0.24 s
  for the camera tuning run.

### Camera Driver Timing (`apple-isp`)

The `apple-isp` driver does **not** request its sensor tuning file at device
probe: probe only records the expected setfile name. It calls
`firmware_request_nowarn()` inside `isp_ch_load_setfile()` on the
`apple_isp_start_camera()` path when a camera stream starts (`isp-v4l2.c`
`start_streaming` -> `apple_isp_start_camera()` ->
`isp_ch_configure_capture()` -> `isp_ch_load_setfile()`). Running
`rouge-apple-fwextract-isp.service` after `rouge-apple-fwextract.service` and
`rouge-apple-wireless-load.service` therefore never races with driver probe and
requires no module reload or device rebind; the tuning files are staged before
userspace opens a camera stream, and each new stream start requests them fresh.

## Usage

```sh
# Read-only check (no writes)
python3 -IB rouge-apple-fwextract.py --check

# Full read-only dry-run with SHA-256 plan (auto: macOS if present, else Recovery)
python3 -IB rouge-apple-fwextract.py --dry-run

# Deterministic dry-run forcing the retained Recovery container on a dual-boot Mac
python3 -IB rouge-apple-fwextract.py --source recovery --dry-run

# Stage fresh into /run/rouge-apple-firmware/firmware
python3 -IB rouge-apple-fwextract.py --output-dir /run/rouge-apple-firmware/firmware

# Stage per-machine ALS calibration from machine area (clean skip if absent)
python3 -IB rouge-apple-fwextract.py --stage-als-cal
```
