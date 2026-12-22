# `rouge-biometrics-apple`

Zero-dependency MIT Rust D-Bus service exposing Apple Silicon Touch ID as
`io.rouge.Biometrics` (`/io/rouge/Biometrics`) directly over Linux 7.4.0's
`/dev/sep-bio` v5 ioctl interface.

## Scope & Hygiene (D193 / D122)

- Pure MIT license (`LICENSE`), zero external crates (`Cargo.toml` has empty `[dependencies]`).
- Direct `/dev/sep-bio` v5 ioctls in `src/uapi.rs` and `src/backend.rs` (no helper subprocess, no shell).
- Zero Apple hardware interface notes or reverse-engineering observations, zero secrets, and zero personal info or local machine paths.
- No PAM, sign-in, folder unlock, or approval wiring (remains undecided until the owner settles what a fingerprint unlocks).
- Mock backend and test broker are strictly gated behind `#[cfg(feature = "mock")]` (off by default); default release builds contain zero mock code or CLI flags.

## D-Bus Interface (`io.rouge.Biometrics` at `/io/rouge/Biometrics`)

| Member | Kind | Signature | Description |
| --- | --- | --- | --- |
| `Status` | Method | `() -> a{sv}` | Sensor availability, enrolled count (per-user for non-root, global for root), capacity, enroll stages, lockout state, busy state |
| `ListEnrolled` | Method | `(u uid) -> a(ssu)` | Enrolled prints `(id_hex, label, finger_slot)` belonging to `uid` (returns `Busy` while a capture is in flight) |
| `EnrollStart` | Method | `(u uid, s label) -> ()` | Begins asynchronous enrollment capture for a human UID (`1000..=60000`; unicast `EnrollProgress` / `EnrollDone` signals) |
| `EnrollCancel` | Method | `() -> ()` | Cancels an in-flight enrollment capture |
| `VerifyStart` | Method | `(u uid) -> ()` | Begins asynchronous verification capture (unicast `VerifyResult` signal) |
| `VerifyCancel` | Method | `() -> ()` | Cancels an in-flight verification capture |
| `Delete` | Method | `(u uid, s id) -> ()` | Deletes a single enrolled print owned by `uid` |
| `DeleteAll` | Method | `(u uid) -> ()` | Deletes all enrolled prints owned by `uid` without disturbing other users |
| `EnrollProgress` | Signal (unicast) | `(u stage, u stages_total, u progress_percent, s guidance, b retry)` | Live enrollment capture progress and retry guidance, addressed only to the originating caller |
| `EnrollDone` | Signal (unicast) | `(s status, s id)` | Terminal enrollment outcome (`completed`, `cancelled`, `timeout`, `disconnected`, `too-many`, `failed`), addressed only to the originating caller |
| `VerifyResult` | Signal (unicast) | `(s status, b matched, s id, s guidance)` | Verification outcome (`match`, `no-match`, `retry`, `lockout`, `cancelled`, `timeout`, `disconnected`, `failed`), addressed only to the originating caller |

## Activation & First-Landing Scope

