# Apple Silicon Touch ID Service on the Rouge Varlink Skeleton (`T477`)

Concise design moving `rouge-apple-biometrics` (UID/GID `851`) off custom D-Bus (`dbus.rs`, bus policy, bus activation, custom caller lookup) onto the reviewed Rouge service skeleton (`os/docs/service.md`, `os/services/example`, `rouge-peer`).
Retains the kernel backend (`backend.rs`, `uapi.rs`), in-place secret wiping, and capture state machine while deleting ~3,800 lines of hand-rolled wire/auth code.

## 1. Root-Only Boundary, Transport, and Units

- **Root-only by design and in code:** Only `Kind::Root` (verified by `rouge_peer::caller` before reading any request byte) is permitted; every non-root caller is refused (`NotAllowed`). No session, app, or user process calls this service directly (future lock-screen / sign-in / approval consumers go through a root system service). What a match unlocks stays the owner's decision and is in no code of this service.
- **`os/peer` boundary:** Use `rouge-peer` as-is; never edit `os/peer` from this worktree (if multi-reply support needs a helper in `os/peer`, request it from `os-coordinator`).
- **Socket unit (`rouge-apple-biometrics.socket`):** `ListenStream=/run/rouge-apple-biometrics/socket`, `Accept=no`, `DirectoryMode=0755`, `SocketMode=0600` (`root:root`).
- **Service unit (`rouge-apple-biometrics.service`):** Copied from `os/services/example/units/rouge-example.service`: `User=rouge-apple-biometrics`, `Group=rouge-apple-biometrics`, empty `CapabilityBoundingSet=` / `AmbientCapabilities=` (paired with `7.4.0-rev2` / `T470`), `ProcSubset=pid`, `SystemCallFilter=@system-service`, `SystemCallFilter=~@privileged @resources` (leaving `pipe2` allowed), `DevicePolicy=closed` with `DeviceAllow=/dev/sep-bio rw` (`/dev/sep-bio-rearm` stays strictly root-only `0600` because `IOC_LOCKOUT_STATE` is answered directly on `/dev/sep-bio`).
- **No-sensor fast exit & firmware ordering:** `Requires=rouge-apple-biometrics.socket`, `After=rouge-apple-fwextract.service rouge-apple-biometrics.socket` (no `dev-sep\x2dbio.device` dependency, avoiding a 90 s systemd device wait on headless Macs). If `/dev/sep-bio` is absent at startup, the daemon drains waiting callers with `NoSensor` (still refusing non-root with `NotAllowed` before reading) and exits `0` so the next call starts fresh and picks up `/dev/sep-bio` in `DeviceAllow` once it appears.
- **Sleep handling (`A3`):** `Conflicts=sleep.target` + `Before=sleep.target` stops the socket-activated daemon before suspend (`SIGTERM` cancels any active capture and drops all caches; the socket stays listening so the first post-wake request starts a fresh daemon with zero pre-sleep state). As defense-in-depth against direct `/sys/power/state` sleeps, the capture loop also checks `CLOCK_BOOTTIME - CLOCK_MONOTONIC` drift (`> 1 s`) and cancels/invalidates caches if observed.
- **Seccomp-filter test (#1):** Automated test runs the service under the unit's own `SystemCallFilter` so regressions like `@ipc` blocking `pipe2` fail before review.

## 2. Varlink Interface (`com.rougeos.Biometrics`)

Framing uses `rouge_peer::listen_activated`, `Slots::new(4, 16)`, `read_message` (4 KiB cap, bounded deadline), and `write_message` (NUL-terminated JSON; requests pass `more: true` for streaming progress, intermediate replies carry standard Varlink `continues: true`, and the final reply omits `continues`). **One connection = one request**; closing the connection cancels any in-flight capture.

| Method | Request (`parameters`) | Replies |
| --- | --- | --- |
| `Status` | `{}` | `{sensor_present, enrolled_count, busy, locked_out, lockout_after_boot, lockout_failed_attempts}`. |
| `ListEnrolled` | `{"uid": u32}` | `{"uid": u32, "fingerprints": [{"id": str, "label": str}]}` (`uid = 0` lists unowned prints). |
| `Verify` | `{"uid": u32}` (`more: true`) | If `uid` has 0 enrolled prints, return error `NotFound` immediately without touching the sensor. Otherwise zero or more `{"status": "retry", "guidance": str}` (`continues: true`), then **exactly one** final reply `{"uid": u32, "status": "matched"\|"no_match"\|"cancelled"\|"timeout"\|"locked_out"\|"disconnected"\|"failed", "id": str, "guidance": str}` (`continues` omitted; no redundant `matched` boolean). Maximum sensor hold: `30 s` on `CLOCK_BOOTTIME`, ending with `"status": "timeout"`. |
| `Enroll` | `{"uid": u32, "label": str}` (`more: true`) | Zero or more `{"status": "progress"\|"retry", "progress_percent": u32, "stage": u32, "stages_total": u32, "guidance": str}` (`continues: true`), then **exactly one** final reply `{"uid": u32, "status": "completed"\|"cancelled"\|"timeout"\|"full"\|"disconnected"\|"failed", "id": str}` (`continues` omitted). Maximum sensor hold: `120 s` on `CLOCK_BOOTTIME`, ending with `"status": "timeout"`. |
| `Delete` | `{"uid": u32, "id": str}` | `{}`. |
| `DeleteAll` | `{"uid": u32}` | `{"deleted": u32}`. |

Errors: `com.rougeos.Biometrics.<Name>` (`NotAllowed`, `InvalidParameter`, `Busy`, `NotFound`, `NoSensor`, `Internal`).

## 3. Core Correctness & Reliability Invariants

- **Single decision point (`A2`, #3, #7, #8, `B3`):** One capture worker owns all `/dev/sep-bio` ioctls, `IOC_CANCEL`, and terminal-state selection under one `Mutex<CaptureState>`. The connection handler polls the client socket (`POLLHUP`/`POLLRDHUP`/EOF) alongside worker progress; on peer close, `SIGTERM`, or `write_message` error (`B3`), it sets the cancel flag scoped to its own capture (`Arc::ptr_eq`) and wakes the worker's cancel pipe immediately. Under the single lock, if cancellation was requested before the terminal reply is committed, the worker runs `IOC_CANCEL` (reporting `"status": "cancelled"`, never `"status": "matched"` after cancel), checks `IOC_CANCEL`'s result (invalidating/reopening the device handle on failure, #3), cleans up any leftover enrolled print matching the active enrollment's unique random tag whenever an `Enroll` does not commit as `"completed"` (logging only `uid` + `status=leftover` if cleanup fails), writes the single final line carrying `uid`, and only then clears `active`. `catch_unwind` routes any worker panic through the same single-terminal-reply path (#8).
- **Log hygiene:** Service logs never include finger IDs or labels — only numeric `uid` and terminal `status`.
- **Honest cache (`B4`, #18):** Status cache uses `Option<...>` (never fabricating `DeviceStatus::default()` when the sensor is unavailable), invalidated unconditionally after every capture and on any device error, disconnect, or sleep.
- **Backend fixes (#12, #13, #16, #17):** Retry `EINTR` / transient `EAGAIN` on repeatable poll/status ioctls and map `ENODEV` consistently to `"disconnected"` (#12); compute service capture deadline on `CLOCK_BOOTTIME` at request start while keeping kernel `deadline_ns` in `CLOCK_MONOTONIC` (#13); deduplicate `Enroll` progress/retry events across `(progress_percent, stage, stages_total, guidance)` with no-progress delay on unchanged retries (#16); separate intermediate `Verify` retry guidance (`continues: true`) from the single terminal `Verify` reply (#17).
