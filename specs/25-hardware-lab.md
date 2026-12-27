# 25 — The hardware lab: our image on a physical machine

**Status: week five, 2026-12-14.** First run on real hardware. The parts done, verified and not done are listed in section 12.

This is the record of the first time our image ran on real hardware rather than in QEMU (tracker Q124). It was written by a delegated agent on the `base/week5` branch. Nothing here changes a decision. Section 10 lists the choices made on the owner's behalf, section 11 the questions for the owner, and section 13 the proposed edits to other specs.

## 1. The machine and how it is reached

The machine, the KVM and the smart plug are described in [lab/README.md](../lab/README.md):

- **Machine:** an Alienware Aurora ACT1250 desktop.
  - Core Ultra 9 285, 32 GB, GeForce RTX 5080.
  - 1 TB KIOXIA BG6 NVMe disk.
  - Realtek Killer E3000 2.5 GbE, Intel BE200 Wi-Fi 7 and Bluetooth.
  - Dell firmware 1.12.0, with Secure Boot and an Intel firmware TPM 2.0 (PTT).
- **How it is driven:** only through the KVM (screen, keyboard, virtual USB media) and the plug (power), plus SSH once our image runs. Nobody is on site.

Scripts in `lab/`, run from the owner's Mac:

| Script | What it does |
| --- | --- |
| `msd.sh` | The KVM's virtual media |
| `ssh.sh` | Puts the lab's SSH key into the running TEST image by typing through the KVM; then a root shell |
| `inventory.sh` | A read-only record of what our image sees |
| `install-nvme.sh` | The clean-slate install onto the internal disk |
| `update.sh` | Updates through bootc from the registry |
| `wake.sh` | Wake on LAN from shutdown |

## 2. The lab disk and the lab image

### 2.1 Where they come from

`lab.yml` is called by `base.yml` after every build pushed to `main` with our kernel (during week five, to `base/week5`), or when `base.yml` is run by hand with `lab-disk=true`. It takes the run's TEST image and does the following:

1. Seals the image with the lab's long-lived test keys (D133).
2. Seals it a second time, to check that sealing with a fixed key is deterministic.
3. Checks that no lab private key is inside the sealed image (section 2.3).
4. Installs it with `os/tools/make-disk-subvol` into a 12 GB raw disk in the D101 layout.
5. Publishes two things:
   - The disk, compressed with zstd: artifact `lab-disk-x86_64`, kept 7 days, with the db certificate as PEM, DER and an EFI signature list.
   - The same sealed image in the registry as `ghcr.io/rougeos/rouge-lab`, tagged by commit as soon as it exists, and with the moving tag `lab`. The moving tag is moved by the run's last job, to the very image the run pushed, only when every image, lint, integrity, updates, accounts and lab job of a run of `main` has passed (a skipped or cancelled job is not a pass), and only when every commit that holds the tag is older in `main`'s history; anything that cannot be read for certain stops the job and moves nothing (`os/tools/lab-tag`, with a self-test in the lint job; T214). A disk made by the lab job follows a name it can pull from its first start: on `main` the TEST/dev image's moving tag, `rouge-dev:latest`, whose x86_64 image is this one, signed (section 6.3); on a work branch its own commit's tag under `rouge-lab`. It is never published under the product name.

`lab.yml` is the only job that names the `lab-signing` environment; the integrity and repro jobs keep their per-run throwaway keys.

How the private keys are handled:
- They are written from the environment's secrets into the job's temporary directory with mode 600.
- They are checked against the committed certificates, by the hash of the public key.
- They are deleted after sealing, in a step that always runs and fails if a key file is left.
- The registry push uses the job's own `GITHUB_TOKEN`, with `packages: write` on that job only.

The first attempt failed: the environment's secrets arrived empty in the called workflow. A reusable workflow gets them only when the caller passes secrets on (`secrets: inherit` on the `lab` job in `base.yml`). The step now stops with a clear message if they are empty.

The first lab disk was made before D133, inside the integrity job of base run 49407424231, sealed with that run's throwaway test key. Milestones 2 to 4 used it.

### 2.2 What changed in the TEST image for the lab

- **Automatic login on the screen.** The TEST image now also logs root in on the virtual consoles (`getty@.service.d/50-rouge-test-autologin.conf`, element `test/autologin.bst`), not only on the serial console. The machine has no serial console we can reach. Without this change the screen shows a login prompt for a root account that has no password.
- **No serial login where there is no UART.** The command line names `ttyS0`, and the kernel registers that legacy port even on a board with no UART behind it (port type 0, "unknown"), as here. The serial login then failed and was restarted every ten seconds, for ever. The TEST image now skips it on such a port, with an `ExecCondition` on `/sys/class/tty/<port>/type`. QEMU's port is a 16550A and keeps its login.
- **Wake on LAN for the lab desktop.** `test/autologin.bst` installs `50-rouge-test-wake-on-lan.link`. It matches the `r8169` driver only, copies the naming and MAC policies of systemd's `99-default.link`, and sets `WakeOnLan=magic`. The card otherwise comes up with wake off, and the image has no `ethtool`.
- The product image is unchanged.

### 2.3 What the public `rouge-lab` image holds

