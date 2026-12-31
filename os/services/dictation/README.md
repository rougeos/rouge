# rouge-dictation

Confined on-device speech-to-text system service for Rouge (`T2621`).

## Architecture

- **Socket-activated system daemon** (`/usr/libexec/rouge-dictation/rouge-dictation`)
  listening on `/run/rouge-dictation/socket` (`rouge-dictation.socket`,
  `rouge-dictation.service`), running as fixed UID/GID `863` (`rouge-dictation`)
  with `SupplementaryGroups=rouge-accel` (GID `846`, zero static members in
  `/etc/group`, defined by `os/elements/rouge/dictation-rights.bst`).
- **Maker-agnostic `AccelBackend` + variant profiles (D193)**:
  - Hardware-specific accelerator logic lives behind the `AccelBackend` trait
    (`src/accel.rs`), with backends under `src/backends/` (currently
    `src/backends/apple_ane/` for `apple-ane-v1`, with Linux ioctl execution
    gated to `aarch64` Linux).
  - At runtime, `rouge-dictation` discovers declarative JSON profiles under
    `/usr/share/rouge/variants/*/dictation/*.json` using
    `openat2(RESOLVE_NO_SYMLINKS | RESOLVE_BENEATH)` (rejecting symlinks,
    unknown fields, non-`/dev/accel/*` paths, oversized BO budgets, or
    duplicate profiles).
  - On generic `x86_64` and non-Apple `aarch64` images with no matching profile
    installed, `NoAccelBackend` is selected: `GetStatus()` returns
    `available: false, accelerator: "none"` without opening `/dev/accel/*`, and
    `Transcribe` returns `Unavailable`.
  - The Apple Silicon variant ships
    `/usr/share/rouge/variants/apple/dictation/apple-ane.json`
    (`os/files/variants/apple/dictation/apple-ane.json`).
- **Varlink interface** (`com.rougeos.Dictation.varlink`, `MIT OR Apache-2.0`):
  - `GetStatus()` returns accelerator availability and the IDs of installed
    bundles whose Ed25519 manifests verify and whose referenced payload files
    are present with matching sizes (full SHA-256 verification runs on
    `Transcribe` to avoid hashing multi-hundred-MB weights on status polls).
  - `Transcribe(model_id, language, sample_rate, sample_count)` takes exactly
    one `SCM_RIGHTS` audio descriptor (`S_ISREG` or `S_ISFIFO`, 16 kHz mono
    PCM16 little-endian, 320..=960,000 samples / 20 ms to 60 seconds /
    640..=1,920,000 bytes). FIFO callers should close their write end after
    writing `sample_count * 2` bytes. Log-mel framing uses a 10 ms hop
    (`160`-sample) centered STFT matching Cohere's feature extractor.
- **Signed AOT bundles + streaming verification**: models under
  `/var/lib/rouge/models/dictation/<model_id>/` are opened via
  `openat2(RESOLVE_NO_SYMLINKS | RESOLVE_BENEATH)`. Every manifest must verify
  against a pinned Ed25519 public key in `/usr/share/rouge/dictation/keys/`
  using OpenSSL `libcrypto` (strict RFC 8032 with small-order public-key and
  canonical-scalar enforcement; no signing symbols exist in the release binary).
  Every payload file's SHA-256 is verified over its already-opened file
  descriptor before use (zero TOCTOU). Encoder subgraphs (up to 128 subgraphs /
  256 manifest files) are streamed and verified one at a time, dropping each
  subgraph buffer before loading the next, and decoder/tokenizer weights are
  loaded only after the encoder loop completes and encoder buffers are freed.
  No ONNX parser, compiler, or dynamic code generation exists in the service.
- **One-shot worker subprocess**: each `Transcribe` request forks/execs
  `rouge-dictation --worker` inheriting only three validated FDs passed via
  `--audio-fd`, `--model-dir-fd`, and `--result-fd`, while all other FDs `>= 3`
  are marked `FD_CLOEXEC` via `CLOSE_RANGE_CLOEXEC`. The daemon enforces a
  30-second wall-clock deadline and client-disconnect cancellation with
  `SIGKILL` + `wait`. The worker exits immediately upon completion so all
  accelerator buffer objects and model weights are released.
- **Zero audio/transcript logging**: audio samples and decoded transcripts are
  never written to stdout, stderr, or the system journal.

## Threat list (`os/docs/service.md`)

- **Who can reach `/run/rouge-dictation/socket`**: local processes outside a
  Flatpak sandbox (mode `0666` so desktop sessions can connect). `rouge-peer`
  authenticates every peer via `SO_PEERCRED`, `SO_PEERPIDFD`, cgroup v2 path,
  and `/proc/PID/mountinfo` before any frame is processed. Only `root` and an
  unsandboxed user-session process belonging to the person currently active on
  `seat0` (verified via `libsystemd.so.0` `sd_seat_get_active` /
  `sd_session_get_class` / `sd_session_get_state` and `rouge_peer::person_at`)
  are allowed. Flatpak sandboxes, non-root system units, background signed-in
  persons, greeters, and user callers when no active `seat0` session can be
  determined are unconditionally refused with `NotAllowed`.
- **What this service can do that its caller cannot**: when a matching hardware
  profile is installed, open the profile's `/dev/accel/*` device node (group
  `rouge-accel`, mode `0660`, `TAG-="uaccess"` via
  `72-accel-rouge-apple.rules`), verify the bound DRM driver name, and submit
  precompiled `.anec` bundles via standard Linux `DRM_IOCTL_ANE_*` ioctls.
- **What it reads that the caller controls**:
  - One Varlink JSON request frame (bounded to 4096 bytes and 10 seconds,
    strictly parsed with duplicate-key and unknown-field rejection).
  - One `SCM_RIGHTS` audio descriptor (verified `S_ISREG` or `S_ISFIFO`,
    strictly bounded to `sample_count * 2 <= 1,920,000` bytes).
  - Model directory contents under read-only `/var/lib/rouge/models/dictation`
    (untrusted until Ed25519 manifest signature and per-file SHA-256 pass).
- **What it does when it cannot tell**: fails closed. Missing `rouge-peer`
  identity or unavailable `seat0` active-session state refuses non-root
  callers; missing/invalid keys or signatures refuse model loading; absent or
  invalid variant profiles select `NoAccelBackend` and return `Unavailable`
  without opening `/dev/accel/*`; slow or hung workers are killed with
  `SIGKILL` at the deadline.

## Hardening notes

- `ProtectProc=invisible` is intentionally omitted because `rouge-peer` reads
  `/proc/PID/cgroup` and `/proc/PID/mountinfo` to verify callers.
- `DynamicUser=yes` and `RestrictSUIDSGID=yes` are intentionally omitted
  because systemd implements them with a seccomp filter that returns `ENOSYS`
  for `openat2(RESOLVE_BENEATH)`.
- `PrivateDevices=no` is paired with `DevicePolicy=closed` and
  `DeviceAllow=char-accel rw` (avoiding boot-probe races before `/dev/accel/*`
  appears while `72-accel-rouge-apple.rules` restricts group `rouge-accel`
  exclusively to Apple ANE and adds `/dev/accel/apple-ane`).
- `SystemCallFilter=prlimit64` is explicitly re-allowed after `~@resources` so
  glibc's aarch64 `getrlimit()` implementation works during thread creation.
