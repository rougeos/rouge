# Our OS in a VM on an Apple Silicon Mac

`os/tools/mac-vm` runs the aarch64 TEST image under QEMU with Apple's hypervisor (HVF), with a screen, a software TPM and SSH. Task T209; brick 2 of [the OS plan](../../specs/os-plan.md).

Needs on the Mac: Homebrew's `qemu` and `swtpm`, `gh` signed in, and an OrbStack Linux machine for the Linux-only steps (default `rouge-base`; another with `MAC_VM_ORB_MACHINE`). Those steps go through the shared lock `build/locks/heavy`.

## From nothing to a picture

```sh
os/tools/ci-wait latest                 # a green base run, for its id
os/tools/mac-vm make RUN_ID             # a machine of its image-aarch64: seconds once the sealed disk is there
os/tools/mac-vm make RUN_ID --artifact image-pages16k-aarch64   # a hardware variant's TEST image instead (hardware-variant.md)
os/tools/mac-vm start                   # about 16 s to a login, 18 s to SSH
os/tools/mac-vm ssh rouge-test-graphics start --software
os/tools/mac-vm ssh 'rouge-test-graphics client shm --seconds 20 &'
os/tools/mac-vm shot screen.png
os/tools/mac-vm stop
```

The first `make` of an image downloads the artifact (checked against GitHub's SHA-256 of it), seals it with throwaway TEST keys (made for this disk, inside the Linux machine, and deleted after sealing) and installs it with `make-disk-subvol` (32 GiB, `--size` to change). `disk.qcow2` is an APFS clone of that sealed disk ([below](#one-sealed-disk-for-each-image)). Everything of a machine is under the main checkout's gitignored `build/mac-vm/`: the disk, the firmware's variable store (`efivars.fd`), the software TPM (`tpm/`), the SSH key, the serial log. The machine area is sealed to that TPM: keep the three together; a new `make` starts all three again. `/home` is in memory in the TEST image; the machine area survives a stop and start.

A second VM beside the first (for another team or another test): set `MAC_VM_DIR` to another folder under `build/` and `MAC_VM_SSH_PORT` to another port, for `make` and for every later command. Each folder has its own disk, variable store, TPM state and key.

`start` options: `--memory MB` (default 4096), `--cpus N` (default 4), `--window`. SSH is on `127.0.0.1:2290` (`MAC_VM_SSH_PORT`), QMP on `build/mac-vm/qmp.sock`, the serial console on `build/mac-vm/serial.sock`, logged to `serial.log`. `make` writes the SSH public key (`build/mac-vm/ssh/id_ed25519.pub`, plus `--key FILE.pub`) to the disk's ESP, where the TEST/dev image takes it at every start ([dev-image.md](dev-image.md)), so `start` only waits for SSH; the host key is recorded in `build/mac-vm/known_hosts` and checked. Only with an image that lacks the dev door does `start` type the key on the serial console, and it says so.

## One sealed disk for each image

Sealing is the slow part of making a machine, and several agents often want machines of one image (task T1347). So `make` and `test-delivery` seal each image once:

- The sealed, never started disk is `build/mac-vm-disks/<name>.qcow2`, the name made from the artifact's digest (which covers the image, its architecture and the sealing tools), `--size`, and the content of the scripts that make the disk. A changed script, in any worktree, makes a disk of its own.
- A machine's `disk.qcow2` is a clone of it (`cp -c`: no space until the machine writes).
- What belongs to one machine is not in the shared disk. Its public keys are written into the clone, over 4 KiB of comment lines left for them on the ESP. The SSH key pair, the TPM state and the variable store are the machine's folder's, and the machine area, the SSH host key and the machine ID are made at the first start. The boot's random seed is removed from the ESP. No private key is in the shared disk: the sealing keys are deleted inside the Linux machine.
- The GPT, btrfs and FAT identifiers are the same in machines of one disk.
- Two `make`s of one disk at once: one seals, the other waits for it. A disk has its name only when it is whole.
- The 3 disks used last are kept, and up to 6 of those used in the last three hours; making another removes the rest and what cut off makes left. A machine's clone stays. `build/mac-vm-disks/` may be removed by hand when no `make` is running.
- `make` still asks GitHub for the run's artifact (two calls), also when the disk is there.

## The screen

The device is `virtio-gpu-pci` without GL, at 1280x800, with a USB keyboard and tablet. The image's `virtio_gpu` module drives it, and Mesa draws with llvmpipe (OpenGL ES 3.2, Vulkan through lavapipe). Measured on 2026-12-18 with run 50328970116: anvil on the screen, each test client (shm, egl, vulkan, wgpu on Vulkan and on OpenGL ES) at about 72 to 75 frames a second.

To see the screen yourself, in a QEMU window: `os/tools/mac-vm start --window` (QEMU's Cocoa display; SSH and `shot` work as usual). Not tried: agents open no window.

## What is not there

- **Secure Boot.** Homebrew's edk2 for aarch64 has no Secure Boot. The image is sealed and signed, but the firmware does not check it in this VM. Secure Boot on aarch64 is tested elsewhere, with Fedora's firmware under TCG (T195).
- **Accelerated graphics.** Homebrew's QEMU has no `virtio-gpu-gl-pci` and no OpenGL display, so there is no virgl or Venus with it. UTM's own QEMU (UTM 5.0.9) does have `virtio-gpu-gl-pci` (virgl, drawn through ANGLE on Metal) and Venus; our image has Mesa's virgl driver (`virtio_gpu_dri.so`), so OpenGL through virgl may work in UTM. Venus would also need Mesa's Venus Vulkan driver, which the image lacks (its Vulkan drivers are lavapipe and hardware ones). Not tried.
- **The saved variable store and another device order.** `efivars.fd` holds boot entries that name `start`'s PCI slots. A QEMU command line with the devices in another order may fall into the firmware's shell; start such a one with an empty 64 MiB store instead (as `test-graphics` does).
- **Sound, clipboard, shared folders, resizing the screen to a window.** None.
- Do not take a processor offline and online again inside this VM: under HVF the guest kernel panics as the processor comes back (`kernel BUG at arch/arm64/kernel/smp.c`, seen with kernel 7.4); emulated (`-accel tcg`) it works.

## Opening the same disk in UTM (written, not tried)

Stop the VM first (`os/tools/mac-vm stop`); two programs must never use the disk at once. UTM keeps its own copy of the disk if you import it; the copy then needs its own TPM state, so the machine area on it will not open with the TPM in `build/mac-vm/tpm` (and its first start in UTM makes the area again, empty).

1. Create a new virtual machine: **Virtualize**, **Other**, skip the ISO.
2. **System**: architecture ARM64 (aarch64), machine `virt`, 4 GiB of memory, 4 cores. Untick "Use Apple Virtualization": use the QEMU backend.
3. **QEMU**: UEFI boot on. **TPM 2.0** on (UTM's own software TPM).
4. **Drives**: delete the empty drive; import `build/mac-vm/disk.qcow2` as a VirtIO drive.
5. **Display**: `virtio-gpu-pci` (or `virtio-gpu-gl-pci` to try virgl, see above).
6. **Network**: Shared network, VirtIO card. To reach SSH from the Mac, add a port forward from 2290 to guest port 22 (emulated VLAN mode), or use the guest's address.
7. **Serial**: add a serial port to see the console, where root is logged in automatically; not needed for SSH with a disk made by `mac-vm make` (the key is on its ESP).

## Testing

The graphics VM test (`os/tests/integrity.py`, G1 and G2) runs on x86_64 in CI under KVM. GitHub's hosted arm64 runners have no KVM (checked 2026-12-18 on `ubuntu-24.04-arm`: no `/dev/kvm`, and the kernel logs "kvm: HYP mode not available"), so on aarch64 in CI it could only run under TCG, which did not finish a boot in 35 minutes (spec 08 section 6.2). On a Mac it runs against this tool's disk: `os/tools/mac-vm test-graphics` (with the VM stopped) boots a copy-on-write copy with a copy of the TPM state, runs `integrity.py`'s G1 and G2 unchanged except for the display device (`virtio-gpu-pci` for x86_64's `virtio-vga`) and writes `results.md` and the pictures to `build/mac-vm/test-graphics/`. On 2026-12-18 (run 50328970116), both passed in 2 min 35 s; every client and kmscube drew at 72 to 75 frames a second.

### A named test: `test ID`

`os/tools/mac-vm test ID [--memory MB]` (the VM stopped, and started once after `make`, so that its TPM state exists) runs one of `integrity.py`'s tests the same way, on a copy of the disk, and writes `results.md`, `results.json`, the serial log and the pictures to `MAC_VM_DIR/test-<id>/`. The tests it takes are those that boot the TEST disk alone with a screen: `G1` (G1 and G2; `test-graphics` is the same as `test G1`) and `G7` (G7 to G11: the play set, Files, the helper for system values, a sandboxed caller and the picture helper, task T519). `G37` (typing Korean and pinyin), `G53` (the file dialogs: an app's Open and Save answered by Files) and `NC1`, `NC2`, `NC4` and `NC12` (the cable under systemd-networkd; one start records several rows) run here too. The test's own temporary files and QMP socket are kept under that folder. Its VM holds no slot of the shared lock (`build/locks/heavy`): it counts against the 4096 MB that all virtual machines have together, and the test waits until there is room (the rule is in the tool's head). `make` also keeps `gh`'s download, a zip of several GB, under the VM's folder.

