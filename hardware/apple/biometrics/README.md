# `rouge-biometrics-apple`

Root-only `GPL-3.0-only` Rust Varlink service exposing Apple Silicon Touch ID as
`com.rougeos.Biometrics` on `/run/rouge-apple-biometrics/socket`, built on the
Rouge service skeleton (`os/docs/service.md`, `rouge-peer`) and speaking
directly to Linux 7.4.0's `/dev/sep-bio` v5 ioctl interface.

## Scope & Hygiene (D193 / D122 / T477 / T2767)

- `GPL-3.0-only` license (`LICENSE`, `D477`); depends on `rouge-peer`, `libc`, `serde`, `serde_json`, `zbus` (with `tokio`, never `async-io`), `tokio`, and `futures-lite`.
- Direct `/dev/sep-bio` v5 ioctls in `src/uapi.rs` and `src/backend.rs` (no helper subprocess, no shell); reads `org.freedesktop.login1.Manager.LidClosed` over `/run/dbus/system_bus_socket` in `src/lid.rs` (fail-closed, sender-verified, zero extra unit privileges or device access).
- Zero Apple hardware interface reverse-engineering notes, zero secrets, and zero personal info or local machine paths.
- Strictly root-only (`SocketMode=0600` and `*caller.kind() == Kind::Root` checked before reading any request byte). No PAM, sign-in, folder unlock, or approval wiring (what a match unlocks remains the owner's decision).
- `Verify` and `Enroll` are refused while the lid is closed or the lid state is unknown (fail-closed); `Status`, `ListEnrolled`, `Delete`, and `DeleteAll` continue working normally.
- `MockBiometricsBackend` is strictly gated behind `#[cfg(feature = "mock")]` (off by default); `--no-default-features` release builds contain zero mock symbols.

## Varlink Interface (`com.rougeos.Biometrics`)

Transport: NUL-terminated JSON over `/run/rouge-apple-biometrics/socket`
(`rouge_peer::listen_activated`, `Slots::new(8, 8)`, `read_message` capped at
4 KiB with a 10 s whole-message deadline, `write_message` with a 5 s
whole-message deadline). **One connection = one request**; closing the
connection cancels any in-flight capture. Streaming calls (`Verify` and
`Enroll` with `"more": true`) emit zero or more intermediate replies with
`"continues": true`, followed by exactly one final reply omitting `"continues"`.
`uid == 0` and `uid == u32::MAX` are refused with `InvalidParameter` in every method.

| Method | Request (`parameters`) | Replies |
| --- | --- | --- |
| `Status` | `{}` | `{"sensor_present", "enrolled_count", "busy", "locked_out", "lockout_after_boot", "lockout_failed_attempts"}` |
| `ListEnrolled` | `{"uid": u32}` | `{"uid": u32, "fingerprints": [{"id": str, "label": str}]}` |
| `Verify` | `{"uid": u32}` (`more: true`) | Refused with `Unavailable` while the lid is closed or lid state is unknown (also re-checked before reporting a match; mid-capture lid close cancels immediately). Otherwise returns `NotFound` immediately without touching the sensor if `uid` has 0 enrolled prints; otherwise 0+ `{"status": "retry", "guidance": str}` (`continues: true`), then 1 final `{"uid": u32, "status": "matched"\|"no_match"\|"cancelled"\|"timeout"\|"locked_out"\|"disconnected"\|"failed", "id": str, "guidance": str}`. Max sensor hold: `30 s` on `CLOCK_BOOTTIME`. |
| `Enroll` | `{"uid": u32, "label": str}` (`more: true`) | Refused with `Unavailable` while the lid is closed or lid state is unknown (also re-checked before completing; mid-capture lid close cancels immediately and cleans up any aborted print). Otherwise 0+ `{"status": "progress"\|"retry", "progress_percent": u32, "stage": u32, "stages_total": u32, "guidance": str}` (`continues: true`), then 1 final `{"uid": u32, "status": "completed"\|"cancelled"\|"timeout"\|"full"\|"disconnected"\|"leftover"\|"failed", "id": str}`. Max sensor hold: `120 s` on `CLOCK_BOOTTIME`. |
| `Delete` | `{"uid": u32, "id": str}` | `{}` |
| `DeleteAll` | `{"uid": u32}` | `{"deleted": u32}` |

Errors: `com.rougeos.Biometrics.<Name>` (`NotAllowed`, `InvalidParameter`,
`Busy`, `NotFound`, `NoSensor`, `Unavailable`, `Internal`) and
`org.varlink.service.MethodNotFound`.

## Threat List (per `os/docs/service.md`)

1. **Who can reach the service:** Root only. `/run/rouge-apple-biometrics/socket` is `0600` (`root:root`), and `handle_connection` checks `*caller.kind() == Kind::Root` via `rouge_peer::caller` before reading any byte from the socket, returning `com.rougeos.Biometrics.NotAllowed` to every non-root caller.
2. **What the service can do that its caller cannot:** Runs as dedicated non-root system user `rouge-apple-biometrics` (UID/GID `851`) with **zero Linux capabilities** (`CapabilityBoundingSet=` and `AmbientCapabilities=` empty; paired with `rouge-apple-7.4.0-rev2` / `T470`), opens root-owned `/dev/sep-bio` (`0660 root:rouge-apple-biometrics`, while `/dev/sep-bio-rearm` remains strictly root-only `0600`), generates nonces via `getrandom(2)`, and is sandboxed with `NoNewPrivileges=yes`, `ProtectSystem=strict`, `ProtectHome=yes`, `PrivateTmp=yes`, `DevicePolicy=closed` (`DeviceAllow=/dev/sep-bio rw`), `PrivateNetwork=yes`, `IPAddressDeny=any`, `RestrictAddressFamilies=AF_UNIX`, `PrivateIPC=yes`, `RemoveIPC=yes`, `KeyringMode=private`, `ProcSubset=pid`, `RestrictNamespaces=yes`, `RestrictRealtime=yes`, `LockPersonality=yes`, `MemoryDenyWriteExecute=yes`, `SystemCallArchitectures=native`, `SystemCallFilter=@system-service`, `SystemCallFilter=~@privileged @resources @aio`, `SystemCallErrorNumber=EPERM`, `Conflicts=sleep.target`, `Before=sleep.target`, `LimitCORE=0`, `MemoryMax=64M`, `MemorySwapMax=0`, `TasksMax=24`, `TimeoutStopSec=12s`, and `prctl(PR_SET_DUMPABLE, 0)`. Only `ENOENT` on `/dev/sep-bio` is treated as absent; when absent at startup, the daemon answers callers with `NoSensor` (refusing non-root with `NotAllowed` before reading) until `10 s` idle, `SIGTERM`, or `/dev/sep-bio` appears, then exits `0` so the next call starts fresh.
3. **What it reads that the caller controls:** One NUL-terminated JSON Varlink call per connection, bounded to 4 KiB and 10 s (`rouge_peer::read_message`), deserialized strictly into typed structs (objects only; unknown fields, duplicate keys, arrays, nulls, `oneway`, `upgrade`, and `more: true` on non-streaming methods rejected; zero `serde_json::Value`). Single-use verify tokens and nonces are wiped via volatile zeroization on drop and are never logged or returned. Logs contain only numeric `uid` and terminal `status` (never finger IDs or labels).
4. **What it does when it cannot tell:** Fails closed (`NotAllowed`, `InvalidParameter`, `NoSensor`, `Unavailable`, or `Internal`) on any unverified caller, malformed call, closed or unknown lid state (absent/restarting `org.freedesktop.login1`, unavailable/disconnected system bus, or timed-out `LidClosed` read), missing/disconnected sensor (never fabricating `DeviceStatus::default()`), failed `IOC_LOCKOUT_STATE` query, unsupported `INFO_VERIFY_ACCOUNT`, oversized kernel identity count, `CLOCK_BOOTTIME - CLOCK_MONOTONIC` sleep drift (`> 1 s`), failed `IOC_CANCEL` (invalidating the cached device handle), or worker panic (`catch_unwind` routes through `IOC_CANCEL` and `"status": "failed"`).

## Building & Testing

```sh
RUSTFLAGS="-D warnings" cargo test --frozen --offline --no-default-features --all-targets
RUSTFLAGS="-D warnings" cargo test --frozen --offline --no-default-features --release --all-targets
RUSTFLAGS="-D warnings" cargo test --frozen --offline --features mock --all-targets
RUSTFLAGS="-D warnings" cargo test --frozen --offline --features mock --release --all-targets
RUSTFLAGS="-D warnings" cargo build --release --frozen --offline --no-default-features --bin rouge-biometrics-apple
```
