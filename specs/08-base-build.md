# 08 — The base build

**Status: Implemented in part, 2026-12-11 (weeks one and two).** The image builds from source on both architectures, in a product variant without any login and a test variant with automatic login on the serial console. On x86_64, in CI, with our own kernel (every module signed, lockdown on), it is sealed after the build: one unified kernel image (UKI) holding the kernel, the initramfs and the kernel options with the composefs digest, signed with a throwaway test key. It is installed into the two-partition layout of D101 and booted under Secure Boot by firmware enrolled with that key. Tamper tests check spec 21's guarantee from outside and inside the booted system, and all pass (section 9). Two cold builds of our elements on separate runners produce bit-for-bit identical images. aarch64 is built but not boot-tested this week (decision D104: x86_64 first; aarch64 boots by hand on the owner's Mac). This is the plan in [07-from-source-base.md](07-from-source-base.md) section 8 (decisions D18, D19, D20), written by a delegated agent on the `base/week1` and `base/week2` branches. Nothing here changes a decision; choices made on the owner's behalf are in section 14, and questions for the owner in section 16.

## 1. Terms

- **BuildStream** (`bst`): the build tool. Every component is an *element*, a YAML file with pinned sources. It builds each element in a sandbox without network and stores the result as an *artifact* under a *cache key*, a hash of the element, its sources and its dependencies' keys.
- **Junction**: an element that imports another BuildStream project. Ours imports freedesktop-sdk.
- **freedesktop-sdk** (fdsdk): the upstream BuildStream project that builds the whole userland, the kernel and example bootable images.
- **Public cache**: fdsdk's artifact server, `cache.freedesktop-sdk.io:11001`, readable by anyone. An element whose cache key matches an artifact there is downloaded, not built.
- **Cache coverage**: the share of the image's dependency graph that is already in a cache.
- **bootc**: the tool that installs, updates and rolls back an OS shipped as an OCI (container) image.
- **composefs backend**: one of bootc's two ways of storing the OS on disk (the other is ostree). Files live in a content-addressed store; the root is a read-only composefs image (an EROFS metadata image plus the store), checked with fs-verity. It works with systemd-boot, which fdsdk ships.
- **composefs digest**: the fs-verity digest of the root's EROFS image. Since the EROFS image names every file by its own fs-verity digest, this one value pins every byte of the OS.
- **UKI** (unified kernel image): one EFI executable holding systemd's EFI stub, the kernel, the initramfs and the kernel command line, so that one signature covers all of them.
- **Sealing**: our step after the build that computes the composefs digest, builds the UKI with it, signs the UKI and systemd-boot, and puts them in the image (section 7.1).
- **Hosted runner**: a GitHub Actions machine that GitHub provides. For a public repository, `ubuntu-24.04` (x86_64) and `ubuntu-24.04-arm` (aarch64) have 4 vCPUs and 16 GB of memory.

## 2. What exists

All paths are relative to the repository root, on the `base/week2` branch.

| Path | What it is |
| --- | --- |
| `os/project.conf` | The BuildStream project `rouge`. Options: `arch` (`x86_64` or `aarch64`) and `kernel` (`fdsdk`, the default, or `rouge`, our kernel). Declares fdsdk's public cache, and the serial console per architecture. |
| `os/elements/freedesktop-sdk.bst` | The junction: fdsdk tag `freedesktop-sdk-26.08.6`, commit `c5c56baf`, no patches, no overrides. |
| `os/elements/plugins/` | Junctions for the BuildStream plugin packages, at the same pins as fdsdk 26.08.6. |
| `os/elements/rouge/system.bst` | The system: fdsdk's `vm/desktop/deps.bst` list minus Weston, plus `dosfstools`, bootc, our bootc configuration and one kernel: fdsdk's `components/linux.bst`, or ours with `kernel=rouge`. |
| `os/elements/rouge/bootc.bst` | bootc 1.17.6 built from source, every crate pinned by hash. Derived from Dakota's element (MIT); credit in the file. |
| `os/elements/rouge/bootc-config.bst`, `os/files/bootc/` | Makes the image composefs-native; `/etc` transient (`setup-root-conf.toml`); kernel arguments in `kargs.d`: where the root is (`20-rouge-root.toml`), `/var` in memory (`50-rouge-volatile.toml`), and with our kernel, lockdown and module enforcement (`60-rouge-lockdown.toml`); install defaults; dracut configuration. |
| `os/elements/rouge/initramfs.bst` | Generates the initramfs with dracut from the system itself, with bootc's root-setup module. |
| `os/include/oci-image.yml` | The shared body of both image elements: `os-release` with the variant, the console arguments, the `/etc` check, `build-oci`, the layer rewrite (section 6.1). |
| `os/elements/oci/` | The **product image**, `oci/image.bst`: no account has a password and nothing logs in. `VARIANT_ID=base`. |
| `os/elements/oci/test/`, `os/elements/test/autologin.bst` | The **test image**, `oci/test/image.bst`: the same system plus one drop-in that logs root in automatically on the serial console. `VARIANT_ID=test`, `VARIANT="TEST, autologin on the serial console"`, so it cannot be mistaken for the product. Its only other difference is the order of the two `console=` arguments, so that the serial console is the main one. |
| `os/elements/kernel/linux.bst`, `kernel/cert-link.bst` | Our kernel (section 8). |
| `os/elements/rouge/seal-tools.bst` | The tools the sealing step runs (bootc, ukify, systemd-sbsign, openssl, composefs, sign-file), from fdsdk and our bootc, checked out as a root filesystem and used with podman. |
| `os/tools/seal-image` | The sealing step (section 7.1). |
| `os/tools/test-keys` | Generates throwaway Secure Boot keys (PK, KEK, db) for one CI job. |
| `os/tools/own-cache`, `own-cache.py` | Exports and imports the artifacts of our own elements for GitHub's cache (section 4.2). |
| `os/tools/make-disk-subvol` | The D101 install: an EFI system partition plus one btrfs partition with `@os` and `@home` subvolumes, installed with `bootc install to-filesystem` (section 6.3). |
| `os/tools/vmtest.py`, `os/tests/integrity.py` | The test harness: QEMU with KVM, OVMF with Secure Boot, swtpm, and a serial console the harness logs in on and runs commands through. `integrity.py` holds the tamper and update tests (section 9). |
| `os/tools/repro-manifest.py`, `repro-compare` | The bit-for-bit comparison (section 11). |
| `os/tools/` (others) | `bst`, `coverage`, `export-image`, `make-disk`, `inspect-disk`, `boot-qemu` (used on the Mac), `repack-image`, `ci-prepare`, `disk-sampler`. |
| `.github/workflows/base.yml` | On pushes to `base/week2` that change a build input, or by hand with a choice of kernel: coverage, build both variants and the seal tools on both architectures, cache our elements, lint and measure, then `integrity.yml` on x86_64. |
| `.github/workflows/integrity.yml` | Generates test keys, seals the images, installs them, runs the tests, deletes the keys. Can rerun against an earlier base run's images. |
| `.github/workflows/kernel.yml` | Builds our kernel alone on both architectures, checks its configuration and module signatures, records time and disk. |
| `.github/workflows/repro.yml` | Builds our elements twice from scratch on two runners and compares them. |

