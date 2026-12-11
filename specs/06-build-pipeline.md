# 06 — Build pipeline

> **Now the comparison baseline.** On 2026-12-10 the base moved to a from-source BuildStream build (D18), after this slice was written. The files described here were moved to `reference/fedora-bootc/` (`os/`, `tools/`, and the workflow as `ci/build.yml`, where it does not run). Paths in this document are relative to that folder. Nothing below is the product's build pipeline; that is being built under [07-from-source-base.md](07-from-source-base.md).

**Status: Implemented in part; see Verified and Not done.** First build slice, written 2026-12-10 by a delegated agent. On the same day the owner decided to move the product to a from-source base (Q38), so this Fedora image is now a reference baseline for comparison, not the product. Work stopped at that point: the aarch64 reproducibility comparison was finished; the x86_64 build, the boot stretch and every further build were not started. It implements part of the proof experiment in [01-base-system.md](01-base-system.md) section 6 on the base decided there (D9, D10, D11). Nothing here changes a decision; the choices made on the owner's behalf are listed under Assumptions.

## 1. What exists

All paths are relative to the repository root.

| Path | What it is |
| --- | --- |
| `os/Containerfile` | The OS image. Four stages: `rpms` (downloads and verifies the locked RPMs; the only stage with network), `system` (base image plus locked RPMs plus our identity, built offline), `debug` (adds a serial-console root login) and `product` (the default target). Both image stages end with `bootc container lint --fatal-warnings`. |
| `os/identity/os-release` | The product identity: placeholder name, ID, version and variant. The one file to change when the name is decided. |
| `os/rpms.in.yaml` | The list of RPMs installed on top of the base image, plus the repositories they are resolved from. |
| `os/rpms.lock.yaml` | The lockfile: for each architecture, every RPM by URL, size and SHA-256. Generated; do not edit by hand. |
| `os/scripts/fetch-rpms.py` | Runs in the `rpms` stage: downloads the locked RPMs for the build's architecture and checks size and SHA-256. |
| `os/files/usr/lib/tmpfiles.d/rouge-var.conf` | Declares the `/var` directories two packages expect, so the image can ship `/var` empty. |
| `os/debug/` | The debug stage's files: serial-getty autologin and per-architecture console kernel arguments. |
| `tools/lib.sh` | Shared settings: every tool image pin, the `SOURCE_DATE_EPOCH` rule, the builder wrapper. |
| `tools/build.sh` | Builds the image for one architecture inside a pinned podman container. |
| `tools/lock-rpms.sh` | Regenerates `os/rpms.lock.yaml`. |
| `tools/update-base.sh` | Moves the base image pin to the current digest of a tag and regenerates the lock. |
| `tools/repro-probe.sh` | The reproducibility probe: two builds from scratch, then image-, file- and byte-level comparison. |
| `tools/boot-test.sh` | Stretch: builds a qcow2 with bootc-image-builder and boots it under QEMU inside an OrbStack machine. |
| `tools/push.sh`, `tools/push-index.sh` | Push one architecture's image, and the multi-arch index. CI only, gated. |
| `tools/in-builder/`, `tools/in-vm/` | Helpers that run inside the builder container and the OrbStack machine. |
| `.github/workflows/build.yml` | CI: native builds on both architectures, lint, probe, artifacts; gated push and signing. **Not yet run.** |

### 1.1 The image

The base is `quay.io/fedora/fedora-bootc:45`, Fedora's current stable release (Fedora 45 reached general availability on 2026-11-03 according to [Phoronix](https://phoronix.com/news/Fedora-45-Released); on quay.io the `latest` tag and the `45` tag pointed at the same index on 2026-12-10). It is pinned by the digest of its multi-arch index, `sha256:34955621fd9ea2d0a5601c6590ccbc34695f2f50090678cfe8d34e2e7b1897b7` (image version `45.20261210.0`, kernel `7.3.8-300.fc45`, bootc 1.17.1), so one pin covers both architectures. Fedora rebuilds this tag daily.

