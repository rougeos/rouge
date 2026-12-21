# rouge-sep

Zero-dependency, MIT-licensed Rust implementation of the Apple hardware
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
| `probe [--wait SECONDS]` | Detects Apple SEP hardware, loads `apple-sep` with `state_dir=$ROUGE_KEEPER_STATE` if not yet bound, verifies `/sys/bus/platform/drivers/apple_sep/*/diag/state_dir` matches (failing closed if missing or unreadable), waits for `diag/keystore == open` and `SEP_KEY_FEATURE_DERIVE`, and prints `apple`. | `0` ready, `1` absent, `2` present but broken/mismatched/timed out |
| `derive LABEL` | Maps `LABEL` deterministically to a NIST P-256 point via RFC 9380 `P256_XMD:SHA-256_SSWU_RO_`, computes in-enclave ECDH via `SEP_KEY_DERIVE` (`SEP_KEY_DERIVE_MACHINE_KEY`), and writes 32 raw non-zero HKDF-SHA256 bytes to stdout. | `0` on success, `2` on error |
| `describe` | Prints canonical `key=value` capability fields. Always reports `boot-state=none`, because `SEP_KEY_DERIVE` does not currently gate or alter its answer based on boot chain verification. | `0` |
| `clear` | Calls `SEP_KEY_CLEAR` (`SEP_KEY_CLEAR_ALL`) to rotate the enclave identity secret and machine key and advance the clear generation. The keeper stores no files of its own and performs no filesystem deletion. | `0` on success, `2` on error |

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
RUSTFLAGS="-D warnings" cargo test --offline --all-targets
RUSTFLAGS="-D warnings" cargo test --offline --all-targets --features mock
RUSTFLAGS="-D warnings" cargo build --release --offline --bin rouge-machine-secret-apple
```
