# 04. State model: users, folders, and a machine that holds almost nothing

Status: **Proposed revision, awaiting owner decision**, except where marked decided. Decided so far: D25 as refined by D577 (`files`, `apps`, `config` and `trash` in each user's Home), D26 (apps get read-write access to `~/files`), D28 (verified, unencrypted OS; per-user encrypted folders; the sign-in screen is the only prompt), D30 (a small shared config store), D32 (`apps/<app>` holds the app's data), D33 (the hostname is in shared config), D34 (no shared cache: each user's apps, runtimes and container images are their own), D35 (shared config holds every Wi-Fi network and every Bluetooth device), D421 (and the computer's language, keyboard and time zone), D36 (btrfs, for the installed system's disk and inside each user's encrypted folder), D39 (history covers everything in the user's folder), D100 (off-machine backup at launch) and D101 (an EFI system partition plus one btrfs partition with subvolumes). Decided on 2026-12-11: D110 (the machine area protects shared config), D111 (account cards), D112 (administration and reset), D113 (only time sync and OS updates before sign-in), D114 (systemd-homed behind our own front end, with two stated exceptions to D25, if it passes a stress test), D119 (sleep and power are paramount), D120 (user folders bound to the TPM as well as the password) and D123 (systemd stays). This revision also relies on D18, D21, D22, D23 and D24 in [open-questions.md](open-questions.md). Still open here: Q31, Q49, Q115 (sleep and power) and the items in section 15; Q6 and Q58 are later questions. Research date: 2026-12-10. Claims about outside projects carry links. Anything not checked is marked **(unverified)**.

**Proof results.** A first proof experiment ran in December 2026; its write-up is [proofs/file-plan.md](proofs/file-plan.md). It ran on stock Fedora 45 (systemd 262, Flatpak 1.18.6), aarch64, in QEMU on a heavily loaded host. Timings are therefore noisy, and nothing ran on our own image. Results from it are marked **(proof, step N)** and summarized in section 14. Separately, the image build's week two tested the disk layout and in-memory `/etc` and `/var` on our own image, on x86_64 ([08](08-base-build.md)); those results are in sections 1.3, 10 and 14.

## Summary

- **Each user's folder** is a separate encrypted volume, unlocked by that user's password at our own sign-in screen, the only prompt after power-on (D28). Its root is read-only and contains exactly `apps/`, `config/` and `user/` (D25). Everything a user installs is in it, apps, runtimes and container images included (D34).
- **The OS** is verified but not encrypted.
- **Besides the OS, the machine holds only shared config** (D30, D33, D35, D421): the computer's name, language, keyboard and time zone, every saved Wi-Fi network and every paired Bluetooth device. Restricting some of these to one user is a later question (Q6).
- **One addition (decided, D111):** a cache of each user's public "account card" (name, picture, language, layout, accessibility needs), so the sign-in screen can show it.
- **Protection (decided, D110):** these few values sit in one small encrypted area of the machine's own, opened at boot by the machine's security chip (TPM), or by any user signing in if the chip refuses. Someone who takes the disk can neither read it nor plant anything in it.
- **Decided (2026-12-27, [D261](../decisions/D261-a-persons-settings-are-one-readable-file.md)):** a person's own settings are one readable file in their folder, with only what they changed. What is needed before sign-in, what gives a right, and passwords are not in it. Its name and format are open (Q133).
- **Decided (2026-12-29, [D281](../decisions/D281-the-computers-services-keep-small-files.md)):** each of the computer's own services keeps small files, and no database. It is the only one to change them.
- Everything else is derived at boot, kept in memory only, or inside some user's folder.

## Terms used

- **Image-based OS:** the OS ships as one read-only filesystem image (here a bootc OCI image) and is updated by swapping images.
- **bootc:** a tool that installs and updates a bootable OCI image. Each deployment records the image reference it came from.
- **TPM:** a chip that holds keys and releases or uses them only if the measured boot chain matches a policy. A **signed PCR policy** ties that to "booted one of our signed kernels", so OS updates do not need re-enrollment.
- **LUKS2:** the standard Linux disk encryption format.
- **Keyslot:** one of up to 32 independent ways to open a LUKS2 volume. Each slot wraps the same volume key with a different secret.
- **systemd-homed (homed):** a systemd service that manages each user's home as a self-contained encrypted unit carrying its own signed JSON **user record**.
- **Shared config:** the machine-level store of shared values (D30), section 3.
- **Machine area:** the machine's own small encrypted image, holding shared config and the account cards (section 3.6; D110, D111).
- **Account card:** the public part of a user's record that the sign-in screen needs: username, real name, picture, language, keyboard layout, accessibility needs.
- **Signed in / locked / signed out / suspended:** defined in section 1.4.
- **Offline attacker:** someone who reads or changes the disk while our OS is not running, by removing it or by booting another OS on the same machine.

## 1. The model on one page

### 1.1 The user's folder

What is on disk today is [26](26-account-service.md) section 2 (D577): Home holds `files`, `apps`, `config` and `trash`, in one mount, and is kept as it is by the immutable attribute. The text below about homed and the read-only mount is the earlier design.

```
/home/alice/              read-only root: nothing can create, rename or delete here
├── apps/                 one folder per app: its data and our record of it (D32)
├── config/               Alice's settings: VPNs, display, input, locale, keyring, ...;
│                           cache/ holds her Flatpak installation (apps and runtimes, 03 section 4.1)
└── files/                everything Alice thinks of as hers: Documents, Downloads, Projects, ... (D407)
```

- Each of the three is a btrfs subvolume inside Alice's own encrypted filesystem (btrfs is decided, D36). Snapshots, quotas and resets act on one subvolume at a time.
- **How the root is kept read-only: a mount.** The root stays owned by Alice, as homed requires. At sign-in the root is bind-mounted read-only over itself, and each of the three subvolumes is bound read-write onto itself. Nothing, Alice's processes or root, can then add, rename or remove an entry in the root through that mount, and the three folders stay writable (proof, step 1).
- **Two simpler ways fail with homed** (proof, step 1):
  - A root owned by root: homed maps the on-disk owner of the home's top directory to the user, so on the next sign-in the three folders appear as owned by `nobody` and Alice cannot open them.
  - An immutable flag (`chattr +i`) on the root: homed writes its record into the root on every record change. On a password change it updated the LUKS key slot, then failed to write the record. The record copies disagreed, and neither the old nor the new password opened the folder; three recovery attempts failed. Seen on two users.
- **What the mount costs.** homed must be able to write the root during every change to the user record (password change, `homectl update`), and the mounts must be gone before it signs the user out: with them in place, sign-out retried "busy" for about 30 s and failed, and one record update in that state crashed homed with an assertion. So our account service owns every homed call: it lifts the read-only mount, runs the homed operation, and puts the mount back; at sign-out it removes the mounts first. The alternative is a small carried patch to homed. This wrapper exists only because homed writes into the root. While the mount is lifted for a signed-in user's record change, that user's processes can write the root. That window is a stated exception to D25, accepted with D114.
- **homed's own entries, a known exception.** homed keeps the signed user record at `~/.identity` (it includes the password hash) and the blob directory at `~/.identity-blob/` in the root ([homed home directories](https://systemd.io/HOME_DIRECTORY/), [blob directories](https://systemd.io/USER_RECORD_BLOB_DIRS/)). On disk they are owned by uid 65534, which homed's mount shows as the user (proof, step 1). homed also copies `/etc/skel` into the root when it creates a folder, so our image ships an empty `/etc/skel`. With homed the root therefore holds `apps`, `config`, `user` and these two entries. This is the second stated exception to D25, accepted with D114.
- **History is not in the folder.** Snapshots live at the top level of Alice's btrfs, beside homed's home subvolume, reachable only through a root-only mount of the top level ([09](09-agent-safety-snapshots.md) section 7). This matters because homed mounts the home with `user_subvol_rm_allowed`: any process running as Alice can create and delete subvolumes and snapshots inside the three folders (proof, step 8).
- A read-only root makes programs that ignore XDG variables fail, but not always loudly. In the proof git and gpg failed with errors, ssh warned and forgot hosts, and Python and sqlite lost their history silently (proof, step 2). Every host process is ours: the session sets the extra variables in section 9.3, and the CI drift test must look for failed writes to the root, not only for errors.

### 1.2 Everything on the machine's writable storage that is not inside a user's folder

| # | What | Status | Deletable without loss? | Protected offline by |
| --- | --- | --- | --- | --- |
| 1 | **The OS:** the ESP (bootloader, signed kernels, boot counters, systemd-boot's random seed, firmware update capsules in transit) and the bootc image store with its deployment records, which include the update channel | Part of the OS | No (it is the OS) | Secure Boot and composefs (verified, not encrypted, D28) |
| 2 | **Shared config** (section 3): the computer's name, language, keyboard and time zone, Wi-Fi networks with their passwords, Bluetooth devices with their keys | Decided (D30, D33, D35, D421) | No: deleting it forgets the networks, devices, name, language, keyboard and time zone. Wiped by factory reset. | The machine area (D110) |
| 3 | Account cards: homed's host-side record copies and blob directories (section 4.2) | **Decided (D111)** | Mostly: the sign-in screen degrades until each user signs in again | The machine area; homed's record signatures as well |

Not on the list: app code, Flatpak runtimes and container images. Each user's copies are in their own folder (D34; sharing between users is Q58, with the earlier design on record in section 4.1).

Not on writable storage at all: Secure Boot keys and boot entries (firmware NVRAM), and the TPM's own keys (TPM non-volatile memory). Kept in memory only, gone at reboot: system logs, crash backtraces, CUPS runtime state, time-sync and timer stamps, fwupd metadata, everything under `/etc` and `/var` not listed above (section 4.3).

### 1.3 On disk

```
GPT disk
├── ESP (FAT)                   systemd-boot, signed UKIs; no separate /boot               item 1
└── one btrfs partition (not encrypted itself)
    ├── OS subvolume            bootc image store (composefs, verified); /etc, /var in RAM  item 1
    ├── @homes   → /home        alice.home, bob.home: one LUKS2 image per user, btrfs inside
    └── @machine                machine.area: one small LUKS2 image for the machine
                                 ├── shared/      shared config                              item 2
                                 └── cards/       → /var/lib/systemd/home and
                                                    /var/cache/systemd/home (D111)           item 3
```

- **Two partitions (decided, D101):** the EFI system partition, which the firmware requires, and one btrfs partition for everything else. The OS and the users' data are separate subvolumes of that one partition, so free space is shared and no sizes are fixed at install time. **Tested on x86_64**, in GitHub Actions, with the sealed image booted under Secure Boot with throwaway test keys ([08](08-base-build.md) sections 6.3 and 10): bootc 1.17.6 installs the OS into its own subvolume and the system boots; an update, and a fall-back to the previous version, leave a sibling subvolume and the file in it unchanged; and a factory reset done by deleting that sibling subvolume and creating it again empty leaves the OS booting. The signed kernel command line cannot name a disk, so the root is found by its partition type, and the image boots only from an OS subvolume named `@os`. **Not yet tested:** mounting the users' subvolume (below), and the same layout on aarch64. The test used the subvolume names `@os` and `@home`; the names here are the design's.
- **Today's build** (test keys) matches the diagram's OS part: one signed UKI per version on the ESP, signed systemd-boot, and `/etc` and `/var` in memory ([08](08-base-build.md) section 7).
  - **Users' folders** are LUKS2 images on the `@homes` subvolume, mounted at `/var/lib/rouge/homes`; they are attached under `/home`, which is in memory (`os/files/bootc/rouge-data-mounts`, `os/accounts/`; [26](26-account-service.md)).
  - **The machine area** is built: `machine.area` on the `@machine` subvolume, mounted at `/var/lib/rouge/area`. It holds the account service's records, paired Bluetooth devices, the computer's name, language, keyboard and time zone (T863), crash records and services' state (`os/files/machine-area/`). Saved networks are kept in it too, by NetworkManager, since 2026-12-27 (T897).
  - **The machine ID** stays the same across reboots (`os/files/bootc/dracut/90rouge-machine-id/`). Its key is bound to the TPM only; binding it to our signed boot policy is not built. Without a TPM the ID is kept on `@machine` (D180, `os/files/bootc/rouge-machine-id-keep`).
  - **Logs are lost at reboot** in the product image: the journal is volatile. This matches the proposal in section 4.3. The TEST image keeps its journal on the machine's subvolume, so that a hang on a test machine can be read afterwards ([22](22-sleep-and-power.md) section 11.5). Both images restart 10 s after a kernel panic and copy the kernel's crash records into the machine area at the next boot (D157; [22](22-sleep-and-power.md) sections 11.3 and 11.4; `os/files/crash-logs/`).

- **Filesystems (decided, D36):** btrfs for the main partition and inside every encrypted image.
- **The machine area** is a small fixed-size LUKS2 image file. It opens at boot through the TPM and, as a fallback, through any user's sign-in. Details in section 3.6.
- **Nothing is encrypted twice.** An earlier revision put a TPM-only LUKS2 layer under the whole data partition of an older layout. It is dropped: it encrypted user data twice, and a TPM refusal locked out every user.
- **What an offline reader of the btrfs partition can see:** file names and sizes: the usernames (also in each image's partition label), the users' folder sizes, nothing inside any image.
- **Per-user encryption.** Each folder is a LUKS2 image that our account service makes (D134), opened by the password or the recovery key (`os/accounts/`; [26](26-account-service.md)). FIDO2 keys are not built. D120 binds each folder key to the TPM as well as the password ([21](21-boot-integrity.md) section 3.4): not built.

### 1.4 What each state means for one user

| State | Folder | Network | Apps | Containers and agents | Audio, input, screen |
| --- | --- | --- | --- | --- | --- |
| **Signed out** | Encrypted, not mounted | Wi-Fi unaffected (it belongs to the machine); their VPN disconnected | Not running, not updated | Stopped | None |
| **Signed in, active** | Mounted | Wi-Fi and their VPN available | Running | Running | Has the devices |
| **Signed in, in background** | Mounted | As above | Running, no display or input | Running | Loses audio and input to the active session (logind device ACLs) |
| **Locked** | Mounted, key in memory | Up | Running | Running | Screen covered |
| **Suspended** | Mounted, key in memory (recommended) or locked by homed | Down while asleep | Frozen | Frozen; harnesses resume (05) | — |

- **Locking is not signing out.** Network and agents keep running while the screen is locked.
- **Suspend.** homed's `lock-all` is wired to suspend and drops the key from memory ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)). Recommended default: keep the key in memory, with "secure suspend" as an option. Whether homed can skip locking per user is **(unverified)**. **To re-examine under D119** (sleep and power are paramount; workstream Q115), together with D120: whether the key stays in memory during sleep.

### 1.5 Boot to desktop

1. Firmware, Secure Boot, signed kernel. The `@homes` and `@machine` subvolumes are mounted; the btrfs partition is not encrypted itself. The TPM-resident key derives into memory the machine ID, NetworkManager's address key, homed's signing key and the machine area's unlock key (section 8.4). The machine area opens with that key, with no prompt.
2. The computer's name, language, keyboard and time zone are set from shared config (D33, D421). Paired Bluetooth devices and saved Wi-Fi networks are available. If a network or a cable is present, the machine goes online for time sync and OS updates only (H7, D113).
3. Our sign-in screen appears. Its language and layout are the computer's (D421) until someone is chosen, then that person's; its accessibility comes from the image default and the account cards (H2, H6).
4. The user types their password. homed unlocks their folder. The session service checks that the user's own keyslot secret opens the machine area that is in use, and opens the area with it if the TPM did not (section 3.6). It then adds their VPN profiles, unlocks their keyring, updates their apps and starts their agents.

## 2. Decided: per-user encryption, not one volume unlocked at boot (D28)

The owner chose this over the macOS FileVault shape. In that shape, one data volume is unlocked in early boot by any enrolled user's password, and that user is then signed in.

- **What decided it.** Both give one password after power-on, then an unlocked desktop. Per-user encryption keeps users cryptographically separate: Bob's files stay encrypted while Alice is signed in. Its prompt is our real sign-in screen, with every language, layout and accessibility feature, not a second UI built into the initrd. The FileVault shape needs that initrd UI and separates users by permissions only.
- **What macOS shows.** FileVault on Apple silicon protects the volume key with "a combination of the user's password and hardware UID", and credentials "are required during the boot process" ([Apple Platform Security](https://support.apple.com/guide/security/volume-encryption-with-filevault-sec4c6dc1b6e/web)). Bluetooth at that prompt is unreliable for third-party devices: Logitech says with FileVault on they "will only re-connect after login" ([Logitech](https://support.logi.com/hc/pl-pl/articles/360037899233)). Neither shape avoids a pre-unlock store for Bluetooth. Ours is shared config.
- **What it costs.**
  - Agents wait for their user after a reboot (section 6.4).
  - Encrypted folders cannot share files, so each user stores and updates their own apps, runtimes and container images (D34).
  - homed's LUKS backend has been in systemd since v245, but few desktops ship it: GNOME OS named homed its main blocker for a stable release in February 2026 ([Vovk](https://blogs.gnome.org/adrianvovk/2026/02/18/gnome-os-hackfest-fosdem-2026/)).

## 3. Shared config (D30, D33, D35, D421)

### 3.1 What it holds

Decided: the hostname (D33), the computer's language, keyboard and time zone (D421), every Wi-Fi network any user saves and every Bluetooth device any user pairs (D35). There is no share switch: saving a network or pairing a device puts it in shared config. It is listed in Settings under "This device", visible to every user, never with its secrets shown, and wiped by a factory reset (D30). Whoever saved a network or paired a device may forget it, an administrator any, and everybody else with an administrator's password (D465). Only the person at the screen changes networks (D462). Whether Wi-Fi is on is not shared: it is remembered for each account (D462).

### 3.2 What sharing everything costs (Q6, later)

- Every user can join every saved network, including one saved with a person's own credentials (an 802.1X work network), and connects as that person.
- Every user's session can use every paired device. For a paired phone or computer that includes its contacts, messages, file transfer and tethering.
- Every user who can open the machine area offline (section 3.6.3) can read every Wi-Fi password and Bluetooth key.
- Restrictions may come later; candidates are listed in Q6. None is designed here.

What sharing removes: a Bluetooth keyboard works at the sign-in screen; a network survives the user who added it signing out; and two users no longer pair one device separately, which would make each pairing overwrite the other (a device keeps one key per host adapter address; [Arch Wiki: Bluetooth, dual boot pairing](https://wiki.archlinux.org/title/Bluetooth)).

### 3.3 NetworkManager, BlueZ and the hostname, as upstream runs them

- **Wi-Fi.** NetworkManager keeps ordinary persistent keyfile profiles. Its keyfile directory, `/etc/NetworkManager/system-connections/`, is a bind mount of `shared/networkmanager/` in the machine area. Passwords are stored in the keyfile (system-owned secrets), so networks connect before anyone signs in. 802.1X certificate files are kept beside the profiles. No program of a person speaks to NetworkManager: on the system bus root alone calls it and hears it, and polkit refuses each of its rights at once (built with NetworkManager in the image, T897; test `G16`). **Joining, leaving, saving, changing and forgetting a network, and switching the radio, go through a small service of ours** (T898, on `main` since 2026-12-27), which has an opening of its own to NetworkManager and never returns a password. The program that does the handshake with a base station, wpa_supplicant, runs under its own user, `rouge-wifi` (T2201). It can read none of the files that hold data, so a network's certificates are handed to it as data and not as a path. An earlier version of this section planned a polkit rule that gives that right to any signed-in user. It must not be built: NetworkManager uses one right, `settings.modify.system`, for adding a shared network and for handing out its password, so every program of every user could read every saved password (tried in a container with Fedora's NetworkManager 1.56.1, 2026-12-23, T197). NetworkManager is what we ship, behind that service, until a manager of our own takes its place ([D411](../decisions/D411-networkmanager-now-our-own-later.md)). Proven (proof, step 5): a Wi-Fi profile saved with `nmcli` landed in the area with its password, and after a reboot with nobody signed in the machine joined that network.
- **Bluetooth (built, on `main` since 2026-12-23, T896).** BlueZ keeps its files in `shared/bluetooth/`. It takes the folder from systemd (`StateDirectory=` in `50-rouge-bluetooth.conf`), so no mount is needed. One bluetoothd, loaded once at boot, with no per-user loading and no restart at sign-in. At each start the devices that a scan found nearby and nobody paired are removed: the area holds no list of other people's devices. Tested on our image with two virtual controllers: a pairing survives a restart with nobody signed in, and the two devices connect again (`BT1` to `BT3`).
- **The computer's name (D33), language, keyboard and time zone (D421).** Built (T863) as in [os/docs/computer-answers.md](../os/docs/computer-answers.md): systemd's own services keep them in `shared/computer/`, which a drop-in names to each of them (`SYSTEMD_ETC_HOSTNAME` and the like). A small step of ours checks the files when the area opens and after each change, keeps the last good one of each, sets the running name and the zone, and lists which questions have been answered.
  - This replaces the unit that was to read `shared/hostname`: since systemd takes the place of its files from its environment, hostnamed's own file can be the store.
  - A person's own language and keyboard win once that person is chosen on the sign-in screen. There is one time zone, the computer's: a person has none of their own (D421).
  - First-boot setup proposes a name and the user may change it. Who may change it later: administrators only (D112). Who may change the other three later is not decided (D421); today systemd's services ask for an administrator.
- **VPNs are sandboxed apps** (D412): the system has none of its own, so nothing of a VPN is kept here or added to NetworkManager. The app keeps its settings in its own folder. Which VPN app a person has picked, whether they stay offline without it, and whether its devices may reach their programs are that person's settings ([D466](../decisions/D466-choosing-and-losing-a-vpn.md)). The interface through which the app gets its tunnel is designed (T1114).
- **A cable with a login (802.1X) is not offered yet.** D35 has it for each person. From the first stage of our own manager, cables are systemd-networkd's; whether such a login is the computer's or the person's is open ([spec 42](42-networks.md), section 9).

### 3.4 Layout and writers

```
/var/lib/rouge/shared/            the machine area's shared/ directory, root-owned, mode 0700
├── computer/                     locale.conf, vconsole.conf, localtime, hostname: written by localed, timedated and hostnamed (section 3.3)
├── networkmanager/               → /etc/NetworkManager/system-connections/ (keyfiles, mode 0600)
├── networkmanager-state/         whether Wi-Fi is on, NetworkManager's own file (T2344)
└── bluetooth/                    → BlueZ's state directory
```

- Only NetworkManager, bluetoothd, systemd's three services and our step that checks their files write here, each in its own place. No user process writes the files directly. CI checks that nothing else ever appears in `shared/`. That is the "explicit, enumerated list" (D30) made testable.
- **Removing a user:** the networks and devices they added stay; they belong to the machine. Their keyslot on the machine area is wiped (section 3.6.2).
- **Resetting a user** changes nothing here.
- **Factory reset** deletes the users' and machine's subvolumes and clears the TPM, so shared config is gone (section 10).

### 3.5 The complete list

1. The computer's name, and its language, keyboard and time zone (D421).
2. Every saved Wi-Fi network: name, security type, password or certificates.
3. Every paired Bluetooth device: address, name, link or long-term keys.
4. Every certificate that an administrator added for a company or a school (D573): the certificate, who added it and when. Put in place at each start; not built yet (T2401).

Nothing else is shared config. One further system item sits in the machine area but is not a setting: on machines without a usable TPM, homed's record-signing key pair, which cannot be derived there (section 8.4). That this sits beside "the whole of shared config" (D35) needs the owner's confirmation (section 15).

### 3.6 Offline protection: the machine area (decided: D110)

**Built:** a 128 MiB LUKS2 image on the machine subvolume, opened at boot with a key derived in the TPM (`os/files/machine-area/rouge-machine-area`, `machine-secret`). It holds the account service's records, paired Bluetooth devices, crash records and services' state.

**Not built:** the binding of its key to our signed boot policy, the encrypted TPM session, the per-user key slots, and the mode without a TPM, which belongs to a separate variant since D188. A machine without a TPM gets no machine area today, so no account can be made.

The design below is the target. What exists, file by file: [os/docs/sealing.md](../os/docs/sealing.md).

#### 3.6.1 The design in plain words

- The machine gets one small encrypted area of its own, built like a user's folder and sitting beside the users' folders, so nothing is encrypted twice.
- It holds shared config, a few kilobytes, and the account cards (D111).
- It opens automatically at boot, with a key that only this machine's TPM can produce when our own signed system starts. If the TPM ever refuses, any user signing in opens it instead.
- Someone who takes the disk can neither read it nor plant anything in it. They can only break it, or put back an old copy they took earlier.

#### 3.6.2 How it works

**Storage.** `machine.area` on the `@machine` subvolume is a LUKS2 image file of a small fixed size, with btrfs inside so that damage is reported by checksums. systemd-cryptsetup opens it from `/etc/crypttab`, which accepts a file as well as a device ([crypttab](https://www.freedesktop.org/software/systemd/man/latest/crypttab.html)), with `headless=yes` so it never prompts. A file rather than a partition: user folders are already stored this way, and it needs no extra partition. **Size:** btrfs needs at least about 109 MiB (proof, step 4), so the area is 128 MiB (part of D110). A smaller filesystem would allow less, at the cost of btrfs's checksums.

**Room for each** (built, T916). Of the 128 MiB about 32 MiB can hold files. So each folder in the area is held by a limit of the file system's own, counted over everything under it: `shared/` 4 MiB, `crash/` 6 MiB, `services/` the sum of what is declared inside it and 1 MiB (T2653), and inside them each service the number it declares, at most 4 MiB. At least 8 MiB stay free for the accounts, which have no limit; the source checks fail when the limits would leave less. A folder at its limit refuses more ("Disk quota exceeded") and keeps what it has. How a service declares its number: [os/docs/service.md](../os/docs/service.md).

**Battery history (built, T1537).** UPower's history (seven days; five files a battery, mice and keyboards with batteries included) is in `services/upower/`, 4 MiB, and the choice of a charge limit in `services/upower-state/`, 256 KiB, both root's alone. Both are kept across restarts and erased by a factory reset. They are in the encrypted area because the file names hold the model and serial number of each device and the lines say when the computer was used. With no machine area UPower keeps them in memory, as before. Any account reads the history through UPower.

**Keyslots: one for the TPM, one per user.**
- **The TPM slot.** Its secret is computed inside the TPM, as an HMAC of a fixed label with the TPM-resident key (section 8.4), which the TPM uses only under our signed boot policy. It is not a blob sealed by the TPM: sealing needs only public information (the TPM's storage key and the policy), and systemd-cryptenroll even enrolls a TPM that is not present (`--tpm2-device-key`, v255; [systemd-cryptenroll](https://www.freedesktop.org/software/systemd/man/latest/systemd-cryptenroll.html)). With a sealed slot anyone could build an area that our boot would open, holding a planted keyboard or network. The published attacks on TPM-unlocked Linux disks exploit this kind of gap ([oddlama, January 2025](https://oddlama.org/blog/bypassing-disk-encryption-with-tpm2-unlock/); [Fedora ticket](https://forge.fedoraproject.org/security/tickets/issues/7)).
  - A small unit computes the secret into memory over an encrypted TPM session, so it cannot be read off the bus, and erases it after use (`keyfile-erase`).
  - Proven (proof, step 4). The key is a keyed-hash key created inside the TPM, with a policy on PCRs 7 and 16. The secret is computed with `tpm2_sign` using that key, in a salted, encrypted policy session; `tpm2_hmac` does not work under a policy session (`TPM_RC_AUTH_UNAVAILABLE`). The result is 32 bytes and the same at every boot; computing it took 635–739 ms, and systemd-cryptsetup then opened the area in 304 ms with no prompt and erased the key file. After a PCR change standing in for a changed boot, the TPM refused and the area did not open through it. Nothing secret is stored on disk.
  - At boot the area opens **only** with that secret, so a token planted in a substituted header is never used. The proof answered the token question: systemd-cryptsetup, given a key file, does not fall back to LUKS2 tokens, even a planted token enrolled for the current PCRs. Plain `cryptsetup open` does: given a wrong key file, it opened the area through the planted token. **Rule:** any code of ours that opens the area outside crypttab, such as the sign-in path with a user's slot, passes `--disable-external-tokens --key-slot N`; with either option the planted token was refused (proof, step 4).
- **One slot per user.** The secret is 32 random bytes in `~/config/machine/area.key`, root-only, inside the user's own encrypted folder. It is not the password, so password changes and recovery-key resets need no hook here, and the slot can use a fast key derivation. A LUKS2 token on each slot records the username. Proven (proof, step 4): a user's slot opens the area, also when the TPM refuses (in 201 ms); a removed slot is refused while the others still work.
- **Limit:** LUKS2 has 32 keyslots (`LUKS2_KEYSLOTS_MAX` in cryptsetup's source), so one TPM slot and up to 31 users.
- **Adding a user:** when the account is created, or at their first sign-in, the account service writes the secret and adds the slot. **Resetting a user:** a new secret goes into the recreated `config`, and the old slot is replaced. **Removing a user:** their slot is wiped and their folder erased. The area's volume key does not change: a former user who deliberately extracted it could read the area later if they get at the disk. An administrator can choose "Renew the machine area's key" (cryptsetup online re-encryption); it is not automatic. Taken as recommended with D110, not separately confirmed by the owner.

**At each sign-in** the session service tries the user's secret on the area:
- The area is open and the secret opens it too: nothing to do.
- The area is not open (the TPM refused or was cleared): the secret opens it, and the system re-enrolls the TPM slot. Networks and devices appear from then on. Re-enrolling needs the TPM to compute the secret, so it waits for a boot the TPM accepts (proof, step 4).
- The area is open but the secret does not open it: the area in use is not this machine's own. Settings warns, and the area is closed and set aside until an administrator decides.

#### 3.6.3 What someone with the disk can and cannot do

| Attempt | Result |
| --- | --- |
| **Read the area** | Cannot: only our boot or a user's secret opens it |
| **Change its contents to something chosen** | Cannot: changed encrypted bytes decrypt to unpredictable data, which btrfs's checksums report. No fake keyboard or network can be planted. |
| **Replace the area with one they built** | Cannot: they cannot produce the TPM slot's secret |
| **Corrupt it** | Can, as with any disk they hold. Networks and devices are lost and must be added again. |
| **Put back an older copy they took earlier** (needs the disk twice) | Can. A network or device removed since comes back: the case that matters is a lost keyboard that was removed and becomes trusted again. A removed user's keyslot comes back with the old header. |
| **A user of this machine reads it offline**, with their own secret | Can: they can read every Wi-Fi password and Bluetooth key. Settings hides these, but that is a convenience, not a cryptographic barrier. |
| **Boot another OS on the same machine** | Same as reading: the TPM will not compute the secret outside our boot policy |
| **Take over the TPM and replace its key** (on PCs the TPM's owner password is usually empty, **from memory, unverified**) | The real area stops opening, as if the TPM refused, and they could build one that opens with their key. It is caught at the first sign-in, when that user's secret does not open it. Before that, a planted keyboard could type at the sign-in screen, which cannot sign in without a password. |

**Rollback.** Closing that gap takes a generation number inside the area and a copy in each user's folder, compared at sign-in. It catches a rollback only at the first sign-in. **Recommendation:** accept the gap in v1; the worst outcome is a removed device or network trusted again. Taken as recommended with D110, not separately confirmed by the owner.

**No TPM.** Two choices:
1. The area opens at the first sign-in. It stays protected offline, but before anyone signs in there are no networks or devices, and the sign-in screen is bare.
2. The area's key is kept in a plain file on the btrfs partition, outside the area. Everything works as with a TPM, but nothing is protected offline. Setup says so.

Proposed: 2, so the machine behaves the same everywhere. Taken as recommended with D110, not separately confirmed by the owner. **Not built.** D188 has settled it since: the product image refuses to install on such a machine, and a separate variant is for it.

**Cost.** Our code: one unit that computes the TPM secret; keyslot handling in the account service (add, wipe, re-enroll); the sign-in check. Everything else is systemd-cryptsetup, cryptsetup and btrfs as they are.

#### 3.6.4 Alternatives considered

| Alternative | Why it lost |
| --- | --- |
| Usual TPM keyslot (`systemd-cryptenroll --tpm2-device=auto`), sealed instead of computed | Simplest, but anyone can build an area that opens with it (3.6.2) |
| User slots keyed by the password | Needs a hook on every password change and reset; an old password that is missed keeps working |
| A partition for the machine | One more partition to lay out; an image file is how users' folders are stored already |
| TPM layer under the whole data partition (earlier revision, older layout) | User data encrypted twice; a TPM refusal locked out every user |
| Each shared item sealed separately | Better against rollback, more moving parts; judged too complex |
| Authenticated LUKS2 (dm-integrity) | Marked experimental in cryptsetup ([cryptsetup](https://gitlab.com/cryptsetup/cryptsetup/-/blob/main/man/common_options.adoc)), and still blind to rollback |
| EFI variables | Readable by any OS booted on the machine, and tiny (Windows requires only 128 KB in total; [EBBR discussion](https://www.github.com/ARM-software/ebbr/issues/77)) |
| Nothing protected | Wi-Fi passwords readable from the disk; a keyboard could be planted |

## 4. Caches and in-memory state

### 4.1 On record for Q58: sharing apps, runtimes and images between users

D34 defers this. The earlier design, kept here so the work is not redone:

- **Runtimes:** a machine-level Flatpak system installation holding runtimes only, written by Flatpak's system helper under a polkit rule allowing runtime installs for active users. Flatpak looks up runtimes in system installations as well as the user's ([flatpak-dir-utils.c](https://github.com/flatpak/flatpak/blob/main/common/flatpak-dir-utils.c)) and treats them as already-installed dependencies ([flatpak-transaction.c](https://github.com/flatpak/flatpak/blob/main/common/flatpak-transaction.c)). Hard part: a signed-out user's needs are invisible, so removing unused runtimes needed an idle period and re-download at sign-in. Saves roughly 2 to 4.5 GB per additional user (runtimes are 0.67 to 1.12 GB each; [03](03-app-model.md) section 3).
- **Container base images:** a root-written, read-only store listed in each user's `additionalimagestores` ([containers-storage.conf](https://man.archlinux.org/man/containers-storage.conf.5.en); [Red Hat](https://www.redhat.com/en/blog/image-stores-podman)). A rootless store not owned by the user can fail if permissions are wrong ([Red Hat KB](https://access.redhat.com/node/7016212)).
- **Protecting a shared cache, two routes:**
  1. Inside the machine's encrypted area: stops planting, not rollback (an older, validly signed runtime comes back until the next update). The area must then share free space with users' folders (an over-committed image) and costs an encryption pass on reads.
  2. Unencrypted but verified by the kernel on every read (composefs and fs-verity), with digests indexed in each user's folder: stops planting and rollback. But Flatpak has no composefs or fs-verity code (main branch, 2026-12-03) and ignores ostree's `fsverity` setting ([flatpak#6370](https://github.com/flatpak/flatpak/issues/6370)), so we would build it. Signed dm-verity images instead would mean re-signing every runtime and losing ostree's updates by difference.
- At download, Flatpak checks signatures and every object's checksum, and refuses older commits on update ([Larsson in flatpak#4031](https://github.com/flatpak/flatpak/issues/4031)); it does not re-check deployed files at launch.

### 4.2 Account cards (decided: D111)

- **What it is.** homed keeps a host-side copy of each user record, and checks that it matches the in-home copy and is signed by a trusted key ([homed](https://systemd.io/HOME_DIRECTORY/)). It also keeps a host copy of each user's blob directory (avatar, sign-in background) in `/var/cache/systemd/home`, "so that the blob data is available while the home directory is encrypted" ([blob dirs](https://systemd.io/USER_RECORD_BLOB_DIRS/)). For LUKS homes, the copy inside the image's header is encrypted ([homed](https://systemd.io/HOME_DIRECTORY/)), so the host copy is the only readable source before sign-in.
- **Is it strictly required?** Not for signing in. homed discovers `/home/*.home` images and rescans on demand (v258). The username is in the image's partition label. `homectl adopt` (v258) re-registers an existing home ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)). Signing in from the image alone works on the same machine (proof, step 1e): with the host copies removed (`homectl unregister`), `homectl adopt` of the image followed by a password sign-in succeeded in 1.5 s, and homed wrote the host copies back. It works because the record is signed by this machine's homed key. On a machine with a different key, adopting would need that key or a record signed by a key the machine trusts; that case is not tested.
- **Without it,** after every reboot the sign-in screen shows bare usernames: no real names, no pictures, no per-user language or layout, no "someone here uses the screen reader" (H2, H6), until each user signs in once.
- **If kept,** it is the second machine item beside shared config. It is a cache of per-user public data, rebuilt at each sign-in and deleted with the user. It holds the password hash: homed's host copy (`/var/lib/systemd/home/<user>.identity`) contains `privileged.hashedPassword` (proof, step 1). Whether homed still works with the hash stripped from its host copy is not tested; inside the machine area the hash is unreadable offline either way.
- **Decided (D111): keep it**, as the orchestrator recommended. It is small, holds nothing beyond each user's own public card, and without it the sign-in screen is worse for everyone and much worse for blind users.
- **Protection (D110).** The cards live in the machine area's `cards/` directory, bind-mounted at `/var/lib/systemd/home` and `/var/cache/systemd/home` before homed starts, so they are unreadable offline, including any password hashes. Integrity also rests on homed: it refuses a record not signed by its key, and the signed `blobManifest` covers the blob files when enforced ([blob dirs](https://systemd.io/USER_RECORD_BLOB_DIRS/)). If the TPM refuses: bare usernames until the first user signs in.

### 4.3 Other machine state

| Item | Strictly required? | Kept in memory instead? |
| --- | --- | --- |
| fwupd metadata and history | No. Metadata is re-downloaded on demand (a few MB). A capsule update's result is also reported by the firmware (ESRT) **(unverified that fwupd relies on it when its history is gone)**. | Yes |
| Time-sync stamp (`/var/lib/systemd/timesync/clock`) | No. It stops the clock going backwards on machines without a battery-backed clock. Laptops and desktops have one. | Yes |
| System journal | No | Yes, volatile by default. Persistent only in the TEST image, on the machine's subvolume (`test-journal`, 256 MiB at most; [22](22-sleep-and-power.md) section 11.5). |
| Persistent timer stamps | No. Use timers that do not need them. | Yes |
| Crash dumps | No. Backtrace goes to the volatile journal; a full dump can go into the user's own `~/config/crashes/` (to build). | Yes |
| Kernel crash records (what the kernel saved in UEFI variables when it stopped) | No, but without them a kernel stop leaves no evidence. **Built for both images (D157):** copied at the next boot into the machine area, `crash/`, root-only, newest 20 and 4 MiB at most ([22](22-sleep-and-power.md) section 11.4). | No: the point is to survive the restart |
| homed signing key | Yes, but derived from the TPM each boot (section 8.4). In the machine area only without a TPM. | Yes (derived) |
| Machine ID, NetworkManager's `secret_key` | Stable values are needed, but they are derived (section 8.4) | Yes (derived) |
| Random seed | systemd-boot keeps one on the ESP | Part of the OS (item 1) |

## 5. Inventory, item by item

Legend: **U** = in a user's folder; **S** = shared config; **C** = account cards (D111); **D** = derived at boot, not stored; **M** = memory only; **OS** = OS image or firmware.

| Item | Handling | Where |
| --- | --- | --- |
| **Wi-Fi networks and passwords**, enterprise ones included | Persistent NetworkManager profiles, available to every user (D35) | S |
| Wired network without credentials | NetworkManager's automatic default profile, generated at run time | M |
| Wired 802.1X | Per user, added in memory at sign-in | U |
| **VPN settings and credentials** | A VPN is a sandboxed app (D412) and keeps them in its own folder. It carries its own person's traffic and nobody else's ([D455](../decisions/D455-a-vpn-carries-one-persons-whole-session.md)). Routes are kept apart by person (tried in small, T1114). Name lookups are kept apart too; how is being designed with the network of each person's apps ([D454](../decisions/D454-each-persons-apps-share-a-network-of-their-own.md)). | U |
| NetworkManager state (`secret_key`, leases, timestamps) | `secret_key` seeds stable IPv6 privacy addresses and stable MAC randomization (`nm-core-utils.c`); derived. The rest in memory. | D, M |
| **Bluetooth pairings** | BlueZ's normal state, available to every user (D35) | S |
| **Sign-in screen language and layout** | The computer's, in shared config (the image's before setup; D421), with on-screen switches; then the selected user's (H2) | S, C |
| **Sign-in screen accessibility** | Shortcuts and switches always available; the screen reader starts if any account uses it; then the selected user's settings (H6) | OS, C |
| **Hostname** | Stored (D33); set when the machine area opens, changed through Settings (section 3.3) | S |
| **Time zone** | The computer's, in shared config; there is one, and no person has their own (D421) | S |
| Locale | The computer's, in shared config, for setup and the sign-in screen (D421); per user otherwise | S, U |
| **Machine ID** | Derived from the TPM-resident key; without a TPM, a random ID made at the first start and kept on the machine's subvolume (D180) | D |
| **Account list** | Discovered from `/home/*.home`; names and pictures from account cards | U, C |
| **Credentials** | The user's own LUKS keyslots and record | U |
| **Administrators** | `memberOf` in each signed record; signing key derived from the TPM (H5) | U, D |
| Fingerprints | Per user, loaded into fprintd at sign-in for lock-screen unlock only; a fingerprint cannot unlock an encrypted folder | U |
| **Printers** | Driverless IPP discovered at run time; saved printers per user. CUPS 3's per-user local server fits but has no stable release **(unverified, December 2026)** ([OpenPrinting 2026](https://events.canonical.com/event/154/contributions/1013/attachments/535/865/talk-openprinting-2026.pdf)); CUPS 2 on tmpfs until then. | U, M |
| **Display configuration** | Per user; the sign-in screen uses heuristics (preferred mode, scale from DPI) | U |
| Backlight, rfkill, color profiles | Firmware default at boot, then the user's | U, M |
| **Logs** | Volatile; persistent only in the debug image | M |
| **Crash dumps** | Backtrace only, volatile; full dumps into the user's folder | M, U |
| **Time sync** | Servers from the image; works before sign-in (H7) | OS, M |
| **Firmware, Secure Boot, TPM** | Firmware NVRAM and TPM | OS |
| **OS update state and channel** | bootc deployments; channel is the deployment's image reference | OS |
| **Swap, hibernation** | **Changed by D165 (owner, 2026-12-17): swap on disk and hibernation are both needed, in addition to zram; how and when are open (Q115, Q162, task T086). The way is decided (D571, 2026-12-30): our own, in encrypted files on the main partition, now in trial. Until they are built: their room on the disk is decided (D426, 2026-12-26): a partition made at installation, last on the disk, as large as the memory, between 8 and 32 GB, none on disks under 128 GB; it stays unused for now.** What this row said before: zram only. **zram built (task T085, branch base/memory, 2026-12-18; not yet on main):** `/dev/zram0` as swap, the size of memory (at most 16 GiB), zstd, priority 100, zswap off while it is in use, swappiness 100, page-cluster 0, set up at start by `rouge-zram-setup.service` and `dev-zram0.swap` (element `rouge/memory.bst`), with systemd-oomd able to end one app's scope at a time and never the session, as the protection until the memory guard of D173 exists and the backstop behind it later ([32](32-guarantees-base-system.md) section 2.2); measured in a VM, not yet on hardware ([32](32-guarantees-base-system.md) section 2.2); checked in every build by integrity test M1. Before it, on 2026-12-17, the image had no swap of any kind (checked on the lab desktop). Swap on disk is not built (T086); open points Q162 (d). No hibernation in v1: the image would hold every signed-in user's decrypted memory, and kernel lockdown under Secure Boot disables hibernation **(from memory, unverified for our config)**. **To re-examine under D119 (Q115):** moving from sleep to hibernation is the usual way to stop a sleeping laptop draining. | M |
| **Flatpak apps and runtimes** | The user's Flatpak installation at `~/config/flatpak/`; app records and data in `~/apps/<id>/` (D32, D34; [03](03-app-model.md) section 4) | U |
| **Container images** (agents, dev) | Per user, in `~/apps/<agent-manager>/containers/storage` (D34) | U |
| Container volumes, environment homes | `~/apps/<agent-manager>/envs/<env>/` | U |
| Subordinate UID ranges | Generated each boot from a fixed rule on the UID. Rootless Podman needs them, and homed does not provide them (proof, step 6). **Built (task T215, [D198](../decisions/D198-subordinate-ids-from-a-fixed-rule.md)):** 65,536 user and group IDs from `0x70000000 + (ID - 1000) * 0x40000`, written by the account service to `/etc/subuid` and `/etc/subgid`; 1,023 accounts on a machine. | D |
| **Fonts** | Image fonts; user fonts in `~/config/fonts/` | OS, U |
| **Keyrings** | `~/config/secrets/`, unlocked with the sign-in password | U |
| SSH host keys | No sshd in the product; debug image only | — |
| System users, unit enablement | `sysusers.d` and presets from the image | OS |

## 6. Multi-user mechanics

### 6.1 Two users at once and fast switching

- Each signed-in user has their own logind session and compositor instance. The sign-in screen is another instance, owned by a system user. Switching hands the GPU and input devices to the new active session (libseat, 02).
- Background sessions keep their apps, agents and VPN, and lose audio, input and screen to the active session.
- Memory for two sessions plus agents is to be measured (proof, section 14).

### 6.2 Network with two users

- Wi-Fi belongs to the machine (D35): a connection survives any user signing out, and every user sees every saved network.
- VPN and DNS: see the VPN row in section 5.
- An external disk can be used by two people at once, each after opening it at the computer ([D456](../decisions/D456-two-people-use-an-external-disk-together.md)). A drive asks each person once and then opens by itself ([D569](../decisions/D569-an-external-drive-asks-once-and-then-opens-by-itself.md); not built yet). Until that is built, whoever opened it has it alone.

### 6.3 Shared hardware

- **Audio:** per-user PipeWire; only the active session has the devices. WirePlumber releases Bluetooth audio for inactive sessions **(unverified for the current version)**.
- **Bluetooth:** one bluetoothd with every paired device. Input and audio devices follow the active session.
- **Printers, cameras, USB devices:** follow the active session.

### 6.4 Quotas, and agents after a reboot

- **Quotas.** Each homed LUKS image has a size. homed grows and shrinks it at sign-in and sign-out (`--auto-resize-mode`, default `shrink-and-grow` for LUKS2 with btrfs) and rebalances free space between homes by weight (`--rebalance-weight`) ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)). Each user's apps, runtimes and images count against their own folder (D34). **Measured in week four:** homed's default storage lost about 256 MiB of the partition per sign-in on btrfs, and sparse images let a full partition lock a user out; the build turns resizing off and keeps folders allocated in full, as a stand-in until Q121 is decided ([23-accounts-build.md](23-accounts-build.md) sections 6.6 and 6.7).
- **Agents after a reboot** wait for their user, even though the machine may now be online. Options:
  1. Accept it (default).
  2. **"Restart and resume", once** (recommended addition, Q49). Before an update reboot started by a signed-in user, the session enrolls a single-use unlock secret for that user's folder, sealed to the TPM under the next boot's signed policy. At boot it unlocks that folder, starts the user's network and agents, shows the lock screen, and is removed. This is Android's [Resume on Reboot](https://source.android.com/docs/core/ota/resume-on-reboot) and macOS's `fdesetup authrestart` **(from memory)**. homed does not offer it. It can be approximated with a temporary second password **(unverified that homed allows several on one LUKS home)**, or done in our own unlock service.
  3. TPM-only unlock for a user who opts in. This weakens that user's protection to "OS integrity plus lock screen" and needs our own service (Q25).

## 7. Hard cases

The Bluetooth keyboard at the sign-in screen and the hostname, once hard cases, are settled by D35 and D33.

**H2. Sign-in language and layout.** Recommended, with the first part decided (D421): the computer's language and layout until a tile is chosen, then that user's language (`preferredLanguage`, [user records](https://systemd.io/USER_RECORD/)) and layout (our own record field; homed has none). With one account the tile is preselected, so the screen is in that user's language from boot. This relies on the account cards (section 4.2); without them, the computer's, with on-screen switches whose choice is not stored.

**H4. Account list.** Discovered from `/home/*.home`; homed rescans on `SIGUSR1` (v258) and re-registers with `adopt` (v258). Names and pictures come from the account cards. If the cards are rejected, the screen shows bare usernames.

**H5. Administrators (decided, D112).** The first account is an administrator. Administrators add and remove users, rename the machine and change the update channel. Any signed-in user installs pending updates (they are vendor-signed), joins networks and pairs devices. Each user can wipe their own account. Only an administrator can factory-reset the whole machine. The proposal had let anyone at the sign-in screen factory-reset (ChromeOS powerwash pattern, [design](https://chromium.org/chromium-os/chromiumos-design-docs/powerwash)); the owner changed that. Consequence, not designed: if no administrator can sign in, the machine cannot be reset from the OS, and the remaining route is reinstalling from installation media (section 15). How administrator status is recorded, below, stays the recommendation; D112 did not address it.

| | Signed records with a TPM-held key (**recommended**) | Administrator list on the machine |
| --- | --- | --- |
| What marks an admin | `memberOf: wheel` in the user's record, signed with homed's key | A username list; polkit rules generated from it at boot |
| Trust anchor | homed's signing key, derived each boot from a TPM-resident key usable only under our signed boot policy. A forged record fails the signature check. | The machine area, whose TPM secret comes from the same key |
| Demoting a signed-out admin | homed updates the host copy, which wins at next activation. **Needs the account cards cache.** | Immediate |
| Mechanism exists today | Yes: homed signs records anyway, and polkit's admin group is standard | Needs our generated polkit rules, and adds an item to the machine beyond D35's list |

Pick: **signed records.** homed needs a signing key regardless, so a list would be a second mechanism. If the owner rejects the account cards cache, demotion needs a place outside the user's folder, and the list comes back as a question.

**H6. Accessibility at the sign-in screen.** A blind user needs speech before signing in. Others need large text, high contrast, zoom, sticky keys or an on-screen keyboard.

1. **Always available, nothing stored.** Keyboard shortcuts work on the sign-in screen and in first-boot setup: a dedicated chord to toggle the screen reader (Windows uses Win+Ctrl+Enter for Narrator and macOS Command+F5 for VoiceOver, **from memory**), plus an accessibility button reachable by keyboard and pointer. First-boot setup also announces the shortcut by speech after a short pause.
2. **Derived from the accounts.** The screen reader starts automatically if any account on the machine has it on. Visual aids follow the selected tile, applied as soon as it is selected; with one account, from boot.
3. A machine-wide sign-in accessibility setting, as Windows and macOS have. Out, unless options 1 and 2 prove insufficient.

- Recommendation: 1 plus 2. Option 2 needs the account cards; without them a blind user must use the shortcut after every reboot.
- Dependencies: Orca and a speech synthesizer are not in freedesktop-sdk (07 section 11), and the sign-in screen's session needs audio output. Paired Bluetooth headphones are available there, since every device is shared (D35).

**H7. What may run before anyone signs in (decided, D113).** With a saved Wi-Fi network in range or a cable, the machine can be online before sign-in. Allowed: time sync; checking for, downloading and staging OS updates. Whether the network wants a sign-in page is asked only for the setup of a new computer, where a person has just picked the network; the sign-in screen asks nothing ([D453](../decisions/D453-a-small-server-says-whether-a-computer-is-online.md)). Nothing belonging to a user runs: no agents, no sync, no VPN, no app updates (apps are inside users' folders, D34). Firmware metadata refresh can wait for a signed-in user. The machine listens on no network ports in the product image.

## 8. Implementation routes (verified December 2026)

### 8.1 Accounts and unlock: systemd-homed or our own (D114, superseded by D134)

> **Changed on 2026-12-14 (D134).** homed failed the stress test of section 14.1, and the owner decided that we own the account service end to end. homed is replaced by our own service on LUKS2, logind and systemd's user database interface. What follows in this section, and every mention of homed in sections 1.1, 3.6 and 8, describes the homed wrapper, which is history: the image has our own service ([26](26-account-service.md)), and the wrapper's code was removed on 2026-12-27 (T1503). The two homed exceptions to D25 went with it.

- **homed today.** systemd 262 is current and 263 is in development ([homectl v262](https://www.freedesktop.org/software/systemd/man/latest/homectl.html); [devel](https://www.freedesktop.org/software/systemd/man/devel/systemd-homed-firstboot.service.html)).
  - Backends: `luks`, `fscrypt`, `directory`, `subvolume`, `cifs`.
  - Unlock: password, PKCS#11, FIDO2, recovery key. No TPM.
  - `firstboot` (v256); `adopt`, `register`, signing-key management and `SIGUSR1` rescan (v258).
  - Signing keys live in `/var/lib/systemd/home/` ([systemd-homed](https://www.freedesktop.org/software/systemd/man/latest/systemd-homed.service.html)). We provide them in memory, derived (section 8.4).
  - GNOME OS still waits on homed integration ([Vovk, February 2026](https://blogs.gnome.org/adrianvovk/2026/02/18/gnome-os-hackfest-fosdem-2026/); nothing newer found, **unverified after July 2026**).
- **Backend.**
  - `luks` with btrfs inside (D36): per-user crypto and quotas. Costs a loop file on btrfs (mark it NOCOW). User data is encrypted once.
  - `fscrypt` would be ideal, but btrfs fscrypt is not in mainline. The v7 series was posted in May 2026 and was still under review in June ([v7](https://lkml.iu.edu/hypermail/linux/kernel/2605.1/09925.html), [June review](https://lkml.iu.edu/2606.0/01796.html)); btrfs-progs support reached v3 in July ([progs v3](https://lkml.iu.edu/2607.0/13896.html)). No merge found **(unverified after July)**.
- **What the proof showed** (proof, steps 1, 1e and 8):
  - Works: one LUKS2 image per user with btrfs inside; two users; signed out means locked (the device-mapper device is gone); after an unclean shutdown the next sign-in ran a filesystem check and went on normally; adopting a home from its image alone (section 4.2).
  - Times: `homectl activate` 3.2–4.2 s (11.2 s on a cold first run), sign-out 2.4–3.7 s, a password sign-in over ssh 4.5–4.6 s. No throughput loss was visible inside the encrypted home, but the test bed cannot show that LUKS is free.
  - Brittle around its record: homed keeps three copies (host, LUKS header, inside the home). When it could not write one of them, they diverged and locked the user out for good. The host copy holds the password hash. One assertion crash was seen during an unusual sequence (section 1.1).
  - It fights a read-only root: our account service must wrap every homed call, or we carry a small homed patch (section 1.1).
- **Our own service** would replace homed's LUKS lifecycle, signing and resize. Reasons: a literal three-entry root with no unlock window, restart-and-resume, TPM opt-in unlock. Several engineer-months **(estimate)**.
- **Decided (D114), as the orchestrator recommended:** homed `luks` for v1, with every homed call made by our account service, and the two homed exceptions to D25 accepted (section 1.1); on condition that it passes a stress test on our image (section 14, step 10), which has not been run. If it fails, we write our own account service. fscrypt when btrfs gains it. systemd itself stays (D123).

### 8.2 Our own sign-in screen

- The greeter talks to homed directly: lists homes, reads account cards, offers the recovery key and FIDO2.
- It switches language, layout and visual accessibility as tiles are selected, and hosts the screen-reader shortcut. It has no factory-reset action: only an administrator can factory-reset (D112).
- Session start still goes through PAM (`pam_systemd_home`, `pam_systemd`). **To change:** `pam_systemd_home` calls homed directly, past our service; session start should go through the service, which needs our own PAM configuration in place of freedesktop-sdk's (Q123; [23-accounts-build.md](23-accounts-build.md) section 11). A small login daemon (greetd, or our own) is enough. No GDM, and no AccountsService, which freedesktop-sdk lacks (07 section 11).

### 8.3 NetworkManager and BlueZ

- **NetworkManager with wpa_supplicant** has every piece, all verified: persistent keyfile profiles for Wi-Fi; in-memory profiles restricted to one user with `permissions` ([settings](https://networkmanager.dev/docs/api/latest/settings-connection.html)); agent-owned secrets; disconnect when a profile's user signs out. iwd keeps its own per-network files and adds nothing here.
- **BlueZ** stores devices as files under its state directory ([settings storage](https://nest-open-source.googlesource.com/manifest_repos/bluez/+/0f58a92c1832a19f4dde9157887990db88e7c7fd/doc/settings-storage.txt)), which lives in the machine area (section 3.3). Nothing to change upstream.

### 8.4 One TPM-resident key, several derived values

**Not built in this form.** Built: the key is made again at every boot from the TPM's seed and bound to no boot policy, and only the machine ID and the machine area's key are derived from it (`os/files/bootc/dracut/90rouge-machine-id/`, `os/files/machine-area/machine-secret-tpm2`). Without a TPM the machine ID is a random one kept on the machine's subvolume (D180), and there is no machine area. The list below is the design; [os/docs/sealing.md](../os/docs/sealing.md) has the detail.

- At first boot a keyed-hash key is created inside the TPM's non-volatile memory. It can be used only under our signed boot policy. It is firmware/TPM state, not a file.
- Each boot, early services compute HMACs with it to produce: the machine ID; NetworkManager's `secret_key`; the seed of homed's signing key pair, written to `/var/lib/systemd/home/` in memory; and the machine area's TPM keyslot secret (section 3.6.2).
- A factory reset clears the TPM, so every derived value changes and old account records stop being trusted.
- Every TPM call here uses an encrypted session, so the results cannot be read off the bus of a discrete TPM.
- Someone who takes over the TPM can replace this key (3.6.3). Every derived value then changes, and the machine area's sign-in check catches it.
- **Proven:** the machine area's secret, computed this way (proof, step 4; section 3.6.2). The other derived values were not tested.
- **Built, for the machine ID only** ([08](08-base-build.md) section 7.2; x86_64, software TPM): the initrd creates a primary keyed-hash key in the TPM's owner hierarchy and takes the HMAC of a fixed label. A primary key is derived by the TPM from its seed and the key's template, so the same key comes back at every boot and nothing is stored, which differs from the non-volatile key described above. The key has to be created as an unrestricted signing key (`fixedtpm|fixedparent|sensitivedataorigin|userwithauth|sign`); with tpm2-tools' default attributes the TPM refuses it. The ID is ready before PID 1 reads it and is the same after a reboot (test E1). Not built: the binding to our signed boot policy, the encrypted session, and the other derived values. Since week four the key is also made with `noda` (no dictionary-attack protection): with an empty authorization value the protection guarded nothing, and power cuts were counted as failed authorizations until the TPM refused the key ([23-accounts-build.md](23-accounts-build.md) section 6.9). The derived ID changed with the template.
- **Built, for the machine area** ([23-accounts-build.md](23-accounts-build.md) section 2.1): its secret is the HMAC of a second label under a key of the same kind. homed's signing key pair is homed's own, kept inside the area, as the stand-in for the derived key. Not built: the same list as above, plus per-user key slots and a TPM-less mode.
- **Built, the seam** (2026-12-19, [D181](../decisions/D181-machine-secret-seam.md); `os/docs/sealing.md` section 5): the area's script no longer talks to the TPM. It asks `/usr/libexec/rouge/machine-secret`, which asks the machine's keeper, one executable per kind (`tpm2` is the only one yet), chosen by the machine from the image's ordered list and never by anything on the disk. The keeper's answer for the label `rouge machine-area v2` goes through HKDF-SHA256 with the use and the keeper's name, and that is the key, in slot 1. An area made before the seam keeps its old key in slot 0 beside the new one, so that the previous image still opens it after a rollback (tests MS1 and U3). Not built: a keeper for a machine without a TPM, so such a machine still has no area.
- **Built, the stand-in keeper and a variant's hook** (2026-12-21, T260 stages three and four; `os/docs/sealing.md` section 5, `os/docs/hardware-variant.md`): the TEST/dev image has a second keeper, `none`, asked only when the TPM's keeper says there is no TPM on this machine (never when a TPM is expected and missing, slow or failing: that stops the start). Its key is a file in its state folder on `@machine`: whoever has the disk has the key, and a critical line in the log says so at every opening. No product image carries it or its list (`os/tools/keepers-check`, in lint, on the images' own files). A hardware variant's own keeper is one executable at `/usr/libexec/rouge/variants/<name>/machine-secret` named by one line in `/usr/lib/rouge/variants/<name>/machine-secret.conf`; it is asked first, and a half-made, doubled or misnamed hook stops the start instead of falling through. The name of the keeper that made an area is written beside it, for messages only: it never chooses. Tests: unit tests, D3 (a machine without a TPM makes an area and an account that last), MS2 (the hook with a test keeper put in place at run time). Not built: moving an area from one keeper to another; what a product image does on a machine with no keeper.
- **Decided, a machine with no security chip** (D188, the owner, 2026-12-21; not built): the product image refuses to install without a TPM 2.0 or a supported security chip. A separate variant, harder to find, installs on such a machine, with a passphrase asked at every start or with no protection; it brings its keeper through the variant's hook above. A chip that binds the secret to the machine but not to the system started is accepted, and Settings says which protection a machine has. A machine installed with a chip that later shows none stops with a clear message and never falls back. Open points: Q174.
- **Unverified:** whether homed accepts a key pair we provide this way (its key type and format).
- Without a TPM: the machine ID is made at random at the first start and kept in the file `machine-id` at the top of the `@machine` subvolume, which the initramfs reads at every later start ([D180](../decisions/D180-machine-id-without-a-tpm.md); built, test D3). It is not taken from the firmware's UUID, as this line said before: systemd reads one only in some virtual machines, and the signed command line cannot differ per machine. A machine is waited for a TPM only when its firmware, its ACPI tables, its device tree or a device says it may have one. NetworkManager's key random per boot (addresses change at every boot), homed's key and the machine area's key in files (section 3.6.3).

## 9. Access rules

### 9.1 Apps (Flatpak), per D24 and D26

**Decided (D26):** apps get read-write access to everything in `~/files` by default, not per-file grants through the file picker. Details in [03](03-app-model.md) section 5.

| Need | Mapping |
| --- | --- |
| App reaches its own folder | App code lives in the user's Flatpak installation, `~/config/flatpak/` (D34; T091); installing there works (proof, step 3, which used `~/config/cache/flatpak/`). The app's private data must move from `~/.var/app/<id>` to `~/apps/<id>/data/`, and this is not optional: with the root read-only, no Flatpak app starts, because Flatpak creates `~/.var/app/<id>` on every run (`mkdirat(.var): Read-only file system`; proof, step 3). Flatpak 1.18.6 has no option for it, and `.var/app` is still hard-coded on the main branch (2026-12-03). The symlink fallback is ruled out by D25, and a per-app fake `HOME` failed in the proof. Two routes remain, set out with their costs in [03](03-app-model.md) section 4.4; the choice was Q16, and the owner chose a carried Flatpak patch, offered upstream (D108); a root helper that starts each app in its own mount namespace (proven, without a graphical session) is the fallback. |
| App reaches `~/files` read-write | A global override generated from the image: `filesystems=~/files;!home;!host;!host-etc;!host-os`. **The system installation does not work as its place:** Flatpak 1.18.6 shows a system-wide `overrides/global` but does not apply it to apps from a user installation, even with nothing installed system-wide (proof, step 3). In the user installation's `overrides/global` it works: it cancels an app's `home` and grants `~/files`, and `xdg-documents` resolves to the folder that `user-dirs.dirs` names, `~/files/Documents` (D407). But that file is under `~/config`, which the user owns, so the user and any host process running as them can change it. Where it lives follows D108 ([03](03-app-model.md) section 5): with the Flatpak patch, the patch also makes Flatpak apply the system override to user installations, and the override stays in the system installation, in memory, generated from the image; with the root helper, the helper mounts the image's copy read-only over the user installation's `overrides/global` in each app's namespace (not tested). |
| App does not reach other apps or `~/config` | Nothing but `~/files` and its own data directory is mounted into its sandbox. `home` and `host` are denied as above. **Specific paths an app requests survive `!home`** (proof, step 3): a test app's `--filesystem=~/config/secrets` and `--filesystem=~/apps:ro` were still mounted. The store therefore writes a per-app override negating each requested path outside `~/files` (`!~/config/secrets;!~/apps`); the proof verified that this works. Apps asking for `org.freedesktop.Flatpak` (host command escape) are refused by store policy (Q15). |
| XDG user directories | `~/config/xdg/config/user-dirs.dirs` sets `XDG_DOCUMENTS_DIR=$HOME/files/Documents` and `XDG_DOWNLOAD_DIR=$HOME/files/Downloads`, and `XDG_PROJECTS_DIR=$HOME/files/Projects`; Desktop, Music, Pictures and Videos are Home itself, `$HOME/files`; Templates and Public are disabled, `$HOME/` ([D407](../decisions/D407-the-standard-folders-of-a-person.md)). Flatpak resolves `xdg-documents`-style permissions through these. |
| What the app sees as home | `HOME=/home/alice` (Flatpak keeps the real path). Inside the sandbox, that directory contains only `user/` (bind mount) and the app's own data directory, with `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME` and `XDG_STATE_HOME` pointing into it. `~/apps/<other>` and `~/config` do not exist there. |
| Extra permissions | Static changes: recorded in `~/apps/<id>/app.toml`, the source of truth, and written by the store into the installation's `overrides/<id>`. Dynamic portal grants (camera, location, background, screenshots): the portal permission store at `~/config/xdg/data/flatpak/db`, keyed by app ID. Both are removed with the app (section 10). |

**What D26 costs, and what limits the damage.** Any installed app can read, change, encrypt or delete every document: ransomware-style damage, exfiltration (61% of Flathub apps have network access, [03](03-app-model.md)) and silent corruption. Mitigations, in order of value:

1. **Continuous snapshots** inside the user's own filesystem, covering `files`, `apps` and `config` (D39), read-only. This is the same mechanism as agent undo (D38). Schedule, retention and disk budget are proposed in [09](09-agent-safety-snapshots.md) sections 1.4 and 5 (Q100). Restoring one file or the whole folder is a Settings action.
2. **A record of who changed which file.** Each Flatpak runs in its own cgroup (`app-flatpak-<id>-<n>.scope`). fanotify reports the writing process, so the change record kept beside the snapshots says "files changed by app X" and allows "undo everything this app changed since …" ([09](09-agent-safety-snapshots.md) section 3). The proof attributed every one of about 46,000 events to the right cgroup (proof, step 7.5); the cost under real load is still to measure.
3. **Mass-change detection.** If one app rewrites or deletes many files quickly, a snapshot is taken at once, the app's cgroup is frozen and the user asked (proposed thresholds in [09](09-agent-safety-snapshots.md) section 5.3, Q100).
4. **Store policy and curation:** verified apps first, network access shown on install, no host escapes (Q15).
5. **Per-app tightening** for apps the user distrusts: a "files only through the picker" switch that sets `!~/files` for that app.
6. **Off-machine backup**, a launch feature (D100); the design is proposed in [20](20-backup.md) (Q102).

What none of these stop: an app with network access reading documents and sending them out. Only per-app tightening, or per-app network policy (Q17), reduces that.

### 9.2 Agents, per D23

- The agent container mounts `/home/alice/user` read-write at the same absolute path. Its own home, harness credentials and nested container storage live in `~/apps/<agent-manager>/envs/<env>/`, mounted at a container-only path. `~/config`, other apps' folders, `/run/user`, the session bus and the host Wayland socket are not mounted (05). The one proposed exception is the user's Flatpak installation, read-only, so an agent can run its own instance of an installed app (Q29; 05 section 2).
- **Extra permissions** ("this agent may read `~/apps/org.gnome.TextEditor`", "this agent may read the display settings") are entries in the environment's policy file, `~/apps/<agent-manager>/envs/<env>/policy.toml`. Each entry names a path, read-only or read-write, and when it was granted and by whom. envd, which runs as root, reads it and adds the mounts. Agents cannot write their own policy, because it is outside what they mount.
- Agents never reach shared config: they have no access to the host's NetworkManager, bluetoothd or hostnamed.
- Agents exist only while their user is signed in (section 1.4).

### 9.3 Keeping the root unwritable, and where XDG points for the session

- Root of the folder: owned by the user, as homed requires, and held read-only by a mount that our account service lifts only for homed's own record writes (section 1.1).
- Host session (our desktop components, systemd user manager, PipeWire, portals, Flatpak's own state):

| Variable | Points to |
| --- | --- |
| `XDG_CONFIG_HOME` | `~/config/xdg/config` |
| `XDG_DATA_HOME` | `~/config/xdg/data` |
| `XDG_STATE_HOME` | `~/config/xdg/state` |
| `XDG_CACHE_HOME` | `~/config/cache` (excluded from snapshots and backup). [Files keeps its thumbnails in its own app directory](../decisions/D507-files-thumbnail-storage.md). |
| `FLATPAK_USER_DIR` | `~/config/flatpak`, a subvolume of its own (the user's apps and runtimes, re-downloadable, excluded from snapshots; not under `~/config/cache`, which an app granted `xdg-cache` would reach; [03](03-app-model.md) section 4.1) |
| `FLATPAK_APP_DATA_DIR` | `~/apps/{id}`: each installed app's folder, with its data, settings, cache and temporary files in folders of their own ([03](03-app-model.md) section 4.4) |
| `XDG_RUNTIME_DIR` | `/run/user/<uid>` (tmpfs) |
| `GNUPGHOME` | `~/config/xdg/data/gnupg` (gpg otherwise fails: "can't create directory") |
| `HISTFILE` | `~/config/xdg/state/bash/history` (bash otherwise writes `~/.bash_history`) |
| `PYTHON_HISTORY` | `~/config/xdg/state/python/history` (Python 3.13 and later; otherwise history is lost silently) |
| `SQLITE_HISTORY` | `~/config/xdg/state/sqlite/history` (otherwise history is lost silently) |

- **The XDG variables are not enough** (proof, step 2). Most programs tested follow them (less, wget, vim, tmux, nano, flatpak). The four variables added above cover gpg, bash, Python and sqlite; the paths are proposals. Two programs need more:
  - **git** uses `$XDG_CONFIG_HOME/git/config` only if that file already exists, and otherwise fails on `~/.gitconfig.lock`. The account service creates an empty `~/config/xdg/config/git/config` when it creates `config/`.
  - **ssh** has no relocation: it cannot remember host keys (`~/.ssh/known_hosts`). A `~/.ssh` link into `config/` would be a fourth entry in the root, which D25 rules out. Open; the options are to set `UserKnownHostsFile` and `IdentityFile` to paths under `~/config/` in the image's system-wide ssh client configuration (not tested), or to patch ssh.
- **How the variables are set** (proof, step 2): `pam_env` lines with paths written as `/home/@{PAM_USER}/config/...` (`@{HOME}` did not work), for the PAM session, plus a user environment generator in `/etc/systemd/user-environment-generators/`, for the systemd user manager. Both reached the session. Not `/etc/environment.d/*.conf` with `${HOME}`: it leaked an unexpanded `${HOME}` into the session and overrode `pam_env`. **Built (T091):** the account service ships both, with the variables of the table above plus `FLATPAK_APP_DATA_DIR=~/apps/{id}/data` (D108): `/usr/lib/rouge/session-env.conf`, read by a `pam_env` line in the `rouge-signin` PAM service, and the generator `/usr/lib/systemd/user-environment-generators/50-rouge-session` (under `/usr`, so verified with the image), which sorts before Flatpak's `60-flatpak` and acts only for a home `/home/<user>` that holds `config` (the folder attached; lingering, which would start the user's manager at boot with the folder closed, is enabled for no one). `pam_env`'s `DEFAULT=` sets the value whatever the PAM environment held before (checked in Linux-PAM 1.7.3's source). The service also makes `config/flatpak` (the Flatpak installation) and `config/cache` (the session's `XDG_CACHE_HOME`) as btrfs subvolumes of their own when it makes a folder, and at sign-in if one is missing, so that a snapshot of `config` leaves them out. A short-lived thread of the service makes them with the user's file identity: it unshares its file-system attributes, takes the user's fsgid and fsuid by raw system call (its real and effective IDs stay root's, so the user cannot signal it, and there is no second process holding the service's memory), sets umask 077 and makes the subvolume, so each is the user's, 0700, from the moment it exists, and the kernel checks the user's permission to make it (tested: in a `config` of root's, 0755, it is refused with `EACCES`). The service waits for the thread at most 10 seconds; one that does not come back is reported and the sign-in goes on. At sign-in, the one thing repaired is the empty placeholder a restored snapshot shows in place of a nested subvolume (inode 2, read only once `fstatfs` says btrfs): the same kind of thread removes it, as the user, and makes the subvolume again; if the kernel refused the user that removal it would be left and reported, never removed as root (on kernel 7.3.8 the user's removal works, test F6; the placeholder's owner there followed the nested subvolume's maker: the user's for one the service made, root's for one root made). Anything else there, a directory or subvolume of root's included, is left as it is and reported in the sign-in's reply: root never removes anything by name inside a folder. A plain directory of the user's there is left as it is, and a snapshot of `config` then includes it.
- Our own settings use named folders: `~/config/network` (VPNs and wired 802.1X), `display`, `input`, `account`, `secrets`, `printers`, `fonts`, `fingerprint`, `desktop`, `machine` (the machine-area key). Third-party host components use the `xdg/` subtree. CI fails on any write elsewhere.

## 10. Reset and removal, as exact operations

**Remove one app** (`org.example.App`, user signed in), as in [03](03-app-model.md) section 9:

1. `flatpak kill org.example.App`.
2. Delete `~/apps/org.example.App/`: the app's record and data.
3. `flatpak uninstall org.example.App`, then `flatpak uninstall --unused`, in the user's installation: code, override, exports, and runtimes no other app of this user needs.
4. `flatpak permission-reset org.example.App` against the user's permission store: portal grants and document-portal entries.
5. Delete the desktop's files keyed by the app ID: `~/config/xdg/config/autostart/org.example.App.desktop` (Background portal), `~/config/xdg/data/applications/org.example.App*` (DynamicLauncher), default-app entries in `~/config/desktop/`. Its notifications go too, also when the app is removed and its data kept (T770). They lie in `~/config/cache/desktop/notices.db`, which only the desktop's program opens, so that program deletes them as the app goes. If the person is not signed in then, it compares with the installed apps at their next sign-in ([the page](../kit/docs/proposals/notifications-and-controls.md), section 6; not built yet, T1599).
6. Files the app wrote into `~/files` stay.

If only step 2 happens, the store's reconciliation runs steps 3 to 5 ([03](03-app-model.md) section 4.2).

**Reset one user** (keep the account and `~/files`; run as the user signs out, or by an administrator with the user's password). This is not the "wipe" of D112: D128 defines that as removal, below. Reset stays a separate operation:

1. Sign the user out; stop their agents and environments.
2. With the folder activated, delete the `apps` and `config` subvolumes and recreate them empty. This removes app data and records, the Flatpak installation, container images and environments, VPNs and every setting.
3. Shared config is untouched: networks and devices they added stay.
4. Keep `~/files` and its snapshots, the account record, password and picture.
5. At the next sign-in a fresh keyring is created (saved passwords are gone; warn) and the desktop starts with defaults. A new machine-area secret is written into the new `config`, and their old keyslot is replaced (section 3.6.2).

**Remove a user** (an administrator, or the user themselves: this is what "wiping one's own account" means, D128; the user is signed out first if needed). Everything associated with the account is deleted, other accounts are untouched, and shared config, the Wi-Fi networks and Bluetooth devices included, is kept:

1. Stop anything of theirs still running.
2. Erase the keyslots of `/home/<user>.home` (`cryptsetup luksErase`), then `homectl remove <user>`. That deletes the image, the host record copy and the blob directory (the account card). Whether `homectl remove` already erases the header is **(unverified)**; the explicit erase makes it moot.
3. Machine area: their keyslot is wiped. Shared config: nothing is removed. The last administrator cannot be removed, and cannot wipe their own account, until another account is an administrator (D131); a sole user who wants everything gone uses the factory reset. The user's backups outside the machine are not touched (D131).
4. Nothing else refers to them: subordinate ID ranges are derived, and their apps and images were inside their folder.

**Factory reset the machine:**

1. Requested by an administrator (D112); confirmed again after the reboot. If no administrator can sign in, this is not available, and the remaining route is reinstalling from installation media (not designed; section 15).
2. `systemd-factory-reset request` sets the request EFI variable. On the next boot, `factory-reset-now.target` runs in the initrd, before anything else is mounted ([FACTORY_RESET](https://systemd.io/FACTORY_RESET), [systemd-factory-reset(8)](https://man7.org/linux/man-pages/man8/systemd-factory-reset.8.html)):
   - a unit of ours deletes the `@homes` and `@machine` subvolumes and creates them again, empty. systemd-repart's `FactoryReset=yes` erases whole partitions, so it does not fit the one-partition layout (D101); the OS subvolume and the EFI system partition are not touched;
   - `systemd-tpm2-clear` asks the firmware to clear the TPM.
3. This removes shared config (hostname, networks, devices), the account cards and every user image, with each user's history inside it. The TPM clear destroys the TPM-resident key, so the machine ID and account-signing key change, and the old machine area can no longer be opened through the TPM. The OS, Secure Boot keys and our enrolled signing key stay. Off-machine backups (D100) are not on this disk and are not touched.
4. First-boot setup sets the language, the keyboard, the time zone and the hostname, and creates the first (administrator) account.
5. **Tested in part** (x86_64, GitHub Actions, test keys; [08](08-base-build.md) section 10): with the disk offline, deleting the users' subvolume and creating it again empty leaves the OS subvolume booting to a running system. Not yet tested: the `@machine` subvolume, the request through `systemd-factory-reset`, our initrd unit, and the TPM clear.

## 11. The flat variant versus the `user/` level (record; decided by D25)

The owner first sketched `documents/` and `downloads/` directly beside `apps/` and `config/`.

| | Flat: `~/documents`, `~/downloads`, … beside `apps`, `config` | One level down: `~/files/…` |
| --- | --- | --- |
| Read-only root | Only works if the set of user folders is fixed. A user who wants `~/projects` must be allowed to write the root, which lets anything create entries next to `apps` and `config`. | Root fixed at three entries. Users create anything inside `user/`. |
| App and agent access | "Everything except `apps` and `config`": either mount the root and mask two folders, or enumerate every user folder and keep the list current | One bind mount: `~/files` |
| Snapshots, quota, backup, reset | One subvolume per user folder, or a root subvolume with `apps`/`config` carved out | One subvolume, one snapshot, one quota, one backup set. Reset = delete the two siblings. |
| Future system folders | Collide with user-chosen names | Room for them at the root |
| Cost | Shorter paths | One more path segment (`/home/alice/user/documents`). The file manager shows `user/` as "Home", so users see the same thing as the flat layout. |

## 12. Prior art

| System | What it does | Learn | Avoid |
| --- | --- | --- | --- |
| **Android** | "Device encrypted" storage available at boot and "credential encrypted" storage after the user's first unlock ([Direct Boot](https://developer.android.com/privacy-and-security/direct-boot)); [Resume on Reboot](https://source.android.com/docs/core/ota/resume-on-reboot) for updates. | The closest match: our TPM-unlocked machine area is "device encrypted"; each user folder is "credential encrypted". | Per-file encryption complexity; no btrfs fscrypt yet. |
| **macOS FileVault** | One volume key unwrapped at boot by any enabled user's password ([Apple](https://support.apple.com/guide/security/volume-encryption-with-filevault-sec4c6dc1b6e/web)); Bluetooth at the prompt unreliable. | The one-prompt experience, which D28 also gives. | One key for all users (rejected, D28). |
| **Windows and macOS sign-in accessibility** | Both have a machine-wide "use at sign-in" accessibility setting and a screen-reader shortcut at the sign-in screen **(from memory)**. | The shortcut. | The machine-wide setting, unless H6 options 1 and 2 prove insufficient. |
| **ChromeOS** | Verified rootfs; per-user cryptohome vaults; powerwash from the sign-in screen ([cryptohome](https://chromium.googlesource.com/chromiumos/platform2/+/HEAD/cryptohome/docs/architecture.md), [powerwash](https://chromium.org/chromium-os/chromiumos-design-docs/powerwash)). | Per-user vaults on a verified OS; reset at the sign-in screen with confirmation. | — |
| **iOS** | Per-app containers deleted with the app; erase by destroying keys. | Per-app folders as the unit of removal; crypto-erase. | No user-visible file tree. |
| **systemd stateless, homed, factory reset** | Hermetic `/usr`, empty `/etc`, `sysusers.d`, `tmpfiles.d`; homed's self-describing homes; factory reset with TPM clear since v258 ([FACTORY_RESET](https://systemd.io/FACTORY_RESET)). | Most of this model is configuration of existing systemd parts. | Its default persistent key and record stores; we derive the key and question the record cache. |
| **GNOME OS** | Image-based, BuildStream, sysupdate, `/etc` as a confext; homed pending ([Vovk](https://blogs.gnome.org/adrianvovk/2026/02/18/gnome-os-hackfest-fosdem-2026/)). | Nearest desktop attempting homed. | Tying our release to homed maturity without the proof. |
| **NixOS impermanence** | Root wiped at boot, persisted paths declared ([impermanence](https://github.com/nix-community/impermanence)). | The allowlist discipline; our list is three lines (section 1.2). | Opt-in, user-configured lists. |

## 13. Risks and mitigations

| Risk | Mitigation |
| --- | --- |
| homed conflicts with the read-only root, derived keys or suspend behavior | The proof confirmed the conflict with the read-only root: our account service wraps every homed call (section 1.1). Derived keys and suspend are still untested. Our own account service as fallback (section 8.1) |
| homed's record copies diverge and lock a user out for good (seen when homed could not write its record) | Nothing may ever block homed's writes to `.identity`: no immutable flag, and the read-only mount lifted before every record change. The recovery attempts tried in the proof all failed |
| Loop-file LUKS on btrfs is slow (double copy-on-write) | NOCOW images; measure; fscrypt when btrfs has it. Nothing is encrypted twice. |
| Forgotten password loses a user's data | Recovery key at account creation; optional FIDO2 key; said plainly at setup |
| The TPM refuses after a firmware change | The first user to sign in opens the machine area with their keyslot and re-enrolls the TPM slot (section 3.6.2). Until then: no networks or devices and bare usernames. Derived values change, which re-signs records. Tested with swtpm. |
| One user's saved network or paired device is used by another (D35) | Accepted for now; restrictions are Q6 |
| Each user's apps, runtimes and images fill their folder (D34) | Shown in the storage panel; `flatpak uninstall --unused`; sharing is Q58 |
| An app damages `~/files` (D26) | Snapshots, change record, mass-change freeze, curation (section 9.1) |
| A VPN carries the other user's traffic | Not allowed from the first version (D455): routes and name lookups by person |
| Offline tampering with shared config | The machine area: nothing can be planted, and an area built by someone else does not open |
| Someone puts back an older copy of the machine area | Accepted in v1 (with D110); worst case a removed device or network trusted again. A generation-number check was proposed and not adopted. |
| Someone replaces the TPM key and plants an area of their own | Caught at the first sign-in, when that user's secret does not open it (section 3.6.2) |
| More than 31 users | LUKS2 has 32 keyslots. Out of scope for a personal machine; documented. |
| A service writes undeclared state | CI drift report on the in-memory `/etc` and `/var`, and a check that `shared/` holds only the three listed items |
| A plain `cryptsetup open` of the area uses a planted LUKS2 token | Every open outside crypttab passes `--disable-external-tokens --key-slot N` (section 3.6.2; proven) |
| No TPM present | A random machine ID kept on the machine's subvolume (D180), random NetworkManager key per boot; the machine area's key in a plain file, so shared config is not protected offline (section 3.6.3); disclosed at setup |

## 14. Proof experiment

Goal: show that per-user homed LUKS folders, shared config in the machine area, derived identity values and per-user Flatpak installations work on our image, and measure the costs. QEMU with swtpm (D14), x86_64 first (D104).

1. Image: freedesktop-sdk plus homed, NetworkManager with wpa_supplicant, BlueZ, Flatpak; `/etc` and `/var` in memory; the D101 layout, with the OS subvolume beside plain `@homes` and `@machine` subvolumes; the machine area as a small LUKS2 image, opened from crypttab with the TPM-computed secret, holding `shared/` and `cards/`.
2. TPM-resident key: derive the machine ID, NetworkManager key, homed key pair and the machine area's secret at boot, over an encrypted TPM session. Check that homed accepts the provided key and that the machine ID is ready before PID 1 needs it.
3. Two users with `homectl create --storage=luks --fs-type=btrfs`, root-owned read-only root, three subvolumes. Record what homed writes and where. Then empty the machine area's `cards/`, reboot, and check whether both users can still sign in and what `homectl adopt` needs.
4. Wi-Fi (mac80211_hwsim) and Bluetooth (a virtual controller, if feasible): Alice saves a network and pairs a keyboard; reboot with nobody signed in. Check that the machine is online and the keyboard works at the sign-in screen, and that only time sync and OS update units ran. (The VPN of this step is gone: a VPN is a sandboxed app, D412.)
5. Accessibility: screen-reader shortcut on the sign-in screen; auto-start when one account has it on.
6. Flatpak: the per-user installation in `~/config/flatpak/`, the global `!host:reset;~/files` override applied from an otherwise empty system installation, and the steps of [03](03-app-model.md) section 11.
7. Measure: sign-in time; memory for two sessions; disk per user with a typical set of apps.
8. Machine area keyslots and attacks (swtpm):
   - Add two users and check each slot opens the area. Remove one and check their slot is gone.
   - Make the TPM refuse (clear swtpm): no networks or devices at the sign-in screen; the first sign-in opens the area and re-enrolls the TPM slot.
   - Build an area with a usual sealed TPM slot (`systemd-cryptenroll --tpm2-device-key`) for our policy, from outside, and confirm our boot does not open it (no token tried, no prompt).
   - Put back an older copy and record what changes.
9. Run every operation in section 10; afterwards search the btrfs partition for the removed user's name and app IDs, and check `shared/` holds only the three listed items.

Success: steps 2 to 6 work without patching homed or NetworkManager (or with small carried patches); nothing persistent outside the three listed items.

**Status after the first run** ([proofs/file-plan.md](proofs/file-plan.md)). It ran on stock Fedora 45, aarch64, in QEMU with swtpm, on a host under heavy load, so times are noisy and probably pessimistic. It is not our image: `/etc` and `/var` were persistent, and there was no graphical session. SELinux was set to permissive; we do not use it (D18).

| Step | Verdict | What remains |
| --- | --- | --- |
| 1. Our image | Not run in the proof: the test bed was Fedora. **Since then, in part on our image** (x86_64, GitHub Actions, test keys; [08](08-base-build.md) sections 6.3, 7.2 and 10): `/etc` and `/var` in memory, with a test that nothing written survives a reboot; the D101 layout, with the OS subvolume beside one users' subvolume | homed, NetworkManager, BlueZ and Flatpak in the image; the users' subvolume mounted (Q110); the `@machine` subvolume; the machine area |
| 2. Derived values | Only the machine area's secret was derived (pass). On our image the machine ID changed at every boot until the derivation was built; since week three the initramfs derives it from the TPM and it stays the same ([08](08-base-build.md) section 7.2) | Machine ID, NetworkManager key and homed key pair; homed accepting the key; the machine ID ready before PID 1 needs it |
| 3. homed, read-only root, `cards/` emptied | **Partly.** Folders, locking and subvolumes work. A root-owned root and an immutable root fail; a read-only mount works, wrapped around every homed call (section 1.1). Sign-in after `homectl adopt` with the host copies gone: pass, on the same machine | Adopting with a different machine key |
| 4. Wi-Fi, Bluetooth, before sign-in, VPN | Wi-Fi: pass. Bluetooth: not testable (no virtual controller) | Bluetooth; the check that only time sync and update units ran; the VPN check |
| 5. Accessibility | Not run (no compositor) | All of it |
| 6. Flatpak | **Partly** (see [03](03-app-model.md) section 11): installation works; with a read-only root no app starts; the system-wide override is ignored | The rest of 03 section 11 |
| 7. Measures | Sign-in time measured (section 8.1); two GNOME apps used 2.5 GB | Memory for two sessions; disk per user with a typical set of apps |
| 8. Machine area | User slots, slot removal and TPM refusal: pass. Token question answered (section 3.6.2) | An area built from outside with a sealed slot; putting back an older copy |
| 9. Section 10 operations | Not run in the proof. On our image, factory reset in part: deleting and recreating the users' subvolume leaves the OS booting (x86_64, GitHub Actions, test keys; [08](08-base-build.md) section 10) | The rest of factory reset (section 10, item 5); the other operations; the search for leftovers |

**Steps added by the first run.** New work is proven on x86_64 first (D104).

10. The account service's wrapper around homed on our image: the stress test that D114 is conditional on. Defined in section 14.1; run on 2026-12-12, it failed ([23](23-accounts-build.md)), and D134 replaced homed with our own service ([26](26-account-service.md)).
11. The session variables of section 9.3 on our image, and a CI drift run that catches silent failed writes to the root.
12. The computer's name, language, keyboard and time zone: set from the area before hostnamed, localed and timedated answer, kept across a restart and through power cuts (section 3.3; `CA1` to `CA3`).
13. The machine area at 128 MiB with btrfs.
14. The sign-in path opening the area with a user's slot, with `--disable-external-tokens --key-slot N`, against a planted token.

### 14.1 The homed stress test (Q118; run on 2026-12-12: fails)

D114 keeps systemd-homed only if it passes a stress test on our own image. This section says what the test runs and what counts as passing. It is written around the failures the proof actually produced (section 8.1): a user locked out for good after a record write failed, a folder left open after sign-out, and one homed crash.

**The one outcome we are testing for.** A user must never end up unable to open their own folder. Everything else in the test is secondary to that.

**Before it can run.** None of this exists yet.

- homed in our image. freedesktop-sdk 26.08 ships systemd 261.5 (the proof used 262). Its build does not switch homed on or off by name, so homed is built only if systemd's build detects what it needs. The image does contain it: the aarch64 image's file list has `systemd-homed`, `systemd-homework`, `homectl`, the PAM module and the homed and userdb units, and the x86_64 systemd build log shows homed and userdb enabled (checked in week three; the x86_64 file list was not read). So no systemd element of our own is needed for this.
- A first version of the account service's front end: the part that lifts the read-only mount, makes the homed call, and puts the mount back. A script is enough for the test.
- The users' subvolume mounted at `/home` and the machine area holding homed's records, since `/var` is in memory on our image. Until the derived homed key exists (step 2), a key kept in the machine area stands in for it, and the report says so.

**Where it runs.** QEMU with swtpm, x86_64 first (D104), then aarch64. Three users. Every operation goes through the front end, never to homed directly.

**Part A: ordinary use, repeated.** 1,000 rounds in total, two users at a time. One round is: sign in, write and sync a file, change the record (for example the display name), sign out. Every fifth round also changes the password. During the whole part, a program running as each signed-in user keeps trying to create a file in the root of their folder.

**Part B: interruptions.** 300 interruptions, each at a random moment during a sign-in, a password change, a record change or a sign-out; at least 100 of them during a password change. Three kinds, 100 each:

- the power is cut (the VM is killed) and the machine boots again;
- homed is killed and restarted;
- the front end is killed and restarted.

After each one, every user signs in again.

**Part C: a full disk.** The user's folder is filled completely, and separately the partition that holds it, and then the password and the record are changed. This is the same kind of failure that locked users out in the proof: homed unable to write one copy of its record.

**Part D: requests that collide.** Two requests for the same user at once, 200 pairs: a password change during a sign-out, a record change during a sign-in, two record changes together. The crash in the proof came from a collision like these.

**Part E: sign-out while the folder is busy.** 100 sign-outs with files held open, a Flatpak app running, and a container running from the folder.

**Part F: starting up.** 50 restarts with homed's machine-side records present, and 50 with them emptied, so that every user is taken back in from their folder alone. Ten of the restarts follow a power cut.

**Passing.** One occurrence of any of these fails the test:

1. A user who cannot sign in with their password. After an interrupted password change, either the old or the new password must work, and the user must not need the recovery key or any repair.
2. A file that was written and synced before an interruption, and is missing or damaged afterwards.
3. A folder still unlocked after its sign-out has finished or reported success.
4. A homed crash or assertion caused by a request that went through the front end. (homed being killed by Part B does not count.)
5. A user's program managing to write in the root of the folder while the front end has not opened it for a change.

And these limits:

6. Parts A, E and F: every operation succeeds. No retries.
7. Parts B, C and D: an operation may be refused or fail, if the state afterwards is consistent and the same request then succeeds. A full disk is a valid reason to refuse.
8. Sign-out finishes within 15 seconds in Part E, after the front end has ended the user's programs.

**Recorded, not pass or fail:** how long each sign-in and sign-out takes; how long the root stays writable during a change, and whether the user's probe program got a file in during that time (the exception D114 accepted); whether the recovery key opens the folder in every Part B and C case.

**What passing shows.** No lockout in 300 interruptions means the chance of a lockout per interruption is probably under 1 in 100 (95% confidence). It does not show the chance is zero. That is why the recovery key (D120) stays the last resort, and why a shorter version of the test (50 rounds, 20 interruptions) then runs on every build, so that a systemd update that breaks this is caught.

**If it fails.** Look first at whether the failure is in our front end or in homed. A front-end bug is fixed and the test repeated. A lockout or lost file that comes from homed itself means the D114 condition is not met: the choice is then a small carried homed patch, if one fixes it, or our own account service. That choice goes back to the owner.

**Result (2026-12-12).** The test ran at full counts on x86_64 under Secure Boot with test keys (run 49028093396; record in [23-accounts-build.md](23-accounts-build.md) section 5.2). It fails.

- Passed: Part A (1,000 rounds; every write a user's program got into the root fell inside a window), Part B with homed killed (100) and with our service killed (100), Parts C, D and E.
- Failed, Part B with power cuts: one cut during a password change left a user whom neither the old nor the new password let in. homed had destroyed the old password's key slot before any copy of the new record existed ([23](23-accounts-build.md) section 6.12). The recovery key repaired it, which fail condition 1 does not allow. This is homed's own, so the D114 condition is not met and the choice is the owner's (Q120).
- Failed, Part F: five sign-ins were refused for lack of disk space after 95 restarts, because homed gives a folder's free space back and allocates it again when it takes the folder back in ([23](23-accounts-build.md) section 6.13).
- An earlier full run (49013926086) failed on three faults that were then fixed: a space leak from homed's default storage, our service failing to lock a root again while a file was open in it, and the TPM's dictionary-attack lockout after power cuts ([23](23-accounts-build.md) sections 6.7, 6.10, 6.9).
- Part C's meaning depends on the storage choice (Q121): with folders kept fully allocated, a full partition cannot reach a folder at all.
- The short version (50 rounds, 20 interruptions) now runs after every build.

**Not covered here.** Sleep and wake with a user signed in ([22](22-sleep-and-power.md)); binding the folder to the TPM (D120; [21](21-boot-integrity.md) section 6.6); taking in a folder made on another machine.

## 15. Questions only the owner can answer

Questions 1 to 4 and 9 were decided on 2026-12-11 and are kept for the record.

1. **Q48, administration:** first account is an administrator; administrators add and remove users, change the update channel and (new) the hostname; any signed-in user installs updates and adds networks and devices; anyone at the sign-in screen can factory-reset, with confirmation. Admin status lives in signed account records. Agreed? **Decided (D112), changed by the owner:** each user can wipe their own account; only an administrator can factory-reset the whole machine.
2. **Q54, account cards** (section 4.2): keep homed's host-side record copies and pictures in the machine area, so the sign-in screen shows names, pictures, each user's language and the screen reader? Or accept bare usernames after each reboot, at the cost of blind users pressing a shortcut every time and of reopening the administrator list? **Decided (D111): keep them.**
3. **Q50, before sign-in:** time sync and OS updates only, nothing of any user's. Agreed? **Decided (D113): yes.**
4. **Q55, the machine area** (section 3.6): one small encrypted area for the machine, opened at boot by the TPM and by any user's sign-in as a fallback. Agreed? And three choices within it:
   - **Rollback:** accept in v1 (proposed), or add the generation-number check at sign-in?
   - **No TPM:** keep the area's key in a plain file (proposed), or open the area only at the first sign-in?
   - **Removing a user:** wipe their keyslot only (proposed), or also renew the area's key?

   **Decided (D110): yes.** The three choices were taken as proposed and not separately confirmed.
5. **No-TPM machines:** homed's signing key must then be stored in the machine area (section 3.5), beside shared config. Acceptable, given D35 calls the hostname, networks and devices "the whole of shared config"?
6. **Q49, agents after reboot:** is a one-time "restart and resume" for OS updates wanted?
7. **Hibernation:** dropped in v1? To re-examine under D119 (sleep and power are paramount, Q115).
8. **Logs:** volatile by default, persistent only in the debug image?
9. **Q52, literal "exactly three":** the proof showed what homed needs (section 1.1). Its two entries, `.identity` and `.identity-blob`, stay in the folder root. And the read-only mount must be lifted while homed changes a signed-in user's record, so for that moment the user's own processes could write in the root. That window conflicts with D25 ("nothing can write directly to the user's folder"). Accept both with homed, or build our own account service, which would keep nothing in the root and need no window? **Decided (D114): accept both with homed, on condition of a stress test on our image (section 14, step 10), not yet run.**
10. **Q31 leftovers:** does a user reset delete `~/files` snapshots (proposed: no), and do `apps` and `config` show in the file manager?

**Opened by the decisions of 2026-12-11** (for the orchestrator to place in `open-questions.md`):

11. **Wiping one's own account (D112):** **decided (D128):** it is removal: the account and all its data are deleted, without affecting other accounts or the Wi-Fi and Bluetooth settings. **Decided (D131):** the last administrator cannot wipe their own account until another account is an administrator; a machine no administrator can open is reinstalled from installation media, a route that is not designed yet; wiping leaves the user's off-machine backups alone.
12. **No administrator can sign in (D112):** the machine cannot then be factory-reset from the OS. The remaining route is reinstalling from installation media, which is not designed.
13. **Connectivity checks before sign-in (D113):** allowed or not? **Decided (D453):** for the setup of a new computer yes, at the sign-in screen no.
14. **Recovery keys (D120):** until a cloud service exists, how the user keeps their recovery key, and what setup asks of them.