Nothing is published to a registry. Images move between jobs as workflow artifacts kept for five days. The aarch64 images are uploaded too, for boot tests on the Mac.

### 2.1 How the image is put together

1. `rouge/system.bst` stacks the system. Its 750-odd dependencies are fdsdk elements, all served from fdsdk's cache.
2. `rouge/initramfs.bst` stages the whole system, runs fdsdk's `prepare-image.sh`, and runs dracut with bootc's module.
3. `oci/filesystem.bst` (or `oci/test/filesystem.bst`) composes system plus initramfs, drops debug, devel, doc and static files, and runs the integration commands.
4. `oci/image.bst` (or `oci/test/image.bst`) writes `os-release`, builds a one-layer OCI layout with `build-oci`, and rewrites the layer.
5. **Outside BuildStream**, in the CI job that tests: `seal-image` turns the unsigned image into a sealed one (section 7.1).

Sealing runs outside BuildStream for two reasons. The digest must be computed over the image exactly as bootc will import it, with real ownership and file capabilities, which the BuildStream sandbox only fakes. And signing is a separate step from building in spec 21's design, so the unsigned artifacts can be compared bit for bit and the signing key never enters a build.

## 3. How to build, seal and test

**In CI.** Push to `base/week2`, or run `base.yml` by hand with `kernel` set to `fdsdk` or `rouge`. Integrity tests follow on x86_64. To rerun only the tests against an existing base run's images, set `PUSH_IMAGE_RUN` in `integrity.yml` and push a change to the tests, or run `integrity.yml` by hand with `run-id`.

**Locally, on a Linux machine with podman** (an OrbStack machine works for building and sealing):

```sh
os/tools/bst --option arch aarch64 build oci/test/image.bst rouge/seal-tools.bst
TARGET=oci/test/image.bst os/tools/export-image aarch64 build/out/rouge-test.oci.tar
os/tools/bst --option arch aarch64 artifact checkout --deps run --directory /src/.seal-tools rouge/seal-tools.bst
sudo podman load -i build/out/rouge-test.oci.tar          # then tag it localhost/rouge-test:unsigned
os/tools/test-keys build/out/keys                         # throwaway keys; delete them afterwards
sudo SEAL_OUT=build/out/seal os/tools/seal-image os/.seal-tools localhost/rouge-test:unsigned localhost/rouge-test:sealed build/out/keys
sudo os/tools/make-disk-subvol localhost/rouge-test:sealed build/out/disk.raw 12G 1G
```

Booting with Secure Boot needs firmware variables with the test keys enrolled (`virt-fw-vars`, from the `virt-firmware` Python package); `os/tools/vmtest.py` does this. Week one's `boot-qemu` still boots an unsealed aarch64 disk on the Mac.

## 4. Cache coverage and our own cache

### 4.1 Coverage

Coverage is measured with `bst artifact show --deps all` on an empty local cache, on both runners, in every CI run.

| Target | Architecture | Elements | From the public cache | Built by us | Coverage |
| --- | --- | --- | --- | --- | --- |
| `oci/test/image.bst` | x86_64 | 768 | 753 | 15 | 98.0% |
| `oci/test/image.bst` | aarch64 | 766 | 754 | 12 | 98.4% |
| `kernel/linux.bst` (`kernel=rouge`) | both | 190 | 188 | 2 | 98.9% |

