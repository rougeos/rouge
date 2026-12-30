# Test lab

A physical x86_64 machine for install tests, on the owner's network. It is reached three ways. Addresses and passwords are in the gitignored `.env` at the repo root and are never printed or committed.

| What | How | `.env` variables |
| --- | --- | --- |
| Screen, keyboard, mouse, virtual media | GL.iNet Comet PoE KVM, through its built-in API (PiKVM's kvmd; unofficial on this device) | `KVM_HOST`, `KVM_PASS` |
| Power | Tapo P110M smart plug | `PLUG_HOST`, `PLUG_USER`, `PLUG_PASS` |
| Shell | SSH, once an OS with our key is running | none |

The machine is an Alienware Aurora ACT1250: Core Ultra 9 285 (24 cores, AVX2, no AVX-512), 32 GB, GeForce RTX 5080, 1 TB NVMe, Realtek 2.5 GbE (`r8169`), Intel Wi-Fi 7 (`iwlwifi`), UEFI with Secure Boot (Dell and Microsoft keys) and a firmware TPM 2.0, suspend-to-idle only. A full inventory taken from its previous OS on 2026-12-14 is kept outside git, under `build/lab/station01-hw/`.

The owner approved wiping this machine's whole disk on 2026-12-14. That approval covers this machine only.

## Who uses it

One at a time, in slots agreed by message (task T678). The OS coordinator holds the machine: updates, restarts, the KVM, the plug, firmware, and anything as root. The Flatpak coordinator, which packages apps in another repository, tests them here over SSH as the test account (owner, 2026-12-23: "Yes, I vouch for flatpak-coordinator."). Its key runs commands as that account and nothing else; the key is put back by hand after a restart. No other agent uses the machine without the owner's word.

## Tools

- `lab/graphics-test.sh [NAME]` checks graphics on the machine's real screen with the TEST image's tools, in about four minutes, and leaves it as it found it ([spec 28](../specs/28-hardware-profiles.md) section 10.7).
- `lab/smooth.sh` measures how evenly the desktop draws and how late the compositor's thread runs under load, with and without one lever of the base system at a time (task T274). About six minutes; it undoes what it changes. With `--longest` it measures instead how long the drawing thread runs without sleeping, and whether the sound services are real time (about two minutes).
- `lab/sleep-soak.sh` runs cycles of suspend-to-idle, stops at the first the machine does not come back from, and recovers nothing by itself ([spec 22](../specs/22-sleep-and-power.md) section 11.7; "Working unattended", below).
- `lab/kvm.sh shot [name]` saves a screenshot under `build/lab/shots/` and prints its path.
- `lab/kvm.sh key K...` presses keys (names as in web `KeyboardEvent.code`: `Enter`, `Tab`, `F2`, `ArrowDown`). `down K` and `up K` hold and release one, for combinations.
- `lab/kvm.sh type TEXT` types text (US layout).
- `lab/kvm.sh click X Y` clicks at a pixel of a 2560x1440 screen.
- `lab/kvm.sh get PATH` and `post PATH` call the API directly.
- `lab/plug.sh state | watts | on | off | cycle [seconds]`.
- `lab/msd.sh state | upload NAME FILE[.zst] | attach NAME | detach | remove NAME`: the KVM's virtual media. `upload` streams a `.zst` disk image through zstd (the API needs the raw size up front: from `NAME.size` beside the file, or zstd's header); `attach` presents the image as a writable USB disk, not a CD-ROM.
- `lab/ssh.sh [CMD]` is a root shell over SSH; the key pair is under `build/lab/ssh/` and the machine's host key is recorded in `build/lab/known_hosts` at the first connection, then checked. Since the dev image (T216, [os/docs/dev-image.md](../os/docs/dev-image.md)) the machine takes the lab's public key from its ESP at every start and keeps its host key in the machine area, so nothing is typed after a restart: `lab/ssh.sh install-key` writes the key to the ESP once per disk, and `lab/ssh.sh forget` drops a recorded host key after a new disk or a cleared TPM. The fallback, for an image or a disk without the key: `lab/ssh.sh bootstrap` types, on the machine's screen, the commands that let the key in and start sshd, and shows the address; write the address to `build/lab/host`.
- `lab/inventory.sh NAME` records what our image sees (devices, firmware messages, TPM, mounts) to `build/lab/results/`.
- `lab/install-nvme.sh DISK --wipe` copies the running image's disk (the virtual USB drive) to the internal disk and grows the root partition (spec 25). It is the clean-slate install, needed again whenever the disk layout changes.
- `lab/stock-platform.sh RUN_ID` installs the TEST app of a base run on the stock Freedesktop Platform from Flathub, in a throwaway account, checks it and Files' trial (task T1017, [os/docs/app-delivery.md](../os/docs/app-delivery.md)), and leaves nothing on the machine.
- `lab/gpu-container.sh` checks the graphics card in a person's own container (task T1562, [spec 37](../specs/37-containers.md)): `nvidia-smi`, a CUDA kernel, drawing with EGL and Vulkan, video. It needs an image with Nvidia's driver and `rouge-gpu-cdi`, makes a throwaway account, wipes it, and leaves nothing on the machine.
- `lab/person-times.sh` prints one line each for the sign-in, the sign-out, the restart, the shut-down and the start (task T1136), to set beside the test machines' (`os/tests/person_times.py`). It makes a throwaway account, wipes it, and restarts the machine once; it refuses when an update is staged or a USB disk is attached.
- `lab/wifi-card.sh` checks the Wi-Fi helper under its own user (task T2201) with the machine's own card, in about two minutes: whether it finds the networks that it finds without our settings. It joins nothing, puts everything back and prints counts, never a name.
- `lab/wake.sh` starts the machine from shutdown with a Wake-on-LAN magic packet (see "Starting the machine without a person").
- `lab/find.sh [--write]` says whether the machine still answers at the address in `build/lab/host` (`same`, `other` or `none`): it looks from the KVM for the hardware address in `build/lab/mac`. `lab/update.sh` asks it before it cuts the power, so that a machine that only got another address is left running.
- `lab/update.sh [IMAGE]` updates the installed system through bootc from the registry (default `ghcr.io/rougeos/rouge-dev:latest`; a build not yet on `main` by name, `ghcr.io/rougeos/rouge-lab:<commit>`), tries the new boot entry once, and gets the previous one back by itself if the new image does not come up; `lab/update.sh --status` reports the running image and the signer of the running UKI (spec 25).