- **Root-only at the bus for first landing:** In this first landing, `os/files/variants/apple/dbus/system.d/io.rouge.Biometrics.conf` denies all non-root `send_destination` and `receive_sender` traffic at the D-Bus policy layer; `root` alone invokes methods and receives signals for hardware trials. **The bus policy is not widened beyond root and no consumer is wired before follow-up task `T477` is closed and the service is read again by both outside harnesses.**
- **On-demand D-Bus activation:** The unit is activated on demand by `dbus-daemon` via `/usr/share/dbus-1/system-services/io.rouge.Biometrics.service` (`Exec=/bin/false`, `SystemdService=rouge-apple-biometrics.service`, gated by `ConditionPathExists=/dev/sep-bio`) and ships no `[Install]` section or `multi-user.target.wants` symlink. Unexpected bus disconnects exit non-zero so systemd's `Restart=on-failure` restarts the daemon, while `SIGTERM`/`SIGINT` exit cleanly with status `0`.
- **Root-only enrollment and deletion in first landing:** `EnrollStart`, `EnrollCancel`, `Delete`, and `DeleteAll` are restricted strictly to `root` (`uid == 0`), and `EnrollStart` rejects target UIDs outside the human UID range `1000..=60000` (refusing UID `0` and system users).
- **Per-user visibility, per-caller busy state & unicast signals:** Non-root callers (once the bus policy is widened after `T477`) see only their own enrolled count in `Status()` and `Properties.Get("EnrolledCount")` / `Properties.GetAll`, see `Busy = true` only for captures they themselves started, receive `NoActionInProgress` (never `PermissionDenied`) from `VerifyCancel` whenever they do not own an active verify, and all capture signals (`EnrollProgress`, `EnrollDone`, `VerifyResult`) are emitted as unicast D-Bus signals (`DESTINATION` set to the originating caller's unique bus name).
- **Cross-user match prevention:** When the kernel does not advertise `INFO_VERIFY_ACCOUNT`, `VerifyStart` is always refused regardless of whether other users have prints enrolled (eliminating any enrollment-presence oracle); on every match result, a clean local match requires `state == STATE_DONE`, `result == MATCH_MATCH`, and `status == 0`, and the returned UUID is independently checked against the target UID's enrolled UUIDs and downgraded to `no-match` if it does not belong to that UID.

## Per-Method Authorization Policy

Every call is authorized in-daemon with zero PID-reuse races and zero `/proc/<pid>` reads:

1. Over a dedicated UNIX-FD-negotiated (`NEGOTIATE_UNIX_FD` / `AGREE_UNIX_FD`) control connection, the daemon calls `org.freedesktop.DBus.GetConnectionCredentials(sender)` via a hardened control-bus path (discarding all non-matching or non-`org.freedesktop.DBus` frames without buffering, draining oversized signals cleanly, closing discarded FDs immediately, bounding skips, and automatically reconnecting once on transport drop) and receives `"UnixUserID"` (`u`) and `"ProcessFD"` (`h`, passed via `SCM_RIGHTS` with `MSG_CMSG_CLOEXEC`). There is no fallback to `GetConnectionUnixProcessID` + `pidfd_open`.
2. On the bus-supplied `ProcessFD`, the daemon invokes `ioctl(pidfd, PIDFD_GET_INFO)` (`PIDFD_INFO_PID | PIDFD_INFO_CREDS | PIDFD_INFO_CGROUPID`), confirms the kernel populated both `PIDFD_INFO_CREDS` and `PIDFD_INFO_CGROUPID`, and confirms `ruid == euid == suid == fsuid == UnixUserID`.
3. For root (`uid == 0`), authorization succeeds immediately after confirming all four UIDs are `0` (with `EnrollStart` still restricted to human target UIDs `1000..=60000`).
4. For non-root callers, the daemon first verifies active local `seat0` ownership via root-owned `O_NOFOLLOW` reads of `/run/systemd/seats/seat0` and `/run/systemd/sessions/<id>` (short-circuiting non-`seat0` callers before touching cgroupfs), and only then confirms `cgroupid != 0` matches a directory inode inside `/sys/fs/cgroup/user.slice/user-<uid>.slice` via a bounded `O_NOFOLLOW | O_DIRECTORY | O_CLOEXEC` walk (max depth 4, max 512 subdirectories, `st_dev` pinned to cgroupfs), denying any match inside `app-flatpak-*.scope`. Under D183, checking `seat0` by UID is consistent with treating all unsandboxed processes of the signed-in user as that user and is sufficient while verification unlocks nothing; this check will be revisited once unlock policy is settled.

| Method | Root (`uid == 0`) | Active local `seat0` non-sandboxed user (`uid == U`) | Any other caller |
| --- | --- | --- | --- |
| `Status` / `Properties.Get*` | Allow | Allow | Deny |
| `ListEnrolled(uid)` | Allow | Allow iff `uid == U` | Deny |
| `VerifyStart(uid)` | Allow | Allow iff `uid == U` | Deny |
| `VerifyCancel()` | Allow | Allow iff caller started active verify | Deny |
| `EnrollStart` / `EnrollCancel` | Allow | Deny | Deny |
| `Delete` / `DeleteAll` | Allow | Deny | Deny |

## Threat List (per `os/docs/service.md`)

1. **Who can reach the service:** In this first landing, **only `root`** can reach `io.rouge.Biometrics` at the D-Bus policy layer (`os/files/variants/apple/dbus/system.d/io.rouge.Biometrics.conf` denies all non-root `send_destination` and `receive_sender` traffic, denies peer-sent signals to `rouge-apple-biometrics` except `org.freedesktop.DBus.NameOwnerChanged`, and allows `root` only explicit `method_call` interfaces/members and service signals). The daemon also independently enforces the in-daemon authorization matrix above (fail-closed), and the bus policy will not be widened beyond root until `T477` is closed and re-read by both outside harnesses.
2. **What the service can do that its caller cannot:** Runs as dedicated non-root system user `rouge-apple-biometrics` (UID/GID `851`, `os/files/variants/apple/sysusers/rouge-apple-biometrics.conf`) with `CAP_SYS_ADMIN` in `CapabilityBoundingSet` and `AmbientCapabilities` in this first landing (currently required by `/dev/sep-bio` for `IOC_PREPARE_ENROL`, `IOC_ENROL_START`, `IOC_DELETE`, and `IOC_DELETE_ALL`), opens root-owned `/dev/sep-bio` (`0660 root:rouge-apple-biometrics`) and `/dev/sep-bio-rearm` (`0440 root:rouge-apple-biometrics`) via `os/files/variants/apple/udev/70-rouge-apple.rules` (using `:=` so the service user cannot `chmod` the nodes), generates nonces via `getrandom(2)` (no `/dev/urandom` access), and is sandboxed with `NoNewPrivileges=yes`, `ProtectProc=invisible`, `ProcSubset=pid`, `DevicePolicy=strict` (`DeviceAllow=/dev/sep-bio rw`, `DeviceAllow=/dev/sep-bio-rearm r`), `ProtectSystem=strict`, `ProtectHome=yes`, `PrivateTmp=yes`, `PrivateNetwork=yes`, `PrivateIPC=yes`, `RemoveIPC=yes`, `InaccessiblePaths=-/dev/shm -/dev/mqueue`, `MemoryDenyWriteExecute=yes`, `SystemCallFilter=@system-service` minus `@mount @swap @reboot @module @raw-io @debug @privileged @resources @keyring @ipc @chown @setuid userfaultfd`, `LimitCORE=0`, `TimeoutStopSec=5s`, `MemoryMax=32M`, `TasksMax=8`, and `prctl(PR_SET_DUMPABLE, 0)`. What `CAP_SYS_ADMIN` still reaches through `ioctl` on files the service can open is the accepted cost of holding it for the first landing (tracked for removal in `T470`).
3. **What it reads that the caller controls:** D-Bus wire messages read through one unified checked/draining reader from the very first byte after SASL `BEGIN` (`Hello`, `AddMatch`, `RequestName`, and the main loop): main service connection omits `NEGOTIATE_UNIX_FD` so `dbus-daemon` rejects FD-bearing messages before they reach the daemon (only the control connection negotiates UNIX FDs for `ProcessFD`), header fields capped at 64 KiB, body capped at 1 MiB, any declared oversized frame length drained in fixed 4 KiB stack chunks with zero heap allocation so no frame size terminates or desynchronizes the loop, method signatures pre-checked before decoding any body byte, byte arrays (`ay`) and fixed-size primitive scalar arrays (such as `au` `UnixGroupIDs`) counted as 1 decoded value while enforcing `MAX_ARRAY_ITEMS = 4096`, max 512 decoded `DbusValue` nodes per message to prevent heap amplification, max nesting depth 32, max 16 UNIX FDs received with `MSG_CMSG_CLOEXEC` and RAII `OwnedFd` drop cleanup, zero-padding verified, out-of-bounds FD indices rejected, and FDs rejected on all `io.rouge.Biometrics` method calls; plus `label`/`id` parameters (strictly validated for length, UTF-8, hex format, and absence of control characters/NUL). Single-use verify tokens and nonces are wiped via volatile zeroization on drop and are never logged or emitted on D-Bus.
4. **What it does when it cannot tell:** Fails closed (`io.rouge.Biometrics.Error.PermissionDenied` or backend error) on any missing/invalid sender, unnegotiated UNIX FD passing, `GetConnectionCredentials` failure, missing or non-pidfd `"ProcessFD"`, `PIDFD_GET_INFO` failure, missing `PIDFD_INFO_CREDS` or `PIDFD_INFO_CGROUPID` mask bits, UID mismatch across `ruid`/`euid`/`suid`/`fsuid`, zero or unmatched `cgroupid` outside `user-<uid>.slice`, symlink escape or cgroup walk bound overflow, Flatpak sandbox scope match, missing/remote/inactive `seat0` state, non-root-owned runtime state files, failed `IOC_LOCKOUT_STATE` query, kernel identity count exceeding `MAX_IDENTITIES`, or non-zero `status` on `MATCH_MATCH`.

## Open Points & Follow-Ups

- **Gate before widening bus policy or wiring any consumer (`T477`):** The bus policy is not widened beyond root and no consumer is wired before follow-up task `T477` is closed and the service is read again by both outside harnesses. `T477` tracks the remaining outside-review items (`N1`, `N8`, `N10`, `N12`'s six points, `A1`, `A2`, `A6`, `A7`, `A8`, `A9`, `A10`, `A12`, startup remark `(c)`, and proper interruptible shutdown wake-up replacing the `TimeoutStopSec=5s` bound).
- **Flatpak D-Bus proxy (`N1`):** Measured on Rouge's image (`os/docs/service.md`): Flatpak's bus proxy (`xdg-dbus-proxy`) runs inside the app's own `app-flatpak-<id>-<n>.scope` on both buses, so our cgroup check already refuses it, and Rouge's Flatpak permission ceiling grants no app access to `io.rouge.Biometrics` today. Two caveats remain tracked in `T477` before wiring any consumer: (1) a caller in `user-<uid>.slice` outside an `app-flatpak-*.scope` is "not proven a Flatpak app", not "proven the person", and (2) an app can only reach the system bus through a root-owned grant file.
- **Accepted first-landing `CAP_SYS_ADMIN` cost (`T470`):** What `CAP_SYS_ADMIN` still reaches through `ioctl` on files the service can open is the accepted cost of holding it for the first landing (tracked for removal in `T470`, together with bounding the control-connection per-call drained byte budget).
- **UID binding & account removal:** Enrolled prints are currently bound to a numeric UID, so after a reboot a removed account's UID could be assigned to a new account. Nothing consumes a verification today; before any consumer is wired, enrolled prints must be deleted when an account is removed (e.g. account removal calling `DeleteAll`, or binding prints to the account's stable ID).

## Building & Testing

```sh
RUSTFLAGS="-D warnings" cargo test --frozen --offline --no-default-features
RUSTFLAGS="-D warnings" cargo test --frozen --offline --no-default-features --release
RUSTFLAGS="-D warnings" cargo test --frozen --offline --features mock
RUSTFLAGS="-D warnings" cargo test --frozen --offline --features mock --release
RUSTFLAGS="-D warnings" cargo build --release --frozen --offline --no-default-features
```