`test G7` needs nothing that `test G1` does not: the same 4 GiB and 4 processors, x86_64's `virtio-vga` given as `virtio-gpu-pci`, and inside the VM the Flatpak test repository that G10 makes (gpg, flatpak and the image's own bash and gdbus). None of its waits was changed for software rendering. On 2026-12-23, with the aarch64 TEST image of main's run 51227671453 (the desktop pinned to 0b640296), all four passed in 231 s:

- G7: every check. Each window was drawn by Mesa's llvmpipe (`gpu-software`; Messages under the shipped setting on the CPU). After the switch to the console and back, ours answered in 0.3 s.
- G8: every check, `gio mime` and both `gio open`s included.
- G9: the helper (1,842,792 bytes) links glibc and libgcc_s only. `power` gave the no-battery line. `sound` gave a value (`Dummy Output`, volume 1.0, not muted): this VM's PipeWire answers, where on x86_64 in CI the answer has been `noService`.
- G10: both refusals were `com.rougeos.Launch.Sandboxed`, from the Flatpak proxy's `app-flatpak-org.rouge.Test.Wayland-<n>.scope`. The bus's start was inactive 75 s after its refusal. The session's own `Activate` was taken. (The refusal of a sandboxed caller predates that pin; what aaa818af adds, `Stalled`, is not exercised by G10.)