The owner approved making `ghcr.io/rougeos/rouge-lab` public on 2026-12-14, so that the lab machine pulls it without a credential.

The image is the TEST image, sealed. It holds:
- freedesktop-sdk's components and our own elements, all built from this public repository;
- a root account without a password and automatic root login on the consoles. These are the TEST image's properties, and the reason it must never be installed outside the lab;
- the lab's public certificates (the module certificate in the kernel, the db certificate's signatures on the boot files).

It holds no private key, no token, no host name or address of the lab, no SSH key and no personal detail. The lab's SSH key is put in at run time through the KVM and lives in memory only. The CI job checks for the lab private keys before the push: it searches every file of the sealed image for a line of each key and fails if one is found. It also lists any file holding a private key of any kind (`report-lab-x86_64`, `image-private-key-files.txt`).

## 3. Booting from the KVM's virtual media (milestone 2)

**Getting the virtual media to work.** This KVM's USB gadget had no mass-storage function at first. GL.iNet's own setting `start_cdrom` presents the image selected through kvmd's `/api/msd`. With `cdrom=0 rw=1` that image appears as a writable USB disk. The details are in lab/README.md.

Uploading the 12 GB raw disk, decompressed on the fly, took about 8 minutes (28 MB/s).

**Secure Boot on, factory keys only (inferred):** the firmware refused the USB entry without any message and fell into Dell SupportAssist diagnostics. That is expected: our test signature is not in the factory db. Screenshots: `m2-sbon-*`.

**Secure Boot off (verified):** the image boots from the virtual USB drive.
- systemd-boot's menu does not show (timeout 0).
- Kernel and systemd messages appear on the screen. The firmware framebuffer is used first, then nouveau takes over.
- Root is logged in on tty1.
- The wired network comes up by DHCP.
- SSH works after `lab/ssh.sh bootstrap`.
- Firmware to `graphical.target`: 1 min 22 s on that first boot. The firmware's own share was 54 s, which includes SupportAssist's first pass.

## 4. Installing onto the internal disk (milestone 4)

`lab/install-nvme.sh /dev/nvme0n1 --wipe` runs over SSH while the machine runs our image from the virtual drive. It does the following:

1. Wipes the NVMe (`wipefs`, `blkdiscard`).
2. Copies the 12 GB disk with `dd`: 300 s, about 43 MB/s, probably limited by the KVM's USB link (inferred).
3. Moves the backup GPT to the end of the disk.
4. Gives the disk and both partitions new identifiers.
5. Grows the root partition to the end of the disk (952.9 GB).
6. Gives btrfs a new filesystem identifier, so the copy never clashes with the virtual drive it came from.
7. Grows btrfs to the partition.

It was rehearsed first in QEMU, from an emulated USB disk to an emulated NVMe disk.

Verified results:
- After detaching the virtual drive, the firmware started systemd-boot from the NVMe through the fallback path `EFI/BOOT/BOOTX64.EFI`. No boot entry was written.
- `/sysroot` is `nvme0n1p2[/@os]`.
- Firmware to `graphical.target`: 21 s, of which the firmware takes 9 s.
- A power cut through the plug (15 s off) with nobody at the keyboard: the machine came back to a running system on its own, on the network 28 s after power returned. Firmware AC Recovery was then set to Power On.
- The machine ID derived from the TPM was the same on every boot: from USB, from the NVMe, and after power cuts.

**What a real installer needs, from this experience:**
- It should write the image to the target with bootc (`bootc install to-disk` or our own `make-disk-subvol`), not copy a running disk. The copy is a lab shortcut.
- It should create fresh identifiers, size the root to the disk, and write a firmware boot entry for systemd-boot. Today the machine relies on the fallback path.
- It must not leave the install medium attached and bootable. Section 9.2 shows what happens when the machine boots from it by accident.
- An installer that offers Secure Boot must also enroll our db certificate (section 5).

## 5. Secure Boot with the lab certificate (milestone 5): parked

**Not done.** The machine runs with Secure Boot off. The integrity checks that need Secure Boot on were not run on hardware:
- Secure Boot state;
- an unsigned or tampered UKI refused;
- the boot loader's options refused;
- the UKI's signer as the firmware enforces it.

What was verified with Secure Boot off is in section 12.

### 5.1 What was done, step by step

