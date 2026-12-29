# rouge-sep

Zero-dependency, `GPL-3.0-only`-licensed Rust implementation of the Apple hardware
variant's `machine-secret` keeper (`rouge-machine-secret-apple`) for the Apple
Silicon Secure Enclave (`apple-sep`) driver.

It is its own standalone Cargo workspace (`Cargo.toml` / `Cargo.lock`) with no
external crate dependencies.

## `machine-secret` keeper contract

The `apple` hardware variant installs `rouge-machine-secret-apple` at:

- `/usr/libexec/rouge/variants/apple/machine-secret` (mode `0755`, regular file)
- `/usr/lib/rouge/variants/apple/machine-secret.conf` (single line naming the
  executable path above)

The dispatcher (`/usr/libexec/rouge/machine-secret`, see
[os/docs/hardware-variant.md](../../../os/docs/hardware-variant.md) and
[os/docs/sealing.md](../../../os/docs/sealing.md) section 5) invokes it as root
with `ROUGE_KEEPER_STATE=/var/lib/rouge/machine/keeper/apple`:

| Verb | Behavior | Exit codes |
| --- | --- | --- |
| `probe [--wait SECONDS]` | Determines hardware family from `/sys/firmware/devicetree/base/compatible` (`apple,*` -> Apple family, never `Absent`), verifies `ROUGE_KEEPER_STATE` exists as a root-owned directory (never creates or chmods it), loads `apple-sep` with `state_dir=$ROUGE_KEEPER_STATE` under the whole-probe deadline if not yet bound, verifies `/sys/bus/platform/drivers/apple_sep/*/diag/state_dir` matches verbatim (retrying while missing until deadline, failing closed immediately if malformed or mismatched), waits for `diag/keystore == open` and `SEP_KEY_FEATURE_DERIVE`, and prints `apple`. | `0` ready, `1` absent, `2` present but broken/mismatched/timed out |
| `derive LABEL` | Maps `LABEL` deterministically to a NIST P-256 point via RFC 9380 `P256_XMD:SHA-256_SSWU_RO_`, computes in-enclave ECDH via `SEP_KEY_DERIVE` (`SEP_KEY_DERIVE_MACHINE_KEY`), and writes 32 raw non-zero HKDF-SHA256 bytes directly to fd 1. | `0` on success, `2` on error |
| `describe` | Queries `SEP_KEY_GET_INFO` (failing closed on error) and prints single-line canonical `key=value` capability fields. Always reports `boot-state=none`, because `SEP_KEY_DERIVE` does not currently gate or alter its answer based on boot chain verification. | `0` on success, `2` on error |
| `clear` | Queries `SEP_KEY_GET_INFO` for `SEP_KEY_FEATURE_CLEAR`, then calls `SEP_KEY_CLEAR` (`SEP_KEY_CLEAR_ALL`) to rotate the enclave identity secret and machine key and advance the clear generation. The keeper stores no files of its own and performs no filesystem deletion. | `0` done, `1` failure, `2` unsupported by driver |

`probe` requires a readable `/sys/firmware/devicetree/base/compatible` with at
least one non-empty entry (and at most 64 KiB) to conclude a machine is not
Apple Silicon (so a non-Apple VM without a device tree exits `2`; with a device
tree such as `linux,dummy-virt`, it exits `1`).

## Threat boundaries

- **Derive, never store plaintext:** No plaintext key material is written to
  disk; raw derived bytes are zeroized on drop and written only to stdout.
- **Persistent state validation:** `probe` inspects only
  `/sys/bus/platform/drivers/apple_sep/*/diag` and refuses to proceed (exit `2`)
  if `diag/state_dir` is missing, unreadable, malformed, or does not match
  `ROUGE_KEEPER_STATE`.
- **Fail-closed on hardware errors:** If Apple SEP hardware is present on the
  platform bus or Device Tree but cannot be brought up, `probe` exits `2` so
  the dispatcher stops rather than falling back to a weaker keeper.
- **Planted or replayed blobs refused:** Foreign handles, malformed handles,
  off-curve points, and pre-`clear` handles are rejected by the kernel driver
  and enclave.
- **Root-only kernel surfaces:** SEP character devices (`/dev/sep-key`) are
  `0600` root-only.
- **No mock in shipped builds:** Mock transport and `--mock` CLI handling are
  gated behind the opt-in `mock` Cargo feature and excluded from default builds.

## Offline build and test

```sh
RUSTFLAGS="-D warnings" cargo test --offline --no-default-features --all-targets
RUSTFLAGS="-D warnings" cargo test --offline --no-default-features --release --all-targets
RUSTFLAGS="-D warnings" cargo test --offline --features mock --all-targets
RUSTFLAGS="-D warnings" cargo build --release --offline --no-default-features --bin rouge-machine-secret-apple
```

### Independent derivation check

`tests/second-implementation.py` is a standalone Python standard-library
implementation of RFC 9380 `P256_XMD:SHA-256_SSWU_RO_` and HKDF-SHA256 that
recomputes all published RFC 9380 J.1.1 / K.1 / K.2 vectors and this crate's
golden derivation values and checks that every value is present in the source:

```sh
python3 -I tests/second-implementation.py src/crypto.rs src/machine_secret.rs
```
