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

Not checked: virtual media; screenshots with no web console open; the KVM's API across a KVM firmware update (automatic updates are on).

## Firmware setup (Dell)

- F2 during start-up enters setup; pressing it every 0.3 s from the restart works.
- The mouse does not work there. Tab moves through the menu, then through the page's controls; Shift+Tab goes backwards (from the first control it reaches Exit, Apply Changes, Load Defaults). Enter selects a radio button or presses a button; Space does nothing. After Apply Changes, focus returns to the menu. Escape leaves setup at once when nothing is pending.
- A screenshot fails with "Service Unavailable" while the machine has no video signal, for example during a restart.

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

- The network card must also be told to wake on a magic packet each time the OS starts: the card comes up with wake off, the image has no `ethtool`, and a `.link` file written under `/etc` on the machine is gone after a restart. Until the lab image carries a `.link` file with `WakeOnLan=magic`, Wake on LAN only works if wake was switched on by hand before the shutdown, so the plug is the way that can be relied on.
- Tested on 2026-12-14 from a shutdown started in the OS: a magic packet (wake switched on by hand first) had the OS answering in 51 s; a plug cycle of 20 s had it answering in 46 s, with all three settings unchanged afterwards.
- Order to try when the machine is off: Wake on LAN, then a plug cycle. Check these three settings after any event that went through a firmware screen; the firmware set `AcPwrRcvry` back to `Off` twice on 2026-12-14 after power was cut during firmware screens.
- Read all three before any planned shutdown. If `AcPwrRcvry` is not `On`, do not shut down.

KVM facts found on the way:

- The KVM can be restarted over SSH (`root`, the same password as its web interface, `reboot`); it is back in under a minute. Its USB state is in `/sys/class/udc/*/state` and its log in `/var/log/kvmd.log`.
- After a restart the KVM gives no picture until a client holds its stream open (`/api/ws?stream=1`); screenshots return "Service Unavailable" until then.
- `GET /api/atx` exists but reports `enabled: false`: no power-button control is attached.

## Care

- **Never cut power while firmware is on screen** (start-up, the boot menu, setup, diagnostics) or while it is saving settings. Cut power only while an operating system is running or the machine is off. On 2026-12-14 a cut at the firmware's boot menu left the machine reporting "Invalid configuration information" and then refusing to stay on after power returned; it needed someone at the machine. An experiment that needs a cut at any other moment is proposed to the orchestrator first.

- Screenshots can show private things on the machine. Keep them under `build/lab/`, which git ignores.
- The Security page in firmware setup has a switch that clears the TPM. Do not press Enter there without looking at a screenshot first.