What we build: bootc, bootc-config, system, initial-scripts, initramfs, oci-tools, autologin, and the `oci/` and `oci/test/` elements. x86_64 also builds three small fdsdk configuration elements the public cache lacks for that architecture (`vm/config/pipewire.bst`, `vm/config/seatd.bst`, `vm/mesa-default.bst`).

### 4.2 Our own cache, in GitHub's cache

`os/tools/own-cache` copies the artifacts of our own elements out of BuildStream's local cache into a small directory, which `actions/cache` saves; the next run restores it and imports it before building. Only our elements are kept: rouge/bootc, bootc-config, system, initial-scripts, initramfs, oci-tools, seal-tools, test/autologin, and our kernel. fdsdk's elements are not cached, since the public cache serves them, and neither are the `oci/` elements: they are 5 GB each and take minutes to rebuild.

- **Keys.** The cache key is the architecture, the kernel choice, and a hash of every tracked file under `os/` (`git ls-files -s os`). Any change starts a new entry; `restore-keys` falls back to the newest entry for the same architecture and kernel, and BuildStream's own cache keys decide what is still valid in it. The kernel has its own entry, keyed on the files that can change it, and shared by `kernel.yml` and `base.yml`.
- **Sizes.** One entry is 330 to 390 MB compressed (414 MB on x86_64 and 487 MB on aarch64 before compression); the kernel's is 82 MB (x86_64) and 106 MB (aarch64).
- **Limits.** GitHub gives a repository 10 GB of cache by default; more can be bought. Entries unused for seven days are deleted, and beyond the limit the least recently used go first. No per-entry limit is documented. A branch can restore entries from its own runs and from the default branch, so `main` will need its own runs to fill its cache. At about 0.4 GB per architecture per change, the 10 GB holds the last dozen or so changes.

**Effect** (`base.yml`, kernel from fdsdk):

