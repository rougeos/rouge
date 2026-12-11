# 04. State model: users, folders, and a machine that holds almost nothing

Status: **Proposed revision, awaiting owner decision**, except where marked decided. Decided so far: D25 (exactly `apps`, `config` and `user` in each user's folder), D26 (apps get read-write access to `~/user`), D28 (verified, unencrypted OS; per-user encrypted folders; the sign-in screen is the only prompt), D30 (a small shared config store), D32 (`apps/<app>` holds the app's data), D33 (the hostname is in shared config), D34 (no shared cache: each user's apps, runtimes and container images are their own), D35 (shared config holds every Wi-Fi network and every Bluetooth device), D36 (btrfs, for the installed system's disk and inside each user's encrypted folder), D39 (history covers everything in the user's folder), D100 (off-machine backup at launch) and D101 (an EFI system partition plus one btrfs partition with subvolumes). This revision also relies on D18, D21, D22, D23 and D24 in [open-questions.md](open-questions.md). It works on Q25, Q31, Q48, Q49, Q50, Q52, Q54 and Q55; Q6 and Q58 are later questions. Research date: 2026-12-10. Claims about outside projects carry links. Anything not checked is marked **(unverified)**.

## Summary

- **Each user's folder** is a separate encrypted volume, unlocked by that user's password at our own sign-in screen, the only prompt after power-on (D28). Its root is read-only and contains exactly `apps/`, `config/` and `user/` (D25). Everything a user installs is in it, apps, runtimes and container images included (D34).
- **The OS** is verified but not encrypted.
- **Besides the OS, the machine holds only shared config** (D30, D33, D35): the hostname, every saved Wi-Fi network and every paired Bluetooth device. Restricting some of these to one user is a later question (Q6).
- **One proposed addition:** a cache of each user's public "account card" (name, picture, language, layout, accessibility needs), so the sign-in screen can show it (Q54).
- **Protection (proposal, Q55):** these few values sit in one small encrypted area of the machine's own, opened at boot by the machine's security chip (TPM), or by any user signing in if the chip refuses. Someone who takes the disk can neither read it nor plant anything in it.
- Everything else is derived at boot, kept in memory only, or inside some user's folder.

## Terms used

- **Image-based OS:** the OS ships as one read-only filesystem image (here a bootc OCI image) and is updated by swapping images.
- **bootc:** a tool that installs and updates a bootable OCI image. Each deployment records the image reference it came from.
- **TPM:** a chip that holds keys and releases or uses them only if the measured boot chain matches a policy. A **signed PCR policy** ties that to "booted one of our signed kernels", so OS updates do not need re-enrollment.
- **LUKS2:** the standard Linux disk encryption format.
- **Keyslot:** one of up to 32 independent ways to open a LUKS2 volume. Each slot wraps the same volume key with a different secret.
- **systemd-homed (homed):** a systemd service that manages each user's home as a self-contained encrypted unit carrying its own signed JSON **user record**.
- **Shared config:** the machine-level store of shared values (D30), section 3.
- **Machine area:** the machine's own small encrypted image, holding shared config and, if accepted, the account cards (section 3.6).
- **Account card:** the public part of a user's record that the sign-in screen needs: username, real name, picture, language, keyboard layout, accessibility needs.
- **Signed in / locked / signed out / suspended:** defined in section 1.4.
- **Offline attacker:** someone who reads or changes the disk while our OS is not running, by removing it or by booting another OS on the same machine.

## 1. The model on one page

### 1.1 The user's folder

```
/home/alice/              read-only root: nothing can create, rename or delete here
├── apps/                 one folder per app: its data and our record of it (D32)
├── config/               Alice's settings: VPNs, display, input, locale, keyring, ...;
│                           cache/ holds her Flatpak installation (apps and runtimes, 03 section 4.1)
└── user/                 everything Alice thinks of as hers: documents, downloads, projects, ...
```

- Each of the three is a btrfs subvolume inside Alice's own encrypted filesystem (btrfs is decided, D36). Snapshots, quotas and resets act on one subvolume at a time.
- The root directory is owned by root with mode 0755. The three children are owned by Alice. Nothing running as Alice can add, rename or remove an entry in the root. Defense in depth: mount the root read-only and mount the three subvolumes read-write on top of it.
- **One honest exception.** homed keeps a copy of the user record at `~/.identity` and the user's blob directory at `~/.identity-blob/` in the home root ([homed home directories](https://systemd.io/HOME_DIRECTORY/), [blob directories](https://systemd.io/USER_RECORD_BLOB_DIRS/)). Both are written by homed as root and hidden from users. If "exactly three" must be literal, that is a reason to build our own account service (section 8.1).
- A read-only root makes programs that ignore XDG variables fail loudly (`EACCES` when writing `~/.something`) instead of scattering dotfiles. Every host process is ours, so the CI drift test finds and fixes these.

### 1.2 Everything on the machine's writable storage that is not inside a user's folder