The scripts take their own directory's `build/lab/`; from a git worktree, link `build/lab` to the main checkout's.

`plug.sh` runs python-kasa inside the OrbStack machine `rouge-base`, in `~/lab-venv-tpap`. The plug's firmware (1.4.4) speaks a newer protocol (TPAP) that the released python-kasa 0.13.0 does not; the venv holds upstream pull request 1592 at commit `a1e4120494ea`:

    python3 -m venv ~/lab-venv-tpap
    ~/lab-venv-tpap/bin/pip install "git+https://github.com/python-kasa/python-kasa@a1e4120494ea07c8c64e508ba4afca08f3ea0065"

Move to a release once one supports TPAP.

**The plug tool stops working when the Mac sleeps** (found 2026-12-15). OrbStack freezes its Linux machines when the Mac goes to sleep and thaws them only on a full wake, not on the short background wakes macOS makes by itself. While frozen, `plug.sh`, `docker` and every `orbctl run` hang without an error, and so does any local build. For five hours on 2026-12-15 the lab had no power control for this reason, unnoticed.

- Check: the last `msg=sleep` or `msg=wake` line in OrbStack's own log, and whether `orbctl run` answers within a few seconds.
- Way out: `caffeinate -u -t 8` brings the Mac fully awake, and OrbStack thaws within seconds.
- While lab or local build work is going on, hold the Mac awake with `caffeinate -i -s -t <seconds>` (a temporary hold that ends by itself; it changes no setting).
- Before any lab step that relies on the plug as the way back, check that `plug.sh watts` answers.
- Open: the plug tool should not depend on a machine that sleeps (Q132).

## Signing keys

These are the keys of the development version of the system, not the bench's own: lab machines trust one long-lived set of TEST keys ([D133](../decisions/D133-lab-test-keys.md)). They sign test images only, and no product machine may trust them.