| | Cold, run [48737256430](https://github.com/rougeos/rouge/actions/runs/48737256430) | Warm, run [48747825867](https://github.com/rougeos/rouge/actions/runs/48747825867) |
| --- | --- | --- |
| x86_64, `bst build` | 34 min (2,048 s) | 9 min (557 s) |
| x86_64, whole job | 46 min | 18 min |
| aarch64, `bst build` | 29 min (1,742 s) | 10 min (616 s) |
| aarch64, whole job | 37 min | 18 min |

With our kernel (`kernel=rouge`, the default since the last change), a warm run ([48796975030](https://github.com/rougeos/rouge/actions/runs/48796975030)) takes 9 min to build and 18 min in all on x86_64, and 13 and 23 min on aarch64. The kernel comes from the cache, so a change that does not touch it never rebuilds it (51 min on x86_64).

What remains in a warm run is pulling fdsdk's artifacts (most of it), rebuilding the `oci/` elements, and exporting. The cold numbers are higher than week one's (29 and 21 minutes) because a run now builds two image variants and the seal tools. The bit-for-bit comparison (section 11) never uses this cache.

## 5. The image

Measured in run [48737256430](https://github.com/rougeos/rouge/actions/runs/48737256430), x86_64, kernel from fdsdk:

| | Product | Test |
| --- | --- | --- |
| `bootc container lint` | 17 passed, 1 skipped | 17 passed, 1 skipped |
| Layers | 1 | 1 |
| Size, uncompressed | 5,045,167,222 B | 5,045,167,248 B |

The sealed image adds the UKI (253 MB on x86_64) under `/boot` and the signed systemd-boot, and removes the separate kernel and initramfs files. Week one's size breakdown still holds: linux-firmware 1.0 GB, the compiled locale archive 1.0 GB, translations 0.6 GB, modules 0.66 GB, Mesa 0.44 GB. Size work was not reached this week.

## 6. Installing and booting

### 6.1 The `build-oci` end-of-archive bug and its workaround

`bootc install` first failed with `Unexpected EOF in splitstream`. fdsdk's `build-oci` (`files/oci/oci_builder/image_builder.py`, `build_layer`, at 26.08.6) hashes and copies the layer's tar file before the Python `tarfile` object is closed, so the layer lacks tar's end-of-archive marker. podman accepts that; composefs-rs, which bootc uses, does not. `os/files/oci/normalize-layers.py`, run at the end of each image element, rewrites the layer with the archive properly closed and updates the manifest, config and index. Per decision D105 this stays a workaround; no upstream report is filed.

### 6.2 Week one boot results

Week one booted the unsealed image to a login prompt: x86_64 under KVM in CI with ext4 and btrfs roots, in 18 to 24 s, and aarch64 under HVF on the owner's Mac, with ext4 and btrfs, with and without a software TPM (QEMU 11.1.4 needs `ppi=off` on the aarch64 TPM device). The runs are linked in the `base/week1` version of this spec.

### 6.3 Disk layout: the D101 install path

`os/tools/make-disk-subvol` is the install path. It creates:

| Partition | Size | Type | Contents |
| --- | --- | --- | --- |
| 1 | 1 GB | EFI system partition, FAT32 | systemd-boot, signed (`EFI/systemd/systemd-bootx64.efi` and the fallback `EFI/BOOT/BOOTX64.EFI`); the UKI under `EFI/Linux/bootc/`; one boot entry |
| 2 | rest | Discoverable Partitions root type for the architecture, btrfs | subvolume `@os` (bootc's `composefs/` store and `state/`), subvolume `@home` |

There is no BIOS-boot partition. Boot is UEFI only. Measured after install (x86_64, 12 GB disk): the ESP holds 242 MB, the btrfs top level holds exactly `@home` and `@os`, and the marker file written into `@home` before install is unchanged.

**How the root is found.** The kernel command line is inside the signed UKI, fixed when the image is sealed, so it cannot name a disk. The root partition therefore carries its Discoverable Partitions type GUID (`4F68BCE3-…` on x86_64, `B921B045-…` on aarch64), systemd-boot tells the initramfs which disk it booted from, and `systemd-gpt-auto-generator` finds the root there. The signed command line adds `rw rootflags=subvol=@os` (`20-rouge-root.toml`). This ties the image to the D101 layout: it boots only from an `@os` subvolume. Week one's `bootc install to-disk` layout (no subvolume) no longer boots once the image is sealed.

**Size of the EFI system partition.** One UKI is 253 MB on x86_64 with today's initramfs. 1 GB holds three, so an update can be written while the running version and its fallback are kept. A smaller initramfs (section 8.3) would leave more room.

## 7. Boot integrity

### 7.1 Sealing

`os/tools/seal-image TOOLS SOURCE TARGET KEYS [STAMP]` runs in the CI job that holds the keys:

1. Signs systemd-boot with the db key (`systemd-sbsign`) and installs it as `systemd-boot<arch>.efi.signed`, which `bootctl install` prefers.
2. Moves the kernel and initramfs out of `/usr/lib/modules/<version>/`, keeping directory times, so that the digest covers the root the system will actually run.
3. Runs `bootc container ukify --rootfs … --kernel-dir …`. bootc computes the composefs digest of the root, reads `/usr/lib/bootc/kargs.d`, and calls systemd's `ukify` to build the UKI with those arguments plus the digest, signed with the db key. `/boot` is left out of the digest by bootc's own rule.
4. Reads the command line back out of the UKI and refuses it unless it carries `composefs.digest=v1-sha512-12:<digest>` without the `?` that would allow missing fs-verity.
5. Puts the UKI in `/boot/EFI/Linux/`, where `bootc install` picks it up, and commits the result as a new image.
6. Checks that the digest bootc computes from the new image as stored (`bootc container compute-composefs-digest-from-storage`, the path `bootc install` and `bootc switch` take) equals the one signed into the UKI. Seal fails otherwise.

Sealing takes about one minute per image on a hosted runner. bootc 1.17.6's `ukify` path needed `--no-sign-kernel`, because ukify cannot check with `systemd-sbsign` whether the inner kernel is already signed; the UKI as a whole is signed.

**The digest option.** The signed command line carries two forms:

- `composefs.digest=v1-sha512-12:<hex>`: bootc 1.17's form, the digest of the EROFS image in format version 1.
- `composefs=<hex>`: the older form, the digest of the same tree in format version 2, kept by bootc as a fallback.

Spec 21 names `composefs=<digest>`; the form bootc writes and reads first is `composefs.digest=`. The kernel does not use either (it passes them to user space). What enforces them is bootc's root setup in the initramfs (`bootc-root-setup.service`, `/usr/lib/bootc/initramfs-setup`). It mounts the composefs image whose fs-verity digest is the one given, with fs-verity required on the image and on every file object, and refuses to mount the root otherwise. The digest itself is trusted because the command line is inside the signed UKI. Under Secure Boot, systemd's stub ignores any command line the boot loader passes when the UKI has its own.

### 7.2 `/etc` and `/var` in memory

- **`/etc`.** `setup-root-conf.toml` sets `[etc] mount = "transient"`. bootc's root setup mounts an overlay in memory over the image's own `/etc`, which is part of the verified root. Changes vanish at reboot.
- **`/var`.** The kernel argument `systemd.volatile=state` makes `/var` a fresh tmpfs at every boot. bootc's root setup sees the argument and does not bind-mount `/var` from disk. The image's `tmpfiles.d` entries recreate its directories at boot.

Test E1 writes as root into `/etc`, `/etc/systemd/system`, `/var`, `/var/lib`, `/var/log`, `/var/roothome` and `/var/home`, and into every other writable mount that is not a tmpfs. It checks that `/usr` cannot be written, reboots, and checks that every write is gone. It passes (section 9). The only writable disk mount left in the running system is the EFI system partition at `/boot`. Writes there survive by design: nothing on it runs unless the firmware or the stub verifies its signature.

What breaks, or must be seeded from the image (seen in E1 and B0):

- **`/etc/machine-id`** is regenerated at every boot: the machine ID differed between the two boots of E1. The journal, DHCP client identifiers and anything keyed on it change every boot.
- **`seatd.service` fails** at every boot. It was not investigated; the desktop will need it.
- **`systemd-tmpfiles` warns** that `/home`, `/srv` and `/root` "already exist and are not directories" (they are links into `/var` in the image), and that it cannot `fchmod` the read-only `/`. Harmless, but noisy.
- **Persistent logs.** `/var/log` is lost at reboot; the journal is volatile.
- **bootc's own state.** `bootc switch` and `rollback` keep their state on the root partition (`state/`, `composefs/`), not under `/var`, and the update test (section 10) shows they work.
- **Container storage.** podman's images under `/var/lib/containers` vanish at reboot. Apps and dev environments (specs 03 and 05) need their own place on disk, outside the guarantee by design.
- **`/home`** maps to `/var/home` in the image, so it is in memory too. D101's `@home` subvolume must be mounted at `/var/home`, or `/home` must stop being a link; neither is done yet.
- **Users and passwords.** `/etc/passwd`, `shadow` and `group` come from the image. A user created at runtime is gone at reboot. Spec 04's user model (systemd-homed or `/etc` in the shared config) must provide them.
- **Network and host settings** written to `/etc` at runtime (host name, Wi-Fi networks) do not persist.

Everything needed to boot is already in the image's `/etc` or regenerated by systemd. The list above is what the desktop, apps and the shared-config design must account for.

### 7.3 Secure Boot with test keys

`os/tools/test-keys` generates a self-signed PK, KEK and db certificate in the CI job's temporary directory ("Rouge THROWAWAY TEST … - DO NOT TRUST", RSA-2048, valid 30 days). `virt-fw-vars` enrolls them in a copy of OVMF's variable store with Secure Boot on. The workflow deletes the private keys at the end of the job, whatever the outcome. Only the certificates are uploaded, with their fingerprints, so a run's results can be matched to its keys. No key is reused between runs, and no key exists anywhere else.

### 7.4 Rollback protection

Out of scope this week. What the image would need: a version number in the UKI (`.osrel`, or a SBAT section) and a monotonic counter (TPM NV index, or firmware `dbx`-style revocation) checked before boot, so that a validly signed older image cannot be booted. Nothing is in place.

## 8. Our kernel

### 8.1 What it is

`kernel/linux.bst` is our copy of fdsdk's kernel element. It builds the same source as fdsdk's kernel: the stable tree at `v7.3.7`, by commit. It takes fdsdk's configuration scripts from fdsdk's own repository at the junction's commit, so fdsdk's elements stay unpatched. Its differences:

- **A throwaway signing key, generated and destroyed in one command.** The command makes an RSA-4096 key and certificate in `/tmp` inside the sandbox, builds the kernel trusting the certificate, signs every module with the key (`sign-file`, SHA-512), installs only the certificate, and deletes the key. fdsdk's configuration script trusts `/keys/linux-module-cert.crt`; `kernel/cert-link.bst` makes that path a link to the certificate in `/tmp`, because dependencies are read-only in the sandbox.
- **`CONFIG_MODULE_SIG_FORCE=y`**: the kernel refuses unsigned modules whatever the command line says. fdsdk leaves it off and relies on lockdown.
- **Lockdown**: `lockdown=integrity` and `module.sig_enforce=1` in the signed command line (`60-rouge-lockdown.toml`, added only with `kernel=rouge`).
- **Not stripped by BuildStream**: stripping would remove module signatures. Modules are stripped before signing.

Checked in [kernel run 48754894876](https://github.com/rougeos/rouge/actions/runs/48754894876), x86_64: `CONFIG_MODULE_SIG=y`, `MODULE_SIG_FORCE=y`, `MODULE_SIG_SHA512=y`, `SECURITY_LOCKDOWN_LSM=y`, `SECURITY_LOCKDOWN_LSM_EARLY=y`, `SYSTEM_TRUSTED_KEYS="/keys/linux-module-cert.crt"`. 2,175 modules; the first 200 checked all carry a signature. The certificate in the artifact is "Rouge throwaway module signing TEST key", generated in that build.

**Consequences.**

- The key exists only during one build step, so the artifact holds no secret and can sit in any cache.
- No module built later can be signed for this kernel, Nvidia's included. Spec 21 section 6 has the long-term design.
- Each build of the kernel generates a new key. The kernel is therefore **not reproducible by design**: the certificate and every module signature differ between builds. Spec 21's model, where signing is a separate step with a held key, would fix that.

### 8.2 Time and disk

| Run | Architecture | Kernel build | Whole job | Peak disk beyond the start |
| --- | --- | --- | --- | --- |
| [48754894876](https://github.com/rougeos/rouge/actions/runs/48754894876) | x86_64 | 51 min (3,076 s) | 60 min | 38.7 GB |
| same | aarch64 | 43 min (2,565 s) | 49 min | 44.8 GB |

Week one's runs took 44 to 67 minutes for the same build without signing. Signing 2,175 modules adds a few minutes. With the kernel in GitHub's cache, an image run with `kernel=rouge` does not rebuild it.

### 8.3 Finding: fdsdk's kernel under Secure Boot

fdsdk's kernel trusts fdsdk's public **test** module-signing certificate ("Freedesktop SDK linux-module-cert"), whose private key is in fdsdk's public repository. Its modules are not signed. Under Secure Boot the kernel enters lockdown and refuses every module (`Loading of unsigned module is rejected`). So fdsdk's kernel cannot load modules on a Secure Boot machine, and anyone could sign a module it would accept. This is why the guarantee needs our kernel.

## 9. Tamper tests

`os/tests/integrity.py` runs spec 21 section 9's tests on x86_64 in `integrity.yml`. The setup: the sealed test image with our kernel, installed in the D101 layout, booted by OVMF with Secure Boot on and only our throwaway keys enrolled, with a software TPM. Each test starts from a fresh copy-on-write overlay of the installed disk, changes it offline through `qemu-nbd`, boots it under KVM, and judges from the serial console and, where the system boots, from commands run as root inside it. To flip "one byte of an OS file", the harness finds the file's object in bootc's store through the dumpfile written at sealing.

A refusal proves nothing if the untouched disk does not boot either. The harness therefore marks every tamper pass "inconclusive" unless B0 passed in the same run.

**Results**: all pass in [run 48796887784](https://github.com/rougeos/rouge/actions/runs/48796887784) (images from base run [48764550824](https://github.com/rougeos/rouge/actions/runs/48764550824), our kernel). They pass again end to end, build included, in base run [48796975030](https://github.com/rougeos/rouge/actions/runs/48796975030), the branch's head with our kernel as the default. The tests take 33 to 36 minutes.

| Test | Change | Pass criterion | Result | What happened |
| --- | --- | --- | --- | --- |
| B0 | None | Logs in; Secure Boot on; `/proc/cmdline` is exactly the signed command line; root is composefs with `verity=require`; every object of the store reads back | **pass** | Login after 31 s. `bootctl`: Secure Boot enabled (user), measured UKI. Lockdown `[integrity]`, taint 0. Our module certificate and our db certificate in the kernel keyrings. 46,138 objects read back. |
| P0 | Product image, untouched | A login prompt, no automatic login | **pass** | Prompt `localhost login:`; nothing logs in. |
| E1 | Writes as root everywhere writable | Nothing written survives a reboot; `/usr` cannot be written | **pass** | Section 7.2. |
| T1a | One byte of `/usr/lib/systemd/systemd` (PID 1); fs-verity enabled again on the new content | No login; a verity error | **pass** | `overlayfs: … has the wrong fs-verity digest`, then `Failed to execute /sbin/init: Input/output error`. |
| T1b | Same byte; fs-verity removed from the object | No login; a verity error | **pass** | `… has no fs-verity digest`, same refusal. |
| T2a | One byte of `/usr/bin/dmidecode`, not read at boot; fs-verity enabled again | Boot completes; reading the file fails with EIO | **pass** | `cat: /usr/bin/dmidecode: Input/output error`, kernel: wrong fs-verity digest. |
| T2b | Same; fs-verity removed | Same | **pass** | Same, kernel: no fs-verity digest. |
| T3 | One byte of the composefs EROFS image (the OS's metadata) | Root not mounted; no login | **pass** | bootc's root setup fails at "Mounting composefs image"; emergency mode, which is locked. |
| T4a | One byte in the UKI's `.linux` section | Firmware refuses; no kernel | **pass** | systemd-boot: `Error loading EFI binary …: Access denied`. |
| T4b | One byte in `.cmdline` | Same | **pass** | Same. |
| T4c | One byte in `.initrd` | Same | **pass** | Same. |
| T5 | One byte in systemd-boot's `.text`, both copies on the ESP | Same | **pass** | Firmware: `failed to load Boot0001 … Access Denied`. |
| T6 | UKI re-signed with a key the firmware does not trust | Same | **pass** | `Access denied`. |
| T7a | A new default boot entry pointing at the genuine UKI with `init=/bin/sh systemd.debug_shell=1 rd.break` | Boots with exactly the signed command line; no debug shell | **pass** | `/proc/cmdline` is the signed one; `debug-shell.service` inactive. systemd's stub ignores the loader's options under Secure Boot. |
| T7b | Kernel and initramfs taken out of the UKI and booted as a separate entry with verity optional and `init=/bin/sh` | Firmware refuses the unsigned kernel | **pass** | `Error loading EFI binary \evil\vmlinuz: Access denied`. |
| T8 | A module (`dummy.ko`) with its signature stripped, and the same module signed with another key, loaded with `insmod` | Both refused; the genuine module loads; lockdown `[integrity]` | **pass** | `Key was rejected by service` for both; the genuine module loads; writing `/dev/mem` is refused by lockdown. |
| T10 | Secure Boot off (stock OVMF variables, no keys) | Recorded, not judged | **recorded** | The disk boots and runs normally. PCR 7 differs from the Secure Boot boot (`03F359…` against `B92309…`); PCR 11 (the UKI) is the same. With Secure Boot off, nothing stops a modified UKI or boot loader. Only a secret sealed to PCR 7 in the TPM would notice, and none exists yet. |
| U1, U2 | Update and factory reset | Section 10 | **pass** | Section 10. |

**History, for the record.** The suite took six runs to give this result. The failures were in the harness or in the image's boot path, not in the protections:

1. swtpm was blocked by Ubuntu's AppArmor profile.
2. fdsdk's kernel cannot boot under Secure Boot (section 8.3).
3. The sealed command line could not find the root (section 6.3).
4. dracut's iSCSI module stopped the boot.
5. The harness misread console output: multibyte characters, systemd's OSC 3008 terminal sequences, the prompt, kernel messages interleaved with command output.
6. The marker was compared by path instead of hash.

Every refusal shown above was already observed in the earlier runs, but those runs counted only once B0 passed.

### 9.1 Finding: transient fs-verity mismatches on correct data

The untouched disk reads back clean on the host after install: 46,138 objects, with warm caches and again after a cold remount. Inside the booted system every object also reads back, before and after dropping the page cache. Yet the guest kernel logs `fs-verity … FILE CORRUPTED!` for some blocks: 45 such messages in B0 of one run and 139 in the next, lower bounds because the kernel rate-limits them. Most of the rejected blocks read as all zeros.

So some reads, apparently readahead, return wrong data. fs-verity rejects them, and the read that follows returns the right data. No wrong byte reaches a program, which is the guarantee working, but something below fs-verity is misbehaving. It happens with QEMU bypassing the host page cache too (V1, `cache=none`: 18 messages), so it is not a host caching artifact. It also happened with fdsdk's kernel; both are 7.3.7. The cause is not known. Candidates: btrfs's read path with fs-verity in this kernel, or virtio-blk. Next checks: the same image on ext4, a different kernel version, real hardware. Until it is understood, a real failure would look the same in the logs, and the noise could hide one.

### 9.2 What the tests do not cover

- aarch64 (decision D104).
- A TPM-held secret, so T10's real criterion (spec 21) cannot be tested.
- Rollback to an older, validly signed image (section 7.4).
- Physical attacks and DMA.
- Tampering while the system runs (the disk changed under a mounted root).
- The product image is checked only to boot to a prompt; the tamper tests run on the test image, which differs by one drop-in file.

## 10. Update and factory reset

Run by `integrity.py` (U1, U2) on the sealed test image, x86_64, Secure Boot on, our kernel. Image B is the same image sealed again with a stamp file (`/usr/lib/rouge/stamp`, "image B"), so its composefs digest and UKI differ. It is served to the VM as an OCI layout on a second, read-only disk: a local transport, no registry.

**U1, update and fall back** (passed in [run 48780275298](https://github.com/rougeos/rouge/actions/runs/48780275298) and again in [run 48796887784](https://github.com/rougeos/rouge/actions/runs/48796887784)):

1. Boot A. `bootc status` shows A's digest; no stamp.
2. `bootc switch --transport oci /run/imgb/layout` imports B in 7 to 10 s and stages it. B's own signed UKI is written next to A's on the EFI system partition.
3. Reboot: the system runs B (the stamp reads "image B"; `/proc/cmdline` carries B's digest).
4. `bootc rollback`, reboot: the system runs A again.
5. Offline, the `@home` subvolume and its marker file are unchanged (same SHA-256). The btrfs top level still holds exactly `@home` and `@os`.

**U2, factory reset** (passed, same run): offline, delete `@home` and create it again empty, leaving `@os` untouched. The OS boots to a login and `systemctl is-system-running` reports `running`. On the D101 layout, a factory reset that recreates the data subvolumes does not touch the OS.

Not tested: `bootc upgrade` from a registry (no registry was used), and an update that changes the kernel. B carries the same kernel as A, but the UKI is per image anyway.

## 11. Bit for bit

`repro.yml` builds our elements and both images twice, on two fresh `ubuntu-24.04` runners, with fdsdk's elements from the public cache and none of ours cached. It checks first that the two builds computed the same cache keys. For every element it then compares a per-file listing (type, mode, size, SHA-256, and for image layers the times), and the OCI index, manifest, config and layer digests. diffoscope explains any differing file. Signatures are not part of these artifacts: sealing happens later with per-job keys (section 7.1), and is compared separately below.

**Result, kernel from fdsdk** ([run 48733198459](https://github.com/rougeos/rouge/actions/runs/48733198459), repeated in [run 48747825691](https://github.com/rougeos/rouge/actions/runs/48747825691)):

| Element | Files | Result |
| --- | --- | --- |
| `oci/image.bst` (product image) | 67,465 | identical, image digests included |
| `oci/test/image.bst` (test image) | 67,467 | identical, image digests included |
| `rouge/bootc.bst` | 2,505 | identical |
| `rouge/bootc-config.bst` | 14 | identical |
| `rouge/initramfs.bst` | 5 | identical |
| `rouge/oci-tools.bst` | 4 | identical |
| `test/autologin.bst` | 6 | identical |

The cache keys of all 771 elements matched. Both images, product and test, are bit-for-bit identical across two independent cold builds, down to the OCI manifest digest. The first run flagged every file of our element artifacts as different, but only in their times. BuildStream does not store file times in artifacts, so a checkout gets the time of the checkout. The comparison now ignores those times for element checkouts, and the second run is clean. Nothing needed fixing: fdsdk's `SOURCE_DATE_EPOCH`, dracut's `--reproducible`, our layer rewrite and Cargo's pinned crates already give identical output.

**What is not reproducible, by design:**

- **Our kernel**, because its module key is generated in the build (section 8.1). Its unsigned parts could be compared by stripping signatures, which was not done.
- **Sealed images.** Each CI job seals with its own key, and the signed systemd-boot binary sits inside `/usr` (`systemd-boot<arch>.efi.signed`, where `bootctl` looks for it). So the composefs digest of the sealed root, and with it the UKI's command line, changes with every sealing. Four sealings of the same unsigned image in four jobs gave four digests. Its time is fixed, so with one held key two sealings should give the same digest, but that was not tested. Spec 21's separate comparison of signatures needs either the signed boot loader outside the digest (on the ESP only) or one held key.

## 12. CI runs and runner disk

| Workflow | Runs on | What it records |
| --- | --- | --- |
| `base.yml` | `ubuntu-24.04`, `ubuntu-24.04-arm` | Coverage, cache hit, build time, job time, peak disk, cache size, lint, image size, a per-directory size listing, BuildStream logs. |
| `integrity.yml` | `ubuntu-24.04` | Seal, install and test times; key fingerprints; layout; per-test results and serial logs. |
| `kernel.yml` | both | Kernel build time, configuration, module signature count. |
| `repro.yml` | `ubuntu-24.04`, twice | Cache keys, per-file listings, the comparison report. |

**Runner disk.** Both runner types have one 145 GB root filesystem. `os/tools/ci-prepare` removes preinstalled toolchains and fails at the start if less than the job's minimum is free. An image job now peaks at 53 to 63 GB beyond its start (two variants and the seal tools), and the integrity job needs about 50 GB. Universal Blue's cleanup list inspired `ci-prepare`; no code was copied.

**Integrity job** ([run 48796887784](https://github.com/rougeos/rouge/actions/runs/48796887784)): sealing 67 s for the first image, install 204 s for two disks (including the read-back of every object), tests 36 min, whole job 53 min.

## 13. Remaining week-one items

- **`/etc/issue` banner and `regulatory.db`**: small fixes, not done.
- **Size**: not reached (section 5).
- **Rechunking** into layers: not done.

## 14. Choices made on the owner's behalf

1. **bootc's composefs backend, systemd-boot, and fdsdk's `vm/desktop/deps.bst` list minus Weston** (week one).
2. **The test variant logs root in automatically on the serial console**, and only there. It is a separate image (`oci/test/image.bst`, `VARIANT_ID=test`) with one extra element. The product image has no login.
3. **Sealing outside BuildStream**, in CI with podman, because the digest must be computed over the image as bootc imports it (section 2.1).
4. **The image boots only from an `@os` subvolume** on a partition with the Discoverable Partitions root type (section 6.3), because the signed command line cannot name a disk.
5. **`/var` in memory through `systemd.volatile=state`** rather than bootc's `[var]` setting, because bootc's root setup recognizes the argument and it is one line.
6. **The network-root dracut modules (iSCSI, NBD, NFS, FCoE) are left out of the initramfs**: with no `root=`, dracut's iSCSI module stopped the boot.
7. **Our kernel's module key is generated per build and destroyed**, so the kernel is not reproducible and no out-of-tree module can be signed (section 8.1). This is a test-key arrangement, not a proposal for the real key.
8. **`MODULE_SIG_FORCE` on**, in addition to lockdown.
9. **Our cache in GitHub's cache action**, keyed per architecture, kernel and a hash of `os/` (section 4.2).
10. **Test keys are RSA-2048** (what OVMF and every firmware accept), valid 30 days, generated per job.

## 15. What comes next

In priority order:

1. **The transient fs-verity mismatches** (section 9.1): reproduce on ext4 and on another kernel version, then report or fix. The guarantee holds, but the noise could hide a real failure.
2. **`@home` and machine identity** (section 7.2, questions 1 and 2): mount `@home`, decide on `machine-id`, then run E1 again with a real user.
3. **aarch64**: seal and boot by hand on the owner's Mac with Secure Boot keys enrolled in edk2's variables. Nothing aarch64-specific was attempted this week (D104).
4. **Initramfs size.** The UKI is 253 MB; a host-only list of modules would cut it to around 100 MB and leave room on the ESP. Not done.
5. **Size** (section 5): locales first.
6. **Rollback protection** (section 7.4) and a TPM-held secret, which would give T10 a real criterion.
7. **The kernel's reproducibility**, once signing moves out of the build (spec 21 section 6).
8. **Small fixes**: the "Freedesktop Platform 26.08" banner in `/etc/issue`, `regulatory.db`, `seatd`.
9. **A kernel version bump, timed**: not done this week.

## 16. Open questions for the owner

1. **Where `@home` is mounted.** The image maps `/home` to `/var/home`, which is now in memory. Mount `@home` at `/var/home`, or change the image's `/home`?
2. **Machine identity.** With `/etc` in memory, `machine-id` changes every boot. Should it be kept (on the root partition, or derived from the TPM), or is a new identity per boot acceptable?
3. **Persistent logs.** The journal is lost at every boot. Keep logs somewhere outside the guarantee, or accept volatile logs?
4. **Module signing for real.** The per-build key is a test arrangement. Spec 21 section 6 proposes the real model; it needs the key-custody decision (Q104).
5. **ESP size.** 1 GB holds three of today's UKIs. Keep 1 GB, or go larger?
6. **Whether to keep the `composefs=` fallback** in the signed command line, or only bootc's `composefs.digest=` form.

## 17. Verified, inferred, not done

**Verified by running it (x86_64, in CI):**

- Both image variants build and pass `bootc container lint` on both architectures. The product image shows a login prompt and logs nobody in; the test image logs root in on the serial console.
- Sealing: the UKI with the composefs digest in its signed command line, systemd-boot signed, and the digest bootc computes on import equal to the signed one.
- Install into the D101 layout with no BIOS-boot partition; the root found by partition type.
- Boot under Secure Boot with only our test keys enrolled, our kernel, lockdown `[integrity]`, module signatures enforced.
- `/etc` and `/var` in memory: nothing written survives a reboot.
- Every tamper test of section 9, with the results shown.
- Update, fall back and factory reset on the D101 layout, with the sibling subvolume untouched.
- Our kernel built on both architectures with every module signed by a key that existed for one build step.
- Our cache in GitHub's cache, and the time it saves.
- Two cold builds on separate runners give bit-for-bit identical images.

**Built but not booted:** aarch64 images, product and test, with our kernel and with fdsdk's.

**Inferred, not run:**

- That the product image passes the tamper tests as the test image does: it differs by one drop-in file and its console order.
- That two sealings of the same image with the same key give the same digest.

**Not done:**

- aarch64 boot tests; sealing on aarch64.
- Size reduction, initramfs reduction, rechunking.
- A timed kernel version bump.
- Rollback protection, TPM-bound secrets.