On top of the base, the image adds:

- **GPU userspace**: `mesa-dri-drivers`, `mesa-vulkan-drivers`, `mesa-libEGL`, `mesa-libGL`, `mesa-libgbm`, `vulkan-loader`. GPU firmware (`amd-gpu-firmware`, `intel-gpu-firmware`) and `linux-firmware` are already in the base.
- **Audio**: `pipewire`, `pipewire-alsa`, `pipewire-pulseaudio`, `wireplumber`.
- **Networking**: `NetworkManager-wifi` (NetworkManager itself is in the base).
- **Apps**: `flatpak` (Podman is in the base).
- **Fonts**: Noto Sans, Serif, Sans Mono and Color Emoji.
- **Branding**: `generic-release`, `generic-release-common` and `generic-logos` replace `fedora-release`, `fedora-release-common` and `fedora-release-identity-basic` (the base ships no `fedora-logos`). The build fails if any `fedora-release*` or `fedora-logos*` package remains. `/usr/lib/os-release` is then overwritten with `os/identity/os-release`.

Weak dependencies are off. With hard dependencies this comes to 119 RPMs on aarch64 and 120 on x86_64 (x86_64 adds `libvmaf`). Removing `fedora-release*` also removes `console-login-helper-messages`, which depends on it.

There is no desktop session, display manager, GNOME or KDE. There is no Nvidia: a later `-nvidia` variant would be one more stage `FROM system AS nvidia` (or a separate Containerfile `FROM` the published product image) that adds the signed kmods and the Nvidia userspace, following the ublue-os/akmods pattern in 01-base-system.md section 3.3. It would have its own RPM lock and its own reproducibility exception for the signed modules.

`/etc` and `/var` are left at bootc defaults (persistent `/etc` with three-way merge, persistent `/var`); transient `/etc` is not enabled. The state model is spec 04's to decide. The image does keep `/var` empty of anything the build created: caches, logs and dnf state are deleted in the same step that installs the packages, and the two directories packages leave in `/var/lib` (AccountsService, flatpak) are declared in tmpfiles.d instead.

The **debug** stage adds a drop-in that makes the serial getty log root in without a password, and `kargs.d` files that put the kernel console on `ttyAMA0` (aarch64) or `ttyS0` (x86_64). It is built only with `tools/build.sh --debug`; the default target is `product`, which does not contain it. CI never builds or publishes it.

### 1.2 Build environment

Builds run inside `quay.io/podman/stable:v6.2.1-immutable`, pinned by digest, as a privileged container with its storage in a named volume per architecture (`rouge-builder-arm64`, `rouge-builder-amd64`). The wrapper (`in_builder` in `tools/lib.sh`) works with Docker or podman as the outer runtime (`CONTAINER_RUNTIME=podman` selects podman), so local and CI builds use the same podman. Only `os/` is the build context; the rest of the repository, including `.env`, is never sent to the build.

The builder's storage uses the kernel's overlayfs, set by `tools/builder/storage.conf`. The image's default is fuse-overlayfs, under which a one-file `COPY` after the large install layer ran for more than ten minutes without finishing.

On the Mac, the measured probe ran with podman as the outer runtime inside an OrbStack Linux machine (Fedora 44), not with OrbStack's Docker. During this work OrbStack's Docker stopped delivering container exit events: containers ran, but `docker run` never returned and one container could not be killed. Restarting OrbStack would have stopped other sessions' machines, so it was not restarted. The cause is not known.

### 1.3 RPM pinning