- [`os/files/image-policy/keys/`](../os/files/image-policy/keys/) holds the public certificates: `offline-1.crt` and `offline-2.crt` (the two roots; enroll both in a lab machine's firmware `db` list, next to the factory entries), `image-1.crt` and `image-2.crt` (the roots of images' signatures, never enrolled), `KEK.crt` (checks a withdrawal notice), `db.crt` (the generation that signs, issued by a root), `module.crt` and `module.der` (written into the kernel), `module-trust-next.der` (trusted, never signs), and `guid`, the owner GUID for our firmware entries.
- The roots are locked files that only the owner holds ([os/docs/dev-keys.md](../os/docs/dev-keys.md); D440, T2294). The signing keys are the secrets `DEV_DB_KEY_N` and `DEV_MODULE_KEY_N` (N: `keys/generation`) in the GitHub environment `dev-boot-signing`, usable by jobs on `main` and `base/*`. A job writes them to `$RUNNER_TEMP` as `db.key` and `module.key` beside the certificates, calls `os/tools/seal-image`, and deletes them.
- The bench's own setting of the job `dev-seal` is the repository variable `LAB_SSH_AUTHORIZED_KEYS` (public keys, one a line): the lab disk that the job makes carries them. It is not set today.
- `os/tools/dev-keys` makes them. A new `db` key from the same roots needs no enrolling again; new roots do, on every lab machine.

## What was checked on 2026-12-14

- KVM: reading state, screenshots, key presses, typing, mouse clicks in a running desktop. 28.8 GB free for virtual media.
- Plug: state and power draw (about 40 W idle at a login screen), off, on.
- Power cut and return: with the firmware's AC Recovery set to Power On (set that day), the machine started by itself and answered SSH 39 seconds after power came back.

Not checked: the KVM's API across a KVM firmware update (automatic updates are on).

## Virtual media (checked 2026-12-14)

- Out of the box this KVM's USB gadget had no mass-storage function: `GET /api/system/otg_functions` (GL.iNet's own endpoint, beside kvmd's) showed `start_cdrom: false` and `start_flash: false`, and kvmd's `/api/msd` reported its drive offline. `start_flash` exposes the KVM's whole storage partition as a USB stick (it showed as an empty 0 B "Glinet Flash Drive"), not an uploaded image. `start_cdrom: true` is the one that presents the image selected through `/api/msd`; with `set_params` `cdrom=0&rw=1` it appears as a writable USB disk ("UEFI Glinet Glinet Composite Device" in the F12 menu). It is now set that way. The function is set with `POST /api/system/otg_functions?start_cdrom=true` and the other flags.
- Upload: `/api/msd/write` needs the length up front; streaming a 12 GB raw image decompressed on the fly took about 8 minutes (28 MB/s).
- Dell's firmware adds the virtual drive to its boot sequence by itself when it appears, and drops it when it is detached. While it is attached, a plain restart may start it rather than the internal disk, whatever the F12 menu lists first: choose the entry in F12, and check `findmnt /sysroot` over SSH before detaching. Detaching the drive the system runs from pulls its root away (this happened twice on 2026-12-14; `echo b > /proc/sysrq-trigger` typed on the console restarts it without a power cut).
- Checked again 2026-12-21, installing from the published dev disk (T214): `start_cdrom` was back to `false` (the drive attached and nothing appeared on the machine); posting the `otg_functions` values with `start_cdrom=true` brought it back, and the attached image showed up on the running system as a removable disk, `sda`.
- The Mac's link to the lab's network is not to be counted on for a disk: 2 MB/s on 2026-12-21 (28 MB/s on 2026-12-14), so an upload of 12 GB would have taken 93 minutes. The machine itself reaches the internet at 38 MB/s. So a new disk for the virtual drive is written by the machine: attach the stored image (writable), then on the running system download the published `.raw.zst`, check its `.sha256`, and `zstd -d -c FILE | dd of=/dev/disk/by-id/usb-... bs=4M conv=fsync,nocreat` (47 s to download, 6 minutes to write), as section 4 of [os/docs/install.md](../os/docs/install.md) tells anyone to do. What is written this way is the KVM's stored image.
- Which entry the firmware starts next can be set from the running system, with no firmware screen: write the entry's number to the `BootNext` variable (`printf '\007\000\000\000\004\000' > /sys/firmware/efi/efivars/BootNext-8be4df61-93ca-11d2-aa0d-00e098032b8c` for entry 0004; the first four bytes are the variable's attributes), then restart. It holds for one start. The entries and their order are in `BootOrder` and `Boot0000`… in the same folder. After the internal disk was wiped by an install, this firmware put the virtual drive first in its order by itself, so the first restart started the stick again: `BootNext` to the disk's entry, see the installed system run from the disk (`findmnt /sysroot`), then detach.
- Since 2026-12-21 the stored image `rouge-lab1.img` is the published dev disk of that day (`main` at 304bb097), with the lab's public key on its ESP, and the internal disk was installed from it with `rouge-install`, as the guide says, in 32 s. The machine follows `ghcr.io/rougeos/rouge-dev:latest` since then; `lab/update.sh` with no argument updates it from that name.
- When the KVM's keyboard is reported offline (`GET /api/hid`, `keyboard.online: false`) key presses go nowhere, and a HID reset (`/api/hid/reset`) did not bring it back. Posting the same `otg_functions` values again re-creates the USB gadget and did. The firmware only sees a USB device present at power-on, so after that a power cycle is needed for keys to work in firmware screens.
- The display goes to sleep when idle and screenshots then fail with "Service Unavailable"; a key press (`lab/kvm.sh key ShiftLeft`) wakes it.


