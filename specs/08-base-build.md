# 08 — The base build: week one

**Status: Implemented in part, 2026-12-11.** The image builds from source on both architectures, passes `bootc container lint`, installs with bootc and boots to a login prompt: x86_64 in CI under KVM, aarch64 on the owner's Mac under HVF, both with a btrfs root, and x86_64 also in the two-partition layout of D101. Our kernel with our own module-signing certificate builds on GitHub's hosted runners for both architectures. Not done: our kernel inside the image, signed modules, Secure Boot, logging in to the booted system, an aarch64 boot in CI. This is week one of the plan in [07-from-source-base.md](07-from-source-base.md) section 8 (decisions D18, D19, D20 in [open-questions.md](open-questions.md)). It was written by a delegated agent on the `base/week1` branch. Nothing here changes a decision; choices made on the owner's behalf are listed in section 9, and questions for the owner in section 11.

## 1. Terms

- **BuildStream** (`bst`): the build tool. Every component is an *element*, a YAML file with pinned sources. It builds each element in a sandbox without network and stores the result as an *artifact* under a *cache key*, a hash of the element, its sources and its dependencies' keys.
- **Junction**: an element that imports another BuildStream project. Ours imports freedesktop-sdk.
- **freedesktop-sdk** (fdsdk): the upstream BuildStream project that builds the whole userland, the kernel and example bootable images.
- **Public cache**: fdsdk's artifact server, `cache.freedesktop-sdk.io:11001`, readable by anyone. An element whose cache key matches an artifact there is downloaded, not built.
- **Cache coverage**: the share of the image's dependency graph that is already in a cache.
- **bootc**: the tool that installs, updates and rolls back an OS shipped as an OCI (container) image.
- **composefs backend**: one of bootc's two ways of storing the OS on disk (the other is ostree). It keeps files in a content-addressed store and mounts the root as a read-only composefs image, checked with fs-verity. It works with systemd-boot, which fdsdk ships; the ostree backend needs GRUB through bootupd, which fdsdk does not have.
- **Hosted runner**: a GitHub Actions machine that GitHub provides. For a public repository, `ubuntu-24.04` (x86_64) and `ubuntu-24.04-arm` (aarch64) have 4 vCPUs and 16 GB of memory.

## 2. What exists

All paths are relative to the repository root, on the `base/week1` branch.

| Path | What it is |
| --- | --- |
| `os/project.conf` | The BuildStream project `rouge`. Options: `arch` (`x86_64` or `aarch64`) and `kernel` (`fdsdk`, the default, or `rouge`). Declares fdsdk's public cache. |
| `os/elements/freedesktop-sdk.bst` | The junction: fdsdk tag `freedesktop-sdk-26.08.6`, commit `c5c56baf`, no patches, `x86_64_v3` off. With `kernel=rouge` it overrides one element, `components/linux-module-cert.bst`. |
| `os/elements/plugins/` | Junctions for the BuildStream plugin packages, at the same pins as fdsdk 26.08.6. |
| `os/elements/rouge/system.bst` | The system: fdsdk's `vm/desktop/deps.bst` list minus Weston and its config, plus `dosfstools`, bootc and our bootc configuration. Every fdsdk element in it is unmodified. |
| `os/elements/rouge/bootc.bst` | bootc 1.17.6 built from source, with all 300-odd Rust crates pinned by hash. Derived from Dakota's element (MIT); credit in the file. |
| `os/elements/rouge/bootc-config.bst`, `os/files/bootc/` | Makes the image composefs-native (`/usr/lib/composefs/setup-root-conf.toml`), sets install defaults (systemd-boot, ext4), declares the `/var` directories in tmpfiles.d, and adds bootc's dracut module to the initramfs. |
| `os/elements/rouge/initramfs.bst` | Generates `/usr/lib/modules/<version>/initramfs.img` with dracut from the system itself, and checks that bootc's root-setup service is inside. |
| `os/elements/oci/` | Composes the root filesystem (`stack.bst` lays it out the way bootc expects: `/home`, `/root`, `/opt`, `/srv`, `/mnt`, `/usr/local` as relative links into `/var`) and writes the OCI image (`image.bst`) with fdsdk's `build-oci`, then rewrites its layer (section 6.1). Sets a placeholder `os-release`. |
| `os/elements/rouge/oci-tools.bst`, `os/files/oci/normalize-layers.py` | The layer rewrite, used only at build time. |
| `os/elements/kernel/module-cert.bst` | Our module-signing certificate for `kernel=rouge`: a throwaway test certificate generated inside the build, whose private key is deleted in the same step. |
| `os/tools/` | `bst` (runs BuildStream in fdsdk's pinned `bst2` container), `coverage`, `export-image`, `make-disk` (`bootc install to-disk`), `make-disk-subvol` (the D101 layout, section 6.3), `inspect-disk` (records a disk's layout), `boot-qemu`, `repack-image` (diagnostic), `ci-prepare` and `disk-sampler` (CI measurements). |
| `.github/workflows/base.yml` | On pushes to `base/week1` that touch `os/`: coverage, build, export, lint and measure on both architectures, then the boot workflow. |
| `.github/workflows/boot.yml` | Installs each image to a disk with `bootc install to-disk`, boots x86_64 under KVM, tries aarch64 under TCG, and uploads the aarch64 disk for the Mac. Also runs alone against an earlier run's images, with a diagnostic rewrite of the image. |
| `.github/workflows/kernel.yml` | Builds the kernel with our certificate on both hosted runners and records time and disk. |

