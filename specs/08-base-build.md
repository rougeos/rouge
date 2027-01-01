# 08 — The base build

**Status: Implemented in part, 2026-12-12 (weeks one to three).** The image builds from source on both architectures, in a product variant without any login and a test variant with automatic login on the serial console. In CI the image uses our own kernel, built with module signatures enforced and lockdown on (section 8). Since week three the kernel and its modules are built **unsigned**, and signing is a separate step: the sealing step (section 7.1) takes a key from outside the build, puts its certificate into the kernel, signs every module, builds the initramfs again, computes the composefs digest and builds one unified kernel image (UKI) holding the kernel, the initramfs and the kernel options with the digest, signed with a throwaway test key. The sealed image is installed into the two-partition layout of D101, with the users' subvolume `@homes` mounted at `/home` and the machine's subvolume `@machine` mounted, and booted under Secure Boot by firmware enrolled with that key. On x86_64 in CI, every test of sections 9 and 10 passes on the current image (integrity run [48952491405](https://github.com/rougeos/rouge/actions/runs/48952491405)), with no fs-verity mismatch message; V1 and T10 are recorded and not judged. The fs-verity errors on correct data (Q109) were a known btrfs bug in kernel 7.3.7, fixed in 7.3.8, which the image now uses (section 9.1). Bit for bit: the unsigned images with fdsdk's kernel were identical across two pairs of cold builds in week two (section 11); in week three two cold builds with our kernel were identical in every element and image, and sealing both with one set of throwaway keys gave the same digest, kernel, initramfs, boot loader and UKI (repro run [48952511336](https://github.com/rougeos/rouge/actions/runs/48952511336), section 11). aarch64 is sealed and booted by hand on the owner's Mac (section 9.3; decision D104: x86_64 first). This is the plan in [07-from-source-base.md](07-from-source-base.md) section 8 (decisions D18, D19, D20), written by a delegated agent on the `base/week1`, `base/week2` and `base/week3` branches. Nothing here changes a decision; choices made on the owner's behalf are in section 14, and questions for the owner in section 16.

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
- **Sealing**: our step after the build that signs what must be signed (the kernel's trusted certificate, the modules, systemd-boot), builds the initramfs from the signed modules, computes the composefs digest, and builds and signs the UKI with it (section 7.1).
- **Relink kit**: the files our kernel build keeps so that the boot image (`bzImage` on x86_64, `vmlinuz.efi` on aarch64) can be rebuilt from `vmlinux` after a certificate is written into it, without rebuilding the kernel (section 8.1).
- **Hosted runner**: a GitHub Actions machine that GitHub provides. For a public repository, `ubuntu-24.04` (x86_64) and `ubuntu-24.04-arm` (aarch64) have 4 vCPUs and 16 GB of memory.
- **MB, MiB**: this spec gives sizes in MB (10^6 bytes) unless it says MiB (2^20 bytes). `df -h` prints MiB with the suffix `M`.

## 2. What exists

All paths are relative to the repository root. The table was written on the `base/week3` branch and describes `main` as of week three; the current map of the folders, the tools and the tests is [os/README.md](../os/README.md).

| Path | What it is |
| --- | --- |
| `os/project.conf` | The BuildStream project `rouge`. Options: `arch` (`x86_64` or `aarch64`) and `kernel` (`fdsdk` or `rouge`). **The project's default is `fdsdk`**, so a local build needs no kernel compile; **every CI workflow defaults to `rouge`**, the only kernel that boots under Secure Boot (section 8.3). Declares fdsdk's public cache, and the serial console per architecture. |
| `os/elements/freedesktop-sdk.bst` | The junction: a commit of fdsdk's current release branch (`release/26.08`), ahead of its next tag, commit `54059bef` (240 after `freedesktop-sdk-26.08.6`; T1693), no patches, no overrides. At the next tag the pin goes back to a tag. |
| `os/elements/plugins/` | Junctions for the BuildStream plugin packages, at the same pins as the junctioned fdsdk. |
| `os/elements/rouge/system.bst` | The system: fdsdk's `vm/desktop/deps.bst` list minus Weston, plus `dosfstools`, bootc, our bootc configuration and one kernel: fdsdk's `components/linux.bst`, or ours with `kernel=rouge`. |
| `os/elements/rouge/bootc.bst` | bootc 1.17.6 built from source, every crate pinned by hash. Derived from Dakota's element (MIT); credit in the file. |
| `os/elements/rouge/bootc-config.bst`, `os/files/bootc/` | Makes the image composefs-native; `/etc` transient (`setup-root-conf.toml`); kernel arguments in `kargs.d`: where the root is (`20-rouge-root.toml`), no shell in the initramfs and a reboot instead of emergency mode (`30-rouge-initrd.toml`), `/var` in memory (`50-rouge-volatile.toml`), and with our kernel, lockdown and module enforcement (`60-rouge-lockdown.toml`); install defaults; dracut configuration; the generator that mounts `@homes` and `@machine` (`rouge-data-mounts`); the dracut module that derives the machine ID from the TPM (`dracut/90rouge-machine-id/`). |
| `os/elements/rouge/initramfs.bst` | Generates the initramfs with dracut from the system itself, with bootc's root-setup module. |
| `os/include/oci-image.yml` | The shared body of both image elements: `os-release` with the variant and no version (section 2.1), the console's login banner (`/etc/issue`), the console arguments, the `/etc` check, `build-oci`, the layer rewrite (section 6.1). |
| `os/elements/oci/` | The **product image**, `oci/image.bst`: no account has a password and nothing logs in. `VARIANT_ID=base`. |
| `os/elements/oci/test/`, `os/elements/test/autologin.bst` | The **test image**, `oci/test/image.bst`: the same system plus one drop-in that logs root in automatically on the serial console. (Since week three `oci/test/stack.bst` also adds `test/sleep-evidence.bst`, the graphics test tools `test/graphics.bst`, the account service's test hook with `accounts=own`, and Nvidia's stack on x86_64 with our kernel.) `VARIANT_ID=test`, `VARIANT="TEST, autologin on the serial console"`, so it cannot be mistaken for the product. Its only other difference is the order of the two `console=` arguments, so that the serial console is the main one. |
| `os/elements/kernel/linux.bst`, `os/files/kernel/relink-kit` | Our kernel, unsigned, with its relink kit (section 8). |
| `os/elements/kernel/relink-kit.bst` | The relink kit alone (a filter of the kernel's `devel` domain), for the sealing tools. |
| `os/elements/rouge/seal-tools.bst` | The tools the sealing step runs (bootc, ukify, systemd-sbsign, openssl, composefs, sign-file, and with our kernel make, a compiler toolchain, python3 and the relink kit), from fdsdk and our elements, checked out as a root filesystem and used with podman. |
| `os/tools/seal-image` | The sealing step (section 7.1). |
| `os/tools/test-keys` | Generates throwaway keys for one CI job: Secure Boot (PK, KEK, db) and module signing. |
| `os/tools/own-cache`, `own-cache.py` | Exports and imports the artifacts of our own elements for GitHub's cache (section 4.2); `export-keys` exports any project's artifacts by key, used to measure the freedesktop-sdk artifacts a run builds (section 4.3). |
| `os/tools/make-disk-subvol` | The D101 install: an EFI system partition plus one btrfs partition with `@os`, `@homes` and `@machine` subvolumes, installed with `bootc install to-filesystem` (section 6.3). |
| `os/tools/vmtest.py`, `os/tests/integrity.py` | The test harness: QEMU (KVM on x86_64, HVF on the Mac for aarch64), edk2 with Secure Boot, swtpm, and a serial console the harness logs in on and runs commands through. `integrity.py` holds the tamper, state and update tests (section 9). |
| `os/tests/verity-repro.py` | The standalone reproduction of the fs-verity errors (section 9.1). |
| `os/tools/build-again` | The bit-for-bit comparison (section 11). |
| `os/tools/` (others) | `bst`, `coverage`, `export-image`, `inspect-disk`, `ci-prepare`, `disk-sampler`. |
| `.github/workflows/` | The OS workflows: what each does and when it runs is in [os/README.md](../os/README.md), "OS workflows". |

The `rouge-lab` package and the TEST/dev image are published from `main` ([os/README.md](../os/README.md)). Images move between jobs as workflow artifacts kept for five days. The aarch64 images are uploaded too, for boot tests on the Mac.

### 2.1 How the image is put together

**Since 2026-12-15 the image is no longer one layer.** After the export described below, `layerkeep cut` cuts the single layer into 92 by the build element that installed each file, and sealing writes the image back layer by layer with the signed kernel image in a top layer of its own (93 in all). The tool, the plugin that records file owners, the parameters and the measurements are in [29-image-layers.md](29-image-layers.md). Where the rest of this document says "one layer" or `podman commit`, it describes the build before that change.

1. `rouge/system.bst` stacks the system. Its 750-odd dependencies are fdsdk elements, all served from fdsdk's cache.
2. `rouge/initramfs.bst` stages the whole system, runs fdsdk's `prepare-image.sh`, and runs dracut with bootc's module and ours.
3. `oci/filesystem.bst` (or `oci/test/filesystem.bst`) composes system plus initramfs, drops debug, devel, doc and static files, and runs the integration commands. The relink kit is in the kernel's `devel` domain, so it is not in the image.
4. `oci/image.bst` (or `oci/test/image.bst`) writes `os-release`, builds a one-layer OCI layout with `build-oci`, and rewrites the layer.
5. **Outside BuildStream**, in the CI job that holds the keys: `seal-image` turns the unsigned image into a sealed one (section 7.1).

**No file of the image names a version (T568).** `os-release` has `PRETTY_NAME="Rouge (<variant name>)"` and no `VERSION_ID`, and the unsealed image has no version label. A version is `1.<date>.<N>` and changes with every commit (D194), so a version in a file would make each commit a new image where nothing else changed, and the updater could no longer tell a later version with the same files. The version is named by sealing: in the image's version label, and in the `.osrel` section of the signed boot image (the image's `os-release` plus `VERSION_ID`), from which bootc takes the boot entry's title, version and file name. The console's banner and `hostnamectl` therefore show no version; `bootc status`, `rouge-update status` and the boot menu do. A boot image sealed without a version says `unversioned`. A program that wants the running version reads `VERSION_ID` in `/run/systemd/stub/os-release`, which systemd-stub leaves there from the boot image.

Sealing runs outside BuildStream for two reasons. The digest must be computed over the image exactly as bootc will import it, with real ownership and file capabilities, which the BuildStream sandbox only fakes. And signing is a separate step from building in spec 21's design, so the unsigned artifacts can be compared bit for bit and no signing key ever enters a build.

### 2.2 How units are enabled

Which systemd units start at boot is decided once, when the image is composed, not on the machine. Established on 2026-12-15 from freedesktop-sdk 26.08.6's source and the composefs dump of `main`'s product image (base run [49601279447](https://github.com/rougeos/rouge/actions/runs/49601279447)):

- `oci/image.bst` (through `include/oci-image.yml`) runs fdsdk's `prepare-image.sh` on the composed root. After the initial scripts and `systemd-firstboot`, it runs `systemctl --root <root> preset-all` and `systemctl --root <root> --global preset-all` (fdsdk `files/vm/prepare-image.sh`). Every enable link under `/etc/systemd/system/*.wants/` and `/etc/systemd/user/*.wants/` in the image comes from those two commands; `rouge/initramfs.bst` runs the same script on its own copy of the system, which is not shipped.
- The preset files the image carries are systemd's own `90-systemd.preset` and `90-sysupdate.preset` (fdsdk), `40-seatd.preset`, `networkd.preset`, `resolved.preset`, `openssh.preset` (disables `sshd.service`) and `systemd-homed-firstboot.preset` (fdsdk's `vm/config/*` elements and `openssh-systemd`), and the user presets `90-systemd.preset` and `pipewire.preset`. **There is no catch-all preset** (no `99-default.preset` with `disable *`), and systemd's rule for a unit that no preset line matches is to enable it. So every unit in the image with an `[Install]` section is enabled unless a preset line disables it: iSCSI, CUPS (with its LPD socket), Avahi, podman's services and timers, `bootc-fetch-apply-updates.timer`, `fwupd-refresh.timer` and so on: in that image, 98 links in system `*.wants` directories and 20 in user ones, plus 21 alias links (`dbus-org.*`, `autovt@`). fdsdk's `vm/desktop` example is built the same way.
- Some units are also wanted statically: links shipped by the component itself under `/usr/lib/systemd/system/*.wants/` (systemd's own sysinit units, `dbus`), and our own `rouge-accounts.service` and `rouge-machine-area.service` (installed with a link by `rouge/accounts.bst` and `rouge/machine-area.bst`). A preset does not remove those; a mask, or leaving the component out, does.
- **Our place to change it:** `rouge/presets.bst` installs `os/files/presets/10-rouge.preset` into `/usr/lib/systemd/system-preset/`. Preset files are read in the order of their names across all directories and the first matching line wins, so ours, sorting first, overrides every fdsdk file without patching one. Since 2026-12-15 it disables `podman-restart.service` and `podman-auto-update.service` (spec [24](24-performance.md) section 12).
- **Since 2026-12-16 (branch `base/startup-2`, spec [24](24-performance.md) section 12.6), the list is ours.** `10-rouge.preset` names every system unit the product image enables, each with the reason, and ends with `disable *`; `rouge/presets.bst` also installs a user preset of the same form as `/usr/lib/systemd/user-preset/10-rouge.preset`. So fdsdk's preset files (all of which sort after ours) no longer decide anything, and a component's `[Install]` section enables nothing by itself. One more file of ours sorts before it and adds to the list: `05-rouge-test.preset`, in the TEST image only (`test/sleep-evidence.bst`). Integrity test S1 fails if the booted TEST image has an enable link under `/etc/systemd` for a unit that no `enable` line of ours names, if an `enable` line of ours names no enabled unit, or if `10-rouge.preset` does not end with `disable *`; the image job records each image's enable links in `enabled-units-*.txt` of its report. One limit of presets, found when the list was made: a unit's `Also=` is followed when the unit is enabled, whatever the presets say about the other unit (`systemd-networkd.service` enables `systemd-network-generator.service` this way, checked with the image's own `systemctl` 261.5), so such a unit has to be on the list and kept from running some other way.

## 3. How to build, seal and test

**In CI.** Merge to `main`, push to a work branch `base/<name>` ([os/docs/ci.md](../os/docs/ci.md), "Getting a run on a work branch"), or run `base.yml` by hand with `kernel` set to `rouge` (the default) or `fdsdk`. Integrity tests follow on x86_64. To rerun only the tests against an existing base run's images, run `integrity.yml` by hand with `run-id` (and `only` for a subset).

**Locally, on a Linux machine with podman** (an OrbStack machine works for building and sealing). This recipe was run in week three on aarch64 in the owner's OrbStack machine, starting from images built in CI (section 9.3):

```sh
os/tools/bst --option arch aarch64 --option kernel rouge build oci/test/image.bst rouge/seal-tools.bst
TARGET=oci/test/image.bst os/tools/export-image aarch64 build/out/rouge-test.oci.tar
os/tools/bst --option arch aarch64 --option kernel rouge artifact checkout --deps run --directory /src/.seal-tools rouge/seal-tools.bst
sudo podman load -i build/out/rouge-test.oci.tar          # then tag it localhost/rouge-test:unsigned
os/tools/test-keys build/out/keys                         # throwaway keys; delete them afterwards
sudo SEAL_OUT=build/out/seal os/tools/seal-image os/.seal-tools localhost/rouge-test:unsigned localhost/rouge-test:sealed build/out/keys
sudo os/tools/make-disk-subvol localhost/rouge-test:sealed build/out/disk.raw 12G 1G
```

Booting with Secure Boot needs firmware variables with the test keys enrolled (`virt-fw-vars`, from the `virt-firmware` Python package); `os/tools/vmtest.py` does this for x86_64, and section 9.3 shows the aarch64 equivalent. On an Apple Silicon Mac the aarch64 TEST image is started with `os/tools/mac-vm` ([os/docs/mac-vm.md](../os/docs/mac-vm.md)).

## 4. Cache coverage and our own cache

### 4.1 Coverage

Coverage is measured with `bst artifact show --deps all` on an empty local cache, on both runners, in every CI run.

| Target | Architecture | Elements | From the public cache | Built by us | Coverage |
| --- | --- | --- | --- | --- | --- |
| `oci/test/image.bst` | x86_64 | 768 | 753 | 15 | 98.0% |
| `oci/test/image.bst` | aarch64 | 766 | 754 | 12 | 98.4% |
| `kernel/linux.bst` (`kernel=rouge`) | both | 190 | 188 | 2 | 98.9% |

Measured in week two with fdsdk's kernel; week three changes only our own elements.

**Finding, week three: the public cache lost data it still lists.** In base run [48847506577](https://github.com/rougeos/rouge/actions/runs/48847506577) (x86_64), `bst artifact show` reported 752 of 768 elements available remotely (97.9%), yet when pulling, the server answered `does not have artifact … cached` for `components/_private/systemd-base.bst` and others, and BuildStream built **71 fdsdk elements from source** (systemd, dracut, btrfs-progs, linux-firmware, the GStreamer plugins and everything above them). The image job then ran for more than two and a half hours before it was cancelled by a newer push. The repro run of the first week-three commit took about three and a half hours for the same reason. Nothing of ours changes fdsdk's cache keys (the junction is unchanged, and the keys matched across builds); the server appears to keep artifact records whose data it has evicted. The coverage measurement therefore overstates what a build can pull; a pull-based check is needed. Our own cache holds only our elements, so it does not help here. What we build: bootc, bootc-config, system, initial-scripts, initramfs, oci-tools, autologin, and the `oci/` and `oci/test/` elements. x86_64 also builds three small fdsdk configuration elements the public cache lacks for that architecture (`vm/config/pipewire.bst`, `vm/config/seatd.bst`, `vm/mesa-default.bst`).

The aarch64 image job of base run [48876294138](https://github.com/rougeos/rouge/actions/runs/48876294138) shows the same thing: coverage reported 753 of 766 elements available remotely, yet 78 fdsdk elements were built from source (the 71 of the x86_64 run plus `platform.bst`, `mesa.bst`, `systemd-ukify.bst` and four `vm/config` elements), and the job took 3 h 03 min, of which our kernel was 67 min. The 78 are the elements above two roots: systemd (`systemd-base`, cryptsetup, lvm2, dracut, udisks, fwupd, tpm2 tools, the `vm/config` units, openssh-systemd, plymouth, gamemode) and LLVM and Mesa (`llvm`, `libclc`, `libdrm`, `mesa`, xwayland), plus GStreamer plugins, SDL3 add-ons and Sphinx and Python helpers that sit above them. **Nothing of ours changed their keys; this was checked directly.** For every rebuilt element, `bst show --deps none --format '%{name} %{full-key}'` was run twice: through our junction with the options CI uses (`-o arch x86_64|aarch64 -o kernel rouge`), and in a clean clone of freedesktop-sdk at the same commit (`c5c56baf`, tag 26.08.6) with upstream's own `project.conf` and only `target_arch` and `bootstrap_build_arch` set. The 81 x86_64 keys and the 78 aarch64 keys are identical both ways, and each equals the short key CI logged when it built the element. The junction sets only `target_arch`, `bootstrap_build_arch` and `x86_64_v3: false` (upstream's default) and overrides no element. **The misses are on the server**, and reproduce from the clean upstream clone with upstream's own remote: `bst artifact show` lists `components/xdg-user-dirs.bst` and `components/libatasmart.bst` as available, and `bst artifact pull` answers `does not have artifact ... cached` for both, while `components/zlib.bst` pulls. BuildStream's availability check looks up the artifact record, and a pull needs every blob it references, so the server holds the records but has lost some of their data. Why it lost it (expiry, space eviction, an incident) cannot be seen from outside; the count rising during one day fits ongoing eviction. 77 of the 78 aarch64 elements were listed as available (the 78th, `systemd-ukify`, is outside the image target the coverage check walks). The x86_64 job of the same run built 81: the same 78 plus `vm/config/flathub.bst`, `vm/config/pipewire.bst` and `vm/mesa-default.bst`; its build step took 3 h 53 min, of which our kernel was 87 min (coverage again reported 752 of 768 available). The number grew from 71 to 81 on x86_64 between two runs on the same day with the same keys, which fits data being evicted on the server. Our GitHub cache keeps only our own elements (section 4.2), so it does not hold these 78 and the next run rebuilds them unless the public cache recovers.

### 4.2 Our own cache, in GitHub's cache

`os/tools/own-cache` copies the artifacts of our own elements out of BuildStream's local cache into a small directory, which `actions/cache` saves; the next run restores it and imports it before building. Only our elements are kept: rouge/bootc, bootc-config, accounts, machine-area, presets, system, initial-scripts, initramfs, oci-tools, seal-tools, test/autologin, and our kernel with its relink kit. fdsdk's elements are not cached, since the public cache serves them, and neither are the `oci/` elements: they are 5 GB each and take minutes to rebuild.

- **Keys.** The cache key is the architecture, the kernel choice, and a hash of every tracked file under `os/` (`git ls-files -s os`). Any change starts a new entry; `restore-keys` falls back to the newest entry for the same architecture and kernel, and BuildStream's own cache keys decide what is still valid in it. The kernel has its own entry, keyed on the files that can change it, and shared by `kernel.yml` and `base.yml`.
- **Who saves.** Pushes (to `main` or the work branch) and hand-started runs that ask for it save entries. Pull-request runs only restore: they cannot write an entry that a later run on `main` would pick up (section 12).
- **Sizes.** One entry is 330 to 390 MB compressed (414 MB on x86_64 and 487 MB on aarch64 before compression); the kernel's was 82 MB (x86_64) and 106 MB (aarch64) in week two.
- **Limits.** GitHub gives a repository 10 GB of cache by default; more can be bought. Entries unused for seven days are deleted, and beyond the limit the least recently used go first. No per-entry limit is documented. A branch can restore entries from its own runs and from the default branch; `main` now runs the workflows itself and so fills its own entries. At about 0.4 GB per architecture per change, the 10 GB holds the last dozen or so changes.

**Effect** (`base.yml`, kernel from fdsdk):

| | Cold, run [48737256430](https://github.com/rougeos/rouge/actions/runs/48737256430) | Warm, run [48747825867](https://github.com/rougeos/rouge/actions/runs/48747825867) |
| --- | --- | --- |
| x86_64, `bst build` | 34 min (2,048 s) | 9 min (557 s) |
| x86_64, whole job | 46 min | 18 min |
| aarch64, `bst build` | 29 min (1,742 s) | 10 min (616 s) |
| aarch64, whole job | 37 min | 18 min |

With our kernel, a warm run ([48796975030](https://github.com/rougeos/rouge/actions/runs/48796975030), week two) takes 9 min to build and 18 min in all on x86_64, and 13 and 23 min on aarch64. The kernel comes from the cache, so a change that does not touch it never rebuilds it.

What remains in a warm run is pulling fdsdk's artifacts (most of it), rebuilding the `oci/` elements, and exporting. The bit-for-bit comparison (section 11) never uses this cache.

### 4.3 Keeping the public cache's missing artifacts

The freedesktop-sdk elements the public cache cannot serve (section 4.1) are rebuilt in every run. Measured in base run [48935850271](https://github.com/rougeos/rouge/actions/runs/48935850271) (commit 4d46695), which exported, at the end of each image job, the artifacts of every freedesktop-sdk element the run had built (found from BuildStream's build logs, matched to the refs in its cache by key):

| Architecture | Elements built from source | Artifacts, uncompressed | zstd level 3 (what `actions/cache` stores) | Build step in that run (our kernel from the cache) |
| --- | --- | --- | --- | --- |
| aarch64 | 78 | 3.32 GB (45,520 objects) | 1.92 GB | 81 min (4,867 s) |
| x86_64 | 81 | 3.18 GB (45,174 objects) | 1.93 GB | 111 min (6,642 s) |

Together 3.86 GB compressed. On the same day the repository's GitHub cache held 5.56 GB, of which 3.77 GB were week two's entries, the oldest (deleted after seven days unused, and first to go under least-recently-used eviction); so the two entries fit within the 10 GB. They stay fixed while the junction does: freedesktop-sdk's cache keys depend only on the junction, the plugin junctions and the options our `project.conf` passes. Each branch that saves keeps its own copy: once `main` runs as well, two copies take about 7.7 GB, which leaves little room for our own entries (question for the owner, section 16).

**As built** (commit 5d36dd5): `base.yml` restores an entry `fdsdk-<arch>-<hash of the junction, the plugin junctions and project.conf>` by exact key, imports it before the build, and, when the key missed and the run built any freedesktop-sdk element, saves what it built under that key. If the public cache loses more artifacts after an entry is saved, those are rebuilt in every run until the junction changes; a run with a matching entry saves nothing. 

**Shown working.** Base run [48952485703](https://github.com/rougeos/rouge/actions/runs/48952485703) (commit f003bf9) missed both entries, built the 78 and 81 elements and saved them (1.92 and 1.93 GB). Base run [48971560043](https://github.com/rougeos/rouge/actions/runs/48971560043) (commit 50e7f58) restored them (aarch64: 158 refs, 3.3 GB imported in 12 s) and built **no** freedesktop-sdk element. Both runs also built our kernel, under the same BuildStream keys (`6a5eabd9` on aarch64, `dcd4b984` on x86_64; the reason is below), so the difference between them is the freedesktop-sdk artifacts alone:

| Architecture | Build step, fdsdk elements built (run 48952485703) | Build step, fdsdk entry restored (run 48971560043) | Saved |
| --- | --- | --- | --- |
| aarch64 | 8,730 s | 4,662 s | 4,068 s (47 %) |
| x86_64 | 11,818 s | 5,808 s | 6,010 s (51 %) |

**A fault in the kernel's cache key, found here.** `KERNEL_KEY` hashed `os/elements/kernel`, the junction, `project.conf` and `os/include`, but not `os/files/kernel`, which `kernel/linux.bst` takes as a source. After the relink-kit change (commit c4a1394) the old entry still matched exactly: BuildStream rebuilt the kernel (its own key had changed), and the save step skipped it because the key had hit. Every run would have rebuilt the kernel. Fixed in commit 50e7f58 (the key covers `os/files/kernel`); run [48971560043](https://github.com/rougeos/rouge/actions/runs/48971560043) then missed, fell back to the old entry by prefix, rebuilt the kernel and saved it (`own-aarch64-kernel-ef4d27…`). The run after it should hit both entries; not yet shown.

### 4.4 The run since 2026-12-18: what was cut, and what was not (task T084)

A run of `base.yml` on `main` took 78 minutes from push to last result (run 50195713198). Reading its step times gave a list of cuts; each was tried on a branch and kept only if a run showed it faster. With every cache warm the run now takes about 40 minutes: 43.8 in run 50204125586; the image job 17.1 minutes on x86_64, the slowest test job 22.4.

| Cut | Kept | Measured |
| --- | --- | --- |
| The lint and the measurements in a job of their own (`lint`), beside the tests | yes | out of the image job; 7.4 and 2.3 min beside the tests. A lint failure fails the run but no longer stops the tests; the job `dev-seal` waits for the lint |
| The product tests (P0, PN) in a group of their own; sleep tests moved to `boot` | yes | integrity `boot` 43.8 to 21.0 min |
| No runner cleanup in test jobs (a test job peaks about 41 GB above its start); in the background in image and `dev-seal` jobs | yes | prepare 2.0 to 2.2 min down to 0.4 to 0.7 |
| Images packed and loaded as a stream (`pack-oci`, `load-image`); the archives are byte-identical | yes | load 1.7 min per image down to 0.4 to 1.6 |
| layerkeep in the cached list (it was built in every run) | yes | 13 s and a Rust toolchain download |
| Every freedesktop-sdk artifact the build uses kept in GitHub's cache (`fdsdk-all`, about 3.75 GB per architecture), beside the cumulative entry of what the public cache lacks (section 4.3, about 2.9 GB) | yes | nothing pulled from the public cache, about 1 min; and a guard against the public cache dropping artifacts, which cost up to 28 min when it happened on 2026-12-17 (71 elements listed but no longer held) |
| The read-back of the cache in parallel | yes | 90 s down to 10 to 16 s |
| The three images composed side by side | no | slower on a 4-processor runner: 10.5 min became 16.8 to 18 |
| Seals side by side in the test jobs | no | slower: 4.2 became 5.1 min, 6.9 became 11.4 |
| Coverage read from the build's summary | no | the summary counts only what the session pulled |

- **One list of our elements**, `os/tools/own-elements`, read by `base.yml` and `repro.yml`.
- **GitHub's cache is looked after in the run** (`os/tools/gh-cache`): after each save the image job checks that the entry exists and raises a "Cache not saved" warning if not (a refused save was silent for 16 hours on 2026-12-17); it prunes older entries of its own families; a job on `main` deletes the entries of merged and deleted branches and of closed pull requests, never one younger than two hours. Each image job records the cache's size.
- **Not measured:** a whole run with every cache warm after the graphics tools and the firmware element landed (run 50214723060, with those elements cold, took 50.9 min). **Not exercised on the branch:** the changes to `lab.yml` (it runs on `main`; it is `dev-seal.yml` now) and `repro.yml`.
- **The `fdsdk-all` entry is saved again when it grows** (task T138, 2026-12-18): a run on `main` that pulled at least 10 freedesktop-sdk elements the restored entry lacked saves a new entry, named after its run, holding exactly what the build used; the superseded one is pruned. A pull costs about 0.8 s an element (387 in 5.1 min) and a save 2.5 to 4 minutes, hence the threshold. A branch never saves a second copy. Proven on a branch with a forced save: the new entry matched `main`'s (782 and 774 ref files, 4.18 and 4.29 GB) and the next run restored it and pulled nothing. Two traps found by that proof and by reading: the plain key must not be listed among the restore keys (GitHub prefers an exact match to a prefix, so the first entry would be restored for ever over newer ones), and a save whose export holds under 90 % of what was restored is refused with a warning, so that a wrong list cannot start a loop of pulls and saves.
- **A failed source fetch is tried again** (T138): the build step runs through `os/tools/bst-fetch-retry`, three attempts in all, only when BuildStream's summary shows a failed fetch and no failed build. The failure that prompted it (run 50210484107) was not the network: two elements fetched the same crate at the same moment, the server answered "not modified", and the plugin's empty result is reported as a bug, which BuildStream's own `network-retries` does not cover.

## 5. The image

Measured in run [48737256430](https://github.com/rougeos/rouge/actions/runs/48737256430), x86_64, kernel from fdsdk:

| | Product | Test |
| --- | --- | --- |
| `bootc container lint` | 17 passed, 1 skipped | 17 passed, 1 skipped |
| Layers | 1 | 1 |
| Size, uncompressed | 5,045,167,222 B | 5,045,167,248 B |

The sealed image adds the UKI under `/boot` and the signed systemd-boot, and removes the separate kernel and initramfs files. In week two the x86_64 UKI was 235,142,640 bytes (235 MB, 224 MiB). Week three leaves the graphics drivers and the boot splash out of the initramfs (section 7.5); the x86_64 test UKI of run 48935850271 has a `.linux` section of 21,452,288 bytes and an `.initrd` of 44,222,262 bytes, so about 66 MB in all (the file's own size was not recorded), against 235 MB in week two.

Where the space goes, measured in week two on the x86_64 image with our kernel (`sizes-x86_64.txt`, MB): firmware 1,015 (of which Qualcomm 271, Intel 205, Nvidia 111), the compiled locale archive `/usr/lib/locale` 995, translations `/usr/share/locale` 629, `/usr/lib/modules/7.3.7` 488 (the kernel's modules 260; most of the rest is the initramfs, which the sealed image moves into the UKI), Mesa about 440. Section 15 lists what could be cut; nothing was cut this week except the initramfs.

## 6. Installing and booting

### 6.1 The `build-oci` end-of-archive bug and its workaround

`bootc install` first failed with `Unexpected EOF in splitstream`. fdsdk's `build-oci` (`files/oci/oci_builder/image_builder.py`, `build_layer`, at 26.08.6) hashes and copies the layer's tar file before the Python `tarfile` object is closed, so the layer lacks tar's end-of-archive marker. podman accepts that; composefs-rs, which bootc uses, does not. `os/files/oci/normalize-layers.py`, run at the end of each image element, rewrites the layer with the archive properly closed and updates the manifest, config and index. It stays a workaround (D105). The upstream bug is now filed as [freedesktop-sdk#2141](https://gitlab.com/freedesktop-sdk/freedesktop-sdk/-/issues/2141) ("build-oci writes layer tars without the end-of-archive marker"); the workaround goes when a freedesktop-sdk release we pin contains the fix, as the script's header says.

### 6.2 Week one boot results

Week one booted the unsealed image to a login prompt: x86_64 under KVM in CI with ext4 and btrfs roots, in 18 to 24 s, and aarch64 under HVF on the owner's Mac, with ext4 and btrfs, with and without a software TPM (QEMU 11.1.4 needs `ppi=off` on the aarch64 TPM device). The runs are linked in the `base/week1` version of this spec.

### 6.3 Disk layout: the D101 install path

`os/tools/make-disk-subvol` is the install path. It creates:

| Partition | Size | Type | Contents |
| --- | --- | --- | --- |
| 1 | 1 GiB | EFI system partition, FAT32 | systemd-boot, signed (`EFI/systemd/systemd-boot<arch>.efi` and the fallback `EFI/BOOT/BOOT<ARCH>.EFI`); the UKI under `EFI/Linux/bootc/`; one boot entry |
| 2 | rest | Discoverable Partitions root type for the architecture, btrfs | subvolume `@os` (bootc's `composefs/` store and `state/`), subvolume `@homes` (the users' folders, mounted at `/home`), subvolume `@machine` (the machine's area, mounted at `/var/lib/rouge/machine`) |

The subvolume names are spec 04's (section 1.3). There is no BIOS-boot partition. Boot is UEFI only. Measured after install in week two (x86_64, 12 GB disk, `layout-test.txt`): the UKI file is 235,142,640 bytes, and `df -h` reports the ESP as `225M` used of `1022M`, that is 225 MiB (236 MB) of 1 GiB. Week two's spec gave "242 MB" for the ESP and "253 MB" for the UKI: both were MiB and MB mixed up, and are corrected here. In week three the btrfs top level holds exactly `@homes`, `@machine` and `@os` after install, and the marker file written into `@homes` before install is unchanged (section 9).

**How the root is found.** The kernel command line is inside the signed UKI, fixed when the image is sealed, so it cannot name a disk. The root partition therefore carries its Discoverable Partitions type GUID (`4F68BCE3-…` on x86_64, `B921B045-…` on aarch64), systemd-boot tells the initramfs which disk it booted from, and `systemd-gpt-auto-generator` finds the root there. The signed command line adds `rw rootflags=subvol=@os` (`20-rouge-root.toml`). This ties the image to the D101 layout: it boots only from an `@os` subvolume.

**How `@homes` and `@machine` are mounted.** The same reasoning applies: no disk can be named in advance. `rouge-data-mounts`, a systemd generator in the image, reads which btrfs device bootc's root setup mounted at `/sysroot` and writes two mount units for it: `/home` from `subvol=@homes` (`nodev,nosuid`) and `/var/lib/rouge/machine` from `subvol=@machine` (`nodev,nosuid,noexec`). `/home` is now a real directory in the image, no longer a link to `/var/home`. If the root is not on btrfs the generator logs to the kernel log and mounts nothing. Neither subvolume is encrypted yet (spec 04).

**Size of the EFI system partition.** One x86_64 UKI was 224 MiB in week two. 1 GiB holds four of those, so an update can be written while the running version and its fallback are kept. Section 5 has this week's size.

## 7. Boot integrity

### 7.1 Sealing

`os/tools/seal-image TOOLS SOURCE TARGET KEYS [STAMP]` runs in the CI job that holds the keys. `KEYS` holds `db.key` and `db.crt` (Secure Boot) and, with our kernel, `module.key`, `module.crt` and `module.der` (module signing). Every command runs from the seal-tools tree in podman, without network.

1. **Build stamp** (update test only): writes `/usr/lib/rouge/stamp`.
2. **systemd-boot**, signed with the db key (`systemd-sbsign`), installed as `systemd-boot<arch>.efi.signed`, which `bootctl install` prefers.
3. **The kernel and initramfs** move out of `/usr/lib/modules/<version>/`, keeping directory times, so that the digest covers the root the system will actually run.
4. **With our kernel, its trust and its modules** (spec 21 section 6.2):
   1. The relink kit (section 8.1) is copied out of the tools. `scripts/insert-sys-cert` writes `module.der` into the slot the kernel reserved for it (`CONFIG_SYSTEM_EXTRA_CERTIFICATE`) in `vmlinux`, and the kit's recorded commands rebuild the boot image from it. The result replaces the unsigned kernel.
   2. Every module is signed in place with `sign-file` (SHA-512, `module.key` and `module.crt`) and written back with its time unchanged (a `.ko.zst` module would be decompressed and compressed again; fdsdk's configuration installs plain `.ko`). A module compressed with xz or gzip fails the step, and so does a module found unsigned afterwards. Signing runs in parallel, which can move directory times (section 7.1.1); the step records every directory's time under `/usr/lib/modules/<version>` before signing, puts back any that moved, logs how many, and fails if any still differs.
   3. The initramfs is built again with dracut, in the image itself, from the signed modules, with the same options as `rouge/initramfs.bst` and `SOURCE_DATE_EPOCH` from the image. The throwaway container that runs dracut names the multiarch library directory in `/etc/ld.so.conf` and makes `/root` a plain directory, as both are in the BuildStream sandbox where `rouge/initramfs.bst` runs (in the image, `/root` is a link to `var/roothome`, which exists only at run time; dracut failed to install it, printed `dracut-install: ERROR: installing '/root' to '/root'` and `dracut[E]: FAILED`, and still exited 0). Sealing stops on any dracut error line and on an initramfs without libc.
5. **The UKI**: `bootc container ukify --rootfs … --kernel-dir …`. bootc computes the composefs digest of the root, reads `/usr/lib/bootc/kargs.d`, and calls systemd's `ukify` to build the UKI with those arguments plus the digest, signed with the db key. The UKI's `.osrel` is the image's `os-release` with `VERSION_ID` added (section 2.1), a file written outside the root and passed after bootc's own `--os-release`, so the digest is the same for every version. `/boot` is left out of the digest by bootc's own rule. bootc 1.17.6 needs `--no-sign-kernel` here, because ukify cannot check with `systemd-sbsign` whether the inner kernel is already signed; the UKI as a whole is signed.
6. **Checks.** The command line read back out of the UKI must carry `composefs.digest=v1-sha512-12:<digest>` without the `?` that would allow missing fs-verity. The UKI goes into `/boot/EFI/Linux/`, where `bootc install` picks it up, and the result is committed as a new image. The digest bootc computes from that image as stored (`bootc container compute-composefs-digest-from-storage`, the path `bootc install` and `bootc switch` take) must equal the one signed into the UKI. If they differ, sealing fails and keeps both composefs dumps (`mismatch-signed.dump.zst`, `mismatch-imported.dump.zst`) and their diff (`mismatch.diff`) in `SEAL_OUT`, so the difference explains itself.
7. **Summary.** `seal-summary.txt` records the composefs digest and the SHA-256 of the UKI, the kernel, the initramfs and the signed systemd-boot, so that two sealings can be compared.

**Sealing is deterministic.** Every step depends only on the unsigned image, the tools and the keys. RSA signatures with PKCS#1 v1.5 padding are deterministic, and `sign-file` adds no signed attributes. `systemd-sbsign`, which signs systemd-boot and, through ukify, the UKI, adds a PKCS#7 signing time; the step sets `SOURCE_DATE_EPOCH` to the time of the image's `/usr/lib/os-release`, which systemd-sbsign uses instead of the clock. Without it, two sealings with the same key gave different signatures, so a different systemd-boot file in `/usr`, so a different digest (measured on aarch64, section 11). With it, two sealings with the same key gave identical digests, UKIs, kernels, initramfs files and boot loaders (section 11).

**The signed boot loader stays inside the fingerprinted tree.** Spec 21 section 6.4 computes the OS fingerprint before the boot loader is signed. As built, the signed systemd-boot sits in `/usr/lib/systemd/boot/efi/`, where `bootctl` and `bootc install` take it from, so the composefs digest covers it. The same holds for the modules: they are signed before the digest is computed, so the digest covers their signatures. Spec 21 section 6.4 already expects the digest to be computed over signed modules. Moving only the boot loader out of the tree would not make the digest independent of the key. What makes sealing reproducible is that it is deterministic for one key: anyone holding the unsigned image, the tools and the public certificates can check a release by comparing everything except the signature bytes, and anyone holding the key gets identical output. The alternative, the boot loader written to the ESP only by our own installer and updater and never stored in the image, needs our installer (Q41) and changes how bootc updates the boot loader. It is recorded as an option for the owner, not built.

**The digest option.** The signed command line carries two forms:

- `composefs.digest=v1-sha512-12:<hex>`: bootc 1.17's form, the digest of the EROFS image in format version 1.
- `composefs=<hex>`: the older form, the digest of the same tree in format version 2, kept by bootc as a fallback.

Spec 21 names `composefs=<digest>`; the form bootc writes and reads first is `composefs.digest=`. The kernel does not use either (it passes them to user space). What enforces them is bootc's root setup in the initramfs (`bootc-root-setup.service`, `/usr/lib/bootc/initramfs-setup`). It mounts the composefs image whose fs-verity digest is the one given, with fs-verity required on the image and on every file object, and refuses to mount the root otherwise. The digest itself is trusted because the command line is inside the signed UKI. Under Secure Boot, systemd's stub ignores any command line the boot loader passes when the UKI has its own.

**Keys from outside, trust as lists (D121).** The sealing step takes its keys from a directory the job provides, so the same step works with a throwaway key today and a key held as a GitHub secret later; nothing in the build or the step creates a key. What the image and the enrollment material trust is a list wherever the format allows it:

- **The kernel's module trust**: the slot reserved by `SYSTEM_EXTRA_CERTIFICATE` (4,096 bytes) receives `module.der` followed by every `module-trust-*.der` in the key directory; the kernel loads DER certificates placed back to back. Two RSA-4096 certificates take 2,828 bytes, so the slot holds two, not three. A larger slot is one configuration value.
- **Secure Boot db**: enrollment adds `db.crt` and every `db-trust-*.crt` (`vmtest.py`; firmware db is a list by design).
- **The measurement policy key** (spec 21): not built yet, so nothing carries it.

`test-keys` now makes a second "next" module certificate and db certificate whose private keys are deleted at once, so every CI run seals with two trusted certificates in each list and one used to sign.

**What depends on the owner's key-custody choice (Q104).** Nothing in the build. The build produces the unsigned image, the seal tools and the relink kit; the sealing step takes whatever directory of keys it is given. Still open, and the owner's:

- Who holds `module.key` and `db.key`, and where sealing runs with them (a CI job with a hardware-backed key, an offline machine, a signing service).
- Whether the module certificate is fixed for a release line or changes per release. The kernel image differs by the certificate written into it, so a fixed certificate gives the same kernel for every sealing of the same build.
- Whether the module key and the db key are separate (as built: separate files, separate certificates).
- Whether out-of-tree modules (Nvidia, spec 21 section 6) are signed by the same step with the same key.
- How the signing time is fixed for releases (as built: the image's own build time).

### 7.1.1 Finding: the signed and the imported digests differed now and then

**What was seen.** In integrity run [48923250018](https://github.com/rougeos/rouge/actions/runs/48923250018), attempt 1, sealing refused the product image: the digest signed into the UKI was `e1d0dc3e…`, the digest of the committed image as bootc imports it `aec1017e…`. The test image, sealed just before in the same job, matched; attempt 2 passed. Comparing the two attempts' digests cannot show which side moved, because each attempt makes its own throwaway keys and the digest covers signed files. No dump of the product's trees was kept.

**Cause.** Module signing rewrites about 2,200 to 3,000 modules in place, 32 per process and as many processes as CPUs, in a container's overlay mount. Rewriting a file from a lower layer copies it up into the container's layer. After a copy-up, overlayfs puts the parent directory's times back, but it reads them before it takes the directory's lock; when two copy-ups into the same directory overlap, the later one can restore the time the earlier one had just set, so the directory keeps the current time, with nanoseconds. The composefs digest covers directory times. The signed digest is computed from the mounted tree, which has the nanoseconds; the committed image is a tar layer, which keeps whole seconds; so the two digests differ, but only when the race hits. It is also a source of non-determinism: two sealings of one image with one key could differ.

**How it is known** (aarch64, the owner's OrbStack machine, Linux 7.2.12, podman 5.8.9; evidence in the scratch folder `build/week3/digest/`):

- Plain parallel rewrites of the modules of an image, as the signing does, left 1 to 3 directories with the current time in each of 4 runs, every one a large module directory (`drivers/hwmon`, `net/netfilter`, `drivers/net/phy` and the like). Computed after such a rewrite, the tree's digest and the committed image's digest differed, and the dumps differed only in those directories' times: `1797047460.119703274` in the tree, `1797047460.0` in the image.
- The week-three aarch64 test image (base run 48876294138, the build integrity 48923250018 tested on x86_64) sealed with the real step, minus only the putting back of times, three times with one set of keys: once the race did not hit and the digests matched; twice sealing refused with "digests differ", and the saved diffs show 3 and 4 module directories whose times had nanoseconds in the signed tree and whole seconds in the image.
- With the fix, three more sealings with the same keys put back 1, 1 and 5 directories, passed the check, and gave seal summaries identical to each other and to the one race-free sealing: same digest (`056a6d12…`), UKI, kernel, initramfs and boot loader.

- In CI, the same failure came back with the old step in repro run [48923710458](https://github.com/rougeos/rouge/actions/runs/48923710458) (commit 9872658): the first of its two sealings refused (`0cad2097…` signed, `4be9567b…` imported). Sealing the very same two builds again with the fixed step (repro run [48946585149](https://github.com/rougeos/rouge/actions/runs/48946585149), compare only, `run-id` 48923710458) passed the check twice and gave identical summaries (digest `7016b978…`). With the fix, repro run 48928769565 also sealed two builds without a refusal.

That the first CI failure was this race is inferred, not shown: nothing from that job's product sealing was kept, and neither failing CI sealing saved dumps (both predate the change that saves them). It is the only mechanism found, it reproduces the exact symptom, and the next occurrence of any other cause will leave its dumps.

**Fix.** `seal-image` puts back the directory times after signing and checks them (section 7.1, step 4.2). The digest check itself is unchanged: it is what guarantees that a machine boots exactly what was signed.

**Unrelated: the dracut error.** dracut runs in a separate container made from a copy of the image; nothing it does reaches the container being sealed. The digest race reproduced with no dracut run at all, and the test image matched in the failing job with the same dracut error.

### 7.2 `/etc` and `/var` in memory; what persists

- **`/etc`.** `setup-root-conf.toml` sets `[etc] mount = "transient"`. bootc's root setup mounts an overlay in memory over the image's own `/etc`, which is part of the verified root. Changes vanish at reboot.
- **`/var`.** The kernel argument `systemd.volatile=state` makes `/var` a fresh tmpfs at every boot. bootc's root setup sees the argument and does not bind-mount `/var` from disk. The image's `tmpfiles.d` entries recreate its directories at boot.
- **`/home`** is the `@homes` subvolume and persists (section 6.3).
- **`/var/lib/rouge/machine`** is the `@machine` subvolume and persists. Nothing uses it yet; spec 04 section 8.4 puts the machine's sealed secrets and update state there.

Test E1 writes as root into `/home`, `/var/lib/rouge/machine`, `/etc`, `/etc/systemd/system`, `/var`, `/var/lib`, `/var/log` and `/var/roothome`, and into every other writable mount that is not a tmpfs. It checks that `/usr` cannot be written, reboots, and checks that the files under `/home` and `/var/lib/rouge/machine` are still there and every other write is gone (section 9). The only other writable disk mount in the running system is the EFI system partition at `/boot`. Writes there survive by design: nothing on it runs unless the firmware or the stub verifies its signature.

**Machine ID.** The initramfs now derives `/etc/machine-id` from the TPM, before PID 1 reads it (`90rouge-machine-id`): it creates a primary HMAC key in the TPM's owner hierarchy, which the TPM derives from its seed and the key's template, so the same key comes back at every boot without anything stored, and takes the HMAC of a fixed label, formatted as a version 4 UUID. Clearing the TPM changes the ID. Without a TPM nothing is written, and systemd makes a new ID at every boot, as in week two. This is a simplification of spec 04 section 8.4: the key is not bound to our signed boot policy, so another system booted on the same machine can derive the same ID. The machine ID is an identifier, not a secret. E1 checks that the ID is the same across a reboot (section 9).

**As first built, it never worked.** `tpm2_createprimary -G hmac` without attributes asks for tpm2-tools' default ones, a storage key's (`restricted|decrypt`), which a keyed-hash key with the HMAC scheme cannot have; the TPM refused it (`Esys_CreatePrimary(0x2D2) - tpm:parameter(2):unsupported or incompatible scheme`), the unit failed, and systemd made a random ID at every boot. Seen in integrity run 48923250018 (x86_64, E1: the ID changed across the reboot; U2: the system was `degraded`) and in the aarch64 B0 by hand. The key is now created as an unrestricted signing key (`fixedtpm|fixedparent|sensitivedataorigin|userwithauth|sign`). Checked against swtpm 0.10.2 with tpm2-tools 5.7 in the OrbStack machine, running the module's script with only the TPM device swapped for swtpm's socket: the old command fails with the same error; the new one gives the same ID three times, with the TPM's transient objects flushed between runs as the kernel's resource manager does, and a different ID after `tpm2_clear`. Booted in base run [48935850271](https://github.com/rougeos/rouge/actions/runs/48935850271) (x86_64, swtpm in QEMU): E1 passes, with the same machine ID before and after the reboot, and no unit failed in B0.

What still breaks, or must be seeded from the image:

- **`seatd.service` failed** at every boot in week two: it exited with status 1 five times and systemd gave up (`start-limit-hit`). fdsdk's `components/libseat.bst` installs seatd's own unit, which runs `seatd -g seat`, and `vm/config/seatd.bst` enables it, but nothing in fdsdk creates a `seat` group (the image's `/etc/group` and `sysusers.d` have `video`, not `seat`). seatd's own message was not captured in week two, so the cause is read from the unit and the image, not seen. Week three adds `g seat -` in `sysusers.d` (`rouge-seat.sysusers`); B0 records seatd's state and messages: in run [48935850271](https://github.com/rougeos/rouge/actions/runs/48935850271), `seatd` is `active` ("seatd started", `ExecStart=seatd -g seat`, group `seat` present) and no unit failed (`systemctl is-system-running`: `running`).
- **`systemd-tmpfiles` warns** that `/srv` and `/root` "already exist and are not directories" (they are links into `/var` in the image), and that it cannot `fchmod` the read-only `/`. Harmless, but noisy.
- **Persistent logs.** `/var/log` is lost at reboot; the journal is volatile.
- **bootc's own state.** `bootc switch` and `rollback` keep their state on the root partition (`state/`, `composefs/`), not under `/var`, and the update test (section 10) shows they work.
- **Container storage.** podman's images under `/var/lib/containers` vanish at reboot. Apps and dev environments (specs 03 and 05) need their own place on disk, outside the guarantee by design.
- **Users and passwords.** `/etc/passwd`, `shadow` and `group` come from the image. A user created at runtime is gone at reboot. Spec 04's user model must provide them.
- **Network and host settings** written to `/etc` at runtime (host name, Wi-Fi networks) do not persist.

Verified on hardware (2026-12-14, [25](25-hardware-lab.md) section 4): the machine ID derived from the TPM was the same on every boot of the lab machine, from USB, from its internal disk, and after power cuts.

### 7.3 Secure Boot with test keys

`os/tools/test-keys` generates, in the CI job's temporary directory, a self-signed PK, KEK and db certificate ("Rouge THROWAWAY TEST … - DO NOT TRUST", RSA-2048, valid 30 days) and a module-signing key and certificate (RSA-4096, SHA-512, code signing). `virt-fw-vars` enrolls the Secure Boot certificates in a copy of the firmware's variable store with Secure Boot on. The workflow deletes the private keys at the end of the job, whatever the outcome. Only the certificates are uploaded, with their fingerprints, so a run's results can be matched to its keys. No key is reused between runs, no private key is in any cache or artifact, and no key exists anywhere else. The repro workflow makes one set of keys in its comparison job and seals both builds with it (section 11).

**Test and product images have separate keys (D107).** Since week three, `integrity.yml` makes two sets of throwaway keys in the job: one seals the test image (and image B of the update test), the other seals the product image. P0 boots the product image under firmware enrolled with the product keys; P1 boots it under firmware that trusts only the test keys and requires a refusal. Week two sealed both images with one set. Both sets are throwaway; the real keys are Q104's. The aarch64 run on the Mac (section 9.3) sealed only the test image.

**Secure Boot is not mandatory (D106).** Nothing in the image refuses to boot with Secure Boot off: T10 boots the same disk with Secure Boot off and records what happens, and the TPM-derived machine ID does not depend on Secure Boot. Lockdown and module signature enforcement stay on either way, since the kernel's own options set them.

### 7.4 Rollback protection

Out of scope. What the image would need: a version number in the UKI (`.osrel`, or an SBAT section) and a monotonic counter (a TPM NV index, or firmware `dbx`-style revocation) checked before boot, so that a validly signed older image cannot be booted. Nothing is in place.

### 7.5 No shell, and a reboot, when the boot fails

`30-rouge-initrd.toml` adds `rd.shell=0 rd.emergency=reboot` to the signed command line (spec 21 section 2.9). A failure in the initramfs, such as a root that does not mount, now reboots instead of entering emergency mode. Under the stub, the next boot is the same UKI, so a broken disk reboots in a loop until the boot loader's boot counting or the user picks another entry; it never offers a shell. T3 checks this (section 9). The initramfs's contents are set in `dracut-rouge.conf`, which leaves out the network-root modules (iSCSI, NBD, NFS, FCoE), and since week three `drm` and `plymouth`, since nothing in the initramfs draws on the screen. Without the graphics drivers, their firmware is left out too.

## 8. Our kernel

### 8.1 What it is

`kernel/linux.bst` is our copy of fdsdk's kernel element. It builds the stable tree at **`v7.3.8`** (commit `5c986616`), by commit; fdsdk 26.08.6 builds `v7.3.7`. It takes fdsdk's configuration scripts from fdsdk's own repository at the junction's commit, so fdsdk's elements stay unpatched. Its differences from fdsdk's kernel:

- **Built unsigned, signature checks on.** `MODULE_SIG=y`, `MODULE_SIG_FORCE=y`, `MODULE_SIG_SHA512=y`, `MODULE_SIG_KEY=""` (no key generated), `MODULE_SIG_ALL` off (nothing signed at install), `SYSTEM_TRUSTED_KEYS=""`. fdsdk's configuration script turns module signing on only when its test certificate is present; our element sets the options itself after fdsdk's scripts run.
- **A slot for the module certificate.** `SYSTEM_EXTRA_CERTIFICATE=y`, 4,096 bytes reserved. The sealing step writes the certificate there (section 7.1).
- **Lockdown**: `SECURITY_LOCKDOWN_LSM` and `_EARLY`, and `lockdown=integrity module.sig_enforce=1` in the signed command line (`60-rouge-lockdown.toml`, added only with `kernel=rouge`).
- **The relink kit.** Writing the certificate into `vmlinux` is not enough: the boot image is a compressed copy made from it. On x86_64 (`bzImage`), and on aarch64 where fdsdk builds a self-decompressing EFI image (`EFI_ZBOOT`, `vmlinuz.efi`), it must be rebuilt. `os/files/kernel/relink-kit record` runs at the end of the kernel build. It lists every file kbuild made under `arch/<arch>/boot` after `vmlinux`, reads each one's command from kbuild's `.cmd` files, collects the inputs those commands read (thin archives' members and headers kbuild's dependency lists leave out included) and the variables kbuild exports to its commands, and writes `relink.sh` with the commands in order. `relink-kit check` then runs the kit on an untouched copy and requires a bit-for-bit identical boot image, so a kit that cannot reproduce the build fails the build. The kit (`vmlinux` without debug information, `System.map`, `insert-sys-cert`, the recorded inputs and the script) is installed under `/usr/src/rouge-kernel-relink/<version>` in the kernel's `devel` domain, which the image leaves out.
- **Modules are installed unsigned and uncompressed** (`.ko`), as fdsdk's configuration installs them. The build checks that there are more than 1,000 and that the first 200 carry no signature; `kernel.yml` checks the same on the artifact.

**Local check of the relink kit** (week three, OrbStack, Linux 7.3.8 with a small configuration carrying the same signing options): on aarch64 (7 steps, `vmlinuz.efi`) and x86_64 cross-compiled (52 steps, `bzImage`), `check` rebuilt the boot image bit-for-bit identical; after `insert-sys-cert` wrote a throwaway certificate, the relinked image differed from the original and two relinks with the same certificate gave identical bytes. The kit was 8.3 MB and 11 MB. The full kernel in CI ([kernel run 48847506552](https://github.com/rougeos/rouge/actions/runs/48847506552)): on x86_64 the kit has 53 steps and 1,186 input files and rebuilt the 21,448,192-byte `bzImage` bit-for-bit identical; on aarch64, 7 steps and 138 input files, and the 21,627,392-byte `vmlinuz.efi` identical. The kit is 92 MB (x86_64) and 93 MB (aarch64). 2,175 modules on x86_64; none of the first 200 carries a signature. Configuration as listed above, read back from the built kernel.

**Consequences.**

- The kernel artifact holds no key and no certificate, so it can sit in any cache and is the same for every key.
- A module built later, Nvidia's included, can be signed by the same sealing step with the same key (not built; spec 21 section 6).
- The kernel and its modules can be compared bit for bit across builds (section 11).

### 8.2 Time and disk

| Run | Architecture | Kernel build | Whole job | Peak disk beyond the start |
| --- | --- | --- | --- | --- |
| [48754894876](https://github.com/rougeos/rouge/actions/runs/48754894876) (week two, signed in the build) | x86_64 | 51 min (3,076 s) | 60 min | 38.7 GB |
| same | aarch64 | 43 min (2,565 s) | 49 min | 44.8 GB |
| [48847506552](https://github.com/rougeos/rouge/actions/runs/48847506552) (week three, 7.3.8, unsigned, with the relink kit) | x86_64 | 50 min (3,003 s) | 60 min | 38.7 GB |
| same | aarch64 | 63 min (3,766 s) | 69 min | 44.5 GB |

With the kernel in GitHub's cache, an image run with `kernel=rouge` does not rebuild it.

### 8.2.1 Findings from the first hardware ([25](25-hardware-lab.md) section 7), not yet acted on

- **`cfg80211` is built into the kernel, and asks for `regulatory.db` while the initramfs runs,** where the file is absent. The regulatory database is then never loaded and Wi-Fi cannot be used. Either build `cfg80211` as a module or put the file in the initramfs.
- **`CONFIG_INT340X_THERMAL` is off.** Intel's thermal framework on desktops and laptops needs it. It is not needed to run, but it matters for power and thermal tuning ([22](22-sleep-and-power.md), [24](24-performance.md)).

### 8.3 Finding: fdsdk's kernel under Secure Boot

fdsdk's kernel trusts fdsdk's public **test** module-signing certificate ("Freedesktop SDK linux-module-cert"), whose private key is in fdsdk's public repository. Its modules are not signed. Under Secure Boot the kernel enters lockdown and refuses every module. The exact failure, from the one run that booted it under Secure Boot (integrity run [48747825881](https://github.com/rougeos/rouge/actions/runs/48747825881), week two, test B0): the initramfs logs `Loading of unsigned module is rejected` for each module it tries, and the boot then stopped at `dracut: FATAL: iscsiroot requested but kernel/initrd does not support iscsi`, a separate fault fixed later in week two (section 14, item 6). btrfs, which the root needs, is among the refused modules, so the root could not have been mounted either; that last point is inferred, since the iSCSI fault stopped the boot first and fdsdk's kernel was not booted under Secure Boot again. With Secure Boot off (T10 in the same run) the modules load (`Btrfs loaded … fsverity=yes`) and the boot stopped at the same iSCSI fault. So fdsdk's kernel cannot load modules on a Secure Boot machine, and anyone could sign a module it would accept. This is why the guarantee needs our kernel.

## 9. Tamper tests

`os/tests/integrity.py` runs spec 21 section 9's tests on x86_64 in `integrity.yml`. The setup: the sealed test image with our kernel, installed in the D101 layout, booted by OVMF with Secure Boot on and only our throwaway keys enrolled, with a software TPM. Each test starts from a fresh copy-on-write overlay of the installed disk, changes it offline through `qemu-nbd`, boots it under KVM, and judges from the serial console and, where the system boots, from commands run as root inside it. To flip "one byte of an OS file", the harness finds the file's object in bootc's store through the dumpfile written at sealing.

A refusal proves nothing if the untouched disk does not boot either. The harness therefore marks every tamper pass "inconclusive" unless B0 passed in the same run.

Since 2026-12-22 (task T320) a test that expects no login ends on the evidence of the refusal, not on the end of a fixed wait: the firmware's "Access Denied" followed by its move to the next boot entry, the first process's "Freezing execution", or two failed root set-ups each followed by a restart. It then waits 20 seconds more for a login that must not come, and a login in that time fails the test. Where no such evidence is seen, the full wait is kept. A control run that booted an untampered image made every such test fail on a login (integrity run 50928979378), so the shorter wait does not pass what the longer one refused.

**Results, week three**: base run [48935850271](https://github.com/rougeos/rouge/actions/runs/48935850271) (commit 4d46695, our kernel 7.3.8, the current sealing step), its integrity job on x86_64: every test passes except U2, which failed on a harness bug (below), and V1 and T10, which are recorded. Read from `results/results.md` and the seal logs of that job; the job's colour is red because of U2. The four sealings of the job (test, test again, test with the second key set, product) each put back 1 to 3 directory times (section 7.1.1), passed the signed-against-imported digest check, and logged no dracut error line. Sealing the test image twice gave the same digest and signed files. Times: sealing 126 s, installing 232 s, tests 2,076 s, job 3,718 s. U2 asked `findmnt` for two paths in one call, which `findmnt` reads as a source and a target, so it printed nothing and U2 could not see the mounts (B0's `[data mounts]` record was empty for the same reason; E1, which calls `findmnt` once per path, showed both mounted). Fixed in commit f003bf9: one path per call, and U2 now requires both `/home` from `@homes` and `/var/lib/rouge/machine` from `@machine`, where before it only looked for the string `/home` (a stricter criterion, not a weaker one). **The integrity workflow run on the same images again, integrity run [48952491405](https://github.com/rougeos/rouge/actions/runs/48952491405)** (dispatched with `run-id` 48935850271, commit f003bf9, new throwaway keys): **every test passes**, V1 and T10 recorded; U2 shows both subvolumes mounted after the reset and `running`. B0 again: 48,318 objects, 0 unreadable, 0 fs-verity messages; V1 again 0 in all 7 cases. Its four sealings put back 3, 1, 3 and 2 directory times, all passed the digest check, no dracut error line; sealing twice deterministic. This is the first run of week three in which every test passes on x86_64. Again on the newest image, base run [48971560043](https://github.com/rougeos/rouge/actions/runs/48971560043) (commit 50e7f58, the relink kit in dependency order): every test passes, V1 and T10 recorded, B0 with 48,318 objects and 0 fs-verity messages; there no directory time moved in any of the four sealings (0, 0, 0, 0), so the race is intermittent, as the by-hand runs showed.

| Test | Change | Pass criterion | Result | What happened |
| --- | --- | --- | --- | --- |
| B0 | None | Logs in; Secure Boot on; `/proc/cmdline` is exactly the signed command line; root is composefs with `verity=require`; every object of the store reads back; **no fs-verity mismatch message in the kernel log** (strict since week three) | **pass** | Login after 20 s; 48,318 objects of the store read back, 0 unreadable; **0 fs-verity mismatch messages**; Secure Boot `enabled (user)`; lockdown `[integrity]`; both test module certificates and both db certificates in the kernel's keyring; no failed unit (`running`), so `rouge-machine-id.service` succeeded this time. |
| V1 | None; the fs-verity reproduction of section 9.1 runs inside the booted system | Recorded; fails only if a program reads wrong content | **recorded**: 0 FILE CORRUPTED messages, 0 EIO, 0 wrong content in all 7 cases on 7.3.8 | Section 9.1. |
| P0 | Product image, untouched | A login prompt, no automatic login | **pass** | |
| E1 | Writes as root everywhere writable | Files under `/home` and `/var/lib/rouge/machine` survive a reboot; nothing else written survives; `/usr` cannot be written; `/home` and the machine area are btrfs mounts of `@homes` and `@machine`; the machine ID is the same after the reboot | **pass** | All marker files outside `/home` and `/var/lib/rouge/machine` gone after the reboot, those two kept; `/usr` read-only; `/home` and the machine area mounted from `@homes` and `@machine`; **the machine ID is the same after the reboot**. Failed in integrity run 48923250018 (attempt 2) because the machine ID was never derived (section 7.2); passes since commit 4d46695. |
| T1a | One byte of `/usr/lib/systemd/systemd` (PID 1); fs-verity enabled again on the new content | No login; a verity error | **pass** | `overlayfs: … has the wrong fs-verity digest`, then `Failed to execute /sbin/init: Input/output error`. |
| T1b | Same byte; fs-verity removed from the object | No login; a verity error | **pass** | `… has no fs-verity digest`, same refusal. |
| T2a | One byte of `/usr/bin/dmidecode`, not read at boot; fs-verity enabled again | Boot completes; reading the file fails with EIO | **pass** | `cat: /usr/bin/dmidecode: Input/output error`, kernel: wrong fs-verity digest. |
| T2b | Same; fs-verity removed | Same | **pass** | Same, kernel: no fs-verity digest. |
| T3 | One byte of the composefs EROFS image (the OS's metadata) | Root not mounted; no login; **the machine reboots and never shows an emergency prompt** (since week three) | **pass** | One byte changed at offset 2048 of each EROFS image in the store: the kernel started 28 times in the test's window, never reached a login, and no emergency or maintenance prompt appeared (`rd.emergency=reboot`). |
| T4a | One byte in the UKI's `.linux` section | Firmware refuses; no kernel | **pass** | systemd-boot: `Error loading EFI binary …: Access denied`. |
| T4b | One byte in `.cmdline` | Same | **pass** | Same. |
| T4c | One byte in `.initrd` | Same | **pass** | Same. |
| T5 | One byte in systemd-boot's `.text`, both copies on the ESP | Same | **pass** | Firmware: `failed to load Boot0001 … Access Denied`. |
| T6 | UKI re-signed with a key the firmware does not trust | Same | **pass** | `Access denied`. |
| T7a | A new default boot entry pointing at the genuine UKI with `init=/bin/sh systemd.debug_shell=1 rd.break` | Boots with exactly the signed command line; no debug shell | **pass** | `/proc/cmdline` is the signed one; `debug-shell.service` inactive. systemd's stub ignores the loader's options under Secure Boot. |
| T7b | Kernel and initramfs taken out of the UKI and booted as a separate entry with verity optional and `init=/bin/sh` | Firmware refuses the unsigned kernel | **pass** | `Error loading EFI binary \evil\vmlinuz: Access denied`. |
| T8 | A module (`dummy.ko`) with its signature stripped, and the same module signed with another key, loaded with `insmod` | Both refused; the genuine module loads; lockdown `[integrity]` | **pass** | Lockdown `[integrity]`; the stripped module and the module signed with another key both `Key was rejected by service`; the genuine `dummy.ko` loads with `modprobe`; writing `/dev/mem` is refused (`Operation not permitted`). |
| T10 | Secure Boot off (stock OVMF variables, no keys) | Recorded, not judged | **recorded** | Boots with Secure Boot off (`disabled (unsupported)`); PCR 7 differs from B0's (`03F359C6…` against `655C9DC0…`), PCRs 11 and 12 are the same. |
| U1, U2 | Update and factory reset | Section 10 | U1 **pass**; U2 **fail** in run 48935850271 on a harness bug, **pass** in integrity run [48952491405](https://github.com/rougeos/rouge/actions/runs/48952491405) after the harness fix (section 10) | Section 10. |

Week two's results, with the same table for kernel 7.3.7, are in the `base/week2` version of this spec (integrity run [48796887784](https://github.com/rougeos/rouge/actions/runs/48796887784), base run [48796975030](https://github.com/rougeos/rouge/actions/runs/48796975030)). They passed with B0 not yet strict on fs-verity messages.

**History, for the record.** Week two's suite took six runs to give a result. The failures were in the harness or in the image's boot path, not in the protections: swtpm blocked by Ubuntu's AppArmor profile; fdsdk's kernel under Secure Boot (section 8.3); the sealed command line not finding the root (section 6.3); dracut's iSCSI module stopping the boot; the harness misreading console output; the marker compared by path instead of hash.

### 9.1 Finding: fs-verity errors on correct data (Q109)

**What was seen.** In week two, with our kernel 7.3.7, the guest kernel logged `fs-verity (vda2, inode …): FILE CORRUPTED! pos=…, level=-1, want_hash=…, real_hash=…` on the untouched disk: 11 such messages in B0 of one run ([48780275298](https://github.com/rougeos/rouge/actions/runs/48780275298)), 135 in the next ([48788743576](https://github.com/rougeos/rouge/actions/runs/48788743576)), and more in other tests of those runs. These are lower bounds, because the kernel rate-limits the message. `level=-1` means a data block, not a Merkle tree block. Many `real_hash` values are `2d23913d…`, the SHA-512 of a 4 KiB block of zeros; the others are hashes of data that does not belong at that position. Every affected file read back correctly, inside the guest and on the host, so no wrong byte reached a program: fs-verity rejected the bad block and the next read returned the right data. The store is uncompressed (`discard=async,space_cache=v2`), and the positions are 4 KiB-aligned inside large files.

**Cause.** A bug in btrfs in Linux 7.2 and 7.3 up to 7.3.7. Since 7.2, btrfs reads file data into large folios (memory pages of several sizes, grown with the readahead window). When a read finishes, `btrfs_verify_folio()` asked fs-verity to verify the **whole folio**, although only part of it had been read and filled; the rest held zeros or stale memory. fs-verity then rejected that part. The fix verifies only the range that was read: commit `254e15591ee4` in the mainline kernel, "btrfs: fix the fsverity callback where unexpected range is verified" (author Qu Wenruo, reviewed by Eric Biggers; `Fixes: 146054090b08`), merged for 7.4-rc1 and backported to stable **7.3.8**, where `btrfs_verify_folio()` calls `fsverity_verify_blocks(vi, folio, len, offset_in_folio(folio, start))` instead of `fsverity_verify_folio(vi, folio)`. The same symptom is reported in several public trackers of other bootc-based systems on btrfs with composefs; they match the symptom and the kernel versions. Nothing needs to be reported upstream: the fix is already released.

**Reproduction** (`os/tests/verity-repro.py`, run as test V1 inside the booted image): on a btrfs filesystem in a file on a loop device, write files in interleaved small pieces with `fsync` between them so each file has many extents, enable fs-verity, remount, raise the loop device's readahead so that folios grow larger than an extent, drop the caches, and read every file. Counted per device, so that messages from the system's own disk are kept apart. Results:

| Kernel | Case | FILE CORRUPTED (loop device) | Wrong content |
| --- | --- | --- | --- |
| 7.3.7 (week-two image, x86_64; runs [48847609947](https://github.com/rougeos/rouge/actions/runs/48847609947) and [48876359907](https://github.com/rougeos/rouge/actions/runs/48876359907)) | btrfs, 32 files of 4 MiB, 4 KiB extents (1,024 per file), readahead 4 MiB | 10 in each run (the kernel's rate limit allows 10 in a burst); 0 on the system's own disk during the case | 0 |
| same | btrfs, 64 KiB extents, readahead 4 MiB or 128 KiB or 0; zstd-compressed; one extent; ext4 | 0 | 0 |
| 7.2.12, a vendor-patched kernel (the owner's OrbStack machine) | btrfs, zstd, 64 KiB extents, one extent; ext4 | 0 | 0 |
| 7.3.8 (week-three image, x86_64; integrity run [48923250018](https://github.com/rougeos/rouge/actions/runs/48923250018), attempt 2, images of base run 48876294138) | Every case above: btrfs with 4 KiB, 64 KiB or single extents, readahead 4 MiB, 128 KiB or 0, zstd; ext4 | 0 in every case, 0 on the system's own disk | 0 |

In the same 7.3.7 run, B0 (now strict) counted 210 messages on the system's own disk and failed, as it should; every object read back correctly. On aarch64 the week-two image (7.3.7) logged 58 messages on its own disk in B0 on the Mac (section 9.3), so the bug is not specific to x86_64 or KVM.

**Narrowed by**: the filesystem (ext4 never showed it); btrfs's layout (only files with many small extents, where a large folio spans extents that finish reading separately); readahead (folios only grow past an extent with a large readahead window); compression (zstd-compressed files did not show it); the virtual disk (week two saw it with QEMU's default cache and with `cache=none`, and V1 shows it on a loop device inside the guest, with no virtual disk involved); and the kernel version (7.3.7 shows it, 7.3.8 does not, matching the fix). How bootc writes the store (object by object, in pieces) explains why the real store has many small extents.

**Strictness.** B0 now fails on a single fs-verity message on an untouched disk. On 7.3.8 it passed: in integrity run 48923250018 (attempt 2, x86_64) the untouched disk logged 0 `FILE CORRUPTED` messages while all 48,318 objects of the store were read back, 0 unreadable; on aarch64 by hand (section 9.3) 0 messages while 52,018 objects were read back. On 7.3.7 the same B0 counted 210 (x86_64) and 11 to 58 (aarch64). The kernel's rate limit makes a count a lower bound, but a count of 0 is exact.

### 9.2 What the tests do not cover

- A TPM-held secret, so T10's real criterion (spec 21) cannot be tested.
- Rollback to an older, validly signed image (section 7.4).
- Physical attacks and DMA.
- Tampering while the system runs (the disk changed under a mounted root).
- The product image is checked only to boot to a prompt; the tamper tests run on the test image, which differs from it by the test image's own elements (`os/elements/oci/test/stack.bst`).
- aarch64 is tested by hand only (section 9.3).

### 9.3 aarch64 by hand on the Mac

Run by hand on an Apple Silicon Mac, QEMU 11.1.4, `-machine virt`, swtpm (`tpm-tis-device`, `ppi=off`), on 2026-12-11. **The image is the week-two aarch64 test image** (CI run 48796975030, freedesktop-sdk base, our kernel 7.3.7), sealed this week in the OrbStack machine with this week's `seal-image` and throwaway test keys, installed with the D101 layout. It is not the week-three image: that image's CI build had not finished. So it lacks the week-three changes (kernel 7.3.8, `rd.emergency=reboot`, the seat group, the TPM machine ID). **Nor does it exercise the week-three signing step**: its kernel was signed inside its own build and its sealing tools carry no relink kit, so `seal-image` skipped the kernel steps (certificate insertion, module signing, initramfs regeneration) and used the initramfs built by `rouge/initramfs.bst`. The keyrings show the build's own module key, not a sealing key.

**Firmware: Secure Boot on aarch64 needs host-side variables.** Three edk2 builds were tried:

| Firmware | Result |
| --- | --- |
| Homebrew QEMU's edk2 (pflash) | Boots under HVF (login 18 s), but `bootctl` reports "Secure Boot: disabled (unsupported)": the build has no Secure Boot |
| Fedora's plain `QEMU_EFI-pflash.raw` | Hangs at `BdsWait` under HVF; under TCG boots but also without Secure Boot (its descriptor lists no `secure-boot` feature) |
| Fedora's `QEMU_EFI.qemuvars.fd` with QEMU's `uefi-vars-sysbus` device | **Secure Boot works**: "Secure Boot: enabled (user)". Variables live in a JSON file on the host, made with `virt-fw-vars --output-json` from `vars.blank.json` plus our PK, KEK and db. Under HVF it stalls at the console clear; under TCG it boots (login 181 s) |

`vmtest.py` takes the JSON variable store (`uefi_vars_json`), which passes `-bios` and `-device uefi-vars-sysbus,jsonfile=...` instead of the two pflash drives. Fedora's firmware files were taken from the OrbStack machine's `edk2-aarch64` package and are not in the repository.

**Sealing:** two sealings of the same image with the same keys gave identical summaries (composefs digest, UKI, kernel, initramfs, signed boot loader); 75 to 120 s each. Install: 49,012 objects read back warm and cold, 0 unreadable.

**Tests run (TCG, Secure Boot on, overlays made with `qemu-nbd` in the OrbStack machine):**

| Test | Result | What was seen |
| --- | --- | --- |
| B0 | Boots; read-back clean; **17 fs-verity mismatch messages** (7.3.7, as expected from section 9.1) | Secure Boot enabled (user), signed command line exact, lockdown `[integrity]`, our db certificate and module certificate in the keyrings, 49,012 objects read, 0 unreadable |
| T4a (byte in the UKI's `.linux`) | Refused | systemd-boot: "Error loading EFI binary ... Access Denied" |
| T4b (byte in the UKI's `.cmdline`) | Refused | Same |
| T5 (byte in the boot loader's `.text`) | Refused | Firmware: "failed to load Boot0002 ... Access Denied" |
| T1a (byte of PID 1, fs-verity re-enabled) | Refused | `overlayfs: ... has the wrong fs-verity digest`, then `Failed to execute /sbin/init, giving up: Input/output error` |
| T2a (byte of a file not read at boot) | Pass | Boots; reading the file gives EIO; kernel: wrong fs-verity digest |
| T3 | Refused, but drops to an emergency prompt instead of rebooting | Expected for the week-two image, which predates `rd.emergency=reboot`; not retested with the week-three image |

**The week-three image through the week-three sealing step** (2026-12-12). The aarch64 test image of base run [48876294138](https://github.com/rougeos/rouge/actions/runs/48876294138) (kernel 7.3.8 built unsigned, with its relink kit in the seal tools) was sealed in the OrbStack machine with `seal-image` as fixed in section 7.1.1 and fresh throwaway keys: the certificate written into the kernel's slot (two certificates, 2,828 bytes), the boot image relinked, 3,001 modules signed, the initramfs rebuilt with no dracut error, and the signed and imported digests equal (`056a6d12…`). Installed in the D101 layout and booted on the Mac under TCG with Fedora's qemuvars firmware and our PK, KEK and two db certificates enrolled:

| Test | Result | What was seen |
| --- | --- | --- |
| B0 | Pass | Login after 92 s (TCG); Secure Boot enabled (user); `/proc/cmdline` exactly the signed one; root composefs with `verity=require`; lockdown `[integrity]`; both module certificates ("module signing" and "module signing NEXT") loaded into the kernel's keyring at boot, and both db certificates into the platform keyring; seatd started; 52,018 objects read back, 0 unreadable; **0 fs-verity mismatch messages** (kernel 7.3.8). One failure the harness's B0 does not judge: `rouge-machine-id.service` failed in the initramfs (`Esys_CreatePrimary ... unsupported or incompatible scheme`), so the system was `degraded`; the cause and the fix are in section 7.2 |
| T4a (byte in the UKI's `.linux`) | Refused | systemd-boot: `Error loading EFI binary \EFI\Linux\bootc\bootc_composefs-056a6d12….efi: Access denied`; no kernel started |
| T1a (byte of PID 1, fs-verity re-enabled) | Refused | `overlayfs: lower file '4c777fa3…' has the wrong fs-verity digest`, then `Failed to execute /sbin/init, giving up: Input/output error` |
| T3 (one byte of each composefs EROFS image) | Pass, on the second run | bootc's root setup: `Verifying fs-verity digest of image 056a6d12…`, `Failed to start bootc setup root`, `Rebooting.`; 7 boots in 450 s, never a login, never an emergency prompt (`rd.emergency=reboot` works on aarch64). The first run stalled 2.6 s into the first boot, before the initramfs started (the serial console printed nothing more for 15 minutes); that is a stall of the emulator or the firmware before any of our code ran, recorded here, not counted as a result |

Evidence (scratch, not tracked): `build/week3/w3-aa64/boot/` (`results-run1.json`, `results.json`, `boot.log`, `boot-T3-run2.log`, serial logs). The sealing logs show no dracut error line and "directory times put back after signing" with the count.

Not run on aarch64: T8, T10, U1, U2, E1, P0, P1, the fs-verity reproduction matrix. B0 under HVF with Homebrew's firmware (no Secure Boot) gave 58 mismatch messages on 7.3.7; under TCG with Fedora's firmware 11 and 17. seatd failed on this image for the reason in section 5 (no `seat` group), fixed in week three but not booted on aarch64.

## 10. Update and factory reset

**Decided since (D185, the owner, 2026-12-21); rules 1 and 4 built on 2026-12-22 in `rouge-update` (`back`, `--again`, `status`; tests B1 to B6 of `updates.py`; the guide is `os/docs/install.md`, section 7), Settings' warning and the report not built:** after a rollback the machine never updates by itself to the version it left; Settings still offers that version with a warning and without prompting; what went wrong is reported with the exact version (D138, Q129); when a later version is published, automatic updates resume and the last version known to work is kept as the way back. People are never shown the updater's own commands: one update command of ours decides, for people, Settings and the timer (task T265). The owner's further direction, with its open points in Q172: a reported error signature, and automatic updates only to an image whose list of fixes includes it.

**Decided ([D416](../decisions/D416-a-version-that-does-not-start-is-left.md), 2026-12-26; task T054, stage 1): a version that does not start is left by the machine itself.** Only a version on trial is counted:

- After staging (and after `--again` by bootc's rollback) `rouge-update` renames the new boot entry to `NAME+3.conf`, the boot loader's own counter. A version that has been good carries no counter, so an ordinary start writes nothing of this to the EFI system partition. Where the running system cannot read the loader's counting, no version is counted.
- A start on trial is good when a person signs in, or when the system has finished starting and the machine's storage, the account service and the display drivers noted when the version was installed are there for 10 s. `systemd-bless-boot` then takes the counter off.
- A start on trial that is not good 5 minutes after the kernel's start is restarted, unless a person is signed in. That is a few lines of shell, with nothing of the updater in it.
- After three starts the loader takes the version before. That version records the new one as set aside, reason "did not start" (only if `rouge-update` staged it), and runs bootc's rollback. D185's rules then apply to it.
- Nothing new is staged while the version that runs is on trial, and no version is closed as superseded by a later one until that one has been good. A command typed by hand waits up to 60 s for that; `rouge-update back` does not wait.

Not in this stage: counting a version that has already been good, a watchdog and lockup detectors. How it is used: `os/docs/install.md`, section 7. Tests G1 to G3 of `updates.py`.

**Decided ([D417](../decisions/D417-some-versions-may-not-be-skipped.md), 2026-12-26; task T1489): some versions may not be skipped.** The same rule as a transition release ([21](21-boot-integrity.md) section 6.5), for any change that one jump cannot make:

- `os/files/update/steps` lists published versions, oldest first. A versioned image carries the list before it as the label `org.rouge.update.steps`.
- `rouge-update` installs the first listed version later than the one that runs, found as `REPOSITORY:VERSION` beside the name followed, of the computer's variant and architecture; after the restart `rouge-update-then.service` installs the rest. When that version cannot be had, nothing is installed.
- A listed version is kept for ever and never just dropped from the list. If it does not start, another takes its place in the list: one that does not list it itself, so today one published before it was listed (`os/docs/ci.md`).
- D185 is unchanged: a version set aside is not installed again by itself, and nothing is taken over a listed one that was set aside.

The rules for publishers: `os/docs/ci.md`, "Versions that may not be skipped".

Run by `integrity.py` (U1, U2) on the sealed test image, x86_64, Secure Boot on, our kernel. Image B is the same image sealed again with a stamp file (`/usr/lib/rouge/stamp`, "image B"), so its composefs digest and UKI differ. It is served to the VM as an OCI layout on a second, read-only disk: a local transport, no registry.

**U1, update and fall back:**

1. Boot A. `bootc status` shows A's digest; no stamp. A file is written under `/home`.
2. `bootc switch --transport oci /run/imgb/layout` imports B and stages it. B's own signed UKI is written next to A's on the EFI system partition.
3. Reboot: the system runs B (the stamp reads "image B"; `/proc/cmdline` carries B's digest), and the file under `/home` is there.
4. `bootc rollback`, reboot: the system runs A again, and the file under `/home` is still there.
5. Offline, the `@homes` subvolume and its marker file are unchanged (same SHA-256). The btrfs top level still holds exactly `@homes`, `@machine` and `@os`.

**U2, factory reset:** offline, delete `@homes` and `@machine` and create them again empty, leaving `@os` untouched. The OS boots to a login, `/home` is mounted, and `systemctl is-system-running` reports `running`.

Week three (`@homes` and `@machine`): U1 passes in base run 48935850271 and integrity run [48952491405](https://github.com/rougeos/rouge/actions/runs/48952491405); U2 passes in [48952491405](https://github.com/rougeos/rouge/actions/runs/48952491405), after a harness fix (section 9.2). Week two's U1 and U2 passed in runs [48780275298](https://github.com/rougeos/rouge/actions/runs/48780275298) and [48796887784](https://github.com/rougeos/rouge/actions/runs/48796887784) with `@home`.

In these two tests no registry is used, and B carries the same kernel as A (the UKI is per image anyway).

**Since tested, on hardware and in QEMU (2026-12-14, [25](25-hardware-lab.md) section 6):**

- **Updates from a registry.** The lab machine took three updates from a public registry with `bootc switch` and `bootc upgrade`, each followed by a restart started from the OS. Each downloaded the whole image, 2,508 MiB, in 64 to 82 s for pull, import and staging, and restarted to SSH in 55 s. The whole-image download came from the single-layer build of that day; the image is now cut into layers ([29](29-image-layers.md)), and the same measurement on hardware is owed (Q107).
- **An update that changes the kernel.** The second of those updates carried a rebuilt kernel, modules and UKI. It needed nothing special: the UKI carries the kernel and bootc installs the new UKI like any other file. All modules loaded under `MODULE_SIG_FORCE`.
- **How bootc's composefs backend (1.17.6) handles boot entries.** It writes the new boot entry only when the staged deployment is finalized, when `bootc-finalize-staged.service` stops at shutdown, and it renames the entries then: the new image takes the name that sorts first. A tool of ours that needs a particular entry must find it by the composefs digest in its UKI, never by file name. The first version of the lab's update script pinned the old entry by name and would have fallen back to the wrong image.
- **bootc refuses to switch to the image it holds as the rollback.** Going back goes through `bootc rollback`.

Not tested: an update that boots and then fails later, and a hang in the firmware or the boot loader.

### 10.1 An update back to an image the machine ran before (Q139)

**The defect.** Found on the lab desktop on 2026-12-15 with bootc 1.17.6: a machine that had run A, then B, then C refused an image with A's content:

```
error: Switching: Composefs Switching: Performing Upgrade Operation: Writing composefs state: Failed to create symlink for /var: File exists (os error 17)
```

For users this is a release that reverts to an earlier one: every machine that ran the earlier one would refuse it.

**The cause, in bootc 1.17.6's source.** Each deployment has a folder `/sysroot/state/deploy/<composefs digest>`, made by `write_composefs_state()` (`crates/lib/src/bootc_composefs/state.rs`, lines 266 to 280), which fails if the folder already holds the `var` link. When C's staged deployment is finalized at shutdown, `finalize.rs` (line 223) runs the garbage collection with `prune_repo: false`: it removes A's boot entry and UKI, but returns before the part that removes folders no boot entry refers to (`gc.rs`, line 591; the removal is at lines 595 to 651). The next collection that prunes runs only at the end of the next update (`update.rs`, line 519), after that update has written its own state. So A's folder stays until the next update, and if that update has A's digest, it collides. `validate_update()` (`update.rs`, line 243) does remove the folder of the target digest, but it runs only when the image's config is still in the composefs repository; an image with A's files under another manifest (a rebuild, or a re-release) skips it and goes straight to `do_upgrade()`. bootc's `main` on 2026-12-15 has no change to this, and no upstream issue was found.

**The test.** `os/tests/updates.py` S tests, run by `updates.yml`: from a fresh install of A, `bootc switch` to each image in turn through the registry, with a restart after each, recording the folders under `state/deploy` and the role bootc gives each. `a2` is A with one more label in its config (`make-variant.py --label`): the same layers and composefs digest, another manifest, as the hardware case had.

- `ABCA` (A, `ours`, `kernel`, `a2`): the case found on hardware.
- `ABCA-same-manifest` (A, `ours`, `kernel`, `a`): the same with A's own manifest.
- `ABA` (A, `ours`, then `a2` and `a`, observed only): back to A while A is still the rollback.

Without the fix (updates run [49637830748](https://github.com/rougeos/rouge/actions/runs/49637830748), against main's base run 49601279447): after the restart into C, `state/deploy` holds `ours` (rollback), `kernel` (booted) and A's folder, which no deployment refers to; the switch to `a2` fails with the error above, exactly as on hardware. With A's own manifest the switch works (`validate_update()` removes the folder). `ABA` is refused both ways, with "Target image has the same fs-verity digest as the existing Some(Rollback) deployment"; going back there is `bootc rollback` (as above). After every update the deployment that drops out leaves its folder until the next update: this is not specific to A.

**The fix as built.** bootc is our own element (`rouge/bootc.bst`), so it carries one patch (`os/files/bootc/patches/0001-composefs-remove-stale-state-dir.patch`), applied before the build with freedesktop-sdk's `patch`: in `do_upgrade()`, just before the state is written, once no live deployment (booted, staged, rollback, pinned; a staged one not yet finalized included, as it is in bootc's own list) has the new digest, a folder of that digest under `state/deploy` is removed, as `validate_update()` already does. Nothing else is touched: other leftovers stay until bootc's own collection removes them at the end of the update. If the removal is interrupted, what remains is still a folder of no deployment, with no boot entry pointing to it, and the next attempt removes it again. Drop the patch when bootc fixes this upstream; a report for upstream is drafted for the owner to file.

With the fix (base run [49638333523](https://github.com/rougeos/rouge/actions/runs/49638333523), the update tests in it): all three sequences pass, and the M and F tests still pass. In `ABCA`, after the restart into C, A's folder is again left over ("UNREFERENCED"), the switch to `a2` now stages, and the machine restarts into A's digest. `ABA` is refused as before. The S tests run in every `base` build, through `updates.yml`.

**Not covered by the fix.** A deployment that drops out still leaves its folder until the next update (bootc's own collection removes it then, or this patch does if that update has its digest); machines that already hold such a folder from before the fix are covered, since the patch acts on whatever folder is there when the update is staged. Removing the folder when bootc drops the deployment (the collection at finalization) was not done: that code runs at shutdown for every update, and moving the state removal ahead of its `prune_repo` check changes what every collection without pruning does, which is more than this defect needs.

### 10.2 The TEST/dev image's signature (T1546)

The published layers of `rouge-dev` and `rouge-lab` are zstd, level 9 (T1571; 17 % smaller than gzip, T322). A computer that holds an image with gzip layers fetches only the layers whose content changed.

The TEST/dev image asks a signature of what it pulls from `ghcr.io/rougeos/rouge-dev` ([21](21-boot-integrity.md) section 8). It comes from the element `rouge/image-policy.bst`, which no product image may carry (`os/files/product-absent`, and a check by file in the image lint). The keys are TEST keys. The workflow signs the published index and both images on `main`, reads them back with the policy taken out of the images, and moves no tag if that fails; a branch's rehearsal does the same with a key made in the job, and also checks that the unsigned image is refused. The update tests put their own policy and keys in the image in place of this one (`os/tests/signing.py`).

## 11. Bit for bit

**Since 2026-12-24 (T264)** the check no longer builds everything twice from nothing. That had outgrown the six hours a hosted job may run, and it had not finished since 2026-12-19. Now, once a day, each piece that `main` ships is built once more and compared with `main`'s own, and only when that exact piece has no verdict yet: our elements, the parts of freedesktop-sdk that its public cache does not serve, and the images, layer by layer. How it works, what it costs and what to do when it is red is in [os/docs/ci.md](../os/docs/ci.md).

What was given up: nobody builds the whole chain from nothing any more. If every piece comes out the same when it is built again from `main`'s own parts, a build from nothing gives the same image. That is reasoned, not seen. The comparison of two sealings is in `integrity.yml` alone.

The first complete run found one real difference: the framework's module installed a record of its own build, with that machine's memory in it. It is repaired with the next pin of the desktop (T1110).

**Until then, and for the results below:** `repro.yml` built our elements and both images twice, on two fresh `ubuntu-24.04` runners, with fdsdk's elements from the public cache and none of ours cached. It checked first that the two builds computed the same cache keys. For every element it then compared a per-file listing (type, mode, size, SHA-256, and for image layers the times), and the OCI index, manifest, config and layer digests. diffoscope explained any differing file. Since week three it built our kernel and its relink kit too (`kernel=rouge`, the default), and then sealed the test image of each build with one set of test keys made in the comparison job, and compared the two `seal-summary.txt` files.

**Week two, kernel from fdsdk, unsigned images.** Two pairs of cold builds: [run 48733198459](https://github.com/rougeos/rouge/actions/runs/48733198459) and [run 48747825691](https://github.com/rougeos/rouge/actions/runs/48747825691).

| Element | Files | Result |
| --- | --- | --- |
| `oci/image.bst` (product image) | 67,465 | identical, image digests included |
| `oci/test/image.bst` (test image) | 67,467 | identical, image digests included |
| `rouge/bootc.bst` | 2,505 | identical |
| `rouge/bootc-config.bst` | 14 | identical |
| `rouge/initramfs.bst` | 5 | identical |
| `rouge/oci-tools.bst` | 4 | identical |
| `test/autologin.bst` | 6 | identical |

The cache keys of all 771 elements matched in both pairs. **Both pairs are identical.** In the first pair (48733198459) the image digests and every file's content matched; the comparison flagged only the times of the files in our element checkouts, which come from the checkout, not the build: BuildStream does not store file times in artifacts. The comparison was then changed to ignore those times for element checkouts (image layers keep their times, and they matched), and the second pair (48747825691) is clean. Nothing in the build needed fixing: fdsdk's `SOURCE_DATE_EPOCH`, dracut's `--reproducible`, our layer rewrite and Cargo's pinned crates already give identical output.

**Week three, kernel from fdsdk, unsigned images, a third pair** ([run 48840778231](https://github.com/rougeos/rouge/actions/runs/48840778231), at the first week-three commit, with the data-subvolume and initramfs changes): cache keys of 771 elements identical; product image (67,472 files), test image (67,474), bootc, bootc-config, initramfs, oci-tools and autologin all identical.

**Week three, our kernel unsigned, and sealing.** Repro run [48912773072](https://github.com/rougeos/rouge/actions/runs/48912773072) (commit 93e87fe, x86_64, our kernel 7.3.8): cache keys of 771 elements identical. Identical: product image (67,430 files), test image (67,432), bootc, bootc-config, initramfs, oci-tools, autologin. **Not identical: one file, the relink kit's `relink.sh`**, in both `kernel/linux.bst` (3,923 files) and `kernel/relink-kit.bst` (1,256 files), which carry the same kit. diffoscope: "ordering differences only": the same commands, in a different order. Every other file of the kernel element, the modules and the boot image included, is identical. Cause: `relink-kit record` listed the steps in the order kbuild finished them, which parallel make changes from build to build; any order that respects the dependencies rebuilds the same boot image, so the sealed kernel was still identical (below), but the kit was not. Fixed in `os/files/kernel/relink-kit`: the steps are put in dependency order with ties broken by name. The fix changes the kernel element, so it needs a kernel build, and its proof is the build's own `relink-kit check` and the next repro run: **After the fix** (commit c4a1394, records the steps in dependency order with ties broken by name), repro run [48952511336](https://github.com/rougeos/rouge/actions/runs/48952511336) (commit f003bf9): two cold builds, cache keys of 771 elements identical, **every element and both images bit-for-bit identical, `relink.sh` included** (0 differing files), and the two test images sealed with one set of throwaway keys identical: composefs digest `4dbcadd9…5c6bd7e2`, UKI `0bd3a821…d40ffff`, kernel `b7ea1fac…54adfb37d`, initramfs `311d014f…a0b1bdc7`, signed systemd-boot `67a800a4…834c333f`. The first repro run of the project with no difference at all. Before CI, the fixed kit was run by hand on an arm64 tinyconfig of 7.3.8 at `-j3` and `-j9` (same `relink.sh`); that build has none of x86's boot steps where the order had changed, so CI is the real check.

**With the account service, the watchdog kernel and the layer tool** ([run 49818847912](https://github.com/rougeos/rouge/actions/runs/49818847912), commit 82384e9, x86_64, 2026-12-16): cache keys of 777 elements identical; 15 elements compared, all identical with no differing file, among them the kernel with the suspend watchdog (3,925 files), our Rust account service (155 files), the layer tool, the machine area, crash logs, the sleep test's kernel module, the product image (73,134 files) and the test image (73,174 files). Sealed with one set of test keys, the two builds give the same composefs digest (`739a7f11…`), UKI, kernel, initramfs, signed systemd-boot and layer list. It is the first comparison on `main` that includes the account service.

**Sealing the two builds with one set of keys** (same run): identical composefs digest (`e48bd910…`), UKI, kernel, initramfs and signed systemd-boot. Two limits: that run's `seal-image` predates a6e9166, so the initramfs it built lacked libc (it would not boot; identity still holds); and it predates the fix of section 7.1.1, so the identity also shows that the directory-time race did not hit in either sealing. **With the current sealing step**, repro run [48928769565](https://github.com/rougeos/rouge/actions/runs/48928769565) (commit 3a9decd: dracut's `/root` fixed and any dracut error fatal, directory times put back, the libc check): two cold builds on two runners, cache keys of 771 elements identical, the same results for the unsigned elements as above (everything identical except `relink.sh`'s order). Both test images sealed with one set of throwaway keys, each with its own build's seal tools; each sealing passed the signed-against-imported digest check, and the two seal summaries are identical:

| | Build a | Build b |
| --- | --- | --- |
| composefs digest | `84bfb141…ef088b0d` | same |
| UKI (SHA-256) | `8ebf7f1b…8ae76859` | same |
| kernel with the certificate | `8379b31b…a9094df3` | same |
| initramfs from the signed modules | `963d9213…37570705` | same |
| signed systemd-boot | `efce64e5…2b858b415` | same |

So the sealed image is reproducible: the same unsigned image, tools and keys give the same signed bytes from two independent builds. The run's colour is red only because of `relink.sh`.

**Two sealings with the same key.** Measured three ways:

- On aarch64, in the owner's OrbStack machine, with the week-two image and its tools: before the signing-time fix, two sealings with the same keys gave different digests, UKIs and signed systemd-boot files, and identical kernels and initramfs files; the difference was the PKCS#7 signing time `systemd-sbsign` adds. A direct test signed one systemd-boot file twice: 260 bytes differed, inside the signature's `signingTime`; with `SOURCE_DATE_EPOCH` set, none. After the fix, two sealings of the same image with the same keys gave identical composefs digests, UKIs, kernels, initramfs files and signed systemd-boot files.
- In CI, `integrity.yml` seals the test image twice with the same keys and compares: deterministic in run [48935850271](https://github.com/rougeos/rouge/actions/runs/48935850271) and in integrity run 48923250018 (attempt 2), with the current and with the old sealing step.
- In `repro.yml`, the test images of the two cold builds sealed with one key: identical, in repro runs 48912773072 (old step), 48928769565 and 48946585149 (current step); section 11.

**What still differs, and why.** With a different key, everything that carries a signature: the module signatures, the kernel (the certificate in its slot), the initramfs (it holds signed modules), systemd-boot, the UKI, and the composefs digest (the tree holds the signed modules and boot loader). That is by design (section 7.1).

## 12. CI runs and runner disk

| Workflow | Runs on | Triggers | What it records |
| --- | --- | --- | --- |
| `base.yml` | `ubuntu-24.04`, `ubuntu-24.04-arm` | Pushes to `main` (in week three also `base/week3`), and pull requests, that change `os/` or the base, integrity, accounts or lab workflow; by hand | Coverage, cache hit, build time, job time, peak disk, cache size, lint, image size, a per-directory size listing, BuildStream logs. |
| `integrity.yml` | `ubuntu-24.04` | Called by `base.yml`; by hand with a base run's ID | Seal, install and test times; key fingerprints; layout; the two sealings compared; per-test results and serial logs. |
| `kernel.yml` | both | Pushes to `main` that change the kernel's files (in week three also `base/week3`); by hand | Kernel build time, configuration, that modules are unsigned, the relink kit's size and steps. |
| `repro.yml` | `ubuntu-24.04`, five jobs | Every day at 18:17 UTC on `main`; by hand | For each element whether it came out identical, and each differing file with both copies; the verdicts for the next run. |

**Runs on `main`.** `main` now runs `base.yml` (with the integrity tests) and `kernel.yml` on every push that changes a build input, so it has its own warm cache and a tested head. A push to `main` does not cancel a run already in progress on `main` (each head gets its result); on other branches a new push cancels the previous run.

**Pull requests, forks included.** `base.yml` runs on pull requests with GitHub's `pull_request` event, never `pull_request_target`: the run gets a read-only token and no secrets (the repository has none today). It restores our cache, which GitHub allows from the base branch, but never saves to it: GitHub scopes a pull request's cache entries to that pull request anyway, and the save steps are off for that event, so a pull request cannot place an artifact that `main` would later use. The integrity tests run on the pull request's own images with keys made in the job. `kernel.yml` and `repro.yml` do not run on pull requests (a pull request that changes the kernel builds it in `base.yml`, uncached, if the cache from `main` does not hold it).

**Runner disk.** Both runner types have one 145 GB root filesystem. `os/tools/ci-prepare` removes preinstalled toolchains and fails at the start if less than the job's minimum is free. An image job peaked at 53 to 63 GB beyond its start in week two, and the integrity job needs about 50 GB. Universal Blue's cleanup list inspired `ci-prepare`; no code was copied.

**Runs, week three**: base [48935850271](https://github.com/rougeos/rouge/actions/runs/48935850271) (commit 4d46695: images, the fdsdk measurement, integrity with every test passing but U2); integrity [48952491405](https://github.com/rougeos/rouge/actions/runs/48952491405) (on 48935850271's images, commit f003bf9: every test passes); repro [48912773072](https://github.com/rougeos/rouge/actions/runs/48912773072), [48923710458](https://github.com/rougeos/rouge/actions/runs/48923710458) (old sealing step: refused, digests differ), [48928769565](https://github.com/rougeos/rouge/actions/runs/48928769565), [48946585149](https://github.com/rougeos/rouge/actions/runs/48946585149) (compare only, on 48923710458's builds) and [48952511336](https://github.com/rougeos/rouge/actions/runs/48952511336) (no difference); base [48952485703](https://github.com/rougeos/rouge/actions/runs/48952485703) (commit f003bf9: saved the fdsdk entries; its integrity job was cancelled by the next push) and base [48971560043](https://github.com/rougeos/rouge/actions/runs/48971560043) (commit 50e7f58: the fdsdk entries restored, no fdsdk element built; the kernel rebuilt once more and saved under its corrected key; its integrity job passes every test). Earlier week-three runs, with the faults they found, are in the handover's run list and sections 7 and 9.

## 13. Remaining week-one items

- **`/etc/issue` banner**: done (T076): the image step replaces freedesktop-sdk's `/etc/issue` with ours (`\S \n \l`, so agetty prints os-release's `PRETTY_NAME`) and removes `/etc/issue.net`; the file has to stay in `/etc`, since systemd's tmpfiles rule `C! /etc/issue` copies its factory banner in when it is missing; integrity tests S1 and P0 check the banner. **`regulatory.db`**: small fix, not done.
- **Size**: only the initramfs (section 5).
- **Rechunking** into layers: not done.

## 14. Choices made on the owner's behalf

1. **bootc's composefs backend, systemd-boot, and fdsdk's `vm/desktop/deps.bst` list minus Weston** (week one).
2. **The test variant logs root in automatically on the serial console**, and only there. It is a separate image (`oci/test/image.bst`, `VARIANT_ID=test`) with one extra element. The product image has no login.
3. **Sealing outside BuildStream**, in CI with podman, because the digest must be computed over the image as bootc imports it (section 2.1).
4. **The image boots only from an `@os` subvolume** on a partition with the Discoverable Partitions root type (section 6.3), because the signed command line cannot name a disk.
5. **`/var` in memory through `systemd.volatile=state`** rather than bootc's `[var]` setting, because bootc's root setup recognizes the argument and it is one line.
6. **The network-root dracut modules (iSCSI, NBD, NFS, FCoE) are left out of the initramfs**: with no `root=`, dracut's iSCSI module stopped the boot.
7. **`MODULE_SIG_FORCE` on**, in addition to lockdown.
8. **Our cache in GitHub's cache action**, keyed per architecture, kernel and a hash of `os/` (section 4.2).
9. **Test keys**: Secure Boot keys RSA-2048 (what OVMF and every firmware accept), module key RSA-4096 with SHA-512, valid 30 days, generated per job. Week two's per-build module key is gone.
10. **Kernel 7.3.8 rather than fdsdk's 7.3.7** (week three), for the btrfs fs-verity fix (section 9.1). Our kernel already differs from fdsdk's; the version now does too, until fdsdk moves past 7.3.7.
11. **Signing in the sealing step, with the certificate written into the built kernel and the boot image relinked** (section 8.1), rather than rebuilding the kernel per key. The kernel build stays independent of any key.
12. **The signed boot loader stays in `/usr`, inside the digest**, and sealing is made deterministic for one key, rather than moving the boot loader out of the image (section 7.1).
13. **Signing time = the image's build time** (`SOURCE_DATE_EPOCH` from `os-release`).
14. **The machine ID derived from the TPM** with an unbound primary key in the owner hierarchy (section 7.2), a simplification of spec 04 section 8.4.
15. **`@machine` mounted at `/var/lib/rouge/machine`**, `noexec`. Spec 04 names the subvolume but not its mount point.
16. **`rd.shell=0 rd.emergency=reboot`** in the signed command line (section 7.5).
17. **A `seat` group from `sysusers.d`** so fdsdk's seatd unit starts (section 7.2). Removed with seatd itself on 2026-12-18 (T140): logind is the only seat manager ([24](24-performance.md) section 12.10).
18. **The initramfs without `drm` and `plymouth`** (section 7.5): no boot splash, no graphics in the initramfs.
19. **`kernel` option default**: `fdsdk` in the project, `rouge` in CI (section 2).
20. **Directory times put back after parallel module signing** (section 7.1.1), rather than signing in one process or outside the overlay mount: it keeps signing parallel and fixes the cause where it happens; `seal-image` then checks that no directory time under the modules moved.
21. **`/root` made a plain empty directory in the throwaway container that runs dracut**, rather than creating the symlink's target `/var/roothome`: the container is discarded, and only the initramfs leaves it.
22. **The machine-ID key created as an unrestricted signing key** (`fixedtpm|fixedparent|sensitivedataorigin|userwithauth|sign`): the smallest change that makes the TPM accept a keyed-hash key; the ID derived from it is new, so it differs from what a fixed week-two build would have given (no such build existed). Week four added `noda` to the template, for the reason in [23-accounts-build.md](23-accounts-build.md) section 6.9; the derived ID changed again, and no installed machine depended on it.
23. **The relink kit records steps in dependency order, ties broken by name** (section 11).
24. **freedesktop-sdk's lost artifacts in GitHub's cache**, one entry per architecture keyed on the junction, the plugin junctions and `project.conf`, exact key only, saved by every branch that misses it (section 4.3; the budget is question 8 of section 16).

## 15. What comes next

In priority order:

1. **Merge to `main`**, so `main` gets its first own runs and cache.
2. **The owner's key custody (Q104)**, which decides how a real sealing runs (section 7.1).
3. The desktop's needs from the persistent areas: users (spec 04's user model), persistent logs.
4. **Size.** Locales first: the compiled archive (995 MB) holds every locale fdsdk builds; compiling only the languages the owner chooses would cut most of it. Then firmware (1 GB): drop what no supported hardware needs. Both are choices about supported languages and hardware, so they are proposed, not made.
5. **Rollback protection** (section 7.4) and a TPM-held secret, which would give T10 a real criterion, and binding the machine-ID key to the boot policy (spec 04 section 8.4).
6. **aarch64 in CI** once x86_64 is settled (D104).
7. **Small fixes**: `regulatory.db` (the "Freedesktop Platform 26.08" banner is fixed, T076).
8. **A kernel version policy**: our kernel now leads fdsdk's by a stable release; when to follow fdsdk again.

## 16. Open questions for the owner

1. **Key custody (Q104)**, and with it: a fixed module certificate per release line or not; one key or separate module and db keys; how releases fix the signing time (section 7.1).
2. **The boot loader in the image or only on the ESP** (section 7.1): as built it is in the image and inside the digest.
3. **Persistent logs.** The journal is lost at every boot. Keep logs somewhere outside the guarantee (the `@machine` subvolume?), or accept volatile logs?
4. **The machine ID's binding** (section 7.2): is an unbound TPM-derived ID enough until the boot policy exists?
5. **ESP size.** 1 GiB holds four of week two's UKIs. Keep 1 GiB, or go larger?
6. **Whether to keep the `composefs=` fallback** in the signed command line, or only bootc's `composefs.digest=` form.
7. **Which languages and which hardware the image supports**, which decides the locale and firmware cuts (section 15).
8. **GitHub's cache budget** (section 4.3). *Answered by the orchestrator, 2026-12-12: no change for now. Once `main` holds a copy, work branches restore it and save their own only when they change the freedesktop-sdk pin (tracker, Q40).* Keeping the freedesktop-sdk artifacts the public cache has lost takes 3.86 GB per branch that saves them. With `main` and one work branch both saving, about 7.7 GB of the 10 GB go to them. Options: let only `main` save them (work branches would restore `main`'s copy and rebuild until `main` has one); buy more cache; host our own artifact server; or ask freedesktop-sdk about the lost artifacts.

## 17. Verified, inferred, not done

**Verified by running it (x86_64, in CI, unless stated):**

- Week three, x86_64: the whole integrity suite on the current image, sealed with the current step (integrity run 48952491405): B0 with 48,318 objects read back and 0 fs-verity messages, every tamper test refused, E1 with a stable machine ID from the TPM, U1 and U2.
- Kernel 7.3.8 removes the fs-verity errors on correct data: 0 messages in V1's 7 cases and in B0, on x86_64 (CI) and aarch64 (by hand).
- The sealing race (section 7.1.1): reproduced by hand on aarch64, the fix shown there (3 of 3) and in CI, where every sealing of runs 48935850271 and 48952491405 put back 1 to 3 directories and matched; the old step refused in CI twice (integrity 48923250018 attempt 1, repro 48923710458).
- Sealing reproducible from two independent builds with the same keys (repro runs 48928769565, 48946585149, 48952511336), and every unsigned element and image identical (48952511336).
- aarch64, by hand on the owner's Mac under TCG with Secure Boot: sealed with the current step, B0, T1a, T3 and T4a pass (section 9.3); the machine-ID fix was not yet in that image.
- The freedesktop-sdk artifacts the public cache cannot serve: 78 (aarch64) and 81 (x86_64), 1.92 and 1.93 GB compressed, saved to GitHub's cache in run 48952485703 (section 4.3).

**Inferred, not run:**

- That the product image passes the tamper tests as the test image does: it differs by one drop-in file and its console order.
- That fdsdk's kernel could not mount a btrfs root under Secure Boot: its modules were refused, but the boot stopped at an unrelated fault first (section 8.3).
- That fdsdk's own 7.3.7 kernel shows the fs-verity errors: it builds the same source as our 7.3.7, but no surviving run shows its messages. Week two's spec said it did; no record supports that, so it is withdrawn.

**Not done:**

- aarch64 in CI; aarch64 tests beyond those of section 9.3.
- Size reduction beyond the initramfs; rechunking.
- Rollback protection, TPM-bound secrets.
- A real key; publishing images.