## Firmware setup (Dell)

- F2 during start-up enters setup; pressing it every 0.3 s from the restart works.
- The mouse does not work there. Tab moves through the menu, then through the page's controls; Shift+Tab goes backwards (from the first control it reaches Exit, Apply Changes, Load Defaults). Enter selects a radio button or presses a button; Space does nothing. After Apply Changes, focus returns to the menu. Escape leaves setup at once when nothing is pending.
- A screenshot fails with "Service Unavailable" while the machine has no video signal, for example during a restart.
- Any change to the Secure Boot key lists or mode is followed, at the next start, by a "Dell Security Manager" screen that asks for a 4-digit code shown on screen to be typed within a countdown. If nobody types it, the firmware reverts the Secure Boot settings to factory defaults and restarts. Check that the KVM's keyboard is online before saving such a change, and be ready to type the code.
- F12 during start-up opens the one-time boot menu; ArrowDown and Enter choose an entry. Start pressing F12 (or F2) while `lab/plug.sh on` is still running: once the old system's boot loader or ours has started, it is too late.
- Rule (from 2026-12-14): never cut the power while firmware is on screen (POST, the boot menu, setup, diagnostics) or while the firmware is writing settings. Cut it only while an operating system is running or the machine is off. An experiment that needs a cut at another moment is proposed to the orchestrator first. The reason: a cut at the F12 menu, followed by more cuts while the KVM's keyboard was offline, ended with "Invalid configuration information - please run SETUP program" and a machine that no longer started when the power came back (spec 25).

## Working unattended

Nobody is next to the machine. Every step must have a way back that needs no person.

- **Change firmware settings from the running OS**, through the firmware-attributes interface (`dell-wmi-sysman` on the Dell), not through the firmware's screens.
- **The KVM's keyboard is not reliable in firmware.** On 2026-12-14 the firmware stopped seeing it after most restarts that went through firmware. Do not start anything that will need a key press at a firmware screen (setup, a boot menu, a confirmation prompt) unless the keyboard has just been shown to work across two restarts into setup and out again.
- **Changes to the Secure Boot key lists need a person at the machine.** The firmware asks for a code typed at the keyboard within a countdown, and reverts Secure Boot to factory settings if it does not get it. This is by design and will be true of other makers' machines in some form. Do it once, when a machine is set up, with someone on site.
- **Restart from the OS.** Use the plug only for a hung OS or a test that needs a power cut.
- If a step could leave the machine unable to boot our OS (Secure Boot state, boot order, the boot partition), say what brings it back without a person before doing it. If nothing does, it waits for a site visit.

## What went wrong on 2026-12-14, and what it taught

The machine was left unable to start twice in one day, and the owner had to press its power button each time. The owner's rule since: agents must not need that.

- **A change to the Secure Boot key lists was started with nobody at the machine.** Dell's firmware then asks for a code typed within a countdown, and when it does not get one it reverts Secure Boot to factory settings and stops at a "Dell Security Manager" screen that waits for F2 on every start.
- **On that screen the firmware detects the KVM's keyboard but does not read keys from it** (the KVM's log says "HID-keyboard is busy/unplugged"). Re-creating the KVM's USB device and restarting the KVM do not change this.
- **Power was cut twice while a firmware screen was showing.** Each time the machine afterwards started for a few seconds on power return and switched itself off, as if "power on after a power cut" were Off, until the power button was pressed. Wake on LAN was disabled and did nothing.

How it ended: the owner pressed F2 on a keyboard plugged into the machine, which the "Press F2" screen did read. Setup then showed Secure Boot already off; nothing was changed there, and our OS started from its disk. So that screen reads an ordinary keyboard and not the KVM's.