1. **The lab disk.** Run 49431276848, commit `57acad4`, sealed with the lab key. It was installed on the NVMe with `lab/install-nvme.sh`.
   - Our OS reports both the UKI and systemd-boot as signed by `CN=Rouge LAB TEST db - DO NOT TRUST`, SHA-256 fingerprint `11:7E:5E:DB:…:B1:2C`. This is `lab/keys/db.crt`. Read with `lab/update.sh --status`, which parses each file's Authenticode signature on the machine.
   - Two seals of the same input with the lab key gave the same composefs digest and the same signed files (`seal-determinism.txt` in the run's report).
2. **The factory key lists were checked.** PK, KEK, db and dbx, read from the running OS, were byte-identical to the copies saved before any change.
3. **The certificate was put on the ESP.** The internal disk's ESP received the public certificate in three forms, under `/LABKEYS/`:
   - `DB.CER` (DER);
   - `DB.ESL` (an EFI signature list with the lab's owner GUID);
   - `DB.CRT` (PEM).
   Their SHA-256 values matched the CI artifact.
4. **The append, in firmware setup.** Setup (F2) → Boot Configuration → Expert Key Management:
   - Enable Custom Mode: ON, confirmed;
   - Select Key Database: **db**;
   - **Append from File**. The firmware's file explorer lists the ESP as `EFI-SYSTEM`; it went to `LABKEYS`, then `DB.CER`, then Submit.
   - PK, KEK and dbx were not touched, and Secure Boot was still off.
   - On leaving setup, "Do you want to save changes?": Yes.
5. **The firmware asked for a code at the next start.**
   - The screen reads "Dell Security Manager: A BIOS setup change was made to the Secure Boot configuration. Please accept the changes! If the changes are not accepted within the time remaining, the secure boot settings will be reverted to factory defaults, and the system will reboot." It shows a 4-digit code to type, with a countdown.
   - The KVM's keyboard was not seen by the firmware after that restart, so nobody typed it.
   - The firmware then reverted its Secure Boot settings to factory defaults, restarted, and waited at "Press F2 to enter BIOS Setup". Without a keyboard that start could not go further.
   - The machine needed someone on site.

### 5.2 Requirements this sets

- **For the installer and for certification:** on this firmware, any change to the Secure Boot key lists or mode must be accepted **by a person at the machine**, who types a code shown on screen within a countdown, at the next start. Enrollment of our certificate through the firmware's key lists therefore cannot be silent, remote or unattended on such machines. An installer that enrolls keys must tell the user to expect the prompt. A certification test for a machine ([27](27-certification.md)) must include it.
- **For the lab:** finishing milestone 5 needs one of these:
  - someone at the machine for about a minute at the restart after the append;
  - nothing remote: the Security Manager's screens do not read the KVM's keyboard (section 9.3).
  The certificate stays on the ESP at `/LABKEYS/DB.CER`.
- **An open design question:** should enrollment on machines like this go through the firmware's own key lists at all? Spec 21 (section 2 and section 7, enrollment) weighs the alternatives, among them shim with its own key list (MOK). This firmware makes the user-facing cost of the firmware route concrete: a code typed at a countdown, and a revert to factory keys if it is missed.

## 6. The lab update channel

### 6.1 How it works

- CI publishes the lab-signed TEST image as `ghcr.io/rougeos/rouge-lab`, and the same image as the x86_64 half of `ghcr.io/rougeos/rouge-dev`, which `lab/update.sh` takes unless told otherwise. `rouge-lab` is for a build tried by hand before it is on `main`. The tags of `rouge-lab` are the commit and the moving tag `lab`, which points only at an image whose run passed every test (section 2.1). Both packages are public, so the machine pulls it with no credential, and no token is put on the machine.
- `lab/update.sh [IMAGE]` runs from the Mac over SSH:
  1. Reports what runs: image, digest, composefs digest, boot entry, Secure Boot state, kernel, and the signers of the UKI and systemd-boot.
  2. `bootc switch IMAGE` the first time, `bootc upgrade` afterwards. Records the bytes received on the wired link, and the time.
  3. Finalizes the staged deployment, finds the running entry and the new entry by their UKI's composefs digest, pins the running one as systemd-boot's default, and sets the new one as a one-shot.
  4. Restarts from our OS. If the new image comes up, it removes the pin and reports. If the machine does not answer within 5 minutes, it cycles the power once. The pinned previous entry then starts, and the script reports the failure.
- `lab/update.sh --status` only reports.
- The full reinstall path is unchanged: `lab/msd.sh` plus `lab/install-nvme.sh`.

Both scripts can be rehearsed against the same image in QEMU. Set `LAB_HOST`, `LAB_SSH_PORT`, `LAB_TYPE` and `LAB_POWER_CYCLE`; see the scripts' headers.

### 6.2 What the QEMU rehearsal found

- **bootc's composefs backend (1.17.6) writes the new boot entry only when the staged deployment is finalized**, when `bootc-finalize-staged.service` stops at shutdown. It also renames the entries then: the new image takes `bootc_rouge-<version>-1.conf`, the name that sorts first, and the old one becomes `-0`.
  - The first version of the script looked for the new entry before the restart and found none.
  - It then pinned the running entry by name, and after the renaming that name meant the new image. The update succeeded only because bootc's own order chose the new image. The fallback would not have worked.
  - The script now stops `bootc-finalize-staged.service` itself, which finalizes, and then finds both entries by digest.
- **bootc refuses to switch to an image it holds as the rollback** ("Target image has the same fs-verity digest as the existing Rollback deployment"). Going back to the previous image goes through `bootc rollback`, not `switch`.
- **User-space update, QEMU** (L0 `57acad4` to L1 `0e067b6`): 2,487 MiB received in 230 s for pull, import and staging, on emulated x86_64 through QEMU's user network. The restart to SSH took 128 s, emulated. That is both layers in full (2,265 MiB plus 129 MiB), inferred from the size: the build's single layer changes with any change to the image, so layers save nothing.

### 6.3 What is not checked on this path

**A signature is checked for `rouge-dev` only** (spec 21 section 8, T1546): a machine whose image holds that policy stages from it only what is signed with a TEST image key. The first update to such an image is not checked, and nothing under `rouge-lab` is. For those the lab relies on:
- TLS to ghcr.io, and the registry's access control on who can push `rouge-lab`. Only the lab job, through its own `GITHUB_TOKEN`, can push.
- The image's own seal, at boot:
  - With Secure Boot on, the firmware would refuse a UKI not signed by a key in db.
  - The UKI's signed command line names the composefs digest, and composefs with fs-verity refuses any file that does not match it.
  - With Secure Boot off, as on the lab machine now, neither holds against an attacker who can write the disk. Against a bad image from the registry, only the TLS and registry trust remain, plus the kernel's own module signature check (`MODULE_SIG_FORCE`).

### 6.4 The updates on the lab machine

All updates were run with `lab/update.sh IMAGE` from the Mac. Every restart was started from our OS. Before each one, `AcPwrRcvry`, `DeepSleepCtrl` and `WakeOnLan` were read. Secure Boot was off. Records: `build/lab/results/hw-update*.txt` (not tracked).

| | From → to | What changed | Received | Pull, import, stage | Restart to SSH | Result |
| --- | --- | --- | --- | --- | --- | --- |
| 1, user space | `57acad4` (the installed lab disk) → `0e067b6` | The serial-login condition (section 2.2) | 2,508 MiB | 67 s | 55 s | New image running. `serial-getty@ttyS0` skipped by its condition, 0 restarts. |
| 2, kernel | `0e067b6` → `264f48b` | `CONFIG_LOG_BUF_SHIFT` 18 → 19: a rebuilt kernel, modules and UKI | 2,508 MiB | 64 s | 55 s | New image running. `/proc/config.gz` reads `LOG_BUF_SHIFT=19`, and the kernel reports a 524,288-byte log buffer. All modules loaded under `MODULE_SIG_FORCE`, signed by the lab module key. `running`, no failed unit. |
| 3, user space | `264f48b` → `4d60724` | The wake-on-LAN `.link` file (section 2.2) | 2,508 MiB | 82 s | 55 s | New image running. The wired card's `power/wakeup` reads `enabled`; udev applied the new `.link` file, and the card kept its name `enp131s0`. |

After each update:
- the UKI and systemd-boot were signed by the lab db certificate (`11:7E:5E:DB:…:B1:2C`);
- the previous image stayed as the second boot entry;
- the one-shot pin was cleared.

Facts for Q107 (update size):
- Every update downloads the whole image, about 2.5 GB, whatever changed. The build produces a single layer, which changes with any change, plus the sealing layer. (So it was in week five; since 2026-12-15 the image is cut into layers, [29](29-image-layers.md).)
- On the machine's 2.5 Gb/s wired link the pull, import and staging took about a minute. The restart into the new image took under a minute.

**Wake on LAN, after update 3.** One test, with nothing done by hand:
1. Shutdown from our OS; the plug read 3.2 W.
2. A magic packet from the Mac (`lab/wake.sh`).
3. The machine answered ping 31 s later, ran the new image, `running`.
4. `AcPwrRcvry`, `DeepSleepCtrl` and `WakeOnLan` were unchanged.

Sending to the subnet's directed broadcast failed on the Mac ("No route to host"). The limited broadcast and the unicast to the machine's address went out.

This is the first test of an update that changes the kernel (spec 08 section 10). It needed nothing special: the UKI carries the kernel, and bootc installs the new UKI like any other file.

### Versions (D194, decided by the owner on 2026-12-21; built in T325)

A published build is numbered `1.<UTC date as YYYYMMDD>.<N>` (for example `1.20261221.2124`), the form of the owner's reference app's scheme, with the last two parts taken from the commit that was built (the owner's second answer, T325): the constant 1, the commit's committer date in UTC, and the number of commits reachable from it (`git rev-list --count`). Any workflow computes the same version for the same commit, two builds of one commit share it, and N rises with every new head of `main`. Versions are ordered by date, then by N.

The version is carried by the image's version label (which the updater shows for what runs and what is staged), by a registry tag beside the tag per commit, and by the Release's title and notes. It is not written into the image's files: a file that changes with every commit would rebuild whatever depends on it at every commit.

How it is built (T325):

- **The helper.** `os/files/update/rouge_version.py` parses, orders, shows and computes versions, with its self-test. It is installed in the image as `/usr/lib/rouge/update/rouge_version.py`, beside the updater, which imports it. Anything that is not a version (the "0.1" every image carried before, an empty label) orders as older than every version and is shown as "unversioned", never as an error; `parse()` gives `None` for it, for a rule that must refuse it (the going-back rules, T265).
- **Computed once a run.** `base.yml`'s first job, `plan`, fetches the history of the run's commit without trees or blobs (`git fetch --filter=tree:0 --unshallow`; the checkout is one commit deep) and passes the version on as `needs.plan.outputs.version`. No call to GitHub's API. The time the fetch takes is printed in the run's summary.
- **The label is set at sealing.** `os/tools/seal-image` takes it as `SEAL_VERSION` and writes it as `org.opencontainers.image.version` (the label bootc 1.17.6 reads for `bootc status`), after the sealed layers are written: `os/tools/oci-labels` rewrites the config, the manifest and `index.json` of the sealed layout, and reads no layer. So the image's files and its composefs digest do not depend on the version, BuildStream's cache keys do not move with each commit, and sealing twice with one version gives the same config and manifest (the lab job seals twice and compares both). Sealing is where every published image takes its final form: the lab job's image (`rouge-lab`, and the x86_64 half of `rouge-dev`, copied registry to registry under one digest), the aarch64 dev image, and a hardware variant's. The images the tests seal for themselves carry no version, except the update tests' parts MS and R, which give made-up ones.
- **The boot entry, too (T568).** Sealing also puts `VERSION_ID=<version>` into the `os-release` inside the signed boot image, so the boot menu names each version; the image's own `os-release` names none (spec 08 section 2.1). Test R1 checks that the boot entry of what runs, `bootc status` and `rouge-update status` show one version.
- **The files' digest, too.** Every sealed image also carries `org.rouge.composefs.digest`, the digest signed into its UKI. With a version per commit, a commit that changes no file of the image publishes a new manifest with the same files, and bootc refuses to stage it ("Target image has the same fs-verity digest as the existing Booted deployment"). `rouge-update` reads the update's config, and takes a version with the files of one on the disk as that one: there is nothing to update, it says so with both numbers, and asks no room.
- **The tags.** `os/tools/lab-tag` gets the version in the jobs `lab tag` and `dev tag`. When the run may move the moving tag (a run of `main` with every job passed), it first checks that the image's label (each architecture's, for the dev index) is the version, then tags `rouge-lab:<version>` (or `rouge-dev:<version>`, the index), before the moving tag moves, and whether or not it then moves: a build that a newer commit's run overtook is still published. A version tag is never changed: one that already names another image (another run of the same commit) is kept. `check` prints what would be pushed, and the dev rehearsal of a `[dev]` branch writes it to the runner's registry.
- **The Release.** `os/tools/dev-publish release` titles the rolling Release `rouge-dev YYYY-MM-DD.N` and names the version and its tag in the notes. The dev package's pruning treats a version tag beside an old commit's tag as that commit's.
- **The updater.** `rouge-update` shows each version as its number and the start of its digest (`1.20261222.2787 (sha256:1e6751c3…)`), or "unversioned", in its status, staging, `back`, `--again` and the notices. It orders versions by number where a rule needs it (T265, second stage): no update moves a machine to an older version under the name it follows, and an unversioned image is older than every version. The lab's update script names a branch's image by hand, which is not ordered by number (D185), and it stops with the command's own words when an image it named is not staged.

## 7. Hardware: what works with our image

Observed on our kernel (7.3.8) and the TEST image, Secure Boot off unless noted. Raw records: `lab/inventory.sh` output under `build/lab/results/` (not tracked).

| Part | Driver or firmware | Works | Notes |
| --- | --- | --- | --- |
| NVMe (KIOXIA BG6, DRAM-less) | `nvme` | Yes | Root, `/home` and the machine area on it. Every composefs object of the image (48,325 files) read back with fs-verity on, with no error and no verity message. |
| USB (Intel xHCI, Thunderbolt 4) | `xhci_hcd`, `thunderbolt` | Yes | The KVM's keyboard, mouse and virtual disk; the board's LED controller; Bluetooth. |
| Wired network (Realtek E3000, RTL8125B) | `r8169` | Yes | 2.5 Gb/s, DHCP through networkd. The firmware warns that the OS has no ASPM control. |
| Display (RTX 5080, GB203) | `simpledrm` (firmware framebuffer), then `nouveau` with GSP firmware 570.144 | Yes, text console | The console is readable through the KVM at 2560x1440. nouveau drives the card (16 GB VRAM). No graphical session was tried (the image has no desktop). The firmware's GOP is signed by Microsoft's third-party CA: keep it in db. |
| Wi-Fi (Intel BE200) | `iwlwifi` and `iwlmld`, firmware `gl-c0-fm-c0-c107` | Driver and firmware load; not used | The image has no tool to join a network: no `iw`, and no iwd or NetworkManager (wpa_supplicant is present). `cfg80211` is built into the kernel and asks for `regulatory.db` while the initramfs runs, where the file is absent, so the regulatory database is not loaded. The file is in the OS. Two ways to fix it: build cfg80211 as a module, or add the file to the initramfs. The owner ranks Wi-Fi low while the machine is wired. |
| Bluetooth (BE200) | `btusb`, firmware `ibt-0291-0291` | Loads | Not used. |
| TPM (Intel PTT, TPM 2.0) | `tpm_crb` | Yes | Machine ID derived and stable; the machine area opens; systemd's SRK, NvPCRs and pcrlock policy are set up. Two findings in section 8. |
| Audio (HDA, ALC1220; NVIDIA HDMI) | `snd_hda_intel` | Codecs probed | Not tested (out of scope). |
| NPU (Intel AI Boost) | `intel_vpu`, firmware `vpu_37xx` | Loads | Not used. |
| Processor thermal device (DTT) | none | No driver | The old OS used `processor_thermal_device_pci`. Ours has `CONFIG_INT340X_THERMAL` off. It is power and thermal tuning, not needed to run. |
| Firmware settings | `dell-wmi-sysman` | Yes | The firmware's 99 settings are readable and writable from the OS (`/sys/class/firmware-attributes`). This is how AC Recovery was restored (section 9.2). |
| Sleep | | `s2idle` only | `/sys/power/mem_sleep` offers only `s2idle`, and hibernation is disabled. Not exercised. |
| Serial console | 8250 | No UART | `ttyS0` exists with no UART behind it. See section 2.2. |

Boot-time messages worth knowing:
- The PCI SR-IOV BARs of the GPU are not assigned. This is harmless.
- One BERT record is skipped.
- avahi reports a second mDNS stack (systemd-resolved).
- PipeWire's session manager fails to start for root.

No kernel taint, no failed system unit, and `systemctl is-system-running` reports `running`.

## 8. TPM findings (recorded, not investigated)

- **The dictionary-attack lockout counter rises by one on every power cut while our OS runs.** It went from 0 to 1 to 2. Orderly restarts leave it unchanged, and it falls by one every 2 hours (`TPM2_PT_LOCKOUT_INTERVAL` 7200 s; the maximum is 32).
  - Our own keys are created `noda`, and so are both persistent SRKs.
  - What the TPM holds that is *not* `noda` is systemd's three NvPCR NV indices (`0x01D10200` to `0x01D10202`: `authwrite`, `orderly`, no `no_da`). These are extended with their authorization value at every boot.
  - The likely mechanism, inferred and not tested: the TPM records that a DA-protected authorization was used, and charges one failure at the next start-up after a disorderly shutdown.
  - Not investigated further, by the owner's decision. Whether the count also rises with Secure Boot on was not checked.
  - The risk is about 32 cuts within a short time. Section 11 asks the owner about it.
- **The TPM's NV index space ran out within a day.**
  - At every boot, systemd's TPM setup reports "NV index space is exhausted" and skips the `login` NvPCR.
  - Seven 34-byte `policywrite` indices in the owner range (`0x0185…` to `0x01A6…`) are systemd-pcrlock policy indices. At least some of them were created by our boots of the day: pcrlock keeps its policy in `/var/lib/systemd/pcrlock.json`, which is in memory on our image, and in a credential on the ESP of the disk it booted from. A boot without the matching credential, such as a new disk or the other disk, allocates a new index.
  - Not investigated further. It needs a decision on where pcrlock's state lives, or on whether pcrlock is used at all; section 13 proposes one.

## 9. Firmware and KVM changes, and an incident

### 9.1 Every change made

| When | What | How | Why |
| --- | --- | --- | --- |
| 2026-12-14, before this work | AC Recovery set to Power On | Setup, by the orchestrator | Unattended restarts |
| Milestone 2 | Secure Boot **off** | Setup → Boot Configuration → Enable Secure Boot, confirmed, saved | The factory db does not hold our certificate |
| Milestone 2 | Virtual drive added to the boot sequence | By the firmware itself when the drive appeared | |
| Section 9.2 | AC Recovery found reverted to **Off**; set back to **On** | `dell-wmi-sysman` from our OS (`AcPwrRcvry`), applied at an orderly restart | Owner's setting of 2026-12-14 |
| Section 9.2 | The old OS's NVRAM boot entry ("Fedora") and the virtual drive's entry gone; BootOrder now NVMe, NIC IPv4, NIC IPv6, HTTPS | By the firmware itself | |
| Milestone 4 | Second accidental boot from the virtual drive, after the lab-key install | By the firmware: an attached virtual drive comes first at a plain restart | Section 9.3 |
| Milestone 5 | Enable Custom Mode **on**; lab db certificate **appended** to db (PK, KEK, dbx untouched; Secure Boot left off); saved | Setup → Boot Configuration → Expert Key Management → db → Append from File → `EFI-SYSTEM/LABKEYS/DB.CER` | Milestone 5 |
| Milestone 5 | The whole change **reverted by the firmware** to factory Secure Boot settings | Dell Security Manager, when its code was not typed in time | Section 9.3 |
| Milestone 5 | One plug cycle while the firmware waited at "Press F2" | `lab/plug.sh`, an exception the orchestrator granted | Section 9.3 |
| After 9.3 | F2 pressed on a local keyboard; setup read Secure Boot OFF; nothing changed | The owner, on site | Section 9.3 |
| After 9.3 | `AcPwrRcvry` On, `DeepSleepCtrl` Disabled (was `S4AndS5`), `WakeOnLan` LanOnly | `dell-wmi-sysman` from our OS, by the orchestrator | Unattended start-up |
| KVM | USB gadget function `start_cdrom` set to true (was false); `start_flash` turned on and back off | KVM API `/api/system/otg_functions` | Virtual media |
| KVM | The same USB function values posted again, twice | Same | Re-creates the gadget when its keyboard is offline |

Nothing else was changed: no firmware default loaded, no password set, no TPM cleared, no firmware or KVM update. The factory PK, KEK, db and dbx were compared byte for byte with the copies saved before any change: identical before milestone 5 and after the incident.

### 9.2 Incident: a machine that would not start again

What was done:
1. An orderly restart into the firmware's F12 menu.
2. A power cut through the plug at that menu. This was an experiment on the TPM counter.
3. More power cuts to recover, while the KVM's keyboard was reported offline.

What happened:
- Next, the firmware showed the F12 menu on its own. The likely cause is that F12 stayed held when the KVM's USB gadget dropped at the cut.
- Then it showed "Invalid configuration information - please run SETUP program".
- Then, on power return, it drew about 70 W for a few seconds and stayed off.
- The firmware had reverted AC Recovery to Off and rebuilt its boot entries. Wake-on-LAN is disabled in the firmware, so it could not wake the machine either.

What it cost:
- Someone had to press the power button on site.
- About an hour of lab time.

A second mistake followed:
- The virtual drive, re-attached during the recovery, came first at the next start, so the machine ran from it.
- Detaching it pulled the running root away. I/O errors followed.
- An emergency restart (sysrq, no power cut) brought the machine back from the NVMe.

The rules that follow, now in lab/README.md:
- Never cut power while firmware is on screen (POST, boot menu, setup, diagnostics) or while it writes settings. Cut only while an operating system runs or the machine is off.
- Detach the virtual drive only while the machine is off or runs from the NVMe.
- Check that the KVM's keyboard is online (`GET /api/hid`) before relying on it in firmware. Its gadget does not always come back after a power cut; posting the same USB function values again re-creates it.
- The firmware only sees a USB keyboard that is present at power-on.

### 9.3 Incident: a Secure Boot change nobody could accept

1. The db append of section 5.1 was saved, and the firmware restarted.
2. The KVM's keyboard went offline at that restart. Re-creating the gadget brought it back only for moments.
3. The Dell Security Manager's code was not typed. The firmware reverted its Secure Boot settings and stopped at "Press F2 to enter BIOS Setup".
4. One plug cycle, allowed by the orchestrator as an exception because the firmware was idle at a prompt, did not help:
   - the KVM's keyboard came online 10 s after power-on, then dropped again;
   - the video stayed blank;
   - the machine later turned itself off.
5. **The "Press F2" screen reads a keyboard plugged into the machine, never the KVM's.** The firmware detects the KVM's keyboard there but takes no keys from it. Re-creating the KVM's USB device and restarting the KVM changed nothing. The owner pressed F2 on a local keyboard.
6. **Setup then showed Secure Boot already OFF after the firmware's revert.** Nothing was changed there, and our OS started from the NVMe.

What fixed unattended start-up afterwards was three firmware settings, set from our OS through `dell-wmi-sysman` and in effect after one restart from the OS (lab/README.md, "Starting the machine without a person"):
- `AcPwrRcvry` = `On`. The firmware had set it back to `Off` after power was cut during firmware screens.
- `DeepSleepCtrl` = `Disabled`. It was `S4AndS5`, which cuts standby power when the machine is off.
- `WakeOnLan` = `LanOnly`.

The lab image now also turns on wake on the wired card at every start (section 6.4).

The KVM's keyboard has stayed up across every restart that our OS started. Across restarts the firmware started, after a power cut or after saving setup, it has mostly not been seen. Not investigated. Later the orchestrator found a known defect of the KVM: it announced its USB device with class 0xEF/02/01. It now announces 0/0/0, through a workaround script on the KVM ([lab/README.md](../lab/README.md)). Whether this fixes the Security Manager screens has not been retested.

## 10. Choices made on the owner's behalf

- **Secure Boot was turned off** for the first boots (milestones 2 to 4). Without the lab certificate in db the firmware refuses our boot loader, and enrolling it needs the firmware's own key manager (section 5).
- **The lab image is published from the job that signs it**, as a second package (`rouge-lab`), tagged by commit and `lab`. Its two layers were the build's single layer plus the sealing layer; since 2026-12-15 the image is cut into layers by layerkeep, 93 when first built ([29](29-image-layers.md)).
- **`lab/update.sh` tries a new image once and falls back to the previous one, without `bootc rollback`.**
  - Before restarting, it pins the running entry as systemd-boot's default (`LoaderEntryDefault`) and sets the new one as a one-shot (`LoaderEntryOneShot`).
  - A new image that does not come up is left behind by a power cycle. Once our OS runs again, the pin is cleared, so bootc's own order applies.
  - `bootc rollback` after a failed boot would have queued the failed image again.
- **The TEST image skips the serial login on a port with no UART** (section 2.2). The product image is unchanged.
- **The kernel's log buffer was raised from 256 KiB to 512 KiB** (`LOG_BUF_SHIFT=19`).
  - It is the small kernel change used to test an update that changes the kernel. It also has a real but minor use: this desktop logs more at boot than a VM.
  - The orchestrator may drop it from `main`.
- **AC Recovery was set back to Power On through `dell-wmi-sysman`**, not through setup, after the firmware had reverted it (section 9.2). The orchestrator allowed it; this is how it was done.

## 11. Questions for the owner

1. **Key enrollment on firmware that asks for a typed code.** Section 5.2 asks: through the firmware's own db, or through another route (shim and MOK, Microsoft's signature), on machines like this one? On this firmware, both routes need a person at the machine for some step. That is inferred for MOK, whose enrollment also asks at the next start.
2. **Finishing milestone 5 on the lab machine.** It needs a site visit: someone at the machine's own keyboard for about a minute after the append. The firmware's Security Manager screens do not read the KVM's keyboard (section 9.3).
3. **The TPM lockout counter and power cuts** (section 8). Is a count of one per power cut acceptable? Or should systemd's NvPCRs, the only objects that are not `noda`, be avoided or changed?
4. **pcrlock's state** (section 8). Where should it live: in memory (today), on the ESP, or in the machine area? Or should pcrlock be left off until spec 21's key list is built? Today each boot from a new disk leaks a TPM NV index.
5. **Wi-Fi.** Which tool should join a network (iwd or NetworkManager)? Asked as Q400 (T197). The driver and firmware already work.
6. **The serial console in the product's command line.** `console=ttyS0` is harmless here only because the TEST image now skips the login. Should the product image name it at all?
7. **The 512 KiB kernel log buffer** (section 10). Keep it on `main`, or drop it after the test?

## 12. Verified, inferred, not done

**Verified on the machine** (records under `build/lab/results/` and screenshots under `build/lab/shots/`, not tracked):
- The image boots from the KVM's virtual drive with Secure Boot off. With Secure Boot on and factory keys, the firmware does not start it.
- The console works through the KVM. Automatic root login and SSH work.
- The hardware table of section 7.
- The machine ID derived from the TPM is stable. The machine area opens.
- Every composefs object reads back with fs-verity on the NVMe.
- The install onto the NVMe: the root grown to 952.9 GB, a 21 s boot, and recovery from a cold power cut with nobody at the machine.
- The lab-key disk from CI installed and booted. Its UKI and systemd-boot are signed by the lab db certificate, as read on the machine.
- The factory key lists matched the saved copies, before milestone 5.
- Wake on LAN from a shutdown started in the OS, with the lab image's `.link` file (section 6.4).
- Updates through `rouge-lab` with `lab/update.sh`: two user-space updates and one kernel-changing update, each with a one-shot trial, the pin cleared, and the signers checked (section 6.4).
- The lockout counter and NV findings of section 8, as observations.

**Verified in CI:**
- The lab keys match the committed certificates.
- Sealing with the lab key is deterministic.
- No lab private key is in the sealed image, and none is left in the job.
- `rouge-lab` is pushed and anonymously pullable.

**Verified in QEMU only:**
- The entry-naming behaviour of bootc that the update script must handle (section 6.2).
- bootc refusing to switch to the rollback image.

**Not tested:** the update script's failure path, where the new image does not come up and the power is cycled. It needs an image that fails to boot, and a power cut while firmware could be on screen.

**Inferred:**
- SupportAssist on Secure Boot refusal means a signature refusal.
- The dd speed is limited by the KVM's USB link.
- The TPM counter's mechanism.
- The firmware's Security Manager would have applied the append had the code been typed.

**Not done on hardware:**
- Secure Boot on with our certificate, and every check that needs it:
  - signed command line enforced;
  - a tampered or unsigned UKI refused;
  - boot-loader options refused;
  - `verity=require` under Secure Boot.
- A modified OS file refused, on hardware. It does not need Secure Boot; it was not reached before the machine left our hands.
- The accounts test (dropped).
- Sleep and resume.
- Audio.
- A graphical session.
- Wi-Fi association.

## 13. Proposed edits to other specs and the tracker

For the orchestrator. Nothing below was edited.

- **Tracker.**
  - Mark Q124 as answered by this spec.
  - Add the questions of section 11 that are new: enrollment route, TPM lockout counter, pcrlock state, Wi-Fi tool, serial console.
- **Spec 21, section 7 (enrollment).** Add: on Dell firmware (Alienware Aurora ACT1250, firmware 1.12.0), a change to the key lists or to Secure Boot is accepted only by a code typed at the next start, within a countdown. Otherwise it is reverted to factory settings. Enrollment must plan for a person at the machine.
- **Spec 21, section 8 (update integrity).** Record that the lab's update path has no check of our signature before staging (section 6.3 here). It is the first place the gap is exercised.
- **Spec 08, section 10 (updates).**
  - Record the two updates of section 6, with their sizes and times.
  - Record that bootc's composefs backend writes the new boot entry only at finalization and renames the entries. Our own tools must find entries by composefs digest, never by file name.
  - Record that an update that changes the kernel was tested, on hardware and in QEMU.
- **Spec 08, kernel and initramfs.** `cfg80211` built in loses `regulatory.db`: build it as a module or put the file in the initramfs. `INT340X_THERMAL` is off: it is needed for Intel DTT on desktops like this, if power and thermal tuning matter.
- **Spec 08, section 7.2 (machine ID).** Verified on hardware: the machine ID derived from the TPM is stable across boots from different disks and across power cuts.
- **Spec 04 or 21, TPM.** The two findings of section 8, as open items.
- **Spec 27 (certification).** Add the Secure Boot key-change prompt of section 5.2 as something a certification must exercise, and the three start-up settings of section 9.3 as what an unattended test machine needs.
- **AGENTS.md pointer to the lab.** No change needed: lab/README.md carries the new rules.
