# Apple Silicon Touch ID Service on the Rouge Varlink Skeleton (`T477`)

One-page design moving `rouge-apple-biometrics` (UID/GID `851`) off custom D-Bus (`dbus.rs`, bus policy, bus activation, custom caller lookup) onto the reviewed Rouge service skeleton (`os/docs/service.md`, `os/services/example`, `rouge-peer`).
Retains the kernel backend (`backend.rs`, `uapi.rs`), in-place secret wiping, and capture state machine while deleting ~3,800 lines of hand-rolled wire/auth code.

## 1. Transport, Units, and Initial Exposure

- **Socket unit (`rouge-apple-biometrics.socket`):** `ListenStream=/run/rouge-apple-biometrics/socket`, `Accept=no`, `DirectoryMode=0755`, **`SocketMode=0600`** (`root:root`, root-only until both outside readings of the rewritten service pass and a real consumer is ready).
- **Service unit (`rouge-apple-biometrics.service`):** Copied from `os/services/example/units/rouge-example.service` (`User=rouge-apple-biometrics`, `Group=rouge-apple-biometrics`, empty `CapabilityBoundingSet=` / `AmbientCapabilities=` paired with `7.4.0-rev2` / `T470`, `ProcSubset=pid`, `SystemCallFilter=@system-service`, `SystemCallFilter=~@privileged @resources` — leaving `pipe2` permitted — `DevicePolicy=closed` with `DeviceAllow=/dev/sep-bio rw` and `DeviceAllow=/dev/sep-bio-rearm r`).
- **Device & firmware ordering (Correctness #9):** `Requires=dev-sep\x2dbio.device`, `After=dev-sep\x2dbio.device dev-sep\x2dbio\x2drearm.device rouge-apple-fwextract.service`, with `TAG+="systemd"` on `sep-bio` and `sep-bio-rearm` in `70-rouge-apple.rules`, so activation waits for device permissions and calibration instead of racing `ConditionPathExists`.
- **Sleep handling (`A3`):** `Conflicts=sleep.target` + `Before=sleep.target` stops the socket-activated service before suspend (`SIGTERM` cancels any active capture and drops all caches; the socket stays listening, so the first post-wake request starts a fresh daemon with zero pre-sleep state). As defense-in-depth against direct `/sys/power/state` sleeps, the capture loop also compares `CLOCK_BOOTTIME - CLOCK_MONOTONIC` on every wake and immediately cancels any capture and invalidates caches if suspend drift (`> 1 s`) is observed.
- **Real seccomp-filter test (Correctness #1):** Integration test runs the binary inside a systemd/seccomp environment matching the unit's exact `SystemCallFilter` (or asserts startup/socket/pipe2 under the unit in CI).

## 2. Varlink Interface (`com.rougeos.Biometrics`)

Framing uses `rouge_peer::listen_activated`, `Slots::new(4, 16)`, `read_message` (4 KiB cap, bounded deadline), and `write_message` (NUL-terminated JSON, Varlink `more: true` for streaming progress, final message omits `more`). **One connection = one request**; closing the connection cancels an in-flight capture.

| Method | Request (`parameters`) | Replies |
| --- | --- | --- |
| `Status` | `{}` | Single reply: `{sensor_present, enrolled_count, busy, locked_out, lockout_after_boot}` (`busy` and `lockout_failed_attempts` scrubbed for non-root; see `A7`). |
| `ListEnrolled` | `{"uid": u32}` | Single reply: `{"uid": u32, "fingerprints": [{"id": str, "label": str}]}`. Served from per-UID cache when busy (`A7`). |
| `Verify` | `{"uid": u32}` (`more: true` required) | Zero or more `{"status": "retry", "guidance": str}` (`more: true`), then **exactly one** final reply `{"uid": u32, "status": "matched"\|"no_match"\|"cancelled"\|"timeout"\|"locked_out"\|"disconnected"\|"failed", "matched": bool, "id": str, "guidance": str}` (`more` omitted). Closing the socket cancels. |
| `Enroll` | `{"uid": u32, "label": str}` (`more: true` required) | Zero or more `{"status": "progress"\|"retry", "progress_percent": u32, "stage": u32, "stages_total": u32, "guidance": str}` (`more: true`), then **exactly one** final reply `{"uid": u32, "status": "completed"\|"cancelled"\|"timeout"\|"full"\|"disconnected"\|"failed", "id": str}` (`more` omitted). Closing the socket cancels. |
| `Delete` | `{"uid": u32, "id": str}` | Single reply: `{}`. |
| `DeleteAll` | `{"uid": u32}` | Single reply: `{"deleted": u32}`. |

Errors use `com.rougeos.Biometrics.<Name>`: `NotAllowed`, `InvalidParameter`, `Busy`, `NotFound`, `NoSensor`, `Internal`.

## 3. Caller Matrix & Security Invariants (`A1`–`A7`, `B3`–`B4`)

- **Who may call what** (once socket mode is widened in a later landing; while `SocketMode=0600`, only `root` can connect):
  - `Kind::Root`: all methods for any `uid` (including `uid = 0` unowned prints); immune to non-root rate limits (`A5`); may preempt an in-flight non-root `Verify` so root/lockscreen is never locked out by a user process (`A5`).
  - `Kind::User { sandbox: Sandbox::None }` **on the active local `seat0` session** (`A4`): `Status`, `ListEnrolled(own_uid)`, and `Verify(own_uid)` only. Refused for `Enroll`, `Delete`, `DeleteAll`, and any other `uid`.
  - `Kind::User { sandbox: Sandbox::Flatpak { .. } }`, `Kind::System { .. }`, and remote/inactive sessions: **refused (`NotAllowed`) on every method**.
- **`A1` (No privilege from "not sandboxed"):** Sandboxing (`Sandbox::Flatpak`) only removes rights. Non-root calls are restricted to read-only status/list and verifying one's own prints; enrollment, deletion, and cross-user operations stay strictly `Kind::Root`.
- **`A4` (Local `seat0` vs remote SSH / inactive VT):** `rouge-peer` does not currently distinguish a user's active local `seat0` session from a remote SSH or inactive VT session of the same UID. **Request to `os-coordinator`:** add a small local-seat check to `rouge-peer` (e.g., `Caller::is_active_local_seat()` verifying `seat0`'s `ACTIVE` session in `/run/systemd/seats/seat0` has `REMOTE=0`, `STATE=active`, and the peer's cgroup is inside `session-<active>.scope` or `user@<uid>.service`, rejecting any other `session-*.scope`), so every hardware service gets one audited local-seat boundary without re-implementing cgroup/logind parsing.
- **`A2` & Correctness #3, #7, #8 (Single decision point, cancel-on-close, panic safety):**
  - One capture worker owns all `/dev/sep-bio` ioctls, cancellation (`IOC_CANCEL`), and terminal-state selection under one `Mutex<CaptureState>`.
  - The connection handler polls the client Unix socket (`POLLHUP`/`POLLRDHUP`/EOF) concurrently with the worker's progress channel; on peer close, sleep (`SIGTERM`), or `write_message` failure (`B3`), it sets the cancel flag and wakes the worker's cancel pipe.
  - Under the single lock: if cancellation was requested before the terminal reply is committed, the worker runs `IOC_CANCEL` (reconciling any already-committed match as `"cancelled"`, `matched: false`, never emitting `"matched": true` after cancel!), verifies `IOC_CANCEL` succeeded (invalidating/reopening the device handle if not, #3), writes the single final line carrying `uid`, and only then clears `active`.
  - `catch_unwind` around the worker routes any panic through the same single-terminal-reply path (#8).
- **`A5` (Rate limiting & root preemption):** Rate limit (e.g. 6/60 s on `CLOCK_BOOTTIME`) is charged **only when a capture actually starts** (never on `Busy` or `NotFound`), tracked per-UID for non-root only. Root (`Kind::Root`, e.g. lock screen) bypasses rate limits and cleanly preempts any in-flight non-root `Verify` (sending `"cancelled"` to the preempted connection before starting root's capture).
- **`A7`, `B4`, & Correctness #18 (No cross-user oracle, honest cache):**
  - Cache stores `Option<DeviceStatus>` and `Option<HashMap<u32, Vec<Fingerprint>>>` (unknown `None` on device error/loss, never fabricating `DeviceStatus::default()` or empty count maps; invalidated on device disconnect and sleep).
  - While busy, `ListEnrolled(own_uid)` answers from cache (never revealing another user's capture via `Busy`); `Status` for non-root reports `busy: false` and omits/scrubs `lockout_failed_attempts`.
- **Core backend fixes retained from Correctness #12, #13, #16, #17:**
  - Retry `EINTR` / transient `EAGAIN` on repeatable poll/status ioctls; map `ENODEV` consistently to `"disconnected"` (#12).
  - Compute capture deadline at request start on `CLOCK_BOOTTIME` (cap each poll to remaining time, re-check after wake), keeping the kernel's `deadline_ns` in `CLOCK_MONOTONIC` (#13).
  - Deduplicate `Enroll` progress/retry events across `(progress_percent, stage, stages_total, guidance)` with no-progress delay on unchanged retries (#16).
  - Distinguish intermediate `Verify` retry guidance (`more: true`) from the single terminal `Verify` reply (`more` omitted) (#17).
