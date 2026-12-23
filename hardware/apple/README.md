# Apple Silicon Hardware Support (`hardware/apple/`)

Apple Silicon platform components, hardware-in-the-loop validation, and audit records for Rouge (`D193`, `D195`). All files in this tree are MIT-licensed; the Linux kernel lives in the separate public GPL-2.0 fork `rougeos/linux-apple`.

Apple hardware wire-protocol notes and raw bring-up observations never belong in this repository.

## Directory Map

| Folder | Purpose | Local tests |
| --- | --- | --- |
| `sep/` | Apple Secure Enclave machine-secret keeper (`rouge-machine-secret-apple`, zero external crates) | `cargo test --offline --all-targets` and `python3 -IB tests/second-implementation.py` |
| `biometrics/` | Root-only Apple Touch ID Varlink service (`com.rougeos.Biometrics`, `rouge-apple-biometrics`, UID/GID `851`) | `cargo test --frozen --offline --no-default-features --all-targets` and `cargo test --frozen --offline --features mock --all-targets` |
| `fwextract/` | Read-only APFS per-machine vendor firmware extractor (`rouge-apple-fwextract`, UID/GID `852`) | `python3 -IB -W error -m unittest discover -s hardware/apple/fwextract` |
| `auto-brightness/` | Session-owned ALS auto-brightness & keyboard backlight state machine and Apple curves (`T601`; hardware-agnostic core slated to relocate to session/kit host when wired) | `cargo test --offline --all-targets` |
| `hil/` | Hardware-in-the-loop regression runner (`rouge-hil.py`), M1/M5 feature matrix, and generated `SUPPORT.md` scorecard | `python3 -IB -W error -m unittest discover -s hardware/apple/hil` |
| `docs/` | Subsystem design docs and commit-by-commit upstream kernel security audit traces (`docs/kernel-audit/`) | — |

## Variant Packaging Boundary

- BuildStream elements live under `os/elements/variants/apple/`.
- Small static variant config files (modprobe, udev, systemd units, sysusers, kargs, dracut, kernel defconfig fragment, speaker profiles) live under `os/files/variants/apple/`.
- Hardware-agnostic services shared across hardware makers (such as `os/services/audio-dsp/`) live under `os/services/`, with only Apple-specific profiles and rules under `variants/apple/`.
- Generated scorecards (`hil/SUPPORT.md`) are updated deterministically via `python3 -I hardware/apple/hil/rouge-hil.py render-support`.