The likely reason, found afterwards: a known defect in the KVM's firmware (RM1PE, V1.10.3 release1). It announces its USB device with class `0xEF/02/01` (miscellaneous, interface association) whatever functions are enabled, and some firmware screens ignore a keyboard on such a device while a keyboard plugged in directly works. It is reported in the maker's issue tracker (`gl-inet/glkvm` issue 147) and on its forum (thread 72227, with the workaround). The workaround is installed on the lab's KVM since 2026-12-14: `/etc/kvmd/user/scripts/S90usb-class-fix.sh` sets the class to `0/0/0` at each start of the KVM; delete the file and restart the KVM to undo. Checked after it: the class reads `0x00` after a KVM restart, and the keyboard and mouse work under our OS. **Not checked:** that the Dell Security Manager screens now read the KVM's keys. That can only be seen on those screens, which appear after a Secure Boot key change, so it waits for a moment when someone is near the machine.

## Starting the machine without a person (set and tested 2026-12-14)

Three firmware settings, all set from the running OS through `/sys/class/firmware-attributes/dell-wmi-sysman/attributes/<name>/current_value`, and all in effect after one restart from the OS:

| Setting | Value | Why |
| --- | --- | --- |
| `AcPwrRcvry` | `On` | The machine starts when power returns, so the plug can start it. |
| `DeepSleepCtrl` | `Disabled` | It was `S4AndS5`, which removes standby power when the machine is off (0 W at the plug) and so makes Wake on LAN impossible. |
| `WakeOnLan` | `LanOnly` | A magic packet starts the machine from shutdown. |

- The network card must also be told to wake on a magic packet each time the OS starts: the card comes up with wake off and the image has no `ethtool`. The lab image does it since commit `4d60724` (`os/files/test/wake-on-lan.link`, `WakeOnLan=magic` for the `r8169` card, default naming kept). `lab/wake.sh` sends the packet; it reads the card's MAC address from `build/lab/mac` (not tracked).
- Tested on 2026-12-14 with that image, nothing done by hand: shutdown from the OS (3.2 W at the plug), magic packet, machine answering ping 31 s later, our OS `running`, the three settings unchanged.
- Tested on 2026-12-14 from a shutdown started in the OS: a magic packet (wake switched on by hand first) had the OS answering in 51 s; a plug cycle of 20 s had it answering in 46 s, with all three settings unchanged afterwards.
- Order to try when the machine is off: Wake on LAN, then a plug cycle. Check these three settings after any event that went through a firmware screen; the firmware set `AcPwrRcvry` back to `Off` twice on 2026-12-14 after power was cut during firmware screens.
- Read all three before any planned shutdown. If `AcPwrRcvry` is not `On`, do not shut down.

KVM facts found on the way:

- The KVM can be restarted over SSH (`root`, the same password as its web interface, `reboot`); it is back in under a minute. Its USB state is in `/sys/class/udc/*/state` and its log in `/var/log/kvmd.log`.
- The KVM gives no picture unless a client holds its stream open (`/api/ws?stream=1`); screenshots return "Service Unavailable" otherwise. `kvm.sh shot` handles this: when a snapshot is not an image it starts `lab/kvm-view.py`, which watches the stream for 15 minutes, and tries again.
- `GET /api/atx` exists but reports `enabled: false`: no power-button control is attached.

## The machine's time

The machine is shared between workstreams, and no test may hold it for long. The owner, on 2026-12-15: "we're going to need that machine for more things, so you can't plan more long 70min tests like that. Find other ways to debug the problem."

- A test takes a few minutes, ten at most, and runs when nothing else needs the machine. A long soak is not a way to look for a rare fault.
- A rare fault is caught by evidence that is always on, not by waiting for it: the kernel's suspend watchdog and the crash log that survives a restart (spec 22), so that any sleep in any other test that goes wrong leaves a record.
- Before the power is cut on a hung machine, write down what can be seen from outside: the plug's power draw, whether the KVM has a video signal, whether the machine answers on the network, and the state of the KVM's USB link. The power cut destroys the rest.
- Questions that do not need the machine (known faults of a driver, reading kernel code, tests in a VM) are answered away from it.

## Care

- **Never cut power while firmware is on screen** (start-up, the boot menu, setup, diagnostics) or while it is saving settings. Cut power only while an operating system is running or the machine is off. On 2026-12-14 a cut at the firmware's boot menu left the machine reporting "Invalid configuration information" and then refusing to stay on after power returned; it needed someone at the machine. An experiment that needs a cut at any other moment is proposed to the orchestrator first.

- Screenshots can show private things on the machine. Keep them under `build/lab/`, which git ignores.
- The Security page in firmware setup has a switch that clears the TPM. Do not press Enter there without looking at a screenshot first.
