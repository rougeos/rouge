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
  - `GetStatus()` returns accelerator availability and, in `models`, what can
    be called now: installed bundles whose signed manifests verify, whose
    referenced payload files are present with matching sizes, and whose
    `accelerator` this computer has (the files' contents are checked on
    `Transcribe`, to avoid reading multi-hundred-MB weights on status polls).
    Each is `(id, languages, longest_samples)`: `languages` is the manifest's
    `supported_languages`, or the service's own list where it has none;
    `longest_samples` is 160 samples for each of the manifest's `mel_frames`,
    at most 960,000. Best first: the longest `longest_samples`, then by `id`.
  - `Transcribe(model_id, language, sample_rate, sample_count)` takes exactly
    one `SCM_RIGHTS` audio descriptor (`S_ISREG` or `S_ISFIFO`, 16 kHz mono
    PCM16 little-endian, 320..=960,000 samples / 20 ms to 60 seconds /
    640..=1,920,000 bytes). FIFO callers should close their write end after
    writing `sample_count * 2` bytes. Log-mel framing uses a 10 ms hop
    (`160`-sample) centered STFT matching Cohere's feature extractor.
- **Where models are**: the computer keeps them on the machine's subvolume, in
  `/var/lib/rouge/machine/models/dictation/<model_id>/` (root's, made at boot
  by `tmpfiles.d`, from `os/elements/rouge/dictation-rights.bst`). The unit
  binds that folder read-only at `/var/lib/rouge/models/dictation`, which is the
  path the service reads. Without the machine area there is nothing to bind
  that lasts, and no model.
- **Signed AOT bundles, verified one file at a time**: models under
  `/var/lib/rouge/models/dictation/<model_id>/` are opened via
  `openat2(RESOLVE_NO_SYMLINKS | RESOLVE_BENEATH)`. Every manifest must verify
  against a pinned ML-DSA-65 public key in `/usr/share/rouge/dictation/keys/`
  using OpenSSL `libcrypto` (see "Keys and signatures"; no signing symbols exist
  in the release binary).
  `manifest.json` is one JSON object, `format_version` 1, whose `files` list
  names each payload with its `path`, `sha256` and `size`, and optionally
  `fsverity` (see "fs-verity"). Every payload file is verified over its
  already-opened file descriptor before use (zero TOCTOU). Encoder subgraphs (up to 128 subgraphs /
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

## fs-verity

Each entry of `files` may carry `"fsverity"`: 64 lower-case hex digits, the
file's fs-verity digest, **SHA-256, Merkle blocks of 4096 bytes, no salt, no
built-in signature** (what `FS_IOC_MEASURE_VERITY` returns, algorithm 1), beside
`sha256` and `size`.

- The part that puts a model in place enables fs-verity on each file and
  compares the kernel's digest with `fsverity`.
- The worker asks the kernel for the digest of the file it opened and compares;
  if equal, it reads without hashing, and the kernel checks each block that it
  reads from disk. A different digest is refused (`hash_mismatch`), never a
  fallback. A file without fs-verity, or an entry without `fsverity`, is hashed
  whole with SHA-256.
- The signing tool always writes the field.

## Keys and signatures

A manifest is signed with ML-DSA-65 (FIPS 204, pure, not pre-hashed), with the
context string `rouge/model-manifest/v1`, over the exact bytes of
`manifest.json`. The context string is the purpose: a signature made for another
purpose under the same key is refused.

A pinned key (`/usr/share/rouge/dictation/keys/NAME.pub`) and a signature
(`manifest.sig`, beside the manifest) are both exactly two lines of ASCII, each
ended by one line feed, with nothing after:

```
rouge-public-key 1 ml-dsa-65 KEYID
BASE64
```

```
rouge-signature 1 ml-dsa-65 KEYID
BASE64
```

- The first line is four fields with one space between them: the word, the
  format version (`1`), the kind of key, and the key id.
- KEYID is the SHA-256 of the raw public key, 64 lower-case hex digits.
- BASE64 is the raw public key (1952 bytes) or the raw signature (3309 bytes) in
  standard base64 with padding, on one line.
- `ml-dsa-65` is the only kind today. A later kind gets its own name.

Several keys may be pinned; only the one whose id the signature names is tried. A
key file that is not exactly this, or whose KEYID is not its own key's, is not
trusted; with no trusted key nothing is (`no_keys`). The manifest may be at most
64 KiB, a signature file 8 KiB, a key file 4 KiB.

A refused signature is `ModelInvalid` with one of these in `code`:

| `code` | Meaning |
|---|---|
| `signature_format` | not the two lines above (also an older kind of file) |
| `signature_kind` | unknown kind of key |
| `signature_key_unknown` | no pinned key has this id |
| `signature_length` | the signature has the wrong length |
| `signature_trailing` | something follows the second line |
| `bad_signature` | the signature does not verify |

Before the signature is looked at, `code` may be `no_keys`, `missing_manifest`,
`missing_signature`, `file_too_large`, `not_regular_file`, `stat_failed`,
`bad_file_size` or `read_failed`. After it, the manifest and its files have their
own: `manifest_utf8`, `manifest_json`, `manifest_fields`, `manifest_version`,
`manifest_model_id`, `manifest_accelerator`, `manifest_mel_frames`,
`manifest_enc_frames`, `manifest_enc_dim`, `manifest_eos_token_id`,
`manifest_languages`, `manifest_files`, `manifest_hash`, `manifest_size`,
`unsafe_path`, `duplicate_file`, `missing_required_file`, `size_mismatch` and
`hash_mismatch`. `hash_failed` says that OpenSSL could not compute a SHA-256.

The models folder may hold at most 256 names and the key folder 64: with more,
no model is listed and no key is trusted.

With OpenSSL 3.5 or later (`private.pem` is the secret: where it is made and kept
is not this file's matter; the key id and files are made from public parts):

```sh
# Once: the key pair and the file to pin.
openssl genpkey -algorithm ML-DSA-65 -out private.pem
openssl pkey -in private.pem -pubout -outform DER | tail -c 1952 > public.raw
id=$(openssl dgst -sha256 -r public.raw | cut -c1-64)
{ echo "rouge-public-key 1 ml-dsa-65 $id"; openssl base64 -A -in public.raw; echo; } > models.pub
# For each manifest.
openssl pkeyutl -sign -inkey private.pem -rawin -in manifest.json \
    -pkeyopt context-string:rouge/model-manifest/v1 -out signature.raw
{ echo "rouge-signature 1 ml-dsa-65 $id"; openssl base64 -A -in signature.raw; echo; } > manifest.sig
```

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
    (untrusted until the manifest signature and each file's fs-verity digest or
    SHA-256 pass).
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