### The apps' service: `test F14`

    os/tools/mac-vm make RUN_ID && os/tools/mac-vm test F14

F14 (what a person's own programs may ask of the apps' service, and Software's controller: one install, one update, one removal) is one row of the accounts test's part FP ([accounts.py](../tests/accounts.py)), which CI runs on x86_64 only. `test F14` runs that part whole, unchanged, against the disk of `make` (the VM never started since), so the other Flatpak rows (F1 to F37 but F4) come with it. Results in `MAC_VM_DIR/test-f14/results.md`. The machine takes 4096 MB, for about half an hour. The part also records its time rows (RT-FP, PT-FP), whose limits are the runners': on a busy Mac they fail (opening a key slot and the machine's start were over them on 2026-12-30), and the command then ends with status 1. Its last line gives F14's result by itself.

It differs from the runner's machine in three ways: there is no Secure Boot; a `virtio-gpu-pci` is named, as this machine type has no graphics device of its own; and where the guest gets no default route (QEMU 11.2 with `restrict=on` gives none) one that leads nowhere is set in the network's profile, as F14 tells "no network" from "a source is down" by it. The network stays cut off from the outside.

### An account's Trash: `test TR`

    os/tools/mac-vm make RUN_ID [--artifact image-pages16k-aarch64] && os/tools/mac-vm test TR

The accounts test's part TR (TR1 to TR5 and F21, T783) the same way as `test F14`: a new account's Trash, the move of an account from before it, and a power cut at each step of the move. CI runs it on x86_64 only. With a variant's image it runs on that kernel's page size.

### Our packaged apps: `test-delivery RUN_ID`

DL1 to DL5 ([app-delivery.md](app-delivery.md), "The tests") on arm64, from one `base` run's own two artifacts (T1313):

    os/tools/mac-vm test-delivery RUN_ID [--downloads DIR] [--memory MB] [--stock-platform] [--web RUN_ID] [--artifact NAME] [--apps RUN_ID]

- **`--web RUN_ID`** runs DL6 to DL8, the web engine ([web-engine-delivery.md](web-engine-delivery.md)), instead: with that run's `web-repo-aarch64` beside the image and app repository of the first. The two runs may differ, so read the commits it says. Results in `test-dl6/`.
- **`--artifact NAME`** takes another image of the run, a variant's (`image-pages16k-aarch64`); **`--apps RUN_ID`** takes the app repository of another run, for an image whose run has none.
- **`--stock-platform`** runs them on the stock Freedesktop Platform from Flathub, which the VM downloads ([app-delivery.md](app-delivery.md), "On the stock Platform").
- **It needs no `make` and no VM of yours.** It takes the image's [sealed disk](#one-sealed-disk-for-each-image) (downloading and sealing the image only when there is none), downloads the app repository, runs the tests and removes its disks. It uses its own folder, `build/mac-vm-delivery`, whatever `MAC_VM_DIR` says; the results stay in `test-dl1/` there. The disk has never started, so it gets an empty TPM, as in CI.
- **It says what is tested by what**, first and last, and in `test-dl1/commits.txt`: the commit of the image and of the app repository, the commit of the tests (this checkout), and by name each test script that differs between them.
- **It refuses two runs.** Both of the first run's artifacts must be of the run named, and of its commit, and their digests must be GitHub's. Kept downloads say in `run.json` which run they are of; those of another run, or without the file, are refused before anything is fetched.
- **`--downloads DIR`** keeps the downloads in DIR, or uses the ones there, which are only read. Without it they are removed at the end.
- **It takes a slot of the shared lock** only for its disks (sealing, the app repository's disk); its VM waits for room like `test`'s. One at a time: a second is refused.

On 2026-12-24, with run 51523003288 (commit 4f9997b20) and the tests of that day's main, DL1 to DL5 passed, the tests in 240 s. A run takes about 16 minutes from kept downloads when nothing makes it wait, and the image takes 8 more to download.