Implemented. `tools/lock-rpms.sh` runs [rpm-lockfile-prototype](https://github.com/konflux-ci/rpm-lockfile-prototype) v0.31.0 (pinned by commit) in a pinned Fedora 45 container. It resolves `os/rpms.in.yaml` against the rpmdb of the pinned base image, for both architectures, using Fedora's master mirror (`dl.fedoraproject.org`) for the `fedora` and `updates` repositories. The output records each RPM's URL, size and SHA-256.

At build time the `rpms` stage downloads exactly those files and fails on any size or checksum mismatch, then checks every signature with `rpmkeys --checksig` against Fedora 45's primary key from the base image. The `system` stage mounts the verified RPMs read-only and runs `dnf install` with `--network=none`, every repository disabled, and only the local files as arguments. dnf therefore cannot install anything that is not in the lock; a missing dependency fails the build.

What it does not yet give: see Not done, item 1 (the locked URLs expire).

### 1.4 Determinism measures

Applied:

- `SOURCE_DATE_EPOCH` is the commit time of `HEAD` (`git log -1 --format=%ct`), or the fixed value `1796860800` (2026-12-10T00:00:00Z) while a checkout has no commits. It is passed to podman as `--source-date-epoch`, which sets the image config and history timestamps, and as a build argument visible to every `RUN` step.
- `--rewrite-timestamp` clamps the modification time of every file in our layers to `SOURCE_DATE_EPOCH`.
- `--identity-label=false` drops the `io.buildah.version` label.
- Every input is pinned: base image, builder image, lockfile tool, RPMs, diffoci, diffoscope, bootc-image-builder and GitHub Actions (by commit).
- The install and its cleanup are one `RUN` step, so deleted files never reach a layer. The cleanup removes `/var/cache`, `/var/log`, `/var/lib/dnf`, `/var/tmp`, `/tmp`, `/run/dnf`, `/run/selinux-policy` and dnf5's history and install-reason databases in `/usr/lib/sysimage/libdnf5`.
- Package installation order is fixed (sorted file names in one transaction), weak dependencies are off, and the build has no network after the fetch stage.
- The probe freezes `SOURCE_DATE_EPOCH` and the revision label before its first build, so a commit landing mid-probe cannot affect one build only. (This happened during development: the first probe run straddled a commit and was discarded.)

Left for later (from 01-base-system.md section 4.2):

- **add-determinism** (`.pyc`, archives): not run. RPM-shipped `.pyc` files come pre-built in the packages. The measurement in section 4 found no differing file, so it is not needed for this package set on aarch64.
- **Rechunking with chunkah**: not done. It changes layer layout, not content; it belongs with the publishing work.
- **Generated caches** (`ld.so.cache`, fontconfig cache, SELinux policy rebuild, sysusers entries): not regenerated or normalised. Section 4 found all of them byte-identical across the two builds on aarch64 (same machine, same day); whether that holds across machines is untested.
- **initramfs**: untouched. The image does not regenerate it, so it is the base image's file, byte for byte.
- **Compression**: the gzip layer compression used when pushing is podman's; its determinism is measured by the probe (manifest digest after a gzip push) but not otherwise controlled.

## 2. How to run it locally

Everything runs on an Apple Silicon Mac with OrbStack. Nothing is installed on the Mac itself. x86_64 runs under Rosetta through OrbStack. The scripts use OrbStack's Docker by default; the measured run instead used podman inside an OrbStack machine (`orbctl create fedora:44 NAME`, then `dnf install -y podman git-core` in it as root, then run the commands below from the repository path with `CONTAINER_RUNTIME=podman`), because Docker misbehaved (section 1.2). Run one build at a time: the OrbStack VM is shared and has 16 GB.

```sh
tools/build.sh                      # product image for the host architecture (aarch64)
tools/build.sh --arch x86_64        # x86_64, emulated
tools/build.sh --debug              # debug image (serial root login), tagged aarch64-debug
tools/repro-probe.sh --arch aarch64 # two clean builds and the comparison; results in build/probe-aarch64/
tools/lock-rpms.sh                  # after editing os/rpms.in.yaml
tools/update-base.sh 45             # move the base pin to today's fedora-bootc:45, then relock
tools/boot-test.sh                  # stretch: disk image and QEMU boot (needs an OrbStack machine, see the script)
```

Images stay in the builder's volume as `localhost/rouge-os:<tag>`. To look inside one: `bash -c '. tools/lib.sh; in_builder aarch64 podman run --rm -it localhost/rouge-os:aarch64 bash'`. `FRESH=1` before any command starts from an empty storage volume (the base image is then pulled again).

### 2.1 Updating pins

- **Base image**: `tools/update-base.sh [TAG]` resolves `quay.io/fedora/fedora-bootc:TAG` to its index digest, rewrites `ARG BASE_IMAGE` and the comment above it in `os/Containerfile`, and regenerates the RPM lock against the new base. Commit both files together. The lock must always be regenerated with the base, because it is resolved against the base's rpmdb.
- **RPMs**: `tools/lock-rpms.sh`. Today this is also the fix when a build fails because a locked URL has disappeared from Fedora's `updates` repository.
- **Tool images and binaries**: the digests and checksums are in `tools/lib.sh` (and bootc-image-builder in `tools/in-vm/boot-test.sh`); update them by hand with `skopeo inspect --raw docker://IMAGE:TAG | sha256sum`.
- **GitHub Actions**: pinned by commit in the workflow, with the version in a comment.

## 3. Verified

Everything below was run on 2026-12-10 on the owner's Apple Silicon Mac, inside OrbStack.

### 3.1 The aarch64 image builds and passes lint

- `tools/build.sh --arch aarch64` built the product image. The first build reported two lint warnings (`nonempty-run-tmp`: `/run/dnf` and `/run/selinux-policy`; `var-tmpfiles`: four directories under `/var/lib`). Both were fixed (cleanup and `os/files/usr/lib/tmpfiles.d/rouge-var.conf`), lint was made fatal on warnings, and the two probe builds then passed `bootc container lint --fatal-warnings`: 14 checks passed, 1 skipped, 0 warnings.
- The `rpms` stage downloaded 119 RPMs, all matching the lock's sizes and SHA-256, and `rpmkeys --checksig` accepted every signature against Fedora 45's primary key. The install step then ran with `--network=none` and all repositories disabled, and installed 119 packages and removed 4 (`fedora-release`, `fedora-release-common`, `fedora-release-identity-basic`, `console-login-helper-messages`).
- After cleanup, `/var` held only `/var/cache`, `/var/lib`, `/var/lib/rpm-state`, `/var/log`, `/var/run` and `/var/tmp` (the empty directories are kept).
- **Image size** (aarch64, uncompressed, as podman reports it): 2,811,345,894 bytes (2.81 GB). The base image is 2,143,476,212 bytes (2.14 GB), so our layer adds about 668 MB. The locked RPMs are 144 MB compressed on aarch64 (164 MB on x86_64). The compressed (gzip) size was not recorded.
- **Build time** under OrbStack with the probe's `--no-cache`: 392 s and 439 s for the two builds. Most of the time is the download from `dl.fedoraproject.org` and writing the install layer. While these ran, other sessions were building on the same OrbStack VM, which was swapping; treat the times as rough.

### 3.2 The RPM lock

`tools/lock-rpms.sh` ran (82 s) and produced `os/rpms.lock.yaml` with 119 aarch64 and 120 x86_64 packages, no upgrades of base packages, and no module metadata. The build installs only from it, as described in 3.1.

### 3.3 x86_64

**Not built.** `tools/lock-rpms.sh` resolved the x86_64 set, and an x86_64 container (Fedora 45 under Rosetta) ran inside the builder, which shows the emulation path works. The image itself was not built: the shared VM was out of memory, and the work was then stopped (see Status).

### 3.4 Workflow and scripts

`.github/workflows/build.yml` passes actionlint (with shellcheck) with no findings. All scripts in `tools/` pass `shellcheck -S warning`. The workflow has **not been run**.

### 3.5 Boot stretch

**Not attempted.** `tools/boot-test.sh` and `tools/in-vm/boot-test.sh` are written (bootc-image-builder pinned by digest, QEMU TCG with `-smp 2 -m 2048`, serial console watched for `multi-user.target`) but were never run, so their correctness is unverified. One open risk to check first: bootc-image-builder chooses its distribution definition from `os-release`, and our `ID=rouge` with `VERSION_ID=0.1` may not match any definition even with `ID_LIKE=fedora`. The debug stage (serial autologin, console kernel arguments) is also untested for the same reason.

## 4. Reproducibility: the measured gap

Measured with `tools/repro-probe.sh --arch aarch64`: two builds of the same source, both with `--no-cache`, run one after the other (build B started after build A finished), with `SOURCE_DATE_EPOCH` and the revision label frozen before the first build. Both builds used the same builder, base image, lock and RPM files.

**Result: the two images are not bit-for-bit identical. Every file is identical; one string in the image config differs.**

| Level | Build A | Build B | Same? |
| --- | --- | --- | --- |
| Manifest digest, gzip-compressed OCI layout (what a registry push produces) | `sha256:b3076e63…f1eb479d` | `sha256:72d39f47…f0a71d0` | No |
| Manifest digest, uncompressed OCI layout | `sha256:38fe46fe…68802ddd` | `sha256:ead1881e…d8df8f17` | No |
| Image config digest (image ID) | `sha256:e04c1a92…d46f28e` | `sha256:67cf591c…2db3ae3` | No |
| Layers (diff IDs), 69 in each image | | | **All 69 identical** |
| Files: content, mode, owner, mtime, xattrs, tar order | | | **0 differences** |

Because all 69 layers have identical uncompressed digests, no file differs in any byte, mode, owner, timestamp, extended attribute or archive position. The layer comparison found 0 differing paths and the diffoci run (non-semantic) reported no layer differences, only the manifest and config. diffoscope had no differing files to examine. The semantic diffoci pass was stopped before it finished, to free memory; it is redundant with the result above.

**The whole difference** is in the image config's `history`, in entry 67 of 72 (the install step). Its `created_by` string is 756 characters in both builds and ends with:

- A: `…| sort:sha256:35490d3e1f7018dd488d8aebaa8d71a2fba5c285fec20f805d47ae217a7ef67a|clamp-mtime=1796948363`
- B: `…| sort:sha256:0c687d924c39c7fd28a70b618988db8c41510127b67e0edbeb428bba3c4d4c42|clamp-mtime=1796948363`

That is 64 hexadecimal characters out of the whole config blob. Buildah appends to a `RUN` step's history the digest of what it bind-mounts with `--mount=type=bind,from=…`, here the `rpms` stage. That stage is an intermediate image that is not itself made deterministic: the downloaded RPMs carry the wall-clock time of the download as their mtime, and `rpmkeys --import` writes a keyring with the time of import. So a different digest goes into the history, which changes the config digest, which changes both manifest digests.

The gzip manifest digests differ only as a consequence: with identical layers and an identical config, they would be equal if podman's gzip output is deterministic, which this run could not show independently.

**Distance to bit-for-bit on aarch64: one history string.** Two fixes, either should close it (neither tried):

1. Make the `rpms` stage deterministic: set every downloaded file's mtime to `SOURCE_DATE_EPOCH` in `fetch-rpms.py`, and move the signature check out of that stage's filesystem (or verify without importing into the stage's rpmdb).
2. Or stop bind-mounting a build stage: fetch the RPMs before the build into a directory under `build/` and pass it with `--build-context`, or rewrite the history afterwards.

Then the next unknowns are the x86_64 build, the same probe across two different machines (the CI workflow does it on one runner per architecture, not across runners), and whether the result survives a lock refresh.

Not covered by this measurement: the initramfs, kernel and everything else in the base image are Fedora's bytes, unchanged by us, so "identical" says nothing about whether Fedora's own builds are reproducible (01-base-system.md section 4.3).

## 5. CI workflow

`.github/workflows/build.yml` runs on pushes to `main`, on pull requests and by hand. **It has not been run.** It was checked with actionlint (no findings); everything it calls was run locally as described above, but not on GitHub's runners.

- A matrix builds natively on `ubuntu-24.04` (x86_64) and `ubuntu-24.04-arm` (aarch64). The repository is public (D15), so arm64 runners are free.
- Each leg runs `tools/repro-probe.sh` for its architecture: two clean builds, each ending in `bootc container lint --fatal-warnings`, then the comparison. A lint or build failure fails the job; a difference between the two builds only raises a warning, because bit-for-bit is a measured goal, not yet a gate. The summary goes to the job summary and the whole probe directory is uploaded as an artifact (`repro-probe-<arch>`).
- A `diffoscope` job on x86_64 runs diffoscope on both architectures' differing files (diffoscope's container exists for amd64 only) and uploads the reports.
- **Publishing is gated** on the repository variable `ROUGE_IMAGE`, which is the single source of the published image name and is unset. When it is set and the event is a push to `main`, each leg pushes its first probe image as `<sha>-<arch>`, and a `publish` job pushes a multi-arch index tagged with the commit SHA and signs it keylessly with cosign through GitHub OIDC. Pull requests never publish.

Not verified: whether the runners have enough disk (the workflow frees about 10 GB first; two builds plus exports need about 20 GB), how long a leg takes on GitHub's hardware, and whether privileged nested podman behaves there as it does under OrbStack.

## 6. Assumptions made on the owner's behalf

Each is the least-committal choice I could find. None is a decision; the orchestrator or the owner should confirm or replace them.

1. **Product identity values.** `NAME="Rouge"`, `ID=rouge`, `ID_LIKE=fedora`, `VERSION_ID=0.1`, `VARIANT_ID=dev`, `DEFAULT_HOSTNAME=rouge`, no URLs. All are placeholders in `os/identity/os-release`. `ID_LIKE=fedora` is kept because tools match on it; it states compatibility, not identity.
2. **`generic-logos` is installed** alongside `generic-release*`. The base ships no `fedora-logos`, but some later package may require `system-logos`; this makes sure it resolves to the generic one.
3. **`generic-release` keeps Fedora's `/usr/lib/system-release` text ("Generic release 45")** and Fedora's dnf repository files (`fedora-repos`) and GPG keys stay installed. They are not branding, and dnf on a running system would need them.
4. **Weak dependencies are off**, so the installed set is exactly what is listed plus hard dependencies. This leaves out things Fedora would pull in by default (for example extra codecs, `mesa-va-drivers`, firmware for specific sound cards). The product's hardware list (Q8) should drive what goes back in.
5. **Flatpak's `flatpak-add-fedora-repos.service`** (enabled by the `flatpak` package, it adds Fedora's Flatpak remote at boot) is left as Fedora ships it. Which app sources exist is Q15.
6. **dnf5's history database** is deleted from the image. Nothing on an image-mode system uses it; the base image ships it empty.
7. **Registry tags when publishing is enabled**: per-architecture `<sha>-<arch>` and a multi-arch index `<sha>`. No moving tag such as `latest` or `stable`: release channels are Q36.
8. **Debug access**: a separate `debug` build stage with passwordless root autologin on the serial console, which is the proposal in Q10. The product stage never contains it.
9. **Lint is fatal on warnings** (`--fatal-warnings`). The two warnings the first build produced were fixed rather than tolerated.
10. **Build host**: the pinned `quay.io/podman/stable` image, with kernel overlayfs instead of the image's default fuse-overlayfs (section 1.2).

