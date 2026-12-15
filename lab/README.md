# Test lab

A physical x86_64 machine for install tests, on the owner's network. It is reached three ways. Addresses and passwords are in the gitignored `.env` at the repo root and are never printed or committed.

| What | How | `.env` variables |
| --- | --- | --- |
| Screen, keyboard, mouse, virtual media | GL.iNet Comet PoE KVM, through its built-in API (PiKVM's kvmd; unofficial on this device) | `KVM_HOST`, `KVM_PASS` |
| Power | Tapo P110M smart plug | `PLUG_HOST`, `PLUG_USER`, `PLUG_PASS` |
| Shell | SSH, once an OS with our key is running | none |

The machine is an Alienware Aurora ACT1250: Core Ultra 9 285 (24 cores, AVX2, no AVX-512), 32 GB, GeForce RTX 5080, 1 TB NVMe, Realtek 2.5 GbE (`r8169`), Intel Wi-Fi 7 (`iwlwifi`), UEFI with Secure Boot (Dell and Microsoft keys) and a firmware TPM 2.0, suspend-to-idle only. A full inventory taken from its previous OS on 2026-12-14 is kept outside git, under `build/lab/station01-hw/`.

The owner approved wiping this machine's whole disk on 2026-12-14. That approval covers this machine only.

## Tools

- `lab/kvm.sh shot [name]` saves a screenshot under `build/lab/shots/` and prints its path.
- `lab/kvm.sh key K...` presses keys (names as in web `KeyboardEvent.code`: `Enter`, `Tab`, `F2`, `ArrowDown`). `down K` and `up K` hold and release one, for combinations.
- `lab/kvm.sh type TEXT` types text (US layout).
- `lab/kvm.sh click X Y` clicks at a pixel of a 2560x1440 screen.
- `lab/kvm.sh get PATH` and `post PATH` call the API directly.
- `lab/plug.sh state | watts | on | off | cycle [seconds]`.
- `lab/msd.sh state | upload NAME FILE[.zst] | attach NAME | detach | remove NAME`: the KVM's virtual media. `upload` streams a `.zst` disk image through zstd (the API needs the raw size up front: from `NAME.size` beside the file, or zstd's header); `attach` presents the image as a writable USB disk, not a CD-ROM.
- `lab/ssh.sh bootstrap` types, on the machine's screen, the commands that let the lab's SSH key in to our TEST image (which logs root in on tty1 but keeps `/root` and `/etc` in memory, so this is needed after every boot) and shows the address; write the address to `build/lab/host`. Then `lab/ssh.sh [CMD]` is a root shell. The key pair is under `build/lab/ssh/`.
- `lab/inventory.sh NAME` records what our image sees (devices, firmware messages, TPM, mounts) to `build/lab/results/`.
- `lab/install-nvme.sh DISK --wipe` copies the running image's disk (the virtual USB drive) to the internal disk and grows the root partition (spec 25). It is the clean-slate install, needed again whenever the disk layout changes.
- `lab/update.sh [IMAGE]` updates the installed system through bootc from the registry (default `ghcr.io/rougeos/rouge-lab:lab`), tries the new boot entry once, and gets the previous one back by itself if the new image does not come up; `lab/update.sh --status` reports the running image and the signer of the running UKI (spec 25).

The scripts take their own directory's `build/lab/`; from a git worktree, link `build/lab` to the main checkout's.

`plug.sh` runs python-kasa inside the OrbStack machine `rouge-base`, in `~/lab-venv-tpap`. The plug's firmware (1.4.4) speaks a newer protocol (TPAP) that the released python-kasa 0.13.0 does not; the venv holds upstream pull request 1592 at commit `a1e4120494ea`:

    python3 -m venv ~/lab-venv-tpap
    ~/lab-venv-tpap/bin/pip install "git+https://github.com/python-kasa/python-kasa@a1e4120494ea07c8c64e508ba4afca08f3ea0065"

Move to a release once one supports TPAP.

## Signing keys

Lab machines trust one long-lived set of TEST keys ([D133](../decisions/D133-lab-test-keys.md)). They sign test images only, and no product machine may trust them.

