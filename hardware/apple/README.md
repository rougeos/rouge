# Apple Silicon Hardware Support (`hardware/apple/`)

Apple Silicon platform components, hardware-in-the-loop validation, and audit records for Rouge (`D193`, `D195`). All files in this tree are licensed under `GPL-3.0-only` (`D477`); the Linux kernel lives in the separate public GPL-2.0 fork `rougeos/linux-apple`.

Apple hardware wire-protocol notes and raw bring-up observations never belong in this repository.

## Directory Map

| Folder | Purpose | Local tests |
| --- | --- | --- |
| `sep/` | Apple Secure Enclave machine-secret keeper (`rouge-machine-secret-apple`, zero external crates) | `cargo test --frozen --offline --no-default-features --all-targets`, `cargo test --frozen --offline --features mock --all-targets`, and `python3 -IB tests/second-implementation.py src/crypto.rs src/machine_secret.rs` |
| `biometrics/` | Root-only Apple Touch ID Varlink service (`com.rougeos.Biometrics`, `rouge-apple-biometrics`, UID/GID `851`) | `cargo test --frozen --offline --no-default-features --all-targets` and `cargo test --frozen --offline --features mock --all-targets` |
| `fwextract/` | Read-only APFS per-machine vendor firmware extractor (`rouge-apple-fwextract`, UID/GID `852`) | `python3 -IB -W error -m unittest discover -s hardware/apple/fwextract` |
| `hil/` | Hardware-in-the-loop regression runner (`rouge-hil.py`), M1/M5 feature matrix, and generated `SUPPORT.md` scorecard | `python3 -IB -W error -m unittest discover -s hardware/apple/hil` |
| `docs/` | Design docs (`audio-dsp-design.md`, `biometrics-varlink-design.md`, `dual-boot-nvme.md`, `uboot-audit.md`, `user-pain-points-and-ideas.md`) and kernel audit logs (`docs/kernel-audit/`) | — |

## Variant Packaging Boundary

- BuildStream elements live under `os/elements/variants/apple/`.
- Small static variant config files (modprobe, udev, systemd units, sysusers, kargs, dracut, kernel defconfig fragment, speaker and power profiles) live under `os/files/variants/apple/`.
- Hardware-agnostic services shared across hardware makers (such as `os/services/audio-dsp/` and `os/services/power/`) live under `os/services/`, with only Apple-specific profiles and rules under `variants/apple/`.
- Generated scorecards (`hil/SUPPORT.md`) are updated deterministically via `python3 -IB hardware/apple/hil/rouge-hil.py render-support`.