Nothing is published to a registry. Images move between jobs, and down to the Mac, as workflow artifacts kept for five days.

### 2.1 How the image is put together

1. `rouge/system.bst` stacks the system. Its 750-odd dependencies are fdsdk elements, all served from fdsdk's cache.
2. `rouge/initramfs.bst` stages the whole system, runs fdsdk's `prepare-image.sh` (users, presets, `depmod`), and runs dracut 113 with the `bootc` module, which installs `bootc-root-setup.service` and `/usr/lib/bootc/initramfs-setup`.
3. `oci/filesystem.bst` composes system plus initramfs, dropping debug, devel, doc and static files, and runs every element's integration commands.
4. `oci/image.bst` runs `prepare-image.sh` and `systemd-sysusers` on that root, writes `os-release`, builds a one-layer uncompressed OCI layout with `build-oci`, and rewrites the layer.

The image carries one kernel (fdsdk's v7.3.7 by default), its modules, the initramfs, systemd 26x with systemd-boot, bootc 1.17.6, podman, flatpak, Mesa, PipeWire, NetworkManager's alternatives from fdsdk (networkd, wpa_supplicant), linux-firmware and fdsdk's whole platform runtime. There is no desktop and no package manager.

## 3. How to build and boot it

Everything heavy runs in GitHub Actions. An install attempt inside an OrbStack machine on the Mac stalled the shared OrbStack VM, so installs run on hosted runners.

**In CI.** Push to `base/week1`. `base.yml` builds both images and calls `boot.yml`. The aarch64 disk comes back as the artifact `disk-aarch64` (a compressed qcow2).

**Locally, on a Linux machine with podman** (an OrbStack machine works for building):

```sh
os/tools/bst --option arch aarch64 build oci/image.bst      # build
os/tools/coverage aarch64 oci/image.bst build/out            # cache coverage
os/tools/export-image aarch64 build/out/rouge.oci.tar        # OCI archive
sudo os/tools/make-disk build/out/rouge.oci.tar build/out/disk.raw 12G --karg console=ttyAMA0,115200n8
```

`BST_CACHE` puts BuildStream's cache on a local disk (default `build/bst-cache`). `--option kernel rouge` builds and uses our own kernel instead of fdsdk's.

**Booting on the Mac** (QEMU, edk2 and swtpm from Homebrew, HVF acceleration):

```sh
gh run download <run> -R rougeos/rouge -n disk-aarch64 -D build/boot
FIRMWARE_DIR=/opt/homebrew/share/qemu os/tools/boot-qemu aarch64 build/boot/disk-aarch64.qcow2 build/boot/serial.log 300
```

`boot-qemu` starts a TPM with swtpm, boots with UEFI, logs the serial console and returns success when a login prompt appears. The image has no password set for any account, so the prompt cannot be used to log in yet (section 9, item 6).

## 4. Cache coverage

Coverage means: of every element in the image's dependency graph (build dependencies included), how many BuildStream would download from fdsdk's public cache instead of building. It is measured with `bst artifact show --deps all` on an empty local cache (`os/tools/coverage`), on both runners, for every CI run.

| Target | Architecture | Elements | From the public cache | Built by us | Coverage |
| --- | --- | --- | --- | --- | --- |
| `oci/image.bst` | aarch64 | 764 | 754 | 10 | 98.7% |
| `oci/image.bst` | x86_64 | 766 | 753 | 13 | 98.3% |
| kernel, `kernel=rouge` | aarch64 | 190 | 188 | 2 | 98.9% |
| kernel, `kernel=rouge` | x86_64 | 190 | 188 | 2 | 98.9% |

Both meet the spec's target of over 95%.

- On aarch64 everything we build is ours: the bootc, bootc-config, system, initial-scripts, initramfs and oci-tools elements and the four `oci/` elements.
- x86_64 also builds three fdsdk elements that the cache does not hold for x86_64 (but does for aarch64): `vm/config/pipewire.bst`, `vm/config/seatd.bst` and `vm/mesa-default.bst`. They are small configuration elements and build in seconds. Why fdsdk's CI does not publish them for x86_64 was not investigated.
- With `kernel=rouge` the kernel and our certificate element are built; everything the kernel needs comes from the cache.
- Our own elements are rebuilt in every CI run, because we have no artifact cache of our own yet (section 10). bootc is the slowest of them: 18 minutes on a hosted runner.

## 5. The image

Measured on the images that CI built from the commit "Fix normalize-layers: hash the rewritten layer after writing it" ([run 48717308634](https://github.com/rougeos/rouge/actions/runs/48717308634)):

| | aarch64 | x86_64 |
| --- | --- | --- |
| `bootc container lint` | 17 passed, 1 skipped, 0 failed | 17 passed, 1 skipped, 0 failed |
| Layers | 1 | 1 |
| Size, uncompressed (podman) | 5,259,920,451 B (5.26 GB) | 5,045,156,931 B (5.05 GB) |
| OCI archive, zstd -10 | 2,111,595,723 B (2.11 GB) | 2,081,851,227 B (2.08 GB) |
| Contents | bootc 1.17.6, kernel 7.3.7 | bootc 1.17.6, kernel 7.3.7 |

That is almost twice the Fedora reference image (2.81 GB uncompressed on aarch64, [06-build-pipeline.md](06-build-pipeline.md)), and it has no desktop yet. The largest directories on aarch64 are linux-firmware (1.0 GB), the compiled locale archive `/usr/lib/locale` (1.0 GB), translations in `/usr/share/locale` (0.6 GB), kernel modules (0.66 GB) and Mesa's drivers (0.44 GB). Trimming these is week-two work (section 10); a per-directory listing is in each run's `report-image-<arch>` artifact.

The image is one layer because that is what `build-oci` produces. One layer means every update downloads the whole image; splitting it into layers (rechunking) is not done yet.

## 6. Installing and booting

### 6.1 The install failure and its fix

`bootc install to-disk` first failed on both architectures, after partitioning, with `Pulling image into composefs repository: Unexpected EOF in splitstream`. The same image re-exported through podman installed and booted, so the problem was in how the layer was written, not in its contents.

The cause is in fdsdk's `build-oci` (`files/oci/oci_builder/image_builder.py`, `build_layer`, at 26.08.6): it hashes and copies the layer's tar file before the Python `tarfile` object is closed, so the layer lacks tar's end-of-archive marker, two zero blocks. The archive in our image ends 247 zero bytes after the last file. podman accepts that; composefs-rs 0.10.0, which bootc 1.17.6 uses, does not.

Our fix is `os/files/oci/normalize-layers.py`, run at the end of `oci/image.bst`: it rewrites the layer with Python's `tarfile`, which closes the archive properly, and updates the manifest, config and index. It also drops the `.` root entry, the `./` name prefixes and fdsdk's custom `freedesktopsdk.checksum.sha256` PAX records. The image also installs when either of those changes is left out, so the fix is closing the archive. The script keeps ownership, modes, timestamps, links and extended attributes, file capabilities included; that the capabilities survive was not checked in a booted system. The fix belongs upstream: closing the tarfile before hashing is a one-line change in fdsdk. We do not patch fdsdk ourselves; reporting it is a question for the owner (section 11).

### 6.2 Results

`bootc install to-disk` runs from the image itself, in privileged podman on the hosted runner, onto a 12 GB loop-backed raw disk. It creates a GPT with a BIOS-boot partition, a 2 GB EFI system partition with systemd-boot, and the root. The composefs backend (section 1) is in use. The kernel and initramfs go to the EFI partition as a boot entry named `bootc_composefs-<digest>`. In the initramfs, `bootc-root-setup.service` mounts the composefs image as the root, and systemd then switches to it.

| Architecture | Where | Root filesystem | Image | Install | Result |
| --- | --- | --- | --- | --- | --- |
| x86_64 | Hosted runner, QEMU with KVM, OVMF, swtpm | ext4 | podman-repacked | 51 s | Login prompt after 18 s ([run](https://github.com/rougeos/rouge/actions/runs/48715951994)) |
| x86_64 | Same | ext4 | rewritten layer (both variants of section 6.1) | | Login prompt ([run](https://github.com/rougeos/rouge/actions/runs/48717346751)) |
| x86_64 | Same | **btrfs** | rewritten layer | 61 s | Login prompt after 18 s ([run](https://github.com/rougeos/rouge/actions/runs/48718794139)) |
| x86_64 | Same | ext4 | rewritten layer | 98 s | Login prompt after 20 s (same run) |
| aarch64 | Owner's Mac, QEMU 11.1.4 with HVF, edk2, **no TPM** | ext4 | podman-repacked, disk installed on the arm runner | 60 s | Login prompt after 153 s; the kernel had been up for 20 s, the rest was firmware |
| aarch64 | Hosted arm runner, QEMU without acceleration (TCG) | ext4 | podman-repacked | | Reached the switch to the real root, then services timed out; no login prompt within 35 minutes. Expected: no KVM on those runners |
| aarch64 | Owner's Mac, QEMU 11.1.4 with HVF, edk2, no TPM | **btrfs** | rewritten layer, disk installed on the arm runner ([run](https://github.com/rougeos/rouge/actions/runs/48718794139)) | | Login prompt after 22 s |
| aarch64 | Same, **with swtpm** (`ppi=off`) | btrfs | same disk | | Login prompt after 87 s; TPM 2.0 detected |
| x86_64 | Hosted runner, KVM | **btrfs, installed by default** (the image's install configuration) | built in the same run, end to end | 60 s | Login prompt after 18 s ([run 48722826456](https://github.com/rougeos/rouge/actions/runs/48722826456)) |
| x86_64 | Hosted runner, KVM | **ESP plus one btrfs partition, OS in subvolume `@os`** (section 6.3) | rewritten layer | 44 s | Login prompt after 24 s ([run 48728705494](https://github.com/rougeos/rouge/actions/runs/48728705494)) |

The x86_64 boot is clean apart from one kernel message: `regulatory.db` (the Wi-Fi regulatory database) is missing. `os-release` reports "Rouge 0.1 (development)", but the console banner still says "Freedesktop Platform 26.08", because the `/etc/issue` file comes from fdsdk.

**Filesystems.** btrfs (owner decision D36) is the default since the commit "Install with a btrfs root by default (D36)". bootc's composefs backend works on it without extra options: btrfs supports fs-verity natively, and the kernel and initramfs carry btrfs. ext4 still works with `--filesystem ext4`; bootc then creates it with the `verity` feature.

**TPM on the Mac.** QEMU 11.1.4 aborts under HVF when the aarch64 TPM device has its physical-presence interface on (`tpm-tis-device`: `HV_BAD_ARGUMENT`). With `ppi=off`, which `boot-qemu` now sets, the btrfs disk boots with an swtpm TPM 2.0 that the kernel detects (`tpm_tis MSFT0101:00: 2.0 TPM`). It reaches a login prompt in 87 s, most of it in firmware, which measures into the TPM. The two earlier Mac boots ran without a TPM.

### 6.3 Disk layout

**What `bootc install to-disk` produces today** (x86_64, 12 GB disk, measured with `os/tools/inspect-disk` in [run 48728705494](https://github.com/rougeos/rouge/actions/runs/48728705494)):

| Partition | Size | Filesystem | Contents |
| --- | --- | --- | --- |
| 1 | 1 MB | none | BIOS boot partition (x86_64 only; aarch64 disks have no such partition) |
| 2 | 2 GB | FAT32, `EFI-SYSTEM` | systemd-boot (`EFI/systemd/systemd-bootx64.efi`, also copied to `EFI/BOOT/BOOTX64.EFI`), one boot entry in `loader/entries/`, and the kernel and initramfs under `EFI/Linux/bootc_composefs-<digest>/`. 242 MB used |
| 3 | rest (10 GB) | btrfs (ext4 with `--filesystem ext4`) | The OS: top-level directories `composefs` (bootc's content-addressed store), `state` (each deployment's `/etc` and `/var`), `boot`, `ostree` |

There is no separate `/boot` partition and no XBOOTLDR partition: kernels live on the EFI system partition. The kernel and initramfs are separate files (a "Type 1" boot entry), not a unified kernel image (UKI).

**The D101 layout: an EFI system partition plus one btrfs partition with subvolumes.** bootc 1.17.6 supports it with `bootc install to-filesystem`, without changes. `os/tools/make-disk-subvol` builds it. It partitions a 1 GB EFI system partition and one btrfs partition, creates subvolumes `@os` and `@home`, and writes a marker file into `@home`. It mounts `@os` alone and runs `bootc install to-filesystem` onto it.

bootc finds the EFI system partition on the same disk by itself. It reads the `subvol=` mount option and adds `root=UUID=… rootflags=subvol=/@os` to the kernel command line. On x86_64 it boots to a login prompt in 24 s, with the composefs root on the `@os` subvolume. After install, the top level of the btrfs partition held exactly `@home` and `@os`, and the marker in `@home` was unchanged.

Not verified:

- **That updates leave sibling subvolumes alone.** `bootc upgrade` runs inside the booted system, and we cannot log in yet. From bootc's code, an update writes only into its own root (`composefs/`, `state/`) and the EFI system partition, never into other subvolumes. The check is: log in, upgrade, compare `@home`.
- **Mounting `@home`.** Nothing mounts `@home` yet. The image maps `/home` to `/var/home` inside the deployment state, so mounting a sibling subvolume at `/var/home` (or `/home`) needs a mount unit or fstab entry of ours.
- **Reinstalling over an existing root.** `bootc install to-existing-root` and `to-filesystem --replace=alongside` were not tried.

**Size of the EFI system partition.** Our kernel (x86_64, fdsdk's 7.3.7) is 21.4 MB and its initramfs 231.6 MB, so one boot entry is 253 MB, and two at once (the running one and the update) about 506 MB, plus 0.3 MB for systemd-boot. A 1 GB partition holds two entries with room to spare; the 2 GB that `to-disk` creates holds about seven. The initramfs is this large because dracut runs with `hostonly=no` and takes in every kernel module and firmware file it might need. Trimming it to what boot needs (storage, btrfs, virtio, the TPM, the display for a password prompt) should bring it under 100 MB, and a UKI would then be about 120 MB. 1 GB stays a comfortable choice; 512 MB would be tight with today's initramfs.

### 6.4 Boot integrity: where this image stands

These are facts about the image as built and booted this week, for [21-boot-integrity.md](21-boot-integrity.md).

1. **Kernel and initramfs are separate, unsigned files.** The boot entry is systemd-boot "Type 1": `vmlinuz` and `initrd` files on the EFI system partition, plus a text entry holding the kernel command line. No UKI, so the initramfs and the command line (which carries the composefs digest) are covered by no signature. fdsdk has what a UKI needs (`components/systemd-ukify.bst`, systemd's EFI stub; `vm/minimal-secure/signed-boot.bst` builds one). bootc's composefs backend installs UKIs when the image ships one. This is week-two work.
2. **`/etc` and `/var` persist on disk.** Our `setup-root-conf.toml` sets nothing, so bootc's defaults apply: in the initramfs, `/etc` and `/var` are bind-mounted from the deployment's directory under `state/` on the root filesystem, and survive reboots. bootc 1.17.6 can make either transient (`[etc] transient = true`, `[var] transient = true`, or `mount = "transient"`, an overlay in memory over the image's copy), but that is untested and not set.
3. **Nothing is signed and Secure Boot is off.** systemd-boot, the kernel and the initramfs are unsigned. Our modules are not signed (section 7). `to-disk` creates a 1 MB BIOS boot partition on x86_64, which D101 drops. `make-disk-subvol` does not create one, and the disk still boots, since boot is UEFI only.
4. **The bootc version is 1.17.6**, pinned by tag and commit `b3bf6d2` in `os/elements/rouge/bootc.bst`, with all crates pinned by hash.
5. **fs-verity is enforced, not just available.** The installer logged `allow_missing_fsverity=false`. The kernel command line carries `composefs.digest=v1-sha512-12:<digest>` without the `?` prefix that bootc writes when fs-verity may be missing. bootc's initramfs then requires fs-verity on the composefs image and on every file object it serves, and refuses to boot otherwise. The boots above passed under that policy on btrfs and on ext4. What enforcing means here: the root image and every file in it is checked against its digest when read. What it does not mean yet: nothing anchors the digest itself, because it sits in an unsigned command line (item 1).

## 7. Our kernel and its module-signing certificate

With `--option kernel rouge`, the junction replaces one fdsdk element, `components/linux-module-cert.bst`, with ours, `kernel/module-cert.bst`. Our element generates a throwaway RSA-4096 certificate inside the build sandbox (subject "Rouge throwaway module signing test key", valid ten years), keeps only the public certificate at `/keys/linux-module-cert.crt`, and deletes the private key in the same step. fdsdk's kernel configuration script sees that file and turns on module signature checking with it as a trusted key. Nothing else in the kernel element changes, but its cache key does, so the kernel is compiled by us.

Verified in the built kernel's configuration on both architectures: `CONFIG_MODULE_SIG=y`, `CONFIG_MODULE_SIG_SHA512=y`, `CONFIG_MODULE_SIG_KEY=""` (modules are not signed during the kernel build), `CONFIG_SYSTEM_TRUSTED_KEYS="/keys/linux-module-cert.crt"`, and the certificate in the artifact is ours.

Two things are not done:

- **Signing the modules.** Our private key is deleted, so no module is signed with it. Signing needs the key in the same build step as the signing, and a real key must never sit in a public cache. The design is open (section 11).
- **Putting this kernel in the image.** The image still uses fdsdk's kernel even with `kernel=rouge`. The override changes only the kernel element; `rouge/initramfs.bst` and the image pick it up automatically, but that build was not run.

**Time and disk on hosted runners** (4 vCPUs, 16 GB, public repository):

| Run | Architecture | Kernel element | Whole job | Peak disk used beyond the start | BuildStream cache at the end |
| --- | --- | --- | --- | --- | --- |
| [first](https://github.com/rougeos/rouge/actions/runs/48698708319) | x86_64 | 52 min (3,148 s) | 61 min | 40.1 GB | 13.3 GB |
| first | aarch64 | 67 min (4,029 s) | 76 min | 47.2 GB | 15.5 GB |
| [second](https://github.com/rougeos/rouge/actions/runs/48715867229) | x86_64 | 52 min (3,115 s) | 58 min | 40.8 GB | 13.3 GB |
| second | aarch64 | 44 min (2,669 s) | 51 min | 46.9 GB | 20.4 GB |

**Hosted runners cope.** The kernel build takes 44 to 67 minutes, well inside the six-hour job limit, and peaks under 50 GB, against about 124 GB free. Two runs of the same build differed by a third in time on aarch64, so expect noise. A full image with our kernel would add the image steps (about 20 to 30 minutes) to that, so about 1.5 hours per architecture, run in parallel.

## 8. CI runs and runner disk

| Workflow | Runs on | What it records |
| --- | --- | --- |
| `base.yml` | `ubuntu-24.04`, `ubuntu-24.04-arm` | Coverage, build time, job time, peak disk, cache size, lint result, image size and layers, compressed size, a per-directory size listing, BuildStream logs. Then `boot.yml`. |
| `boot.yml` | Same | Install time, the root filesystem of the disk (`blkid`), time to a login prompt, the serial log. Uploads the aarch64 disk as a compressed qcow2 (about 2.8 GB) for the Mac. |
| `kernel.yml` | Same | Time to pull dependencies and to build the kernel, job time, peak disk, cache size, the kernel's signing configuration. |

Image builds, from the run linked in section 5:

| | aarch64 | x86_64 |
| --- | --- | --- |
| Build (`bst build oci/image.bst`) | 21 min (1,255 s) | 29 min (1,725 s) |
| Whole job | 24 min | 36 min |
| Peak disk used beyond the start | 46.9 GB | 43.4 GB |
| BuildStream cache at the end | 23.7 GB | 20.8 GB |

**Runner disk.** Measured in December 2026, both runner types have one 145 GB root filesystem. At job start, about 88 GB is free on x86_64 and 106 GB on aarch64. After `os/tools/ci-prepare` removes preinstalled toolchains (Android SDK, .NET, Haskell, the tool cache, Swift, Julia, JVMs, browsers, LLVM), 124 GB is free on both. Our peak is under 50 GB, so disk is not the limit today; the cleanup is headroom. `ci-prepare` now fails at the start if less than 60 GB is free, so a smaller disk would fail loudly instead of mid-build.

What was checked before choosing this, on 2026-12-10:

- GitHub's [hosted runner reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) still promises only 14 GB of SSD for the public-repository runners. GitHub staff wrote in [actions/runner-images#14492](https://github.com/actions/runner-images/issues/14492) (closed 2026-08-05) that public repositories get a 150 GB disk with about 90 GB free, with no plans to shrink it but no guarantee.
- The separate `/mnt` disk that older tricks relied on is gone by design: one disk per runner ([actions/runner-images#13587](https://github.com/actions/runner-images/issues/13587), 2026-01-26). So the trick of joining the root disk and `/mnt` into one LVM or btrfs volume no longer gains anything, and neither does a loop file on the same disk.
- Larger runners are paid (Team and Enterprise plans). The only reduced image, `ubuntu-slim`, is a one-CPU container with a 15-minute limit, so it is no use for builds. No official way to add disk exists.
- Universal Blue's workflows (ublue-os on GitHub, read at their December 2026 heads) mostly delete preinstalled software in parallel ([remove-unwanted-software](https://github.com/ublue-os/remove-unwanted-software) v10). Some skip cleanup when 80 GB is already free (aurora). Their btrfs-on-`/mnt` container-storage action now falls back to deleting, because `/mnt` is gone. We borrowed the idea of parallel deletion and their directory list; no code was copied, since that repository has no license.
- The DaVinci Resolve Flatpak repository in the `flatsoftware` organization could not be read: the organization shows no public repositories.

The simplest option that gives enough space is to delete the big preinstalled directories and guard the free space. That is what we do.

## 9. Choices made on the owner's behalf

1. **bootc's composefs backend, not ostree.** The ostree backend needs bootupd and GRUB, which fdsdk does not ship; composefs works with fdsdk's systemd-boot. This is also where bootc is heading. It ties us to bootc's newer code path.
2. **systemd-boot** as the bootloader. It is the only one fdsdk has.
3. **The system is fdsdk's `vm/desktop/deps.bst` list minus Weston.** It keeps things a desktop-less base may not need (Mesa, PipeWire, flatpak, podman, all of linux-firmware). This was the brief's starting point; trimming it is week two.
4. **bootc's element is Dakota's, adapted** (MIT; credit in the file). Dakota and gnome-build-meta are both MIT.
5. **A rewrite of the layer after `build-oci`** instead of writing our own OCI builder or patching fdsdk (section 6.1).
6. **No root password and no user.** The prompt appears, but nobody can log in. A first-boot user flow or a test-only autologin is a product decision.
7. **`os-release` is a placeholder**: `NAME="Rouge"`, `ID=rouge`, `VERSION_ID=0.1`, `VARIANT_ID=base`.
8. **Images move as workflow artifacts kept for five days**, not through a registry, as the brief asked.
9. **The local toolchain is fdsdk's pinned `bst2` container image**, run with podman. BuildStream is not installed anywhere else.

## 10. What week two needs

- **Our own artifact cache.** Each run rebuilds bootc (18 minutes) and our other elements. A BuildStream cache server we control (or GitHub's cache action over the local cache) would cut an image run to a few minutes. Which one is a decision.
- **Report the `build-oci` bug upstream** and drop `normalize-layers.py` once fdsdk has the fix.
- **Size.** Trim locales (the 1 GB compiled locale archive), firmware, translations, and anything a base without a desktop does not need. Then rechunk into layers so updates download less.
- **Our kernel in the image**, and a module-signing design that keeps the key out of caches and logs (section 7).
- **A way to log in for tests**: a test-only image variant with autologin, or credentials injected at install time, so CI can run commands in the booted system (`bootc status`, `getcap`, `systemctl --failed`).
- **An aarch64 boot in CI.** Hosted arm runners have no KVM, and the TCG boot did not finish in 35 minutes. Either accept the Mac as the aarch64 boot test, or find a runner with nested virtualization.
- **Reproducibility.** Build twice and compare digests. `--reproducible` is already on for dracut, and `SOURCE_DATE_EPOCH` is set by fdsdk; none of this has been measured yet.
- **Secure Boot**: signing the systemd-boot binary and the kernel image. Not started.
- **Boot integrity (section 6.4)**: build a UKI as our own element so the initramfs and command line are signed with the kernel; set `/etc` and `/var` transient in `setup-root-conf.toml` and test it; trim the initramfs (231 MB today).
- **The D101 layout as the install path**: make `make-disk-subvol`'s layout what the installer produces (no BIOS boot partition), mount `@home`, and test that an update leaves it alone once we can log in.
- **The `/etc/issue` banner and `regulatory.db`**: small fixes.

## 11. Open questions for the owner

1. Should we report the `build-oci` end-of-archive bug to freedesktop-sdk (and propose the fix), or would you rather do it? It is a public issue on their tracker and names nothing of ours.
2. What should hold our build cache: a self-hosted BuildStream cache server, GitHub's cache, or GHCR?
3. Module signing: where may the real key live, and should signing happen in CI at all, or only on a separate signing machine? This is also where Secure Boot keys will live.
4. Is the Mac the aarch64 boot test from now on, or should we look for a paid arm runner with KVM?
5. Login in test images: autologin on the serial console in a test variant, or credentials injected at install time?
6. Does the image keep all of linux-firmware, Mesa and PipeWire in the base, or do those move to the desktop layer?
7. The EFI system partition size for D101: 1 GB holds two of today's boot entries (253 MB each) with room to spare. Is 1 GB the size, or should it be larger to allow more kept versions or a bigger initramfs?

## 12. Verified, inferred, not done

**Verified by running it:**

- Cache coverage on both architectures, in CI and locally.
- Image builds and `bootc container lint` on both hosted runners.
- Install with `bootc install to-disk`, composefs backend, systemd-boot, on both architectures.
- x86_64 boots to a login prompt under KVM with ext4 and btrfs roots, and in the D101 layout (ESP plus one btrfs partition, OS in `@os`, a sibling `@home` untouched by install).
- The whole pipeline in one CI run: build, layer rewrite, lint, install with the default btrfs root, boot.
- The disk layout, partition sizes and ESP contents (section 6.3); the boot policy on fs-verity, from the install log and the kernel command line (section 6.4).
- aarch64 boots to a login prompt under HVF on the Mac, with ext4 and btrfs roots, and with a software TPM.
- Our kernel builds with our certificate on both hosted runners, and its configuration trusts that certificate.
- The root cause of the install failure, read in the layer bytes and in fdsdk's code; and that the rewrite fixes it.
- Free disk on both runner types, before and after cleanup.

**Inferred, not run:**

- That an image built with `kernel=rouge` boots: the override only swaps the certificate, and the initramfs is generated from whatever kernel is in the system.
- That updates leave sibling subvolumes alone (section 6.3).
- That the rewritten layer keeps file capabilities intact (for example on `newuidmap`). The script copies extended attributes, but nobody could log in to check.

**Not done:**

- Logging in to the booted system.
- Signed modules and Secure Boot.
- A reproducibility comparison.