## 7. Not done

1. **Durable RPM sources.** The lock points at `dl.fedoraproject.org`. Fedora's `updates` repository keeps only the newest build of each package, so a locked URL stops resolving as soon as Fedora ships a newer build, often within days; the build then fails at the fetch step (by design, it does not fall back). Until RPMs are mirrored, rebuilding an old commit is not possible, and a fresh commit needs `tools/lock-rpms.sh` whenever a locked update has been superseded. `fetch-rpms.py` already accepts `RPM_MIRROR` to fetch the same paths from another host. Missing: a job that copies every locked RPM into storage we control (OCI artifacts on GHCR, or object storage), keyed by checksum, and the decision of where. Koji keeps old builds, but its retention policy is unverified.
2. **Source RPMs.** The lock has no source RPMs (rpm-lockfile-prototype warned "No sources found" for each package, because no source repositories are configured). A distribution shipping GPL binaries needs to be able to provide the corresponding sources; add the source repositories to `rpms.in.yaml` and mirror them with the binaries.
3. **The lockfile tool's own Python dependencies** are installed by pip without hashes. Only the tool itself is pinned (by commit). Its output is reviewed and committed, so this does not affect builds, but it is not hermetic.
4. **x86_64**: neither built nor probed (section 3.3).
5. **CI**: written, never run.
6. **Rechunking (chunkah), SBOM (syft), signing**: not done locally; signing is written into the gated CI job only.
7. **Boot, upgrade and rollback tests** (the stretch in section 3.5 was not attempted); the x86_64 boot, Secure Boot check, `/etc` and `/var` writer inventory (01-base-system.md section 6, steps 5 to 8).
8. **Nvidia variant**: not started (where it attaches is in section 1.1).