| # | What | Status | Deletable without loss? | Protected offline by |
| --- | --- | --- | --- | --- |
| 1 | **The OS:** the ESP (bootloader, signed kernels, boot counters, systemd-boot's random seed, firmware update capsules in transit) and the bootc image store with its deployment records, which include the update channel | Part of the OS | No (it is the OS) | Secure Boot and composefs (verified, not encrypted, D28) |
| 2 | **Shared config** (section 3): the hostname, Wi-Fi networks with their passwords, Bluetooth devices with their keys | Decided (D30, D33, D35) | No: deleting it forgets the networks, devices and name. Wiped by factory reset. | The machine area (proposal, Q55) |
| 3 | Account cards: homed's host-side record copies and blob directories (section 4.2) | **Proposal, Q54** | Mostly: the sign-in screen degrades until each user signs in again | The machine area; homed's record signatures as well |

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
                                                    /var/cache/systemd/home (if Q54)         item 3
```

- **Two partitions (decided, D101):** the EFI system partition, which the firmware requires, and one btrfs partition for everything else. The OS and the users' data are separate subvolumes of that one partition, so free space is shared and no sizes are fixed at install time. Confirmed on x86_64 ([08](08-base-build.md) section 6.3): bootc 1.17.6 installs the OS into its own subvolume, the system boots, and a sibling subvolume is left untouched by the install. **Not yet tested:** that an OS update also leaves sibling subvolumes alone (it needs a login in the booted system, which the test image does not allow yet), mounting the users' subvolume at `/home`, and the same layout on aarch64. The test used the subvolume names `@os` and `@home`; the names here are the design's.
- **Today's build** ([08](08-base-build.md) section 6.4) still differs from the diagram: kernel and initramfs are separate, unsigned files rather than signed UKIs, nothing is signed yet, and `/etc` and `/var` persist on disk. Making them in-memory is part of [21](21-boot-integrity.md) section 2.6.

- **Filesystems (decided, D36):** btrfs for the main partition and inside every encrypted image.
- **The machine area** is a small fixed-size LUKS2 image file. It opens at boot through the TPM and, as a fallback, through any user's sign-in. Details in section 3.6.
- **Nothing is encrypted twice.** An earlier revision put a TPM-only LUKS2 layer under the whole data partition of an older layout. It is dropped: it encrypted user data twice, and a TPM refusal locked out every user.
- **What an offline reader of the btrfs partition can see:** file names and sizes: the usernames (also in each image's partition label), the users' folder sizes, nothing inside any image.
- **Per-user encryption.** Each folder is a homed LUKS2 image. Its key is wrapped by the user's password, and optionally a FIDO2 key and a recovery key. homed has no TPM unlock option ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)); this bears on Q25.

### 1.4 What each state means for one user

| State | Folder | Network | Apps | Containers and agents | Audio, input, screen |
| --- | --- | --- | --- | --- | --- |
| **Signed out** | Encrypted, not mounted | Wi-Fi unaffected (it belongs to the machine); their VPN disconnected | Not running, not updated | Stopped | None |
| **Signed in, active** | Mounted | Wi-Fi and their VPN available | Running | Running | Has the devices |
| **Signed in, in background** | Mounted | As above | Running, no display or input | Running | Loses audio and input to the active session (logind device ACLs) |
| **Locked** | Mounted, key in memory | Up | Running | Running | Screen covered |
| **Suspended** | Mounted, key in memory (recommended) or locked by homed | Down while asleep | Frozen | Frozen; harnesses resume (05) | — |

- **Locking is not signing out.** Network and agents keep running while the screen is locked.
- **Suspend.** homed's `lock-all` is wired to suspend and drops the key from memory ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)). Recommended default: keep the key in memory, with "secure suspend" as an option. Whether homed can skip locking per user is **(unverified)**.

### 1.5 Boot to desktop

1. Firmware, Secure Boot, signed kernel. The `@homes` and `@machine` subvolumes are mounted; the btrfs partition is not encrypted itself. The TPM-resident key derives into memory the machine ID, NetworkManager's address key, homed's signing key and the machine area's unlock key (section 8.4). The machine area opens with that key, with no prompt.
2. The hostname is set from shared config. Paired Bluetooth devices and saved Wi-Fi networks are available. If a network or a cable is present, the machine goes online for time sync and OS updates only (H7, Q50).
3. Our sign-in screen appears. Its language, layout and accessibility come from the image default and the account cards (H2, H6).
4. The user types their password. homed unlocks their folder. The session service checks that the user's own keyslot secret opens the machine area that is in use, and opens the area with it if the TPM did not (section 3.6). It then adds their VPN profiles, unlocks their keyring, updates their apps and starts their agents.

## 2. Decided: per-user encryption, not one volume unlocked at boot (D28)

The owner chose this over the macOS FileVault shape. In that shape, one data volume is unlocked in early boot by any enrolled user's password, and that user is then signed in.

- **What decided it.** Both give one password after power-on, then an unlocked desktop. Per-user encryption keeps users cryptographically separate: Bob's files stay encrypted while Alice is signed in. Its prompt is our real sign-in screen, with every language, layout and accessibility feature, not a second UI built into the initrd. The FileVault shape needs that initrd UI and separates users by permissions only.
- **What macOS shows.** FileVault on Apple silicon protects the volume key with "a combination of the user's password and hardware UID", and credentials "are required during the boot process" ([Apple Platform Security](https://support.apple.com/guide/security/volume-encryption-with-filevault-sec4c6dc1b6e/web)). Bluetooth at that prompt is unreliable for third-party devices: Logitech says with FileVault on they "will only re-connect after login" ([Logitech](https://support.logi.com/hc/pl-pl/articles/360037899233)). Neither shape avoids a pre-unlock store for Bluetooth. Ours is shared config.
- **What it costs.**
  - Agents wait for their user after a reboot (section 6.4).
  - Encrypted folders cannot share files, so each user stores and updates their own apps, runtimes and container images (D34).
  - homed's LUKS backend has been in systemd since v245, but few desktops ship it: GNOME OS named homed its main blocker for a stable release in February 2026 ([Vovk](https://blogs.gnome.org/adrianvovk/2026/02/18/gnome-os-hackfest-fosdem-2026/)).

## 3. Shared config (D30, D33, D35)

### 3.1 What it holds

Decided: the hostname (D33), every Wi-Fi network any user saves and every Bluetooth device any user pairs (D35). There is no share switch: saving a network or pairing a device puts it in shared config. It is listed in Settings under "This device", visible to every user, never with its secrets shown, and wiped by a factory reset (D30).

### 3.2 What sharing everything costs (Q6, later)

- Every user can join every saved network, including one saved with a person's own credentials (an 802.1X work network), and connects as that person.
- Every user's session can use every paired device. For a paired phone or computer that includes its contacts, messages, file transfer and tethering.
- Every user who can open the machine area offline (section 3.6.3) can read every Wi-Fi password and Bluetooth key.
- Restrictions may come later; candidates are listed in Q6. None is designed here.

What sharing removes: a Bluetooth keyboard works at the sign-in screen; a network survives the user who added it signing out; and two users no longer pair one device separately, which would make each pairing overwrite the other (a device keeps one key per host adapter address; [Arch Wiki: Bluetooth, dual boot pairing](https://wiki.archlinux.org/title/Bluetooth)).

### 3.3 NetworkManager, BlueZ and the hostname, as upstream runs them

- **Wi-Fi.** NetworkManager keeps ordinary persistent keyfile profiles. Its keyfile directory, `/etc/NetworkManager/system-connections/`, is a bind mount of `shared/networkmanager/` in the machine area. Passwords are stored in the keyfile (system-owned secrets), so networks connect before anyone signs in. 802.1X certificate files are kept beside the profiles. Users add, change and remove networks through NetworkManager's own D-Bus API; a polkit rule lets any signed-in user do so.
- **Bluetooth.** bluetoothd's state directory, `/var/lib/bluetooth`, is a bind mount of `shared/bluetooth/`. BlueZ stores pairings there as usual. One bluetoothd, loaded once at boot, with no per-user loading and no restart at sign-in.
- **Hostname.** `/etc/hostname` is a bind mount of `shared/hostname`, so systemd-hostnamed reads and writes it as usual. First-boot setup proposes a name and the user may change it. Who may change it later is proposed as administrators only (Q48).
- **VPNs and wired 802.1X stay per user** (D35). At sign-in the session service adds them to NetworkManager in memory only (`AddConnection2` with `IN_MEMORY`; [NM Settings API](https://networkmanager.dev/docs/api/latest/gdbus-org.freedesktop.NetworkManager.Settings.html)), with `connection.permissions = user:alice` and secrets from Alice's keyring. NetworkManager disconnects such a connection when its user signs out: "the moment the user logs out, the connection becomes invisible and disconnects" (`nm-manager.c`, read 2026-12-10).

### 3.4 Layout and writers

```
/var/lib/rouge/shared/            the machine area's shared/ directory, root-owned, mode 0700
├── hostname                      → /etc/hostname
├── networkmanager/               → /etc/NetworkManager/system-connections/ (keyfiles, mode 0600)
└── bluetooth/                    → /var/lib/bluetooth
```

- Only NetworkManager, bluetoothd and systemd-hostnamed write here, each in its own place. No user process writes the files directly. CI checks that nothing else ever appears in `shared/`. That is the "explicit, enumerated list" (D30) made testable.
- **Removing a user:** the networks and devices they added stay; they belong to the machine. Their keyslot on the machine area is wiped (section 3.6.2).
- **Resetting a user** changes nothing here.
- **Factory reset** deletes the users' and machine's subvolumes and clears the TPM, so shared config is gone (section 10).

### 3.5 The complete list

1. The hostname.
2. Every saved Wi-Fi network: name, security type, password or certificates.
3. Every paired Bluetooth device: address, name, link or long-term keys.

Nothing else is shared config. One further system item sits in the machine area but is not a setting: on machines without a usable TPM, homed's record-signing key pair, which cannot be derived there (section 8.4). That this sits beside "the whole of shared config" (D35) needs the owner's confirmation (section 15).

### 3.6 Offline protection: the machine area (Q55, proposal)

#### 3.6.1 The design in plain words

- The machine gets one small encrypted area of its own, built like a user's folder and sitting beside the users' folders, so nothing is encrypted twice.
- It holds shared config, a few kilobytes, and the account cards if those are accepted.
- It opens automatically at boot, with a key that only this machine's TPM can produce when our own signed system starts. If the TPM ever refuses, any user signing in opens it instead.
- Someone who takes the disk can neither read it nor plant anything in it. They can only break it, or put back an old copy they took earlier.

#### 3.6.2 How it works

**Storage.** `machine.area` on the `@machine` subvolume is a LUKS2 image file of a small fixed size, with btrfs inside so that damage is reported by checksums. systemd-cryptsetup opens it from `/etc/crypttab`, which accepts a file as well as a device ([crypttab](https://www.freedesktop.org/software/systemd/man/latest/crypttab.html)), with `headless=yes` so it never prompts. A file rather than a partition: user folders are already stored this way, and it needs no extra partition.

**Keyslots: one for the TPM, one per user.**
- **The TPM slot.** Its secret is computed inside the TPM, as an HMAC of a fixed label with the TPM-resident key (section 8.4), which the TPM uses only under our signed boot policy. It is not a blob sealed by the TPM: sealing needs only public information (the TPM's storage key and the policy), and systemd-cryptenroll even enrolls a TPM that is not present (`--tpm2-device-key`, v255; [systemd-cryptenroll](https://www.freedesktop.org/software/systemd/man/latest/systemd-cryptenroll.html)). With a sealed slot anyone could build an area that our boot would open, holding a planted keyboard or network. The published attacks on TPM-unlocked Linux disks exploit this kind of gap ([oddlama, January 2025](https://oddlama.org/blog/bypassing-disk-encryption-with-tpm2-unlock/); [Fedora ticket](https://forge.fedoraproject.org/security/tickets/issues/7)).
  - A small unit computes the secret into memory over an encrypted TPM session, so it cannot be read off the bus, and erases it after use (`keyfile-erase`).
  - At boot the area opens **only** with that secret: no LUKS2 token is tried and no prompt is shown, so a token planted in a substituted header is never used. Whether systemd-cryptsetup tries enrolled tokens on its own when a key file is given is **(unverified)**; the proof checks it, and our unit can call cryptsetup directly if needed.
- **One slot per user.** The secret is 32 random bytes in `~/config/machine/area.key`, root-only, inside the user's own encrypted folder. It is not the password, so password changes and recovery-key resets need no hook here, and the slot can use a fast key derivation. A LUKS2 token on each slot records the username.
- **Limit:** LUKS2 has 32 keyslots (`LUKS2_KEYSLOTS_MAX` in cryptsetup's source), so one TPM slot and up to 31 users.
- **Adding a user:** when the account is created, or at their first sign-in, the account service writes the secret and adds the slot. **Resetting a user:** a new secret goes into the recreated `config`, and the old slot is replaced. **Removing a user:** their slot is wiped and their folder erased. The area's volume key does not change: a former user who deliberately extracted it could read the area later if they get at the disk. An administrator can choose "Renew the machine area's key" (cryptsetup online re-encryption); it is not automatic.

**At each sign-in** the session service tries the user's secret on the area:
- The area is open and the secret opens it too: nothing to do.
- The area is not open (the TPM refused or was cleared): the secret opens it, and the system re-enrolls the TPM slot. Networks and devices appear from then on.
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

**Rollback.** Closing that gap takes a generation number inside the area and a copy in each user's folder, compared at sign-in. It catches a rollback only at the first sign-in. **Recommendation:** accept the gap in v1; the worst outcome is a removed device or network trusted again. Owner question 4.

**No TPM.** Two choices:
1. The area opens at the first sign-in. It stays protected offline, but before anyone signs in there are no networks or devices, and the sign-in screen is bare.
2. The area's key is kept in a plain file on the btrfs partition, outside the area. Everything works as with a TPM, but nothing is protected offline. Setup says so.

Proposed: 2, so the machine behaves the same everywhere. Owner question 4.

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

### 4.2 Account cards (proposal, Q54)

- **What it is.** homed keeps a host-side copy of each user record, and checks that it matches the in-home copy and is signed by a trusted key ([homed](https://systemd.io/HOME_DIRECTORY/)). It also keeps a host copy of each user's blob directory (avatar, sign-in background) in `/var/cache/systemd/home`, "so that the blob data is available while the home directory is encrypted" ([blob dirs](https://systemd.io/USER_RECORD_BLOB_DIRS/)). For LUKS homes, the copy inside the image's header is encrypted ([homed](https://systemd.io/HOME_DIRECTORY/)), so the host copy is the only readable source before sign-in.
- **Is it strictly required?** Not for signing in. homed discovers `/home/*.home` images and rescans on demand (v258). The username is in the image's partition label. `homectl adopt` (v258) re-registers an existing home ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)). Whether a LUKS home can be signed into from the image alone, with no host copy, is **(unverified)**; it is proof step 3.
- **Without it,** after every reboot the sign-in screen shows bare usernames: no real names, no pictures, no per-user language or layout, no "someone here uses the screen reader" (H2, H6), until each user signs in once.
- **If kept,** it is the second machine item beside shared config. It is a cache of per-user public data, rebuilt at each sign-in and deleted with the user. Whether it holds password hashes (homed's privileged section) is **(unverified)**; if it does, those should be stripped from the host copy.
- **Recommendation:** keep it. It is small, holds nothing beyond each user's own public card, and without it the sign-in screen is worse for everyone and much worse for blind users.
- **Protection (Q55).** The cards live in the machine area's `cards/` directory, bind-mounted at `/var/lib/systemd/home` and `/var/cache/systemd/home` before homed starts, so they are unreadable offline, including any password hashes. Integrity also rests on homed: it refuses a record not signed by its key, and the signed `blobManifest` covers the blob files when enforced ([blob dirs](https://systemd.io/USER_RECORD_BLOB_DIRS/)). If the TPM refuses: bare usernames until the first user signs in.

### 4.3 Other machine state

| Item | Strictly required? | Kept in memory instead? |
| --- | --- | --- |
| fwupd metadata and history | No. Metadata is re-downloaded on demand (a few MB). A capsule update's result is also reported by the firmware (ESRT) **(unverified that fwupd relies on it when its history is gone)**. | Yes |
| Time-sync stamp (`/var/lib/systemd/timesync/clock`) | No. It stops the clock going backwards on machines without a battery-backed clock. Laptops and desktops have one. | Yes |
| System journal | No | Yes, volatile by default. Persistent only in the debug image. |
| Persistent timer stamps | No. Use timers that do not need them. | Yes |
| Crash dumps | No. Backtrace goes to the volatile journal; a full dump can go into the user's own `~/config/crashes/` (to build). | Yes |
| homed signing key | Yes, but derived from the TPM each boot (section 8.4). In the machine area only without a TPM. | Yes (derived) |
| Machine ID, NetworkManager's `secret_key` | Stable values are needed, but they are derived (section 8.4) | Yes (derived) |
| Random seed | systemd-boot keeps one on the ESP | Part of the OS (item 1) |

## 5. Inventory, item by item

Legend: **U** = in a user's folder; **S** = shared config; **C** = account cards (proposed); **D** = derived at boot, not stored; **M** = memory only; **OS** = OS image or firmware.

| Item | Handling | Where |
| --- | --- | --- |
| **Wi-Fi networks and passwords**, enterprise ones included | Persistent NetworkManager profiles, available to every user (D35) | S |
| Wired network without credentials | NetworkManager's automatic default profile, generated at run time | M |
| Wired 802.1X | Per user, added in memory at sign-in | U |
| **VPN profiles and credentials** | Per user, added in memory at sign-in (section 3.3). **Strain:** routes and DNS are machine-wide, so one user's full-tunnel VPN carries the other signed-in user's traffic. Linux can route by user ID range, but NetworkManager support for that is **(unverified)**. v1 shows "Alice's VPN is active on this device". | U |
| NetworkManager state (`secret_key`, leases, timestamps) | `secret_key` seeds stable IPv6 privacy addresses and stable MAC randomization (`nm-core-utils.c`); derived. The rest in memory. | D, M |
| **Bluetooth pairings** | BlueZ's normal state, available to every user (D35) | S |
| **Sign-in screen language and layout** | Image default, with on-screen switches; then the selected user's (H2) | OS, C |
| **Sign-in screen accessibility** | Shortcuts and switches always available; the screen reader starts if any account uses it; then the selected user's settings (H6) | OS, C |
| **Hostname** | Stored (D33) | S |
| **Time zone** | Per user; system in UTC; sign-in clock uses the selected user's zone | U |
| Locale | System `C.UTF-8`; per user otherwise | OS, U |
| **Machine ID** | Derived from the TPM-resident key; firmware UUID (`systemd.machine_id=firmware`, [machine-id(5)](https://www.freedesktop.org/software/systemd/man/latest/machine-id.html)) without a TPM | D |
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
| **Swap, hibernation** | zram only. No hibernation in v1: the image would hold every signed-in user's decrypted memory, and kernel lockdown under Secure Boot disables hibernation **(from memory, unverified for our config)**. | M |
| **Flatpak apps and runtimes** | The user's Flatpak installation at `~/config/cache/flatpak/`; app records and data in `~/apps/<id>/` (D32, D34; [03](03-app-model.md) section 4) | U |
| **Container images** (agents, dev) | Per user, in `~/apps/<agent-manager>/containers/storage` (D34) | U |
| Container volumes, environment homes | `~/apps/<agent-manager>/envs/<env>/` | U |
| Subordinate UID ranges | Generated each boot from a fixed rule on the UID | D |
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

### 6.3 Shared hardware

- **Audio:** per-user PipeWire; only the active session has the devices. WirePlumber releases Bluetooth audio for inactive sessions **(unverified for the current version)**.
- **Bluetooth:** one bluetoothd with every paired device. Input and audio devices follow the active session.
- **Printers, cameras, USB devices:** follow the active session.

### 6.4 Quotas, and agents after a reboot

- **Quotas.** Each homed LUKS image has a size. homed grows and shrinks it at sign-in and sign-out (`--auto-resize-mode`, default `shrink-and-grow` for LUKS2 with btrfs) and rebalances free space between homes by weight (`--rebalance-weight`) ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)). Each user's apps, runtimes and images count against their own folder (D34).
- **Agents after a reboot** wait for their user, even though the machine may now be online. Options:
  1. Accept it (default).
  2. **"Restart and resume", once** (recommended addition, Q49). Before an update reboot started by a signed-in user, the session enrolls a single-use unlock secret for that user's folder, sealed to the TPM under the next boot's signed policy. At boot it unlocks that folder, starts the user's network and agents, shows the lock screen, and is removed. This is Android's [Resume on Reboot](https://source.android.com/docs/core/ota/resume-on-reboot) and macOS's `fdesetup authrestart` **(from memory)**. homed does not offer it. It can be approximated with a temporary second password **(unverified that homed allows several on one LUKS home)**, or done in our own unlock service.
  3. TPM-only unlock for a user who opts in. This weakens that user's protection to "OS integrity plus lock screen" and needs our own service (Q25).

## 7. Hard cases

The Bluetooth keyboard at the sign-in screen and the hostname, once hard cases, are settled by D35 and D33.

**H2. Sign-in language and layout.** Recommended: the image default until a tile is chosen, then that user's language (`preferredLanguage`, [user records](https://systemd.io/USER_RECORD/)) and layout (our own record field; homed has none). With one account the tile is preselected, so the screen is in that user's language from boot. This relies on the account cards (section 4.2); without them, the image default with on-screen switches whose choice is not stored.

**H4. Account list.** Discovered from `/home/*.home`; homed rescans on `SIGUSR1` (v258) and re-registers with `adopt` (v258). Names and pictures come from the account cards. If the cards are rejected, the screen shows bare usernames.

**H5. Administrators.** The first account is an administrator. Administrators add and remove users and change the update channel. Any signed-in user installs pending updates (they are vendor-signed). Anyone at the sign-in screen can factory-reset, with a confirmation after reboot (ChromeOS powerwash pattern, [design](https://chromium.org/chromium-os/chromiumos-design-docs/powerwash)). This is Q48.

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

**H7. What may run before anyone signs in (Q50).** With a saved Wi-Fi network in range or a cable, the machine can be online before sign-in. Allowed: time sync; checking for, downloading and staging OS updates; connectivity checks. Nothing belonging to a user runs: no agents, no sync, no VPN, no app updates (apps are inside users' folders, D34). Firmware metadata refresh can wait for a signed-in user. The machine listens on no network ports in the product image.

## 8. Implementation routes (verified December 2026)

### 8.1 Accounts and unlock: systemd-homed or our own (Q52)

- **homed today.** systemd 262 is current and 263 is in development ([homectl v262](https://www.freedesktop.org/software/systemd/man/latest/homectl.html); [devel](https://www.freedesktop.org/software/systemd/man/devel/systemd-homed-firstboot.service.html)).
  - Backends: `luks`, `fscrypt`, `directory`, `subvolume`, `cifs`.
  - Unlock: password, PKCS#11, FIDO2, recovery key. No TPM.
  - `firstboot` (v256); `adopt`, `register`, signing-key management and `SIGUSR1` rescan (v258).
  - Signing keys live in `/var/lib/systemd/home/` ([systemd-homed](https://www.freedesktop.org/software/systemd/man/latest/systemd-homed.service.html)). We provide them in memory, derived (section 8.4).
  - GNOME OS still waits on homed integration ([Vovk, February 2026](https://blogs.gnome.org/adrianvovk/2026/02/18/gnome-os-hackfest-fosdem-2026/); nothing newer found, **unverified after July 2026**).
- **Backend.**
  - `luks` with btrfs inside (D36): per-user crypto and quotas. Costs a loop file on btrfs (mark it NOCOW). User data is encrypted once.
  - `fscrypt` would be ideal, but btrfs fscrypt is not in mainline. The v7 series was posted in May 2026 and was still under review in June ([v7](https://lkml.iu.edu/hypermail/linux/kernel/2605.1/09925.html), [June review](https://lkml.iu.edu/2606.0/01796.html)); btrfs-progs support reached v3 in July ([progs v3](https://lkml.iu.edu/2607.0/13896.html)). No merge found **(unverified after July)**.
- **Our own service** would replace homed's LUKS lifecycle, signing and resize. Reasons: a literal three-entry root, restart-and-resume, TPM opt-in unlock. Several engineer-months **(estimate)**.
- **Recommendation:** homed `luks` for v1; fscrypt when btrfs gains it; our own service if the proof shows homed cannot be bent to the model.

### 8.2 Our own sign-in screen

- The greeter talks to homed directly: lists homes, reads account cards, offers the recovery key and FIDO2.
- It switches language, layout and visual accessibility as tiles are selected, and hosts the screen-reader shortcut and factory reset.
- Session start still goes through PAM (`pam_systemd_home`, `pam_systemd`). A small login daemon (greetd, or our own) is enough. No GDM, and no AccountsService, which freedesktop-sdk lacks (07 section 11).

### 8.3 NetworkManager and BlueZ

- **NetworkManager with wpa_supplicant** has every piece, all verified: persistent keyfile profiles for Wi-Fi; in-memory profiles restricted to one user with `permissions` ([settings](https://networkmanager.dev/docs/api/latest/settings-connection.html)) for VPNs; agent-owned secrets; disconnect when a profile's user signs out. iwd keeps its own per-network files and adds nothing here.
- **BlueZ** stores devices as files under its state directory ([settings storage](https://nest-open-source.googlesource.com/manifest_repos/bluez/+/0f58a92c1832a19f4dde9157887990db88e7c7fd/doc/settings-storage.txt)), which lives in the machine area (section 3.3). Nothing to change upstream.

### 8.4 One TPM-resident key, several derived values

- At first boot a keyed-hash key is created inside the TPM's non-volatile memory. It can be used only under our signed boot policy. It is firmware/TPM state, not a file.
- Each boot, early services compute HMACs with it to produce: the machine ID; NetworkManager's `secret_key`; the seed of homed's signing key pair, written to `/var/lib/systemd/home/` in memory; and the machine area's TPM keyslot secret (section 3.6.2).
- A factory reset clears the TPM, so every derived value changes and old account records stop being trusted.
- Every TPM call here uses an encrypted session, so the results cannot be read off the bus of a discrete TPM.
- Someone who takes over the TPM can replace this key (3.6.3). Every derived value then changes, and the machine area's sign-in check catches it.
- **Unverified:** whether homed accepts a key pair we provide this way (its key type and format); whether the machine ID can be derived early enough, given that PID 1 needs it at start (the initrd has TPM access, so it is plausible).
- Without a TPM: machine ID from the firmware UUID, NetworkManager's key random per boot (addresses change at every boot), homed's key and the machine area's key in files (section 3.6.3).

## 9. Access rules

### 9.1 Apps (Flatpak), per D24 and D26

**Decided (D26):** apps get read-write access to everything in `~/user` by default, not per-file grants through the file picker. Details in [03](03-app-model.md) section 5.

| Need | Mapping |
| --- | --- |
| App reaches its own folder | App code lives in the user's Flatpak installation, `~/config/cache/flatpak/` (D34). The app's private data moves from `~/.var/app/<id>` to `~/apps/<id>/data/`. That needs the small Flatpak patch (Q16; [03](03-app-model.md) section 4.4) unless another route is found. The symlink fallback is ruled out: under D25 the folder root is read-only and holds exactly three entries, so `~/.var` cannot exist. The only no-patch route left is 03's unverified private mount namespace. Flatpak has no such option: `.var/app` is still hard-coded on the main branch (2026-12-03), and the current releases are 1.18.6 stable and 1.19.4 development ([releases](https://github.com/flatpak/flatpak/releases)). |
| App reaches `~/user` read-write | A global override generated from the image into the default system installation's `overrides/global` (in memory; the system installation holds nothing else): `filesystems=~/user;!home;!host;!host-etc;!host-os`. Flatpak merges system-global, system-per-app, user-global and user-per-app overrides in that order (`flatpak-dir.c`, read 2026-12-10), so an app's own `--filesystem=home` request is cancelled by the global `!home`, and `~/user` is granted to all. |
| App does not reach other apps or `~/config` | Nothing but `~/user` and its own data directory is mounted into its sandbox. `home` and `host` are denied as above. Apps asking for `org.freedesktop.Flatpak` (host command escape) are refused by store policy (Q15). |
| XDG user directories | `~/config/xdg/config/user-dirs.dirs` sets `XDG_DOCUMENTS_DIR=$HOME/user/documents`, `XDG_DOWNLOAD_DIR=$HOME/user/downloads`, and so on. Flatpak resolves `xdg-documents`-style permissions through these. |
| What the app sees as home | `HOME=/home/alice` (Flatpak keeps the real path). Inside the sandbox, that directory contains only `user/` (bind mount) and the app's own data directory, with `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME` and `XDG_STATE_HOME` pointing into it. `~/apps/<other>` and `~/config` do not exist there. |
| Extra permissions | Static changes: recorded in `~/apps/<id>/app.toml`, the source of truth, and written by the store into the installation's `overrides/<id>`. Dynamic portal grants (camera, location, background, screenshots): the portal permission store at `~/config/xdg/data/flatpak/db`, keyed by app ID. Both are removed with the app (section 10). |

**What D26 costs, and what limits the damage.** Any installed app can read, change, encrypt or delete every document: ransomware-style damage, exfiltration (61% of Flathub apps have network access, [03](03-app-model.md)) and silent corruption. Mitigations, in order of value:

1. **Continuous snapshots** inside the user's own filesystem, covering `user`, `apps` and `config` (D39), read-only. This is the same mechanism as agent undo (D38). Schedule, retention and disk budget are proposed in [09](09-agent-safety-snapshots.md) sections 1.4 and 5 (Q100). Restoring one file or the whole folder is a Settings action.
2. **A record of who changed which file.** Each Flatpak runs in its own cgroup (`app-flatpak-<id>-<n>.scope`). fanotify reports the writing process, so the change record kept beside the snapshots says "files changed by app X" and allows "undo everything this app changed since …" ([09](09-agent-safety-snapshots.md) section 3; cost to measure).
3. **Mass-change detection.** If one app rewrites or deletes many files quickly, a snapshot is taken at once, the app's cgroup is frozen and the user asked (proposed thresholds in [09](09-agent-safety-snapshots.md) section 5.3, Q100).
4. **Store policy and curation:** verified apps first, network access shown on install, no host escapes (Q15).
5. **Per-app tightening** for apps the user distrusts: a "files only through the picker" switch that sets `!~/user` for that app.
6. **Off-machine backup**, a launch feature (D100); the design is proposed in [20](20-backup.md) (Q102).

What none of these stop: an app with network access reading documents and sending them out. Only per-app tightening, or per-app network policy (Q17), reduces that.

### 9.2 Agents, per D23

- The agent container mounts `/home/alice/user` read-write at the same absolute path. Its own home, harness credentials and nested container storage live in `~/apps/<agent-manager>/envs/<env>/`, mounted at a container-only path. `~/config`, other apps' folders, `/run/user`, the session bus and the host Wayland socket are not mounted (05). The one proposed exception is the user's Flatpak installation, read-only, so an agent can run its own instance of an installed app (Q29; 05 section 2).
- **Extra permissions** ("this agent may read `~/apps/org.gnome.TextEditor`", "this agent may read the display settings") are entries in the environment's policy file, `~/apps/<agent-manager>/envs/<env>/policy.toml`. Each entry names a path, read-only or read-write, and when it was granted and by whom. envd, which runs as root, reads it and adds the mounts. Agents cannot write their own policy, because it is outside what they mount.
- Agents never reach shared config: they have no access to the host's NetworkManager, bluetoothd or hostnamed.
- Agents exist only while their user is signed in (section 1.4).

### 9.3 Keeping the root unwritable, and where XDG points for the session

- Root of the folder: root-owned, mode 0755, optionally a read-only mount (section 1.1).
- Host session (our desktop components, systemd user manager, PipeWire, portals, Flatpak's own state):

| Variable | Points to |
| --- | --- |
| `XDG_CONFIG_HOME` | `~/config/xdg/config` |
| `XDG_DATA_HOME` | `~/config/xdg/data` |
| `XDG_STATE_HOME` | `~/config/xdg/state` |
| `XDG_CACHE_HOME` | `~/config/cache` (excluded from snapshots and backup; thumbnails of private files stay encrypted) |
| `FLATPAK_USER_DIR` | `~/config/cache/flatpak` (the user's apps and runtimes, re-downloadable; [03](03-app-model.md) section 4.1) |
| `XDG_RUNTIME_DIR` | `/run/user/<uid>` (tmpfs) |

- Our own settings use named folders: `~/config/network` (VPNs and wired 802.1X), `display`, `input`, `account`, `secrets`, `printers`, `fonts`, `fingerprint`, `desktop`, `machine` (the machine-area key). Third-party host components use the `xdg/` subtree. CI fails on any write elsewhere.

## 10. Reset and removal, as exact operations

**Remove one app** (`org.example.App`, user signed in), as in [03](03-app-model.md) section 9:

1. `flatpak kill org.example.App`.
2. Delete `~/apps/org.example.App/`: the app's record and data.
3. `flatpak uninstall org.example.App`, then `flatpak uninstall --unused`, in the user's installation: code, override, exports, and runtimes no other app of this user needs.
4. `flatpak permission-reset org.example.App` against the user's permission store: portal grants and document-portal entries.
5. Delete the desktop's files keyed by the app ID: `~/config/xdg/config/autostart/org.example.App.desktop` (Background portal), `~/config/xdg/data/applications/org.example.App*` (DynamicLauncher), notification and default-app entries in `~/config/desktop/`.
6. Files the app wrote into `~/user` stay.

If only step 2 happens, the store's reconciliation runs steps 3 to 5 ([03](03-app-model.md) section 4.2).

**Reset one user** (keep the account and `~/user`; run as the user signs out, or by an administrator with the user's password):

1. Sign the user out; stop their agents and environments.
2. With the folder activated, delete the `apps` and `config` subvolumes and recreate them empty. This removes app data and records, the Flatpak installation, container images and environments, VPNs and every setting.
3. Shared config is untouched: networks and devices they added stay.
4. Keep `~/user` and its snapshots, the account record, password and picture.
5. At the next sign-in a fresh keyring is created (saved passwords are gone; warn) and the desktop starts with defaults. A new machine-area secret is written into the new `config`, and their old keyslot is replaced (section 3.6.2).

**Remove a user** (administrator; the user is signed out first if needed):

1. Stop anything of theirs still running.
2. Erase the keyslots of `/home/<user>.home` (`cryptsetup luksErase`), then `homectl remove <user>`. That deletes the image, the host record copy and the blob directory (the account card). Whether `homectl remove` already erases the header is **(unverified)**; the explicit erase makes it moot.
3. Machine area: their keyslot is wiped. Shared config: nothing is removed. The last administrator cannot be removed.
4. Nothing else refers to them: subordinate ID ranges are derived, and their apps and images were inside their folder.

**Factory reset the machine:**

1. Requested from the sign-in screen (physical presence) or by an administrator; confirmed again after the reboot.
2. `systemd-factory-reset request` sets the request EFI variable. On the next boot, `factory-reset-now.target` runs in the initrd, before anything else is mounted ([FACTORY_RESET](https://systemd.io/FACTORY_RESET), [systemd-factory-reset(8)](https://man7.org/linux/man-pages/man8/systemd-factory-reset.8.html)):
   - a unit of ours deletes the `@homes` and `@machine` subvolumes and creates them again, empty. systemd-repart's `FactoryReset=yes` erases whole partitions, so it does not fit the one-partition layout (D101); the OS subvolume and the EFI system partition are not touched;
   - `systemd-tpm2-clear` asks the firmware to clear the TPM.
3. This removes shared config (hostname, networks, devices), the account cards and every user image, with each user's history inside it. The TPM clear destroys the TPM-resident key, so the machine ID and account-signing key change, and the old machine area can no longer be opened through the TPM. The OS, Secure Boot keys and our enrolled signing key stay. Off-machine backups (D100) are not on this disk and are not touched.
4. First-boot setup sets the hostname and creates the first (administrator) account.
5. **Not yet tested:** that deleting and recreating sibling subvolumes leaves the OS subvolume booting, which is the same open check as for updates (section 1.3).

## 11. The flat variant versus the `user/` level (record; decided by D25)

The owner first sketched `documents/` and `downloads/` directly beside `apps/` and `config/`.

| | Flat: `~/documents`, `~/downloads`, … beside `apps`, `config` | One level down: `~/user/…` |
| --- | --- | --- |
| Read-only root | Only works if the set of user folders is fixed. A user who wants `~/projects` must be allowed to write the root, which lets anything create entries next to `apps` and `config`. | Root fixed at three entries. Users create anything inside `user/`. |
| App and agent access | "Everything except `apps` and `config`": either mount the root and mask two folders, or enumerate every user folder and keep the list current | One bind mount: `~/user` |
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
| homed conflicts with the read-only root, derived keys or suspend behavior | Proof first; our own account service as fallback (section 8.1) |
| Loop-file LUKS on btrfs is slow (double copy-on-write) | NOCOW images; measure; fscrypt when btrfs has it. Nothing is encrypted twice. |
| Forgotten password loses a user's data | Recovery key at account creation; optional FIDO2 key; said plainly at setup |
| The TPM refuses after a firmware change | The first user to sign in opens the machine area with their keyslot and re-enrolls the TPM slot (section 3.6.2). Until then: no networks or devices and bare usernames. Derived values change, which re-signs records. Tested with swtpm. |
| One user's saved network or paired device is used by another (D35) | Accepted for now; restrictions are Q6 |
| Each user's apps, runtimes and images fill their folder (D34) | Shown in the storage panel; `flatpak uninstall --unused`; sharing is Q58 |
| An app damages `~/user` (D26) | Snapshots, change record, mass-change freeze, curation (section 9.1) |
| A VPN carries the other user's traffic | Disclosure in v1; per-user routing later |
| Offline tampering with shared config | The machine area: nothing can be planted, and an area built by someone else does not open |
| Someone puts back an older copy of the machine area | Accepted in v1; worst case a removed device or network trusted again. Optional generation-number check (owner question 4). |
| Someone replaces the TPM key and plants an area of their own | Caught at the first sign-in, when that user's secret does not open it (section 3.6.2) |
| More than 31 users | LUKS2 has 32 keyslots. Out of scope for a personal machine; documented. |
| A service writes undeclared state | CI drift report on the in-memory `/etc` and `/var`, and a check that `shared/` holds only the three listed items |
| No TPM present | Firmware UUID for the machine ID, random NetworkManager key per boot; the machine area's key in a plain file, so shared config is not protected offline (section 3.6.3); disclosed at setup |

## 14. Proof experiment

Goal: show that per-user homed LUKS folders, shared config in the machine area, derived identity values and per-user Flatpak installations work on our image, and measure the costs. QEMU with swtpm (D14), x86_64 first (D104).

1. Image: freedesktop-sdk plus homed, NetworkManager with wpa_supplicant, BlueZ, Flatpak; `/etc` and `/var` in memory; the D101 layout, with the OS subvolume beside plain `@homes` and `@machine` subvolumes; the machine area as a small LUKS2 image, opened from crypttab with the TPM-computed secret, holding `shared/` and `cards/`.
2. TPM-resident key: derive the machine ID, NetworkManager key, homed key pair and the machine area's secret at boot, over an encrypted TPM session. Check that homed accepts the provided key and that the machine ID is ready before PID 1 needs it.
3. Two users with `homectl create --storage=luks --fs-type=btrfs`, root-owned read-only root, three subvolumes. Record what homed writes and where. Then empty the machine area's `cards/`, reboot, and check whether both users can still sign in and what `homectl adopt` needs.
4. Wi-Fi (mac80211_hwsim) and Bluetooth (a virtual controller, if feasible): Alice saves a network and pairs a keyboard; reboot with nobody signed in. Check that the machine is online and the keyboard works at the sign-in screen, and that only time sync and OS update units ran. Add a VPN for Alice and check Bob never sees it and it drops when she signs out.
5. Accessibility: screen-reader shortcut on the sign-in screen; auto-start when one account has it on.
6. Flatpak: the per-user installation in `~/config/cache/flatpak/`, the global `~/user;!home;!host` override applied from an otherwise empty system installation, and the steps of [03](03-app-model.md) section 11.
7. Measure: sign-in time; memory for two sessions; disk per user with a typical set of apps.
8. Machine area keyslots and attacks (swtpm):
   - Add two users and check each slot opens the area. Remove one and check their slot is gone.
   - Make the TPM refuse (clear swtpm): no networks or devices at the sign-in screen; the first sign-in opens the area and re-enrolls the TPM slot.
   - Build an area with a usual sealed TPM slot (`systemd-cryptenroll --tpm2-device-key`) for our policy, from outside, and confirm our boot does not open it (no token tried, no prompt).
   - Put back an older copy and record what changes.
9. Run every operation in section 10; afterwards search the btrfs partition for the removed user's name and app IDs, and check `shared/` holds only the three listed items.

Success: steps 2 to 6 work without patching homed or NetworkManager (or with small carried patches); nothing persistent outside the three listed items.

## 15. Questions only the owner can answer

1. **Q48, administration:** first account is an administrator; administrators add and remove users, change the update channel and (new) the hostname; any signed-in user installs updates and adds networks and devices; anyone at the sign-in screen can factory-reset, with confirmation. Admin status lives in signed account records. Agreed?
2. **Q54, account cards** (section 4.2): keep homed's host-side record copies and pictures in the machine area, so the sign-in screen shows names, pictures, each user's language and the screen reader? Or accept bare usernames after each reboot, at the cost of blind users pressing a shortcut every time and of reopening the administrator list?
3. **Q50, before sign-in:** time sync and OS updates only, nothing of any user's. Agreed?
4. **Q55, the machine area** (section 3.6): one small encrypted area for the machine, opened at boot by the TPM and by any user's sign-in as a fallback. Agreed? And three choices within it:
   - **Rollback:** accept in v1 (proposed), or add the generation-number check at sign-in?
   - **No TPM:** keep the area's key in a plain file (proposed), or open the area only at the first sign-in?
   - **Removing a user:** wipe their keyslot only (proposed), or also renew the area's key?
5. **No-TPM machines:** homed's signing key must then be stored in the machine area (section 3.5), beside shared config. Acceptable, given D35 calls the hostname, networks and devices "the whole of shared config"?
6. **Q49, agents after reboot:** is a one-time "restart and resume" for OS updates wanted?
7. **Hibernation:** dropped in v1?
8. **Logs:** volatile by default, persistent only in the debug image?
9. **Q52, literal "exactly three":** are homed's hidden, system-owned `.identity` files in the folder root acceptable?
10. **Q31 leftovers:** does a user reset delete `~/user` snapshots (proposed: no), and do `apps` and `config` show in the file manager?