- `lab/keys/` holds the public certificates: `db.crt` (enroll this one in a lab machine's firmware `db` list, next to the factory entries), `module.crt` and `module.der` (written into the kernel), the two "next" certificates that are trusted but never sign, and `guid`, the owner GUID for our firmware entries.
- The private halves are the secrets `LAB_DB_KEY` and `LAB_MODULE_KEY` in the GitHub environment `lab-signing`, usable by jobs on `main` and `base/*`. A job writes them to `$RUNNER_TEMP` as `db.key` and `module.key` beside the certificates, calls `os/tools/seal-image`, and deletes them.
- `lab/make-lab-keys` made them. Rerun it only to replace the keys, which means enrolling again on every lab machine.

## What was checked on 2026-12-14

- KVM: reading state, screenshots, key presses, typing, mouse clicks in a running desktop. 28.8 GB free for virtual media.
- Plug: state and power draw (about 40 W idle at a login screen), off, on.
- Power cut and return: with the firmware's AC Recovery set to Power On (set that day), the machine started by itself and answered SSH 39 seconds after power came back.

Not checked: the KVM's API across a KVM firmware update (automatic updates are on).

## Virtual media (checked 2026-12-14)

- Out of the box this KVM's USB gadget had no mass-storage function: `GET /api/system/otg_functions` (GL.iNet's own endpoint, beside kvmd's) showed `start_cdrom: false` and `start_flash: false`, and kvmd's `/api/msd` reported its drive offline. `start_flash` exposes the KVM's whole storage partition as a USB stick (it showed as an empty 0 B "Glinet Flash Drive"), not an uploaded image. `start_cdrom: true` is the one that presents the image selected through `/api/msd`; with `set_params` `cdrom=0&rw=1` it appears as a writable USB disk ("UEFI Glinet Glinet Composite Device" in the F12 menu). It is now set that way. The function is set with `POST /api/system/otg_functions?start_cdrom=true` and the other flags.
- Upload: `/api/msd/write` needs the length up front; streaming a 12 GB raw image decompressed on the fly took about 8 minutes (28 MB/s).
- Dell's firmware adds the virtual drive to its boot sequence by itself when it appears, and drops it when it is detached. While it is attached, a plain restart may start it rather than the internal disk, whatever the F12 menu lists first: choose the entry in F12, and check `findmnt /sysroot` over SSH before detaching. Detaching the drive the system runs from pulls its root away (this happened twice on 2026-12-14; `echo b > /proc/sysrq-trigger` typed on the console restarts it without a power cut).
- When the KVM's keyboard is reported offline (`GET /api/hid`, `keyboard.online: false`) key presses go nowhere, and a HID reset (`/api/hid/reset`) did not bring it back. Posting the same `otg_functions` values again re-creates the USB gadget and did. The firmware only sees a USB device present at power-on, so after that a power cycle is needed for keys to work in firmware screens.
- The display goes to sleep when idle and screenshots then fail with "Service Unavailable"; a key press (`lab/kvm.sh key ShiftLeft`) wakes it.


## Firmware setup (Dell)

- F2 during start-up enters setup; pressing it every 0.3 s from the restart works.
- The mouse does not work there. Tab moves through the menu, then through the page's controls; Shift+Tab goes backwards (from the first control it reaches Exit, Apply Changes, Load Defaults). Enter selects a radio button or presses a button; Space does nothing. After Apply Changes, focus returns to the menu. Escape leaves setup at once when nothing is pending.
- A screenshot fails with "Service Unavailable" while the machine has no video signal, for example during a restart.
- Any change to the Secure Boot key lists or mode is followed, at the next start, by a "Dell Security Manager" screen that asks for a 4-digit code shown on screen to be typed within a countdown. If nobody types it, the firmware reverts the Secure Boot settings to factory defaults and restarts. Check that the KVM's keyboard is online before saving such a change, and be ready to type the code.
- F12 during start-up opens the one-time boot menu; ArrowDown and Enter choose an entry. Start pressing F12 (or F2) while `lab/plug.sh on` is still running: once the old system's boot loader or ours has started, it is too late.
- Rule (from 2026-12-14): never cut the power while firmware is on screen (POST, the boot menu, setup, diagnostics) or while the firmware is writing settings. Cut it only while an operating system is running or the machine is off. An experiment that needs a cut at another moment is proposed to the orchestrator first. The reason: a cut at the F12 menu, followed by more cuts while the KVM's keyboard was offline, ended with "Invalid configuration information - please run SETUP program" and a machine that no longer started when the power came back (spec 25).

## Care

- Screenshots can show private things on the machine. Keep them under `build/lab/`, which git ignores.
- The Security page in firmware setup has a switch that clears the TPM. Do not press Enter there without looking at a screenshot first.