## 8. Next steps, in order

Given the switch to a from-source base, these are the steps to finish this baseline, if it stays useful as a comparison:

1. Close the one-string gap (section 4, fix 1 or 2) and rerun `tools/repro-probe.sh --arch aarch64`; expect identical manifest digests.
2. Build x86_64 and run the probe on it (on a machine with memory to spare, or in CI).
3. Run the workflow once on GitHub (it can run without publishing) and compare a CI build's digest with a local build of the same commit: the first cross-machine check.
4. Mirror the locked RPMs and their source RPMs into storage we control, so old commits stay buildable (Not done, items 1 and 2).
5. The boot stretch: `tools/boot-test.sh`, starting with the `os-release` risk in 3.5; then the native Mac boot path decided in D14 (QEMU with HVF and swtpm).
6. Decide the registry name (Q9), set `ROUGE_IMAGE`, and publish and sign.
7. Rechunk with chunkah, attach an SBOM, then the upgrade and rollback tests in 01-base-system.md section 6.

## 9. Things created outside the project folder

All in OrbStack on the owner's Mac. Sizes are as reported by Docker or OrbStack at deletion time.

| Item | Location | Size | Status |
| --- | --- | --- | --- |
| OrbStack machine `rouge-vm` (Fedora 44, with podman, QEMU, edk2; held the builder volume, the base and builder images, and both probe images) | OrbStack | not measured as a whole; the builder volume inside it was at least 3.1 GB | **Deleted** |
| Docker volume `rouge-builder-arm64` (builder storage from the first, fuse-overlayfs builds) | OrbStack Docker | 1.62 GB | **Deleted** |
| Docker volume `rouge-podman-arm64` (an early test) | OrbStack Docker | not measured | **Deleted** |
| Docker images `quay.io/podman/stable` (pinned), `registry.fedoraproject.org/fedora` (pinned), `quay.io/skopeo/stable:latest`, `rhysd/actionlint:latest` | OrbStack Docker | 951 MB, 288 MB, 349 MB, 152 MB | **Deleted** |
| Two leftover `echo hello` test containers and their anonymous volumes (Docker never reaped them) | OrbStack Docker | small | **Deleted** |
| Scratch files (a downloaded diffoci binary, image metadata, logs) | the session's temporary directory | under 100 MB | **Deleted** |

Nothing was installed on the Mac itself. Kept, inside the repository's gitignored `build/`: the probe report (`build/probe-aarch64/`, 32 KB), build summaries and logs (under 200 KB). The Docker images that the boot and diffoscope steps would pull (bootc-image-builder, diffoscope) were never pulled.
