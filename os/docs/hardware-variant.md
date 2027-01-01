# Adding a hardware variant

A hardware variant is our image for one family of machines: its own kernel, modules, firmware and boot pieces, everything else shared ([spec 28](../../specs/28-hardware-profiles.md), [D176](../../decisions/D176-one-aarch64-image-4k-disk-formats.md)). This page is for the coordinator of a project that brings one, first the Mac hardware project. It says where your files go, how the variant is chosen in the build, what it may and may not change, how to build it, how to start it, and what it must pass.

The worked example is the variant `pages16k`: our own kernel's recipe with 16 KiB pages, aarch64 only. It needs nobody's sources, so it is always buildable, and it is the stand-in for a 16 KiB machine family. Copy it.

This is stage one of task T243. What is not built yet is listed at the end.

## Where your files go

| Folder | What | Who changes it |
| --- | --- | --- |
| `os/elements/variants/<name>/` | Your BuildStream elements: `kernel.bst` (if you bring a kernel), `relink-kit.bst` (with it), `config.bst` (what the initramfs needs: `dracut.conf.d`, `modprobe.d`, etc.), `stack.bst` (everything else you add) | You |
| `os/files/variants/<name>/` | Small files your elements install, and `allowed-paths`, the list of where your elements may install files | You |
| `os/project.conf`, `os/elements/rouge/system.bst`, `rouge/firmware.bst`, `rouge/seal-tools.bst`, `rouge/initramfs.bst`, `oci/stack.bst`, `oci/image.bst`, `oci/test/image.bst` | One conditional line each that names your variant | The OS coordinator, with you |
| Everything else under `os/` | The shared image | The OS coordinator |

Your sources (kernel patches, your tools' source code) stay in your own repository. An element here fetches them by a pinned ref, the way every element fetches its upstream. They must be public: this repository and its CI are public, and a published kernel comes with its sources.

## The option `variant`

The build has one option for it, `variant`, declared in `os/project.conf` between the markers `# >>> variant` and `# <<< variant`. Its default is `generic`, the image for every machine of the architecture. Each variant adds its name to the list of values.

Where your name appears:

- `rouge/system.bst` and `rouge/firmware.bst`: if you bring a kernel, add your name to the list in `variant not in [...]` on the two lines that take our kernel, and add a conditional `variant == "<name>"` that takes `variants/<name>/kernel.bst`. The firmware element keeps, from linux-firmware, what your kernel's drivers can ask for; it reads your kernel for that.
- `rouge/seal-tools.bst`: the same for the relink kit (your `relink-kit.bst`), so that sealing can sign your kernel.
- `rouge/initramfs.bst`: if you add `dracut.conf.d` or `modprobe.d` files the initramfs must see, a conditional `variant == "<name>"` that adds your one small config element (`variants/<name>/config.bst`, never `stack.bst`, so later service changes do not rebuild the initramfs) to `build-depends`.
- `oci/stack.bst`: a conditional `variant == "<name>"` that adds `variants/<name>/stack.bst`.
- `oci/image.bst` and `oci/test/image.bst`: your `variant-id` and `variant-name` (they go into `os-release`).

Why an option and not an image element of your own: the kernel sits under `rouge/system.bst`, and the initramfs and the firmware are built from it. An image element can add to the image, but it cannot take our kernel out.

What it costs: nothing for anyone else. With the option and `pages16k`'s conditionals in place, no cache key of the generic build moved: 0 of 790 elements on aarch64, 0 of 801 on x86_64 (measured with `bst show`, T243). A variant build reuses every artifact of ours and of freedesktop-sdk's, and builds only its own elements and the few that sit on the kernel: `rouge/system.bst`, `rouge/initial-scripts.bst`, `rouge/initramfs.bst`, `rouge/firmware.bst`, `rouge/seal-tools.bst`, and the `oci/` stacks and images. Check it for your change: run `bst show --deps all --format '%{name} %{full-key}'` on the images before and after, without `--option variant`, and compare.

The workflow names its GitHub cache entries after a hash of parts of the tree (`os/tools/ci-keys`). The `variant` block of `project.conf` is left out of those hashes, so adding a value moves no entry. Keep your option change between the markers.

## Your kernel

Build it our way, so that our sealing step signs it with our key and nothing changes there:

- modules unsigned, no key at build time;
- an empty slot for one certificate (`SYSTEM_EXTRA_CERTIFICATE`, 4096 bytes) and `MODULE_SIG_FORCE`;
- the relink kit recorded and checked (`os/files/kernel/relink-kit`), installed in split domain `devel`, and a `relink-kit.bst` filter for it;
- a release string of its own (`pages16k` gives `7.4-pages16k`), so that its modules never share a folder with ours.

A kernel that signs its own modules with a key made during its build cannot be reproduced bit for bit, and that key is gone after the build. Our sealing needs the empty slot and the kit.

The simplest way is `pages16k`'s: include our kernel's element whole and change it with list composition. `variants/pages16k/kernel.bst` does:

```yaml
kind: manual

(@):
- elements/kernel/linux.bst

config:
  install-commands:
    (<):
    - <one command that edits arch/arm64/configs/defconfig before `make defconfig`>
    (>):
    - <one command that checks the result>
```

Including the element file leaves `kernel/linux.bst` and its cache key untouched (measured). A kernel from another tree can do the same with its own `sources:` (they replace ours) and its configuration lines first. If your kernel needs another toolchain, say so to the OS coordinator: freedesktop-sdk has GCC, LLVM with Clang and lld, Rust, bindgen and the Rust sources, and our kernel already builds its Rust parts with them.

The recipe refuses a build with 1000 modules or fewer, a guard for our broad kernel. A slim kernel with a few hundred modules sets its own floor in its `kernel.bst`, beside the include:

```yaml
variables:
  min-modules: '200'
```

Tried with `bst show`: the variant's resolved command then reads `-gt 200`, and our kernel's own key does not move.

Your kernel must give our user space what it needs: the list is `os/tools/kernel-required-options`, the check is `os/tools/kernel-check CONFIG` ([another-kernel.md](another-kernel.md) explains each option). Run it on your configuration before your first build; the variant job runs it on every build.

## Two traps in the YAML

- **A conditional between the keys of a `variables:` block** makes BuildStream 2.8 stop with "Severely malformed YAML". Put the `(?)` block last in `variables:`.
- **A kernel condition written as `variant == "generic"`** takes our kernel out of every other variant, the ones that bring none included. Write it as "unless this variant brings its own": `kernel == "rouge" and variant not in ["pages16k", "<name>"]`.

## What a variant may provide

Each needs its own element in your folder, installing under the paths below, named after your variant where the path says `<name>`. `os/tools/variant-check` holds the outer bound (`BOUND`); your `allowed-paths` narrows it to what you use.

| Part | Where |
| --- | --- |
| Kernel, modules, device trees | `/usr/lib/modules/<your release>/` (the kernel installs them there; device trees under `dtbs/`). Our signed kernel image (UKI) carries no device tree |
| Relink kit (never in the image) | `/usr/src/rouge-kernel-relink/<your release>/` |
| Firmware from linux-firmware | Nothing to do: `rouge/firmware.bst` keeps what your kernel's drivers ask for |
| Firmware built from source by the variant | `/usr/lib/firmware/<name>/*.bin` (never a vendor's binary file): your `allowed-paths` lists each `.bin` file by its exact literal path, no wildcard, and may never replace a file the generic image carries |
| Modprobe settings | `/usr/lib/modprobe.d/NN-rouge-<name>.conf` |
| udev rules and hardware database | `/usr/lib/udev/rules.d/NN-rouge-<name>.rules`, `/usr/lib/udev/hwdb.d/NN-rouge-<name>.hwdb` |
| Kernel command line, additions only | `/usr/lib/bootc/kargs.d/NN-rouge-<name>.toml` |
| Drivers the initramfs must carry | `/usr/lib/dracut/dracut.conf.d/NN-rouge-<name>.conf` (and any `modprobe.d` blacklist/options) live in one small element, `variants/<name>/config.bst`, which `rouge/initramfs.bst` depends on conditionally so both the unsealed initramfs and sealing's initramfs see them; `os/files/variants/<name>/initramfs-required` (not in the image) is the list the guard checks (below) |
| Files and folders made at start | `/usr/lib/tmpfiles.d/NN-rouge-<name>.conf` |
| PipeWire and WirePlumber settings | `/usr/share/pipewire/<part>.conf.d/NN-rouge-<name>.conf`, `/usr/share/wireplumber/wireplumber.conf.d/NN-rouge-<name>.conf` |
| ALSA use-case files | `/usr/share/alsa/ucm2/<vendor>/**`, with the vendor folder named in your `allowed-paths` (for example `usr/share/alsa/ucm2/Apple/**`). Our images carry no `ucm2` today (freedesktop-sdk 26.08.6 has no alsa-ucm-conf element), so you add; you never replace |
| D-Bus system services | `/usr/share/dbus-1/system.d/<bus name>.conf` and `/usr/share/dbus-1/system-services/<bus name>.service`. They are named after the bus name, not your variant, so your `allowed-paths` lists each one by its exact path, no wildcard |
| polkit | Actions `/usr/share/polkit-1/actions/<action>.policy`, each by its exact path in `allowed-paths` as for D-Bus; rules `/usr/share/polkit-1/rules.d/NN-rouge-<name>.rules` |
| Services of your own | `/usr/lib/systemd/system/rouge-<name>-*`, presets `NN-rouge-<name>.preset`, programs under `/usr/libexec/rouge/variants/<name>/` |
| The user of a service of your own | `/usr/lib/sysusers.d/rouge-<name>-<service>.conf`: one user, `rouge-<name>-<service>`, with a number the OS coordinator registers in `os/files/services/users` (its element there is yours, `variants/<name>/<service>.bst`), no home folder and no login shell. Its unit is `rouge-<name>-<service>.service`. The variant job runs `os/tools/service-check users` on your image: the number, and every `rouge-*` unit covered by the register (the units you run as root by one `reserved rouge-<name>` line). The unit's hardening is not checked by a tool for a variant: write it to [service.md](service.md), "The unit", and it is read at the merge |
| What that service keeps for the computer | A folder of its own in the machine area, `/var/lib/rouge/area/services/rouge-<name>-<service>/`, by `StateDirectory=` in its unit, and its size limit in `/usr/lib/rouge/area.d/rouge-<name>-<service>.conf`: one line, `services/rouge-<name>-<service> 1M`, 4M at most ([service.md](service.md)). `os/tests/test_area_limits.py` counts it in the sum that the area must hold; its form is read at the merge |
| VA-API driver | `/usr/lib/<arch>-linux-gnu/dri/<graphics driver>_drv_video.so`, and for sandboxed apps the same file as an unmanaged extension, `/usr/share/rouge/flatpak/core/extension/org.freedesktop.Platform.GL.host/<arch>/1.4/lib/dri/`; each by its exact path in `allowed-paths` (`variants/apple/video-driver.bst`) |
| Data | `/usr/lib/rouge/variants/<name>/`, `/usr/share/rouge/variants/<name>/` |
| Boot pieces for the EFI partition | `/usr/lib/rouge/variants/<name>/esp/`, with its `manifest.toml` (below, "Boot pieces on the EFI partition"); never under `/usr/share` |
| Licences | `/usr/share/licenses/<thing>/` |

An element of yours carries no integration command other than `depmod`: what integration commands write belongs to no element, so the check cannot see it.

## What a variant may not touch

- Any file of the generic image: not removed, not replaced, not changed. The only exceptions are the kernel's files, what is built from the kernel (the initramfs, the firmware list) and the one program compiled against its types (`rouge-system-programs`), which must be there.
- The disk formats of D176: 4 KiB blocks in btrfs, erofs and fs-verity, so that one disk serves 4 KiB and 16 KiB kernels.
- The root's layout and its composefs setup (`/usr/lib/composefs/`, `/usr/lib/bootc/` other than your `kargs.d` file, our dracut modules).
- The sealing chain: `os/tools/seal-image`, the sealing tools, systemd-boot, the UKI's sections.
- Our kernel arguments: you may add, not remove (sealing refuses a command line that makes verity optional).
- The account service, the machine area, sign-in and its PAM configuration, the session (spec 34), users and groups, presets of units that are not yours.

A sign-in method such as a fingerprint reader in PAM crosses this line and waits for a seam of ours, not a file of yours. A keeper of the machine's secret other than the TPM has its seam: see "Your keeper of the machine's secret" below. Talk to the OS coordinator. Boot pieces on the EFI partition have their seam: see "Boot pieces on the EFI partition" below.

## Your keeper of the machine's secret

Our machine area (shared settings and the account records) is opened at every start with a key only the machine can give. On a PC that is the TPM. A machine family without one brings its own keeper through a hook of ours, `machine-secret` (task T260; [sealing.md](sealing.md) section 5, which holds the reasons).

Where it goes, and nothing else:

- one executable, `/usr/libexec/rouge/variants/<name>/machine-secret`: a regular file, not a link, root's, executable, writable by no one else (install it 0755);
- one file, `/usr/lib/rouge/variants/<name>/machine-secret.conf`, whose whole content is that path, absolute, and one newline: `/usr/libexec/rouge/variants/<name>/machine-secret` followed by `\n`. No comment, no blank line, nothing else. A regular file, root's, writable by no one else.

The keeper's name is your variant's name, and it must be a keeper's name: lower-case letters, digits and `-`, starting with a letter or digit, at most 32 characters; and not the name of one of the image's own keepers (`tpm2`, `none`, or anything else in `/usr/libexec/rouge/machine-secret.d/`). Its state folder is `/var/lib/rouge/machine/keeper/<name>/`. Put both paths in your `allowed-paths`. Your keeper is asked first, before the image's own list (`tpm2`): if it says "not here", tpm2 is asked next.

Who checks what. One rule, in one place (functions of `machine-secret` that `os/tools/variant-check` loads), applied twice:

- At build, `os/tools/variant-check` (rule 4): both files or neither; no file named `machine-secret` or `machine-secret.conf` anywhere else among your files (that would be a second keeper, or one elsewhere); the executable is a file, not a link; the conf's content is exactly the line above; the name follows the rules above. The build cannot see file modes or owners: those are checked at start only.
- At start, `machine-secret`, before anything is asked: the same, plus each folder of yours is a folder and not a link, the executable is root's, executable and writable by no one else, and the conf is a regular file, root's, writable by no one else, read without following a link and at most 4 KiB. Anything wrong is a stop (the machine area is not opened), never a skip to the next keeper: a variant that meant to bring a keeper and got it wrong must not fall through to a weaker one.

What `machine-secret` asks of it, verb by verb. It runs as root, with no environment but `PATH`, `LANG` and `ROUGE_KEEPER_STATE` (its state folder), no standard input and no terminal: it never prompts.

| Verb | It must | Exit |
| --- | --- | --- |
| `probe --wait SECONDS` | say whether it can answer on this machine, waiting at most that long for its device, and print its own name | 0 here; 1 not on this machine (the next keeper is asked); 2 here but broken: the start stops, and no weaker keeper is tried |
| `derive LABEL` | print exactly 32 bytes, not all zero: the same for this machine and label at every start, different for every other label and machine, not computable without the machine | 0; anything else is a refusal |
| `describe` | print `key=value` lines that say truthfully what its binding means: `machine-bound`, `boot-state`, `survives-os-update`, `cleared-by`, `answers-in-initramfs` | 0 |
| `clear` | make every earlier answer unrecoverable (a factory reset) | 0, or 2 if another part does it |

Rules that hold whatever the hardware:

- **Derive, not seal.** An answer is computed from the label and the machine; nothing secret is stored. If your keeper keeps something in its state folder (a wrapped blob), it keeps only what it made itself, and a blob it did not make is refused (exit 2), never used.
- **The state folder is on the disk.** Someone with the disk can read it, replace it, or put back an older copy. That must at worst stop the area from opening, never open it for them or open it with a weaker key.
- **probe is called often.** Every verb begins with a probe of every keeper before yours, and of yours (that is how `machine-secret` learns which keeper answers): about three probes at an ordinary start of the machine area, five or six at its first. So probe must be quick, must give the same answer each time, and its time adds up.
- **Limits.** `probe` has its wait plus 5 seconds, every other verb 30 seconds; `derive` may print 32 bytes (a 33rd is a refusal), `describe` 64 KiB. Past a limit the keeper's whole process group is killed.
- **Root only.** `machine-secret` refuses to run for anyone else; your keeper need not check again, but must not hand its answer to anyone but its standard output.
- **No core dumps, and what that leaves to you.** `machine-secret` runs with its core limit at zero, soft and hard, and so does your keeper and everything it starts (task T362): a crash while it holds an answer keeps no core of its memory on the disk or in the journal, and no backtrace made from one (integrity test MS3; the reasons and their conditions in [sealing.md](sealing.md) section 5.5). systemd-coredump still records the crash, with what it reads from your process: its command line, environment, auxiliary vector, process and thread names, the targets of its open descriptors, its folders and its maps. What stays yours: never put a secret in an argument, the environment, a name or a path; do not raise the limit again (as root you can); and a process outside your keeper's own tree that holds the secret, such as a daemon your keeper talks to, is not covered: its unit needs `LimitCORE=0` itself. Optional: clearing your process's dumpable flag (`prctl(PR_SET_DUMPABLE, 0)`) after it starts means the kernel does not dump it at all, not even to the record above; `machine-secret` cannot do it for you, as the flag does not survive the exec.
- **An area made by another keeper does not open with yours.** The machine chooses the keeper, never the disk: an area made by `tpm2` (or by the TEST image's stand-in, `none`) on a machine where your keeper now answers stays closed, and the start says `made by tpm2; <name> answers now`. Moving an area from one keeper to another is not built.

The TEST/dev image proves the hook with integrity test MS2: a test keeper put at run time where yours would go, chosen first, an area made with it and opened again, the account service waiting for its late answer; a keeper that is here but broken, that gives no key after answering its probe, or whose describe fails, each stopping the start. Integrity test MS3 crashes a test keeper while it holds a marker: through `machine-secret` nothing of it is kept, while the same keeper started by hand leaves a dump that holds it.

## Boot pieces on the EFI partition

Some machine families run a chain of their own before our systemd-boot: a loader, the device trees and U-Boot in one file, **the bundle**, read from the EFI partition. A **selector** of yours at a fixed place, which updates never touch, starts one of the bundles of a folder. You declare the bundle and the folder in your image; our tool, `/usr/libexec/rouge/esp-pieces` (its source, `os/files/bootc/rouge-esp-pieces`, starts with its contract), brings a newer bundle there at an update, has it tried once, and confirms it or gives it up. Nothing of yours is run to do it: your manifest and your bundle are data, checked before anything is written.

**Listing the element.** The tool, its two units and a drop-in for bootc's finalize unit are the element `rouge/esp-pieces.bst`, in no generic image. A variant that declares a bundle lists it in its `depends`.

**The manifest**, `/usr/lib/rouge/variants/<name>/esp/manifest.toml`, beside the bundle's file:

```toml
format = 1

[[piece]]
class = "bundle"                 # at most one
folder = "m1n1"                  # on the EFI partition: yours to name
file = "bundle.bin"              # in esp/, beside this manifest
size = 14680064
sha256 = "<64 lowercase hex digits>"

[[piece]]
class = "machine"                # the machine's own: never written
path = "vendorfw/firmware.cpio"
```

**The rules**, checked by `os/tools/variant-check` (paths), by sealing (`seal-image` runs `esp-pieces check`; the bundle's hash goes into the seal summary as an `esp_piece=` line), and again by the tool on the machine:

- At most 16 pieces, one `bundle` among them; the manifest at most 64 KiB; the bundle at most **32 MiB**.
- A `folder` is relative, 1 to 3 parts of `[A-Za-z0-9._-]` (no part starting or ending with a dot: FAT drops a last one), never under `EFI/BOOT`, `EFI/systemd`, `EFI/Linux`, `EFI/rouge` or `loader` (compared without case, as FAT does). A `machine` piece's `path` has 2 to 4 such parts, and is not in the bundle's folder.
- A `file` is under `esp/`, with no link anywhere on the way; its size and sha256 must be the manifest's. Unknown keys are refused.

### The interface between the selector and us

These are rules between your selector and our tool.

- **Files.** In the folder: `boot-<seq>-<first 16 hex digits of the content's SHA-256>.bin`, one for each bundle, and an empty `pending-<seq>` for one being tried. `<seq>` is decimal, 1 to 2^32-1, without leading zeros. Files are only created and deleted, never rewritten or renamed. We touch no other name in the folder, one with a larger number included. Two bundle files with one number: we change nothing, an update is held back and `rouge-update status` says why.
- **The choice.** The selector goes through the valid names from the highest `<seq>` down and starts the first that passes both: (a) it has no pending marker while the machine's error count is 1 or more, and (b) its content fits its name.
- **What it tells us**, in the device tree's `/chosen`: `rouge,stage2-seq`, one big-endian 32-bit cell with the number of the bundle it started; `rouge,stage2-skipped`, a row of big-endian 32-bit cells, one for each number skipped by rule (a), highest first, the property missing or empty when none was. A bundle whose content does not fit its name (a torn write) is not listed, so it never counts as a failed try.
- **The error count** is back at 0 after a good start of the bundle it fell back to, so a bundle written again is really tried.

`rouge,stage2-seq` is exactly one cell, not 0, and names a bundle that is whole in the folder. Without it, or when it is anything else, the tool writes and deletes nothing, and says why in the journal. One case is in order: a start that finds the running image's bundle older than the one it started on deletes the newer one and notes its number until the next restart; for the rest of that boot the number counts, as long as a whole, confirmed bundle is there.

### What happens

- **An update.** At shutdown, before bootc's own last step, the staged deployment is first held back (bootc's download-only state), then its bundle is written as a new, pending one, and only then is it released. bootc's last step itself asks the tool first (`gate`, in the drop-in), and does not run unless the staged image was released. So whatever stops the tool (a failure, a signal, a time limit, another run that holds its lock, a unit that was stopped or never started) leaves the update held back: this machine starts its current image again, and `rouge-update status` says why. An image that declares no bundle, or another folder, is held back too while the running one declares one. A bundle already on the partition is not written again, and the update goes on. An image whose bundle was given up never goes in without it: each version that carries it gets one more try, and the same version again is held back. An update is also held back while the running image's own bundle has neither started this computer nor been given up: restart, then update again. The bundle that started the machine is never deleted at shutdown: when the staged image's is there under a lower number (an older version installed again), nothing is deleted until that image has started.
- **A rollback by `rouge-update`** (`back`, and `--again` when the version is still on the disk): before `bootc rollback` runs, `esp-pieces ready` makes that version's bundle ready by the same rules. If that fails, nothing is switched and the reason is said. A given-up bundle is treated as at an update. Until the next restart, the confirming unit then writes nothing, so that it cannot undo what was made ready. **`bootc rollback` typed by hand is not covered:** the old image first starts on the newer bundle, and takes its own back once it runs.
- **A good start** is systemd's `boot-complete.target`, with `multi-user.target` reached: then the bundle that started is confirmed (its marker deleted). What must hold for a start to be good puts itself before that target. Today nothing does, so nothing of the screen, the sign-in or any device is checked: **a bundle that leaves the display dead is confirmed.**
- **A failed try.** A skipped bundle is deleted and counted; the first time, the running image's is then written once more under a new number. Skipped again, it is given up: never written again, said in the journal and in `rouge-update status`. A power cut during a first try counts as a try, and so does a kernel that fails in its first start (the selector sees only that the start failed); the count is on the disk before the failed bundle is deleted, and names it, so a cut does not add to it or lose it (the selector may try that one number once more).
- **The bundle before** stays on the partition until a newer one than the confirmed one is written.
- **Room.** The partition holds two bundles at most. Before anything is deleted or written, the tool reckons whether the new one fits beside what stays, with 2 MiB to spare; if not, nothing is changed. Count, for a partition of your machines: two UKIs (ours are about 110 MB each on aarch64), a third while an update is staged, two bundles, your `machine` pieces, your selector, systemd-boot, and one more UKI that a power cut while an update is staged can leave behind. On a 500 MiB partition that is too tight. Ours is 1 GiB.
- **Without the machine area** (where the tool's record of tries is), bundles are written at an update and confirmed; a skipped one is deleted, and nothing is written at a start. A factory reset forgets what was given up: two more tries.

### Your promises

The rule for every variant with a bundle. The bundle and the kernel change in one image and are tried apart:

1. **The bundle of image N starts the kernel of the image before it, fully.** This covers a going back, and a power cut before the update's last step.
2. **The kernel of image N starts on the bundle of the image before it** as far as `boot-complete.target`, with the disk, the network or USB, and `rouge-update` working; the screen and other devices may be poor. This covers a new bundle that does not start.
3. **"The image before it"** is any image a machine may come from: until 1.0 the release published just before; from 1.0 on every release of the last six months. Or back to the last stepping-stone release, if that is newer. A computer that was off can jump over several releases, so until 1.0 every release whose bundle differs from the one before is listed as one that may not be skipped (`os/files/update/steps`, [ci.md](ci.md)) before the next release is published: a computer then never crosses more than one change of bundle at a time.
4. **A change that cannot keep 1 or 2 goes out in two releases:** a stepping stone that carries the new bundle while its kernel still starts on the old one, then the kernel that needs it.
5. **Before a release that changes the bundle or the kernel is published,** both crossings are started on real hardware as far as `boot-complete.target`: the new bundle with the kernel before, the bundle before with the new kernel. From 1.0 on also with the oldest release of the span.

The updater holds a machine to a listed release, a stepping stone included (D417; [ci.md](ci.md), "Versions that may not be skipped").

If you break a promise, a machine can stop before any of our code runs.

**Not covered.** `FSCK*.REC` files and a UKI that a power cut leaves behind are not cleaned by this tool. Bundles outside the signed UKI are not covered by Secure Boot or measured by our chain: what starts them is your selector's business. A machine whose running image declares no bundle gets the new one at its first start of an image that does. Writing the selector and the first bundle at installation is not built.

## The check: `os/tools/variant-check`

```sh
os/tools/variant-check <name> owners-generic.json owners-<name>.json
```

It reads the owners maps of the TEST image built without and with your variant (`oci/test/owners.bst`; each lists every file the image's elements install, the element that installed it and its digest) and fails on:

- a file of the generic image missing from yours, unless it was the kernel's or built from it;
- a file in both with other content, unless it is one of the named files built from the kernel;
- a file only in yours that your elements installed outside `BOUND` or outside your `allowed-paths`, or that an element not yours installed;
- a D-Bus or polkit action file that your `allowed-paths` does not name exactly (a wildcard there is not enough).

`pages16k`'s `allowed-paths` names only its kernel's two folders.

## Your initramfs's driver list

The guard of spec 24 section 12.12 checks that every driver for a disk or its controller, and every module's dependencies, are in the initramfs; otherwise nothing is sealed. Its list is `os/files/bootc/initramfs-required-<arch>`. A variant whose machines boot from other controllers ships its own, `os/files/variants/<name>/initramfs-required`, in the same format: one module a line, `#` comments. Sealing (`os/tools/seal-image`) and the variant's job use it in place of the architecture's list when the image's `os-release` says `VARIANT_ID=<name>` or `test-<name>` (your image elements set that). Start from the aarch64 list and change what your machines need; `pages16k`'s is that list less one line, to show the mechanism. The drivers themselves get into the initramfs through your dracut drop-in.

## Building it

**Build a new or changed element locally before you push it.** In the build machine, through the shared lock, for the elements you changed:

```sh
build/locks/heavy bst -o arch aarch64 -o variant <name> build variants/<name>/<element>.bst
```

It takes under a minute for a small element and shows what a run shows after a place in the queue: a missing build dependency, a pin older than the files the element's own test reads, a test that assumes it is not in the sandbox. A source pinned at a commit that is not pushed yet builds from a local mirror. Why it is a rule: on 2026-12-22 three such faults, each of one or two lines, cost three runs of the Apple variant in a row, 12 to 35 minutes each, on a day the queue was 45 minutes long; the local build found the third in 29 seconds.

In the build sandbox your tests run as uid 0 in a user namespace that has that one id, with no network: a test must not change a file's owner, need a second user, or expect not to be root.

There is no build on push yet. A build is started by hand, on `main` or on a branch that has your change:

```sh
gh workflow run base.yml -R rougeos/rouge --ref <branch> -f variant=<name> -f variant-only=true
```

With `variant-only=true` that run is the plan and one aarch64 job, `variant <name> (aarch64)`, nothing else (task T320; before it, the same run also built and linted both generic images, five more jobs, and with the tests' inputs left on, about twenty-five). Without it, the run builds the generic images as usual, with the variant job beside them. **After a merge that changes a variant's kernel, the OS coordinator starts this run once on `main`** (task T839). GitHub lets a branch restore only its own entries and `main`'s. So a kernel that `main` has saved is there for every branch, and one that only a branch has saved is built again on the next branch. Measured on the Apple variant: about 22 minutes with the kernel restored, 89 to 122 without. The run waits in a queue of its own, so it takes no place from `main`'s other runs. GitHub drops an entry that nothing has read for seven days.

The variant job:

1. restores the caches (your kernel has an entry of its own in GitHub's cache, `own-aarch64-vkernel-<name>-...`, keyed on your `kernel.bst` and `relink-kit.bst`, the folders their `path:` lines name, and what your kernel shares with ours; your other files do not move it);
2. builds the generic TEST image's owners map, then your TEST image, its owners map and the sealing tools;
3. saves your kernel to the cache (the first build of a kernel takes about an hour);
4. checks: `variant-check`, `kernel-check` on the kernel in your image, `bootc container lint`, and the initramfs guard (`os/tools/initramfs-check` with `os/files/bootc/initramfs-required-aarch64`);
5. seals your TEST image with throwaway TEST keys through the unchanged `seal-image`: the module certificate written into your kernel, every module signed, the initramfs made again, the UKI built and signed, the composefs digest checked;
6. uploads `image-<name>-aarch64`: the unsealed TEST image and the sealing tools, the same two files as the generic `image-aarch64`; and `report-variant-<name>-aarch64` with every check's output and the two owners maps.

The job publishes nothing; publishing is the next section.

Wait for a run with `os/tools/ci-wait wait RUN_ID` ([ci.md](ci.md)), never `gh run watch`.

## Publishing the Mac's development image (D187, task T1877)

```sh
gh workflow run base.yml -R rougeos/rouge --ref main -f variant=apple -f variant-only=true -f variant-publish=true
```

After the variant job passed: `variant dev (apple)` seals the TEST image with throwaway keys, reads it for firmware of Apple's and of its radio chips' maker (`os/tools/mac-firmware-check`: the sealed image file by file and the initramfs inside its UKI; it stops the run before anything is pushed), pushes `ghcr.io/rougeos/rouge-apple-dev:<commit>`, installs it on a disk and starts it in a virtual machine. `dev sign` signs it with the TEST/dev image's key and reads it back with the image's own policy; `variant tag` then writes `rouge-apple-dev:<version>` and moves `rouge-apple-dev:latest`, never backwards (`os/tools/dev-tag --profile apple`). From another branch the same run is a rehearsal against a registry on the runner, and publishes nothing.

How long it takes (rehearsal run 52079493582, 2026-12-27): 57 minutes. The variant job took 50, of which the build 43, with the kernel from the cache and many of our own elements built anew; `variant dev (apple)` took 6.5, of which sealing 2.5 and installing and starting 2.5. The start, emulated, reached its login after 95 seconds.

A Mac installed with `rouge-install --follow ghcr.io/rougeos/rouge-apple-dev:latest ...` updates from that tag, takes only signed images and goes back with `rouge-update back`. A version listed in `os/files/update/steps` is looked for as `rouge-apple-dev:<version>`, so it has to be published under this name too: `variant tag` stops otherwise.

Each kind of computer has a name of its own (D449): a signature covers the name and not the tag, so a Mac refuses a PC's image and a PC a Mac's. A name that is new on GHCR starts private. `variant tag` reads the image with no login before it moves a tag, and stops, saying what the organization's owner has to do; its failed job is then run again.

The image holds none of linux-firmware's `brcm/` and `cypress/`: a Mac's radios take the files that `rouge-apple-fwextract` reads from its own macOS partition.

The start in the virtual machine says that the image starts, and nothing about Apple's hardware.

## Starting it

On an Apple Silicon Mac, under QEMU with Apple's hypervisor (a real 16 KiB page granule):

```sh
os/tools/mac-vm make RUN_ID --artifact image-<name>-aarch64
os/tools/mac-vm start
os/tools/mac-vm ssh 'getconf PAGESIZE; systemctl --failed'
```

`make` seals the image again with throwaway keys made for the disk, installs it, and puts your SSH key on the disk ([mac-vm.md](mac-vm.md), [dev-image.md](dev-image.md)). The virtual machine is QEMU's `virt` machine, so your kernel also needs the virtio drivers there (listed as wanted in `kernel-required-options`).

On your own hardware, with your boot chain: the UKI is a normal EFI program for a UEFI loader. For a start without firmware, take the kernel and initramfs out of it and give the command line yourself ([another-kernel.md](another-kernel.md), "How the root is found").

## What it must pass

In our CI, on every build: its kernel element's own checks (for `pages16k`: 16 KiB pages and the release, as built); `kernel-check`; `variant-check`; `bootc container lint`; the initramfs guard; sealing with its digest check.

Not in CI for a variant's own build: starting it. The hosted arm64 runners have no KVM. (An earlier start of our aarch64 image under emulation there did not finish in 35 minutes, [spec 36](../../specs/36-page-sizes.md); the Mac's image, 16 KiB kernel, does start in the publishing run above.) So a start under the Mac's hypervisor, by you or by us, and your own tests on your hardware, are part of every change you bring. Say in your task what you started, and what it showed: the page size, no failed unit, the machine area open (needs a TPM: `mac-vm` gives the VM a software one), composefs with verity on.

## Not built yet

- Builds on push, and the variant in every run on `main`.
- Publishing any variant's image but the Mac's, and the Mac's by anything but a run started by hand.
- A replaced Mesa, a sign-in method in PAM: seams of ours, each to be designed with you.
- Boot pieces at installation (the selector, `machine` pieces and the first bundle): the seam above covers updates, rollbacks and starts.
- The Nvidia image in this form (it is still `oci/nvidia/`, an image element of its own, which works because Nvidia adds and replaces nothing).
