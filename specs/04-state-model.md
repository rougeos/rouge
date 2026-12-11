# 04. State model: users, folders, and a machine that holds almost nothing

Status: **Proposed revision, awaiting owner decision**, except where marked decided. Decided so far: D28 (verified, unencrypted OS; per-user encrypted folders; the sign-in screen is the only prompt), D30 (a small shared config store, private by default), D31 (beyond the OS, the machine holds only the shared values and a Flatpak runtime cache), D26 (apps get read-write access to `~/user`). This revision also relies on D18, D21, D22, D23 and D24 in [open-questions.md](open-questions.md). It works on Q6, Q25, Q31, Q44, Q48, Q50, Q53 and Q55. Research date: 2026-12-10. Claims about outside projects carry links. Anything not checked is marked **(unverified)**.

## Summary

**The model.**
- **Each user's folder** is a separate encrypted volume, unlocked by that user's password at our own sign-in screen. That password is the only prompt after power-on (D28). The folder's root is read-only and contains exactly `apps/`, `config/` and `user/`.
- **The OS** is verified but not encrypted.
- **Besides the OS, the machine's writable storage holds two decided things (D31):**
  1. A tiny **shared store** of values that must work before anyone signs in and that some user deliberately shared (D30).
  2. A **cache of Flatpak runtimes** shared by all users: no settings, no secrets, deletable.
- **Two further items are proposals** that need the owner's approval because they would add to that list:
  1. A cache of public container base images (Q53).
  2. A cache of each user's public "account card" (name, picture, language, layout, accessibility needs) so the sign-in screen can show it.
- Everything else is either derived at boot, kept in memory only, or lives inside some user's folder.

**How the machine's part is protected (Q55, proposal, section 3.6).** In plain words:
- The machine gets one encrypted area of its own, built like a user's folder and sitting beside the users' folders, so nothing is encrypted twice.
- It holds the shared Wi-Fi networks and Bluetooth devices and the Flatpak runtime cache.
- It opens automatically at boot, with a key that only this machine's security chip can produce when our own signed system starts. If the chip ever refuses, any user signing in opens it instead.
- Someone who takes the disk can neither read it nor plant anything in it. They can only break it, or put back an old copy they took earlier.

**What the shared store holds, under the owner's strict test** ("only if something breaks without it and no default, derived value or per-user copy can replace it"):

1. Wi-Fi networks that a user explicitly marked "shared with this device", with their passwords. Only personal-password (WPA-Personal or WPA3-SAE) and open networks can be shared. Enterprise (802.1X) networks and VPNs cannot.
2. Bluetooth devices that a user explicitly marked shared, with their pairing keys. Settings suggests sharing when a keyboard, mouse or braille display is paired.
3. On machines with no usable TPM only: the key that signs account records.

That is the whole list. The hostname, machine ID, sign-in screen language and layout, accessibility at the sign-in screen, time zone, update channel and the administrator list all stay out. Each is derived at boot, taken from the selected user, or recorded where it already lives (sections 3 and 7).

**What got simpler with the store.**
- A Bluetooth keyboard at the sign-in screen is solved: it is a shared device.
- Two users on one network: a shared network survives either user signing out.
- The machine can be online before anyone signs in, for OS updates, time sync and runtime-cache updates only (Q50).

**What is unchanged.**
- Agents wait for their user after a reboot, with an optional one-time "restart and resume".
- A VPN brought up by one signed-in user carries every signed-in user's traffic.
- Logs and crash dumps are volatile.
- There is no hibernation in v1.

**Recommended implementation route.**
- systemd-homed with its LUKS backend: one LUKS2 image per user, btrfs inside.
- Our own sign-in screen and compositor.
- NetworkManager with wpa_supplicant: shared networks as persistent profiles in the store, private networks as per-user in-memory profiles.
- BlueZ with its state directory in memory, filled from the store at boot and from each user's folder at sign-in.
- A TPM-resident key from which the machine ID, hostname, NetworkManager's address key, homed's signing key and the machine area's unlock key are derived. So no identity value or machine key is stored on disk.
- The machine area: a LUKS2 image file with btrfs inside, stored like a homed user image, with one TPM-derived keyslot and one keyslot per user (section 3.6).

## Terms used

- **Image-based OS:** the OS ships as one read-only filesystem image (here a bootc OCI image) and is updated by swapping images.
- **bootc:** a tool that installs and updates a bootable OCI image. Each deployment records the image reference it came from.
- **TPM:** a chip that holds keys and releases or uses them only if the measured boot chain matches a policy. **TPM-only unlock** means the TPM releases a disk key with no prompt. A **signed PCR policy** ties that to "booted one of our signed kernels", so OS updates do not need re-enrollment.
- **LUKS2:** the standard Linux disk encryption format.
- **systemd-homed (homed):** a systemd service that manages each user's home as a self-contained encrypted unit carrying its own signed JSON **user record**.
- **Link key:** the secret two Bluetooth devices share after pairing. LE devices have the equivalent long-term key.
- **Shared store:** the machine-level store of shared values (D30), section 3.
- **Account card:** the public part of a user's record that the sign-in screen needs: username, real name, picture, language, keyboard layout, accessibility needs.
- **Signed in / locked / signed out / suspended:** defined in section 1.4.
- **Machine area:** the machine's own encrypted image, holding the shared store and the caches (section 3.6).
- **Keyslot:** one of up to 32 independent ways to open a LUKS2 volume. Each slot wraps the same volume key with a different secret.
- **Offline attacker:** someone who reads or changes the disk while our OS is not running, by removing it or by booting another OS on the same machine.

## 1. The model on one page

### 1.1 The user's folder

```
/home/alice/              read-only root: nothing can create, rename or delete here
├── apps/                 one folder per app (Flatpak installation, data, permission overrides)
├── config/               Alice's settings: private networks, private Bluetooth pairings, display, input, locale, keyring, ...
└── user/                 everything Alice thinks of as hers: documents, downloads, projects, ...
```

- Each of the three is a btrfs subvolume inside Alice's own encrypted filesystem. Snapshots, quotas and resets act on one subvolume at a time.
- The root directory is owned by root with mode 0755. The three children are owned by Alice. Nothing running as Alice can add, rename or remove an entry in the root. Defense in depth: mount the root read-only and mount the three subvolumes read-write on top of it.
- **One honest exception.** homed keeps a copy of the user record at `~/.identity` and the user's blob directory at `~/.identity-blob/` in the home root ([homed home directories](https://systemd.io/HOME_DIRECTORY/), [blob directories](https://systemd.io/USER_RECORD_BLOB_DIRS/)). Both are written by homed as root and hidden from users. If "exactly three" must be literal, that is a reason to build our own account service (section 8.1).
- A read-only root makes programs that ignore XDG variables fail loudly (`EACCES` when writing `~/.something`) instead of scattering dotfiles. Every host process is ours, so the CI drift test finds and fixes these.

### 1.2 Everything on the machine's writable storage that is not inside a user's folder

The owner asked for one short list. This is it.

| # | What | Status | Settings or secrets? | Deletable without loss? | Protected offline by (proposal, section 3.6) |
| --- | --- | --- | --- | --- | --- |
| 1 | **The OS:** the ESP (bootloader, signed kernels, boot counters, systemd-boot's random seed, firmware update capsules in transit) and the bootc image store with its deployment records, which include the update channel | Part of the OS | No user settings | No (it is the OS) | Secure Boot and composefs (verified, not encrypted, D28) |
| 2 | **Shared store** (section 3) | Decided (D30, D31); contents Q6 | Yes: shared Wi-Fi passwords and Bluetooth keys, deliberately shared | No: deleting it forgets shared networks and devices. Wiped by factory reset. | The machine area |
| 3 | **Flatpak runtime cache** (section 4.1) | Decided (D31) | No | Yes: runtimes are re-downloaded when needed | The machine area |
| 4 | Container base-image cache (section 4.2) | **Proposal, Q53** | No | Yes | The machine area |
| 5 | Account cards cache: homed's host-side record copies and blob directories (section 4.3) | **Proposal, Q54** | Per-user public data: name, picture, language, layout, accessibility needs. Possibly password hashes **(unverified)**. | Mostly: the sign-in screen degrades until each user signs in again | The machine area; homed's record signatures as well |

Items 2 to 5 all live in one place, the **machine area** (section 3.6): one encrypted image, opened at boot by the TPM or, as a fallback, by any user signing in.

Not on writable storage at all: Secure Boot keys and boot entries (firmware NVRAM), and the TPM's own keys (TPM non-volatile memory). Kept in memory only, gone at reboot: system logs, crash backtraces, NetworkManager, BlueZ and CUPS runtime state, time-sync and timer stamps, fwupd metadata, everything under `/etc` and `/var` not listed above (section 4.4).

### 1.3 On disk

```
GPT disk
├── ESP                         systemd-boot, signed UKIs                                 item 1
├── system (btrfs)              bootc image store (composefs, verified); /etc, /var in RAM item 1
└── data (btrfs, not encrypted itself)
    ├── @homes   → /home        alice.home, bob.home: one LUKS2 image per user, btrfs inside
    └── @machine                machine.area: one LUKS2 image for the machine, btrfs inside
                                 ├── shared/      → /var/lib/rouge/shared                   item 2
                                 ├── flatpak/     → /var/lib/flatpak                        item 3
                                 ├── containers/  → /var/lib/containers/shared (if Q53)     item 4
                                 └── cards/       → /var/lib/systemd/home and
                                                    /var/cache/systemd/home (if Q54)        item 5
```

- **The machine area** is built like a user's folder. It is a LUKS2 image file with btrfs inside, stored the way homed stores user images, so the users and the machine draw on the same free space. It opens at boot through the TPM and, as a fallback, through any user's sign-in. Details are in section 3.6.
- **Nothing is encrypted twice.** The previous revision put a TPM-only LUKS2 layer under the whole data partition. It is dropped (section 3.6).
- **What an offline reader of the partition can see:** file names and sizes. That means the usernames (also in each image's partition label) and the size of the machine area, nothing inside it.
- **Per-user encryption.** Each folder is a homed LUKS2 image. Its key is wrapped by the user's password, and optionally a FIDO2 key and a recovery key. homed has no TPM unlock option ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)); this bears on Q25.

### 1.4 What each state means for one user

| State | Folder | Network | Apps | Containers and agents | Audio, input, screen |
| --- | --- | --- | --- | --- | --- |
| **Signed out** | Encrypted, not mounted | Their private profiles removed. Shared networks unaffected. | Not running | Stopped | None |
| **Signed in, active** | Mounted | Private and shared profiles available | Running | Running | Has the devices |
| **Signed in, in background** | Mounted | As above | Running, no display or input | Running | Loses audio and input to the active session (logind device ACLs) |
| **Locked** | Mounted, key in memory | Up | Running | Running | Screen covered |
| **Suspended** | Mounted, key in memory (recommended) or locked by homed | Down while asleep | Frozen | Frozen; harnesses resume (05) | — |

- **Locking is not signing out.** Network and agents keep running while the screen is locked.
- **Suspend.** homed's `lock-all` is wired to suspend and drops the key from memory ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)). Recommended default: keep the key in memory, with "secure suspend" as an option. Whether homed can skip locking per user is **(unverified)**.

### 1.5 Boot to desktop

1. Firmware, Secure Boot, signed kernel. The data partition is mounted; it is not encrypted itself. The TPM-resident key derives into memory the machine ID, hostname, NetworkManager's address key, homed's signing key and the machine area's unlock key (section 8.4). The machine area opens with that key, with no prompt.
2. Shared Bluetooth devices are loaded and shared Wi-Fi networks become available. If a shared network or a cable is present, the machine goes online for OS updates, time sync and runtime-cache updates only (H7).
3. Our sign-in screen appears. Its language, layout and accessibility come from the image default and the account cards (H2, H6).
4. The user types their password. homed unlocks their folder. The session service checks that the user's own keyslot secret opens the machine area that is in use, and opens the area with it if the TPM did not (section 3.6). It then adds their private networks and Bluetooth devices, unlocks their keyring and starts their agents.

## 2. Decided: per-user encryption, not one volume unlocked at boot (D28)

The owner chose this over the macOS FileVault shape. In that shape, one data volume is unlocked in early boot by any enrolled user's password, and that user is then signed in.

- **What decided it.** Both give one password after power-on, then an unlocked desktop. Per-user encryption keeps users cryptographically separate: Bob's files stay encrypted while Alice is signed in. Its prompt is our real sign-in screen, with every language, layout and accessibility feature, not a second UI built into the initrd. The FileVault shape needs that initrd UI and separates users by permissions only.
- **What macOS shows.** FileVault on Apple silicon protects the volume key with "a combination of the user's password and hardware UID", and credentials "are required during the boot process" ([Apple Platform Security](https://support.apple.com/guide/security/volume-encryption-with-filevault-sec4c6dc1b6e/web)). Bluetooth at that prompt is unreliable for third-party devices: Logitech says with FileVault on they "will only re-connect after login" ([Logitech](https://support.logi.com/hc/pl-pl/articles/360037899233)). Older reports say macOS keeps pre-boot pairings in NVRAM ([Apple Community, 2016](https://discussions.apple.com/thread/7226079?page=1), anecdotal). Neither shape avoids a pre-unlock store for Bluetooth. Ours is the shared store.
- **What it costs.**
  - Agents wait for their user after a reboot (section 6.4).
  - Runtimes cannot be shared between users by reflinks, hence the runtime cache (D31).
  - homed's LUKS backend has been in systemd since v245, but few desktops ship it: GNOME OS named homed its main blocker for a stable release in February 2026 ([Vovk](https://blogs.gnome.org/adrianvovk/2026/02/18/gnome-os-hackfest-fosdem-2026/)).

## 3. The shared store (D30)

### 3.1 The rule

An item goes into the store only if something breaks without it and no default, derived value or per-user copy can replace it. Private is the default. An item enters the store only when a user deliberately shares it. Shared items are listed in Settings under "This device", visible to every user, never with their secrets shown.

### 3.2 The orchestrator's proposal (Q6), item by item

| Proposed | My view | Why |
| --- | --- | --- |
| Bluetooth device, only when a user marks it shared; suggested when pairing a keyboard or mouse | **Agree.** Extend the suggestion to braille displays and, for users with the screen reader on, to headphones. | A keyboard needed at the sign-in screen breaks without the store. Nothing derived can replace a link key. See 3.3 for what happens to unshared pairings. |
| Wi-Fi network, only when a user marks it shared; 802.1X and VPNs never shared | **Agree.** Open networks can be shared too (no secret). Sharing is offered, not defaulted, at the moment a second user is signed in on that network or at sign-out (section 6.2). | Without it the machine is offline before sign-in and drops network when its user signs out. Personal-credential networks identify a person. Sharing them would let every user act as that person. |
| Administrator list, possibly | **Out.** Use admin flags in signed account records, with the signing key derived from a TPM-resident key (H5). | Equally strong (both rest on the same TPM-protected boot), and it needs no store entry on any machine with a TPM. The list would only win if the account cards cache (item 5) is rejected, because demoting a signed-out admin then has nowhere to be written until their next sign-in. |
| Hostname out | **Agree.** Derived (H3). | — |
| Sign-in language and layout out | **Agree.** Image default, then the selected user's (H2). | Fragile only if the account cards cache is rejected (section 4.3). |
| Time zone out | **Agree.** Per user. System services run in UTC. | The only cost: "install updates at 3 a.m." has no local time before sign-in. Use "when idle and on power" instead. |
| Update channel out | **Agree.** The channel is the image reference bootc records with each deployment (item 1). | — |
| Accessibility at the sign-in screen, without the store | **Agree, with one derived rule** (H6). | Shortcuts plus "start the screen reader if any account on this machine uses it". That rule needs account cards, not the store. |

One addition: on a machine with **no usable TPM**, nothing can derive homed's signing key, so it is stored in the shared store. That is the only case where the store holds anything not shared by a user.

### 3.3 Bluetooth: one key per host, verified

The claim holds. A pairing creates a link key held by both ends. The device keeps it against the host adapter's Bluetooth address, and pairing again from the same address replaces it. The best public evidence is dual-boot machines: two operating systems on one adapter, where pairing in one OS "generates a different link key, which overwrites the previous one on your devices. This invalidates the pairing for the other OS" ([write-up](https://medium.com/@AshwinCodes/a-dual-boot-probem-no-one-talks-about-7a0ad4302dbf)). The standard fix is to copy the key so both use the same one ([Arch Wiki: Bluetooth, dual boot pairing](https://wiki.archlinux.org/title/Bluetooth), [bt-dualboot](https://github.com/x2es/bt-dualboot)). Two users of one machine are exactly that case: same adapter, same address. Some devices also cope badly with several pairings from one address (same sources). I did not find this stated in the Bluetooth Core Specification itself; the behavior is established by these reports and by how BlueZ stores keys per device address.

**What this means for unshared pairings.**

- A device paired privately by Alice and then paired privately by Bob now holds Bob's key. Alice's stored key fails the next time she connects. If she re-pairs, Bob's fails. Private pairings of the same device by two users take it from each other.
- The machine cannot warn Bob, because Alice's pairing is inside her encrypted folder. Mitigation: when a stored private pairing fails authentication, Settings says "This device was paired again, perhaps by another person on this computer. Pair it again, or ask them to share it."
- Devices used by one person (their headphones, their phone) work fine as private pairings.
- Devices used by several people (the family keyboard, the living-room speaker) should be shared. Settings suggests sharing for keyboards, mice and braille displays, and for any device whose pairing failed this way.

**Phones and watches.** A shared pairing lets every user's session use the device's profiles: contacts and messages access, file transfer, tethering. Recommendation: Settings does not offer "share" for phones and computers (by Bluetooth device class).

### 3.4 Design

**Where it lives and how it is protected (proposal, section 3.6).**
- The `shared/` directory of the machine area, mounted at `/var/lib/rouge/shared`, owned by root, mode 0700.
- It is readable before anyone signs in, because the area opens at boot through the TPM. Booting another OS, or our OS with Secure Boot off, cannot open it.
- **If the TPM refuses** (for example after a change the policy did not anticipate), shared networks and devices are missing until the first user signs in. That user's keyslot opens the area, and the system then re-enrolls the TPM keyslot. No recovery key needs to be printed.
- **Without a usable TPM**, see section 3.6.3.

**Format.** Each daemon's own file format, plus a manifest:

```
/var/lib/rouge/shared/
├── manifest.json               schema version; one entry per shared item:
│                               kind (wifi | bluetooth | homed-key), id, display name,
│                               shared by (username), shared at (time)
├── wifi/<uuid>.nmconnection    NetworkManager keyfiles, mode 0600
├── bluetooth/<adapter>/<device>/info   BlueZ device files, shared devices only
└── homed/local.private, local.public   only on machines without a usable TPM
```

CI checks that nothing else ever appears in the store and that every file has a manifest entry. That is the "explicit, enumerated list" made testable.

**NetworkManager: shared and private side by side.**
- **Shared networks** are ordinary persistent profiles. `wifi/` is bind-mounted at `/etc/NetworkManager/system-connections/`, NetworkManager's keyfile directory. `connection.permissions` is empty, so every user sees them. The password is stored in the keyfile (system-owned secret), so the network connects before sign-in.
- **Private networks** stay as in the first pass. At sign-in the session service adds them in memory only (`AddConnection2` with `IN_MEMORY`; [NM Settings API](https://networkmanager.dev/docs/api/latest/gdbus-org.freedesktop.NetworkManager.Settings.html)), with `connection.permissions = user:alice` and secrets fetched from Alice's keyring. NetworkManager's source binds such a connection's lifetime to its visibility: "the moment the user logs out, the connection becomes invisible and disconnects" (`nm-manager.c`, read 2026-12-10).
- **Same network, both kinds.** If a network is shared, Settings removes the sharer's private copy. Other users' private copies stay, and NetworkManager may use either; both work.
- **Users never write NetworkManager's system profiles directly.** The polkit action for modifying system connections is denied to users. Our settings service, running as root, is the only writer of the store.

**BlueZ: shared and private side by side.**
- bluetoothd's state directory (`STATE_DIRECTORY`, [BlueZ](https://lore.kernel.org/all/165032641205.24068.15560750776902412548.git-patchwork-notify@kernel.org/)) is in memory.
- At boot, before bluetoothd starts, a helper copies the shared devices from the store into it.
- At sign-in, the helper adds the user's private devices from `~/config/bluetooth/` and restarts bluetoothd. BlueZ reads device files only at start, and I found no D-Bus call to import one. The restart drops the other signed-in user's connections for a few seconds.
- At sign-out, the user's private devices are removed (`RemoveDevice` and file deletion).
- A newly paired device is written by bluetoothd into memory. The helper then copies it to the store or to the user's folder, as the user chose. Key refreshes are copied back the same way.
- Upstream goal: a BlueZ D-Bus call to load or unload one device without a restart.

**Settings.** "This device" lists shared networks and shared devices: name, who shared it and when. No passwords or keys are shown. Each private network and device has a "Share with this device" switch. Each shared item has "Stop sharing", which moves it back into that user's private settings.

**Who may write each item.**

| Action | Who |
| --- | --- |
| Share a network or device | Any signed-in user, for a network they can join or a device they paired |
| Update a shared network's password (router changed) | Any signed-in user who enters the new password |
| Stop sharing, or remove a shared item | The user who shared it, or an administrator |
| homed signing key (no-TPM machines) | The system only |

**Effect of removing a user.**
- Shared items stay. Sharing was a deliberate act, so the item now belongs to the machine. The manifest's "shared by" becomes "a former user".
- Their keyslot on the machine area is wiped (section 3.6.3). Every other user's keyslot, and the TPM's, still opens it.
- Nothing is owned by only one user, so nothing in the store is removed. Resetting a user changes nothing in the store.
- **Factory reset** erases the whole data partition and clears the TPM, so the store is gone (section 10).

### 3.5 The complete list of what the store holds

1. Wi-Fi networks a user deliberately shared: name, security type, password. Personal-password or open networks only.
2. Bluetooth devices a user deliberately shared: address, name, link or long-term keys. Not phones or computers.
3. On machines without a usable TPM only: homed's record-signing key pair.
4. The manifest listing the above.

Nothing else.

### 3.6 Offline protection of the store and the caches: the machine area (Q55)

The owner asked whether the shared store and the runtime cache should be protected against someone who reads or changes the disk offline, and how. Simplicity is the first criterion: the owner will not adopt a design they cannot follow. The previous revision proposed one TPM-unlocked layer under the whole data partition. This section replaces it with the owner's own idea, in its simplest form. Nothing here changes D28, D30 or D31.

#### 3.6.1 The design in plain words

- The machine gets one encrypted area of its own, built like a user's folder and sitting beside the users' folders, so nothing is encrypted twice.
- It holds the shared Wi-Fi networks and Bluetooth devices and the Flatpak runtime cache, plus the container image and account-card caches if those are accepted.
- It opens automatically at boot, with a key that only this machine's security chip can produce when our own signed system starts. If the chip ever refuses, any user signing in opens it instead.
- Someone who takes the disk can neither read it nor plant anything in it. They can only break it, or put back an old copy they took earlier.

#### 3.6.2 How it works

**Storage: an image file, like a user's folder.**
- `machine.area` on the `@machine` subvolume of the data partition is a LUKS2 image with btrfs inside. It is stored the way homed stores `alice.home`: a sparse file marked NOCOW.
- systemd-cryptsetup opens it from `/etc/crypttab`, which accepts a file as well as a device ([crypttab](https://www.freedesktop.org/software/systemd/man/latest/crypttab.html)). Options: `discard`, so space freed inside is handed back to the data partition, and `headless=yes`, so it never prompts.
- **Free space is shared.** The image's nominal size is the size of the data partition, and it only takes the space its contents use. This is the over-commit homed warns about for user images: if the data partition fills up, writes into the area fail ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html), `--luks-discard`). The machine area's writers are few and known: the runtime installer and the settings service. So the installer checks free space before writing, and the same disk-full warning that covers users' folders covers it. What btrfs inside does when the host runs out mid-write is **(unverified)**; it is a proof step.
- **Why not a partition:** a partition has a fixed size and does not share free space with the users. Growing LUKS and btrfs in place later means moving the partitions around it.
- **Size:** the store is a few KB. The runtime cache is about 2 to 10 GB, the image cache several GB if Q53 is accepted, and the cards a few MB.

**Keyslots: one for the TPM, one per user.**
- **The TPM slot.** Its secret is not a blob sealed by the TPM. It is computed inside the TPM, as an HMAC of a fixed label with the TPM-resident key (section 8.4), which the TPM uses only under our signed boot policy.
  - The reason: sealing needs only public information (the TPM's storage key and the policy). systemd-cryptenroll even enrolls a TPM that is not present (`--tpm2-device-key`, v255; [systemd-cryptenroll](https://www.freedesktop.org/software/systemd/man/latest/systemd-cryptenroll.html)). So with the usual sealed slot, anyone could build an area that our boot would open, holding a planted keyboard or runtime.
  - The published attacks on TPM-unlocked Linux disks exploit this kind of gap ([oddlama, January 2025](https://oddlama.org/blog/bypassing-disk-encryption-with-tpm2-unlock/); [Fedora ticket](https://forge.fedoraproject.org/security/tickets/issues/7)).
  - A computed secret cannot be produced outside our boot, so no one can build an area that opens with it.
  - A small unit computes the secret into memory before cryptsetup runs, over an encrypted TPM session so it cannot be read off the bus, and erases it afterwards (`keyfile-erase`).
  - The area must open **only** with that computed secret at boot: no LUKS2 token is tried and no prompt is shown. Otherwise a token planted in a substituted header would still be used. Whether systemd-cryptsetup tries enrolled tokens on its own when a key file is given is **(unverified)**; the proof checks it, and our unit can call cryptsetup directly if needed.
- **One slot per user.**
  - The secret is 32 random bytes in `~/config/machine/area.key`, root-only, inside the user's own encrypted folder. It is not the password, so changing a password changes nothing here.
  - Because the secret is random, the slot uses a fast key derivation: milliseconds, not the seconds that password slots spend.
  - A LUKS2 token on each slot records the username.
- **Limit:** LUKS2 has 32 keyslots (`LUKS2_KEYSLOTS_MAX` is 32 in cryptsetup's source), so one TPM slot and up to 31 users.
- **Adding a user:** when the account is created, or at the user's first sign-in, the account service writes the secret and adds the slot. The area is open at that point, through the TPM or another user.
- **Resetting a user:** a new secret goes into the recreated `config`, and the old slot is replaced.
- **Removing a user:** their slot is wiped, and their folder with the secret is erased. The area's own volume key does not change. A former user who deliberately extracted it while they could still open the area could read the area later, if they get at the disk. What they would see is the shared Wi-Fi passwords and Bluetooth keys. An administrator who cares can choose "Renew the machine area's key" (cryptsetup's online re-encryption, **cost not measured**). It is not automatic.

**At boot and at sign-in.**
- **At boot,** the TPM slot opens the area before NetworkManager, bluetoothd and homed start.
- **At each sign-in,** the session service tries the user's secret on the area.
  - **The area is open and the secret opens it too:** nothing to do.
  - **The area is not open** (the TPM refused or was cleared): the secret opens it, and the system re-enrolls the TPM slot from the current TPM key. Shared networks and devices appear from then on.
  - **The area is open but the secret does not open it:** the area in use is not this machine's own. Settings shows a warning, and the area is closed and set aside until an administrator decides. This is the one check that catches the case below where someone replaced the TPM key.

#### 3.6.3 What someone with the disk can and cannot do

| Attempt | Result | What it means for Wi-Fi, Bluetooth and runtimes |
| --- | --- | --- |
| **Read the area** | Cannot: it is encrypted, and only our boot or a user's secret opens it | Passwords, link keys and caches stay private |
| **Change its contents to something chosen** | Cannot. Changing encrypted bytes turns them into random data on decryption, and the attacker cannot predict what they become. btrfs's checksums inside then report an error. | Nothing can be planted: no fake keyboard, no fake network, no modified runtime |
| **Replace the area with one they built** | Cannot: they cannot produce the TPM slot's secret (above) | Same |
| **Corrupt it** | Can, as with any disk they hold | A runtime fails to start and is downloaded again; a shared item is lost and must be shared again. Nothing runs. |
| **Put back an older copy they took earlier** | Can. They need the disk twice: once to copy it, once to put the copy back. | **Wi-Fi:** a network unshared since then comes back; an old password simply fails. **Bluetooth:** a device unshared or removed since comes back. The case that matters is a shared keyboard that was lost or stolen and removed, which becomes trusted again until someone removes it again. **Runtimes:** older, validly signed runtimes come back until the next update, which runs before sign-in when the machine is online (Q50). In that window apps run with the holes fixed since. **Keyslots:** a removed user's slot comes back with the old header. |
| **A user of this machine reads it offline**, with their own password and the secret in their folder | Can | They can read shared Wi-Fi passwords and Bluetooth keys. Settings hides these from users, but that is a convenience, not a cryptographic barrier. Password-keyed slots would be the same. |
| **Boot another OS on the same machine** | Same as above: that OS cannot meet our boot policy, so the TPM will not compute the secret | — |
| **Take over the TPM and replace its key** (on PCs the TPM's owner password is usually empty, **from memory, unverified**) | The TPM slot stops opening the real area, as if the TPM had refused. They could then build an area that opens with their new key. | That area is in use at the sign-in screen until the first user signs in. That user's secret does not open it, so it is caught and closed (3.6.2). Before that, a planted shared keyboard could type at the sign-in screen, which cannot sign in without a password. |

**The remaining gap is rollback, and what closing it costs.**
- The simple design does not notice an old copy. Closing that takes a generation number inside the area and a copy of it in each user's folder, compared at sign-in; an older area is refused and the runtimes are refreshed. That is a few dozen lines, but it is one more thing to explain, and it catches a rollback only at the first sign-in, not before.
- Closing the gap before sign-in too would need a TPM counter, or kernel-verified runtimes (3.6.5). That is clearly more complex.
- In practice, the gap needs two visits to the disk, and the worst outcome is a removed keyboard trusted again or an older runtime until the next update.
- **Recommendation:** accept the gap in v1. Owner question 6.

**No TPM.** The area cannot open by itself at boot. Two choices:
1. **The area opens at the first sign-in.** It stays protected offline. But before anyone signs in, there are no shared networks or devices: no Bluetooth keyboard at the sign-in screen, no updates before sign-in. Without the cards, the sign-in screen is bare.
2. **The area's key is kept in a plain file on the data partition.** Everything works as with a TPM, but nothing is protected offline. Setup says so. This matches the previous revision, where the store was unencrypted without a TPM.

Proposed: 2, so that the machine behaves the same everywhere, and a machine that later gains a TPM can switch to it. Owner question 6.

**Cost.**
- Disk speed: one encryption pass on reads from the cache, mainly at app start. With AES instructions this should be small, and nothing is encrypted twice **(not measured; proof step 8)**.
- Our code: one unit that computes the TPM secret; keyslot handling in the account service (add, wipe, re-enroll); the sign-in check. Everything else is systemd-cryptsetup, cryptsetup and btrfs as they are.

#### 3.6.4 Answers to the owner's three questions

1. **Could the shared area be unlocked by the TPM OR any user's password?** Yes, and it is the recommendation, with one refinement: each user's slot uses a random secret kept in their folder, not the password itself.
   - Password slots would need a hook on every password change and every recovery-key reset. Missing one leaves an old password that still opens the area.
   - **The OR buys** recovery without any printed key when the TPM refuses: the first user who signs in opens it.
   - **It does not make the TPM path stronger.** The TPM path is what opens the area at every boot, so the area is as strong as our boot policy and the TPM. That is why its secret is computed in the TPM rather than sealed (3.6.2).
2. **Could config and cache both live in it?** Yes; recommended for simplicity.
   - The cost is that public runtimes are encrypted for nothing: a small amount of CPU.
   - The cache is then protected against planting, not against rollback.
3. **Could the cache's integrity be anchored per user, by an index in each folder?** It is not needed against planting, because the encryption already stops that once the TPM slot cannot be forged.
   - A per-user index would add rollback protection only. It is dropped for simplicity.
   - The cheaper form of that protection is the generation number in 3.6.3, offered as an option.

#### 3.6.5 Alternatives considered

| Alternative | Why it lost |
| --- | --- |
| Usual TPM keyslot (`systemd-cryptenroll --tpm2-device=auto`), sealed instead of computed | Simplest of all, but anyone can build an area that opens with it, so a keyboard or a runtime could be planted (3.6.2) |
| User slots keyed by the password | Needs a hook on every password change and reset; an old password that is missed keeps working |
| A partition for the machine instead of an image file | Fixed size, no free space shared with the users |
| Outer TPM layer under the whole data partition (previous revision) | User data encrypted twice (no published measurement of nested dm-crypt found; single-layer cost varies widely: [Cloudflare](https://blog.cloudflare.com/speeding-up-linux-disk-encryption/), [SCS](https://scs.community/2023/02/24/impact-of-disk-encryption)). A TPM refusal would lock out every user, because the layer had no password slot. |
| Each shared item sealed separately, with its source copy in the sharer's folder | Protects better against rollback, but has more moving parts; judged too complex |
| Runtime cache unencrypted, verified on every read by composefs and fs-verity, digests indexed per user | The strongest protection for runtimes, rollback included. But we would build it ourselves: Flatpak has no composefs or fs-verity code (main branch, 2026-12-03) and ignores ostree's `fsverity` setting ([flatpak#6370](https://github.com/flatpak/flatpak/issues/6370)). Judged too complex for v1; the route if rollback ever matters. |
| Runtimes as signed dm-verity images | We would re-sign and republish every runtime, losing ostree's updates by difference |
| Authenticated LUKS2 (dm-integrity) | Marked experimental in cryptsetup, no discards ([cryptsetup](https://gitlab.com/cryptsetup/cryptsetup/-/blob/main/man/common_options.adoc)), and still blind to rollback |
| EFI variables | Readable by any OS booted on the machine, and tiny (Windows requires only 128 KB in total; [EBBR discussion](https://www.github.com/ARM-software/ebbr/issues/77)) |
| Nothing protected | Wi-Fi passwords readable from the disk; a runtime could be changed to run code in every user's apps |

**What replaces each job of the dropped outer layer.**

| The outer layer did | Now |
| --- | --- |
| Kept shared passwords and link keys unreadable offline | The machine area |
| Stopped planted changes to the store and caches (only partly: a whole substituted volume would have opened) | The machine area, with its TPM secret computed rather than sealed |
| Kept account cards, and any password hashes in them, unreadable | The machine area (`cards/`) |
| Protected the no-TPM fallback | Nothing: there was no layer without a TPM either. Unchanged. |
| Made leftover blocks unreadable after a factory reset | The TPM clear destroys the TPM key. The repartition erases the data partition. User images are erased by header. |
| Hid the file names on the data partition | Not replaced: usernames and the size of the area are visible offline |

## 4. Caches and in-memory state

### 4.1 Flatpak runtime cache (decided, D31)

- Flatpak's own system installation, used for runtimes only (platforms, GL drivers, theme and locale extensions), in the machine area's `flatpak/` directory, mounted at `/var/lib/flatpak` (section 1.3). Apps are never installed there.
- Each user's apps live in per-app user installations in `~/apps/<id>/`. Flatpak falls through to system installations when looking up runtimes ([03](03-app-model.md) section 4).
- Written only by Flatpak's privileged system helper and checked against the remote's signatures. Flatpak's polkit policy makes `runtime-install` `auth_admin_keep` for active users ([policy](https://github.com/flatpak/flatpak/blob/main/system-helper/org.freedesktop.Flatpak.policy.in)). We ship a rule that allows runtime installs and updates for any active local user and denies app installs into the system installation.
- Remotes come from the image (`/etc/flatpak/remotes.d`, rebuilt each boot). Its overrides (the global `~/user` policy, section 9) come from the image too. So the cache contains no settings.
- **Garbage collection.** A signed-out user's needs are invisible, because their folder is encrypted. Recording them at machine level would reveal their apps. Rule: remove a runtime only when no signed-in user references it and it has been unused for N days. If a needed runtime was removed, the user's store re-downloads it at sign-in before launching the app. Deleting the whole cache loses nothing but download time.
- Sizes avoided: 0.67 to 1.12 GB per runtime (Freedesktop 25.08 about 671 MB, GNOME 51 about 1,119 MB, KDE 6.11 about 1,093 MB; [03](03-app-model.md)), roughly 2 to 4.5 GB per user.

**Protection (proposal, Q55; section 3.6).**
- The cache lives in the machine area's `flatpak/` directory, bind-mounted at `/var/lib/flatpak`.
- At download, Flatpak checks the commit's signature against the remote's key (which comes from the verified OS image), checks every object's checksum, and refuses an older commit on update ([Larsson in flatpak#4031](https://github.com/flatpak/flatpak/issues/4031)).
- Offline, the area's encryption stops anyone from planting a modified runtime. It does not stop someone putting back an older copy of the whole area; the effect and the optional check are in section 3.6.3.
- Flatpak does not re-check deployed files at launch, and it has no composefs or fs-verity support (main branch, 2026-12-03). Kernel-verified runtimes are the alternative kept on record in section 3.6.5.

### 4.2 Container base images (proposal, Q53)

- **Proposal.** A root-written, read-only image store in the machine area's `containers/` directory. Each user's rootless Podman reads it through `additionalimagestores` ([containers-storage.conf](https://man.archlinux.org/man/containers-storage.conf.5.en)). Images there appear read-only to users, and users' own pulls go to their own storage ([Red Hat](https://www.redhat.com/en/blog/image-stores-podman)). envd fills it with the public agent and dev base images we publish, and nothing else.
- **Without it.** Each user's Podman pulls every base image into their own folder (`~/apps/<agent-manager>/containers/`). Nothing breaks. Each user pays the full size: our agent base image is several GB (**estimate**: compositor, browser, toolchains, three harnesses), plus each dev image they use. Two users who both run agents store it twice.
- A rootless store that is not owned by the user can fail to start containers if permissions are wrong ([Red Hat KB](https://access.redhat.com/node/7016212)). This is to be checked in the proof.
- **Protection:** like the runtime cache, in the machine area (`containers/`, section 3.6).

### 4.3 Account cards (proposal, Q54)

- **What it is.** homed keeps a host-side copy of each user record, and checks that it matches the in-home copy and is signed by a trusted key ([homed](https://systemd.io/HOME_DIRECTORY/)). It also keeps a host copy of each user's blob directory (avatar, sign-in background) in `/var/cache/systemd/home`, "so that the blob data is available while the home directory is encrypted" ([blob dirs](https://systemd.io/USER_RECORD_BLOB_DIRS/)). For LUKS homes, the copy inside the image's header is encrypted ([homed](https://systemd.io/HOME_DIRECTORY/)), so the host copy is the only readable source before sign-in.
- **Is it strictly required?** Not for signing in. homed discovers `/home/*.home` images and rescans on demand (v258). The username is in the image's partition label. `homectl adopt` (v258) re-registers an existing home ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)). Whether a LUKS home can be signed into from the image alone, with no host copy, is **(unverified)**; it is proof step 3.
- **Could it be kept in memory only?** Yes, if the proof passes. After every reboot the sign-in screen would then show bare usernames: no real names, no pictures, no per-user language or layout, no "someone here uses the screen reader" (H2, H6), until each user signs in once.
- **Does it count against "exactly two things"?** Yes, if kept: it is a third item. It is a cache of per-user public data, rebuilt at each sign-in and deleted with the user. Whether it holds password hashes (homed's privileged section) is **(unverified)**; if it does, those should be stripped from the host copy.
- **Recommendation:** keep it. It is small, holds no settings beyond each user's own public card, and without it the sign-in screen is worse for everyone and much worse for blind users.
- **Protection (Q55).**
  - The cards live in the machine area's `cards/` directory, bind-mounted at `/var/lib/systemd/home` and `/var/cache/systemd/home` before homed starts.
  - So they are unreadable offline, including any password hashes the host copy may hold. That a copy outside the area would expose such hashes, possibly behind a weaker hash than the folder's own LUKS2, is a reason to keep them inside it.
  - Integrity also rests on homed itself: it refuses a record not signed by its key ([homed](https://systemd.io/HOME_DIRECTORY/)), and the signed `blobManifest` covers the blob files when enforced ([blob dirs](https://systemd.io/USER_RECORD_BLOB_DIRS/)).
  - **If the TPM refuses:** bare usernames until the first user signs in and opens the area.

### 4.4 Other machine state the first pass listed

| Item | Strictly required by the mechanism? | Kept in memory instead? | Counts against the two? |
| --- | --- | --- | --- |
| fwupd metadata and history | No. Metadata is re-downloaded on demand (a few MB). The result of a firmware capsule update is also reported by the firmware itself (the EFI system resource table, ESRT) **(unverified that fwupd relies on it when its history is gone)**. | Yes | No |
| Time-sync stamp (`/var/lib/systemd/timesync/clock`) | No. It stops the clock going backwards on machines without a battery-backed clock. Laptops and desktops have one. | Yes | No |
| System journal | No | Yes, volatile by default. Persistent only in the debug image. | No |
| Persistent timer stamps | No. Use timers that do not need them. | Yes | No |
| Crash dumps | No. Backtrace goes to the volatile journal; a full dump can go into the user's own `~/config/crashes/` (to build). | Yes | No |
| homed signing key | Yes, but derived from the TPM each boot (section 8.4). In the store only without a TPM. | Yes (derived) | No |
| Machine ID, hostname, NetworkManager's `secret_key` | Stable values are needed, but they are derived (section 8.4) | Yes (derived) | No |
| Random seed | systemd-boot keeps one on the ESP | — | Part of the OS (item 1) |

## 5. Inventory, item by item

Legend: **U** = in a user's folder; **S** = shared store, only if a user shares it; **C** = cache (decided or proposed); **D** = derived at boot, not stored; **M** = memory only; **OS** = OS image or firmware.

| Item | Handling | Where |
| --- | --- | --- |
| **Wi-Fi networks and passwords** | Private by default: in-memory, per-user NetworkManager profiles with the password in the user's keyring. Shared on request: a persistent profile in the store. | U, or S |
| Enterprise Wi-Fi (802.1X), wired 802.1X | Always private | U |
| Wired network without credentials | NetworkManager's automatic default profile, generated at run time | M |
| **VPN profiles and credentials** | Always private. **Strain:** routes and DNS are machine-wide, so one user's full-tunnel VPN carries the other signed-in user's traffic. Linux can route by user ID range, but NetworkManager support for that is **(unverified)**. v1 shows "Alice's VPN is active on this device". | U |
| NetworkManager state (`secret_key`, leases, timestamps) | `secret_key` seeds stable IPv6 privacy addresses and stable MAC randomization (`nm-core-utils.c`); derived. The rest in memory. | D, M |
| **Bluetooth pairings** | Private by default; shared on request (section 3.3) | U, or S |
| **Bluetooth keyboard or mouse at the sign-in screen** | Works if shared; sharing is suggested when it is paired | S |
| **Sign-in screen language and layout** | Image default, with on-screen switches; then the selected user's (H2) | OS, C (account cards) |
| **Sign-in screen accessibility** | Shortcuts and switches always available; the screen reader starts if any account uses it; then the selected user's settings (H6) | OS, C |
| **Hostname** | Derived (H3) | D |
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
| **Time sync** | Servers from the image; works before sign-in on a shared or wired network (H7) | OS, M |
| **Firmware, Secure Boot, TPM** | Firmware NVRAM and TPM | OS |
| **OS update state and channel** | bootc deployments; channel is the deployment's image reference | OS |
| **Swap, hibernation** | zram only. No hibernation in v1: the image would hold every signed-in user's decrypted memory, and kernel lockdown under Secure Boot disables hibernation **(from memory, unverified for our config)**. | M |
| **Flatpak apps** | `~/apps/<id>/flatpak/` | U |
| **Flatpak runtimes** | Runtime cache (D31) | C |
| **Container images** (agents, dev) | Per user; public base images in the proposed shared cache (Q53) | U, C? |
| Container volumes, environment homes | `~/apps/<agent-manager>/envs/<env>/` | U |
| Subordinate UID ranges | Generated each boot from a fixed rule on the UID | D |
| **Fonts** | Image fonts; user fonts in `~/config/fonts/` | OS, U |
| **Keyrings** | `~/config/secrets/`, unlocked with the sign-in password | U |
| SSH host keys | No sshd in the product; debug image only | — |
| System users, unit enablement | `sysusers.d` and presets from the image | OS |

## 6. Multi-user mechanics

### 6.1 Two users at once and fast switching

- Each signed-in user has their own logind session and compositor instance. The sign-in screen is another instance, owned by a system user. Switching hands the GPU and input devices to the new active session (libseat, 02).
- Background sessions keep their apps, agents and networks, and lose audio, input and screen to the active session.
- Memory for two sessions plus agents is to be measured (proof, section 14).

### 6.2 Who owns the network when two users are signed in

- At the kernel level the network is shared: Bob's apps use whatever link is up. Bob cannot see Alice's private profile or its password.
- **Shared network:** survives either user signing out.
- **Alice's private network:** NetworkManager drops it when she signs out (verified in source). It then autoconnects any profile visible to Bob, shared or his own. If none matches, Bob loses network.
- **Offer, do not default.** When Alice signs out while Bob is on her private network, Settings asks Alice "Share this network with this device, so Bob stays connected?" Yes puts it in the store. This replaces the first pass's in-memory handover.
- VPN and DNS: see the VPN row in section 5.

### 6.3 Shared hardware

- **Audio:** per-user PipeWire; only the active session has the devices. WirePlumber releases Bluetooth audio for inactive sessions **(unverified for the current version)**.
- **Bluetooth:** one bluetoothd. Shared devices are loaded at boot. Private devices are loaded at their user's sign-in, which restarts bluetoothd (section 3.4).
- **A Bluetooth device used by two users:** verified in section 3.3. Two private pairings of one device take it from each other. Sharing is the answer.
- **Printers, cameras, USB devices:** follow the active session.

### 6.4 Quotas, and agents after a reboot

- **Quotas.** Each homed LUKS image has a size. homed grows and shrinks it at sign-in and sign-out (`--auto-resize-mode`, default `shrink-and-grow` for LUKS2 with btrfs) and rebalances free space between homes by weight (`--rebalance-weight`) ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)).
- **Agents after a reboot** wait for their user, even though the machine may now be online. Options:
  1. Accept it (default).
  2. **"Restart and resume", once** (recommended addition). Before an update reboot started by a signed-in user, the session enrolls a single-use unlock secret for that user's folder, sealed to the TPM under the next boot's signed policy. At boot it unlocks that folder, starts the user's network and agents, shows the lock screen, and is removed. This is Android's [Resume on Reboot](https://source.android.com/docs/core/ota/resume-on-reboot) and macOS's `fdesetup authrestart` **(from memory)**. homed does not offer it. It can be approximated with a temporary second password **(unverified that homed allows several on one LUKS home)**, or done in our own unlock service.
  3. TPM-only unlock for a user who opts in. This weakens that user's protection to "OS integrity plus lock screen" and needs our own service (Q25).

## 7. Hard cases, revisited with the store

| Case | First pass | Now |
| --- | --- | --- |
| H1 Bluetooth keyboard at sign-in | Declared "sign-in devices" list | **Simpler:** a shared device. No separate list. |
| H2 Sign-in language and layout | Image default, then the selected user's | Unchanged. Not in the store. |
| H3 Hostname | Derived | Unchanged |
| H4 Account list | Disk scan plus host record cache | Unchanged. The cache is now an explicit owner question (section 4.3). |
| H5 Administrators | TPM-sealed signing key, admin flag in records | **Simpler:** the signing key is derived from a TPM-resident key, with no sealed blob on disk; admin flag in records. The store holds the key only on machines without a TPM. |
| H6 Accessibility at sign-in | Missed | **New**, below |
| H7 What runs before sign-in | Nothing (no network) | **New**, below |
| Machine ID, NetworkManager key | TPM-derived | Unchanged. They could live in the store, but the strict test keeps them out, because derivation works. |
| Two users, one network | Strict, or in-memory handover | **Simpler:** offer sharing |
| Agents after reboot | Wait, or restart and resume | Unchanged |
| Shared runtimes | Machine cache, proposed | **Decided** (D31) |

**H2. Sign-in language and layout.**
1. Image default only, with on-screen switches whose choice is not stored.
2. **Recommended:** the image default until a tile is chosen, then that user's language (`preferredLanguage`, [user records](https://systemd.io/USER_RECORD/)) and layout (our own record field; homed has none). With one account, the tile is preselected, so the screen is in that user's language from boot. This relies on the account cards (section 4.3).
3. A machine default in the store. Out, by the strict test.

**H3. Hostname.**
1. **Recommended:** derived: a fixed prefix plus four characters from the TPM-resident key, or the firmware UUID without a TPM. It changes after a factory reset. DHCP is configured not to send it **(to configure)**.
2. A per-user "device name", applied while that user is active. Confusing with two users.
3. Stored in the store. Out, by the strict test.

**H4. Account list.** Discovered from `/home/*.home`; homed rescans on `SIGUSR1` (v258) and re-registers with `adopt` (v258). Names and pictures come from the account cards. If the cards are rejected, the screen shows bare usernames.

**H5. Administrators.** The first account is an administrator.

- Administrators add and remove users and change the update channel. Any signed-in user installs pending updates (they are vendor-signed). Anyone at the sign-in screen can factory-reset, with a confirmation after reboot (ChromeOS powerwash pattern, [design](https://chromium.org/chromium-os/chromiumos-design-docs/powerwash)). This is Q48.
- **The comparison asked for:**

| | Signed records with a TPM-held key (**recommended**) | Administrator list in the store |
| --- | --- | --- |
| What marks an admin | `memberOf: wheel` in the user's record, signed with homed's key | A username in `admins.json` in the store; polkit rules generated from it at boot |
| Trust anchor | homed's signing key, derived each boot from a TPM-resident key usable only under our signed boot policy. A forged record on the disk fails the signature check. | The machine area, whose TPM secret is derived from the same TPM-resident key. A forged list cannot be written offline. |
| Strength | Same anchor: our signed boot plus the TPM | Same |
| Store entries | None with a TPM | One file |
| Demoting a signed-out admin | homed updates the host copy, which wins at next activation. **Needs the account cards cache.** | Immediate |
| Mechanism exists today | Yes: homed signs records anyway, and polkit's admin group is standard | Needs our generated polkit rules and group membership |

  Pick: **signed records.** homed needs a signing key regardless, so the list would be a second mechanism, not a replacement. If the owner rejects the account cards cache, switch to the list, because demotion then needs a place outside the user's folder.

**H6. Accessibility at the sign-in screen (new).** A blind user needs speech before signing in. Others need large text, high contrast, zoom, sticky keys or an on-screen keyboard.

1. **Always available, nothing stored.** Keyboard shortcuts work on the sign-in screen and in first-boot setup: a dedicated chord to toggle the screen reader (Windows uses Win+Ctrl+Enter for Narrator and macOS Command+F5 for VoiceOver, **from memory**), plus an accessibility button reachable by keyboard and pointer. First-boot setup also announces the shortcut by speech after a short pause.
2. **Derived from the accounts, no store.** The screen reader starts automatically if any account on the machine has it on. For a blind user this works after every reboot, without anyone sharing anything. Visual aids (large text, contrast, zoom) follow the selected tile, applied as soon as it is selected. With one account, that is from boot.
3. A machine-wide sign-in accessibility setting in the store, as Windows and macOS have. Out, by the strict test, unless options 1 and 2 prove insufficient.

- Recommendation: 1 plus 2. This is good enough if the account cards cache is kept. Without it, option 2 is unavailable, and a blind user must use the shortcut after every reboot. Then option 3 would pass the strict test, because nothing else could replace it.
- Dependencies: Orca and a speech synthesizer are not in freedesktop-sdk (07 section 11), and the sign-in screen's session needs audio output. Bluetooth headphones work there only if shared, which is why Settings suggests sharing them to screen-reader users.

**H7. What may run before anyone signs in (Q50).** With a shared Wi-Fi network or a cable, the machine can be online before sign-in. Agree with the orchestrator's proposal and add one item. Allowed:
- time sync;
- checking for, downloading and staging OS updates;
- updating the Flatpak runtime cache (it belongs to the machine, D31; this means users' apps start on current runtimes);
- connectivity checks.

Nothing belonging to a user runs: no agents, no sync, no user VPN, no app. Firmware metadata refresh can wait for a signed-in user. The machine listens on no network ports in the product image.

## 8. Implementation routes (verified December 2026)

### 8.1 Accounts and unlock: systemd-homed or our own

- **homed today.** systemd 262 is current and 263 is in development ([homectl v262](https://www.freedesktop.org/software/systemd/man/latest/homectl.html); [devel](https://www.freedesktop.org/software/systemd/man/devel/systemd-homed-firstboot.service.html)).
  - Backends: `luks`, `fscrypt`, `directory`, `subvolume`, `cifs`.
  - Unlock: password, PKCS#11, FIDO2, recovery key. No TPM.
  - `firstboot` (v256); `adopt`, `register`, signing-key management and `SIGUSR1` rescan (v258).
  - Signing keys live in `/var/lib/systemd/home/` ([systemd-homed](https://www.freedesktop.org/software/systemd/man/latest/systemd-homed.service.html)). We provide them in memory, derived (section 8.4).
  - GNOME OS still waits on homed integration ([Vovk, February 2026](https://blogs.gnome.org/adrianvovk/2026/02/18/gnome-os-hackfest-fosdem-2026/); nothing newer found, **unverified after July 2026**).
- **Backend.**
  - `luks` with btrfs inside: per-user crypto and quotas. Costs a loop file on btrfs (mark it NOCOW). With the outer layer dropped (section 3.6), user data is encrypted once.
  - `fscrypt` would be ideal, but btrfs fscrypt is not in mainline. The v7 series was posted in May 2026 and was still under review in June ([v7](https://lkml.iu.edu/hypermail/linux/kernel/2605.1/09925.html), [June review](https://lkml.iu.edu/2606.0/01796.html)); btrfs-progs support reached v3 in July ([progs v3](https://lkml.iu.edu/2607.0/13896.html)). No merge found **(unverified after July)**.
- **Our own service** would replace homed's LUKS lifecycle, signing and resize. Reasons: a literal three-entry root, restart-and-resume, TPM opt-in unlock. Several engineer-months **(estimate)**.
- **Recommendation:** homed `luks` for v1; fscrypt when btrfs gains it; our own service if the proof shows homed cannot be bent to the model.

### 8.2 Our own sign-in screen

- The greeter talks to homed directly: lists homes, reads account cards, offers the recovery key and FIDO2.
- It switches language, layout and visual accessibility as tiles are selected, and hosts the screen-reader shortcut and factory reset.
- Session start still goes through PAM (`pam_systemd_home`, `pam_systemd`). A small login daemon (greetd, or our own) is enough. No GDM, and no AccountsService, which freedesktop-sdk lacks (07 section 11).

### 8.3 NetworkManager or iwd

**NetworkManager with wpa_supplicant.** It has every piece, all verified:
- persistent keyfile profiles, for shared networks;
- per-user `permissions` ([settings](https://networkmanager.dev/docs/api/latest/settings-connection.html));
- in-memory profiles;
- agent-owned secrets;
- disconnect when a profile's user signs out.

iwd keeps its own per-network files and has no notion of users. It adds nothing here.

### 8.4 One TPM-resident key, several derived values

- At first boot a keyed-hash key is created inside the TPM's non-volatile memory. It can be used only under our signed boot policy. It is firmware/TPM state, not a file.
- Each boot, early services compute HMACs with it to produce:
  - the machine ID;
  - the hostname suffix;
  - NetworkManager's `secret_key`;
  - the seed of homed's signing key pair, written to `/var/lib/systemd/home/` in memory;
  - the machine area's TPM keyslot secret (section 3.6.2). It is computed inside the TPM, not unsealed. A sealed secret could be made by anyone who knows the TPM's public key and our policy; a computed one cannot.
- A factory reset clears the TPM, so every derived value changes and old account records stop being trusted.
- Every TPM call here uses an encrypted session, so the results cannot be read off the bus of a discrete TPM.
- Someone who takes over the TPM can replace this key (3.6.3). Every derived value then changes, and the machine area's sign-in check catches it.
- **Unverified:**
  - whether homed accepts a key pair we provide this way (its key type and format);
  - whether the machine ID can be derived early enough, given that PID 1 needs it at start (the initrd has TPM access, so it is plausible).
- Without a TPM: machine ID from the firmware UUID, hostname from the same, NetworkManager's key random per boot (addresses change at every boot), homed's key in the store, and the machine area's key in a plain file (section 3.6.3).

### 8.5 BlueZ

- Device storage is files under one state directory per daemon ([settings storage](https://nest-open-source.googlesource.com/manifest_repos/bluez/+/0f58a92c1832a19f4dde9157887990db88e7c7fd/doc/settings-storage.txt)); the directory follows `STATE_DIRECTORY`.
- Our route: in-memory state directory, filled from the store and from users' folders, with a restart at each sign-in (section 3.4).
- Upstream: per-device load and unload over D-Bus.

## 9. Access rules

### 9.1 Apps (Flatpak), per D24 and D26

**Decided (D26):** apps get read-write access to everything in `~/user` by default, not per-file grants through the file picker.

| Need | Mapping |
| --- | --- |
| App reaches its own folder | Each app is its own Flatpak user installation at `~/apps/<id>/flatpak/`. Its private data moves from `~/.var/app/<id>` to `~/apps/<id>/data/`. That needs the small Flatpak patch (Q16; [03](03-app-model.md) section 4.3) unless another route is found. The symlink fallback is ruled out: under D25 the folder root is read-only and holds exactly three entries, so `~/.var` cannot exist. The only no-patch route left is 03's unverified private mount namespace. Flatpak has no such option: `.var/app` is still hard-coded on the main branch (2026-12-03), and the current releases are 1.18.6 stable and 1.19.4 development ([releases](https://github.com/flatpak/flatpak/releases)). |
| App reaches `~/user` read-write | A system-wide override, generated from the image into the runtime cache installation's `overrides/global` (section 4.1): `filesystems=~/user;!home;!host;!host-etc;!host-os`. Flatpak merges system-global, system-per-app, user-global and user-per-app overrides in that order (`flatpak-dir.c`, read 2026-12-10), so an app's own `--filesystem=home` request is cancelled by the global `!home`, and `~/user` is granted to all. |
| App does not reach other apps or `~/config` | Nothing but `~/user` and its own data directory is mounted into its sandbox. `home` and `host` are denied as above. Apps asking for `org.freedesktop.Flatpak` (host command escape) are refused by store policy (Q15). |
| XDG user directories | `~/config/xdg/config/user-dirs.dirs` sets `XDG_DOCUMENTS_DIR=$HOME/user/documents`, `XDG_DOWNLOAD_DIR=$HOME/user/downloads`, and so on. Flatpak resolves `xdg-documents`-style permissions through these, so apps that ask for "Documents" get `~/user/documents`. |
| What the app sees as home | `HOME=/home/alice` (Flatpak keeps the real path). Inside the sandbox, that directory contains only `user/` (bind mount) and the app's own data directory, with `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME` and `XDG_STATE_HOME` pointing into it. `~/apps/<other>` and `~/config` do not exist there. |
| Extra permissions | Static changes: the app's own `~/apps/<id>/flatpak/overrides/<id>`, mirrored in `~/apps/<id>/app.toml` as the source of truth. Dynamic portal grants (camera, location, background, screenshots): the portal permission store at `~/config/xdg/data/flatpak/db`, keyed by app ID. Both are removed with the app (section 10). |

**What D26 costs, and what limits the damage.** Any installed app can read, change, encrypt or delete every document. That covers ransomware-style damage, exfiltration (61% of Flathub apps have network access, [03](03-app-model.md)) and silent corruption. Mitigations, in order of value:

1. **Snapshots of `~/user`** inside the user's own filesystem: periodic (proposed hourly, plus at app install and update), read-only, kept within a disk budget. This is the same mechanism as agent undo (05). Restoring one file or the whole folder is a Settings action.
2. **A per-app write journal.** Each Flatpak runs in its own cgroup (`app-flatpak-<id>-<n>.scope`). fanotify reports the writing process, so the desktop can record "files changed by app X" and offer "undo everything this app changed since …" **(design idea; cost to measure)**.
3. **Mass-change detection.** If one app rewrites or deletes many files quickly, freeze its cgroup and ask the user. Cheap, and stops the worst case early.
4. **Store policy and curation:** verified apps first, network access shown on install, no host escapes (Q15).
5. **Per-app tightening** for apps the user distrusts: a "files only through the picker" switch that sets `!~/user` for that app. Some apps will break; that is the user's choice.
6. **Backup** of `~/user` off the machine, later.

What none of these stop: an app with network access reading documents and sending them out. Only per-app tightening, or per-app network policy (Q17), reduces that.

### 9.2 Agents, per D23

- The agent container mounts `/home/alice/user` read-write at the same absolute path, and nothing else from the folder. Its own home, harness credentials and nested container storage live in `~/apps/<agent-manager>/envs/<env>/`, mounted at a container-only path. `~/config`, other apps' folders, `/run/user`, the session bus and the host Wayland socket are not mounted (05).
- **Extra permissions** ("this agent may read `~/apps/org.gnome.TextEditor`", "this agent may use the Wi-Fi settings") are entries in the environment's policy file, `~/apps/<agent-manager>/envs/<env>/policy.toml`. Each entry names a path, read-only or read-write, and when it was granted and by whom. envd, which runs as root, reads it and adds the mounts. Agents cannot write their own policy, because it is outside what they mount.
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
| `XDG_RUNTIME_DIR` | `/run/user/<uid>` (tmpfs) |

- Our own settings use named folders: `~/config/network`, `bluetooth`, `display`, `input`, `account`, `secrets`, `printers`, `fonts`, `fingerprint`, `desktop`. Third-party host components use the `xdg/` subtree. CI fails on any write elsewhere.

## 10. Reset and removal, as exact operations

**Remove one app** (`org.example.App`, user signed in):

1. `flatpak kill org.example.App`.
2. Delete `~/apps/org.example.App/`: code, private repository, overrides, exports, data, cache, state.
3. `flatpak permission-reset org.example.App` against the user's permission store: portal grants and document-portal entries.
4. Delete the desktop's files keyed by the app ID: `~/config/xdg/config/autostart/org.example.App.desktop` (Background portal), `~/config/xdg/data/applications/org.example.App*` (DynamicLauncher), notification and default-app entries in `~/config/desktop/`.
5. The runtime cache collector removes runtimes no signed-in user references once their idle period has passed (section 4.1).
6. Files the app wrote into `~/user` stay.

**Reset one user** (keep the account and `~/user`; run as the user signs out, or by an administrator with the user's password):

1. Sign the user out; stop their agents and environments.
2. With the folder activated, delete the `apps` and `config` subvolumes and recreate them empty.
3. The shared store is untouched. The user's private networks and Bluetooth pairings are gone with `config`. Networks and devices they shared stay shared.
4. Keep `~/user` and its snapshots, the account record, password and picture.
5. At the next sign-in a fresh keyring is created (saved passwords are gone; warn) and the desktop starts with defaults. A new machine-area secret is written into the new `config`, and their old keyslot is replaced (section 3.6.2).

**Remove a user** (administrator; the user is signed out first if needed):

1. Stop anything of theirs still running.
2. Erase the keyslots of `/home/<user>.home` (`cryptsetup luksErase`), then `homectl remove <user>`. That deletes the image, the host record copy and the blob directory (the account card). Whether `homectl remove` already erases the header is **(unverified)**; the explicit erase makes it moot.
3. Machine area: their keyslot is wiped. Shared store: no entries are removed (none belongs to one user). "Shared by" entries naming them become "a former user". The last administrator cannot be removed.
4. Nothing else refers to them: subordinate ID ranges are derived, and runtimes are collected by the usual rule.

**Factory reset the machine:**

1. Requested from the sign-in screen (physical presence) or by an administrator; confirmed again after the reboot.
2. `systemd-factory-reset request` sets the request EFI variable. On the next boot, `factory-reset-now.target` runs in the initrd: `systemd-repart` erases and re-creates the data partition (`FactoryReset=yes`), and `systemd-tpm2-clear` asks the firmware to clear the TPM ([FACTORY_RESET](https://systemd.io/FACTORY_RESET), [systemd-factory-reset(8)](https://man7.org/linux/man-pages/man8/systemd-factory-reset.8.html)).
3. This removes the shared store, the runtime cache, any other cache and every user image. The TPM clear destroys the TPM-resident key, so the machine ID, hostname and account-signing key all change, and nothing on the old machine area can be opened through the TPM again. The OS image, Secure Boot keys and our enrolled signing key stay.
4. First-boot setup creates the first (administrator) account.

## 11. The flat variant versus the `user/` level (Q44)

The owner first sketched `documents/` and `downloads/` directly beside `apps/` and `config/`.

| | Flat: `~/documents`, `~/downloads`, … beside `apps`, `config` | One level down: `~/user/…` |
| --- | --- | --- |
| Read-only root | Only works if the set of user folders is fixed. A user who wants `~/projects` must be allowed to write the root, which lets anything create entries next to `apps` and `config`. | Root fixed at three entries. Users create anything inside `user/`. |
| App and agent access | "Everything except `apps` and `config`": either mount the root and mask two folders, or enumerate every user folder and keep the list current | One bind mount: `~/user` |
| Snapshots, quota, backup, reset | One subvolume per user folder, or a root subvolume with `apps`/`config` carved out | One subvolume, one snapshot, one quota, one backup set. Reset = delete the two siblings. |
| Future system folders | Collide with user-chosen names | Room for them at the root |
| Cost | Shorter paths | One more path segment (`/home/alice/user/documents`). The file manager shows `user/` as "Home", so users see the same thing as the flat layout. |

The extra level turns every rule in this document into "exactly this one folder". The owner's own "nothing can write to the root" rule effectively requires it.

## 12. Prior art

| System | What it does | Learn | Avoid |
| --- | --- | --- | --- |
| **Android** | "Device encrypted" storage available at boot and "credential encrypted" storage after the user's first unlock ([Direct Boot](https://developer.android.com/privacy-and-security/direct-boot)); [Resume on Reboot](https://source.android.com/docs/core/ota/resume-on-reboot) for updates. | The closest match: our TPM-unlocked machine area (shared store, caches) is "device encrypted"; each user folder is "credential encrypted". | Per-file encryption complexity; no btrfs fscrypt yet. |
| **macOS FileVault** | One volume key unwrapped at boot by any enabled user's password ([Apple](https://support.apple.com/guide/security/volume-encryption-with-filevault-sec4c6dc1b6e/web)); Bluetooth at the prompt unreliable. | The one-prompt experience, which D28 also gives. | One key for all users (rejected, D28). |
| **Windows and macOS sign-in accessibility** | Both have a machine-wide "use at sign-in" accessibility setting and a screen-reader shortcut at the sign-in screen **(from memory)**. | The shortcut. | The machine-wide setting, unless H6 options 1 and 2 prove insufficient. |
| **Dual-boot Bluetooth tools** | Copy one OS's link key into the other so both can use a device ([bt-dualboot](https://github.com/x2es/bt-dualboot)). | Confirms one key per host adapter, and that sharing the key is the only way two "hosts" on one adapter can both use a device. | — |
| **ChromeOS** | Verified rootfs; per-user cryptohome vaults; powerwash from the sign-in screen ([cryptohome](https://chromium.googlesource.com/chromiumos/platform2/+/HEAD/cryptohome/docs/architecture.md), [powerwash](https://chromium.org/chromium-os/chromiumos-design-docs/powerwash)). | Per-user vaults on a verified OS; reset at the sign-in screen with confirmation. | Machine-level Wi-Fi and policy by default; ours is private by default. |
| **iOS** | Per-app containers deleted with the app; erase by destroying keys. | Per-app folders as the unit of removal; crypto-erase. | No user-visible file tree. |
| **systemd stateless, homed, factory reset** | Hermetic `/usr`, empty `/etc`, `sysusers.d`, `tmpfiles.d`; homed's self-describing homes; factory reset with TPM clear since v258 ([FACTORY_RESET](https://systemd.io/FACTORY_RESET)). | Most of this model is configuration of existing systemd parts. | Its default persistent key and record stores; we derive the key and question the record cache. |
| **GNOME OS** | Image-based, BuildStream, sysupdate, `/etc` as a confext; homed pending ([Vovk](https://blogs.gnome.org/adrianvovk/2026/02/18/gnome-os-hackfest-fosdem-2026/)). | Nearest desktop attempting homed. | Tying our release to homed maturity without the proof. |
| **NixOS impermanence** | Root wiped at boot, persisted paths declared ([impermanence](https://github.com/nix-community/impermanence)). | The allowlist discipline; our list is now five lines (section 1.2). | Opt-in, user-configured lists. |

## 13. Risks and mitigations

| Risk | Mitigation |
| --- | --- |
| homed conflicts with the read-only root, derived keys or suspend behavior | Proof first; our own account service as fallback (section 8.1) |
| Loop-file LUKS on btrfs is slow (double copy-on-write) | NOCOW images for users and the machine area; measure; fscrypt when btrfs has it. Nothing is encrypted twice. |
| Forgotten password loses a user's data | Recovery key at account creation; optional FIDO2 key; said plainly at setup |
| The TPM refuses after a firmware change: machine area and derived values unavailable | The first user to sign in opens the area with their keyslot and re-enrolls the TPM slot (section 3.6.2). Until then: no shared networks or devices and bare usernames. Derived values change, which re-signs records and renames the machine. Disclosed as a rare event; tested with swtpm. |
| A user shares a network or device another user considers theirs | Sharing is visible to all with who and when; the sharer or an administrator can stop it |
| Private Bluetooth pairings by two users fight over one device | Clear error text; sharing suggested (section 3.3) |
| Bluetooth restarts at sign-in disturb the other user | Rare; upstream BlueZ per-device load |
| An app damages `~/user` (D26) | Snapshots, per-app write journal, mass-change freeze, curation (section 9.1) |
| A VPN carries the other user's traffic | Disclosure in v1; per-user routing later |
| Offline tampering with the runtime cache or the store | The machine area: nothing can be planted. An area built by someone else does not open, because the TPM secret is computed, not sealed. |
| Someone puts back an older copy of the machine area | Accepted in v1. Worst cases: a removed shared keyboard trusted again; older runtimes until the next update. Optional generation-number check at sign-in (section 3.6.3, owner question 6). |
| Someone replaces the TPM key and plants an area of their own | Caught at the first sign-in, when that user's secret does not open it (section 3.6.2) |
| More than 31 users | LUKS2 has 32 keyslots. Out of scope for a personal machine; documented. |
| The data partition fills up while the machine area is writing | Free-space check before runtime installs; the same disk-full warning as for users' folders; behavior to test (proof) |
| The runtime collector removes a signed-out user's runtime | Idle period; re-download at sign-in before launch |
| A service writes undeclared state | CI drift report on the in-memory `/etc` and `/var`, and a check that the store holds only manifest-listed items |
| No TPM present | Firmware UUID for identity values, random NetworkManager key per boot; the machine area's key in a plain file, so the store and caches are not protected offline (section 3.6.3); disclosed at setup |

## 14. Proof experiment

Goal: show that per-user homed LUKS folders, the shared store, in-memory private network and Bluetooth state, derived identity values and the runtime cache work on our image, and measure the costs. QEMU with swtpm (D14), aarch64 first.

1. Image: freedesktop-sdk plus homed, NetworkManager with wpa_supplicant, BlueZ, Flatpak; `/etc` and `/var` in memory; data partition plain btrfs with `@homes` and `@machine`; the machine area as a LUKS2 image, opened from crypttab with the TPM-computed secret, holding `shared/`, `flatpak/` and `cards/`.
2. TPM-resident key: derive the machine ID, hostname, NetworkManager key, homed key pair and the machine area's secret at boot, over an encrypted TPM session. Check that homed accepts the provided key and that the machine ID is ready before PID 1 needs it.
3. Two users with `homectl create --storage=luks --fs-type=btrfs`, root-owned read-only root, three subvolumes. Record what homed writes and where. Then empty the machine area's `cards/`, reboot, and check whether both users can still sign in and what `homectl adopt` needs.
4. Wi-Fi (mac80211_hwsim): Alice joins privately, then shares; reboot with nobody signed in. Check that the machine is online before sign-in and that only time sync, update and runtime-cache units ran. Bob signs in, Alice signs out; check private and shared behavior.
5. Bluetooth (a virtual controller, if feasible): pair a keyboard as shared and a headset as private. Reboot; the keyboard works at the sign-in screen. Pair the same device privately as two users and confirm the first pairing breaks.
6. Accessibility: screen-reader shortcut on the sign-in screen; auto-start when one account has it on.
7. Flatpak: runtimes in the system installation only; per-app user installations; global `~/user;!home;!host` override; no runtime downloaded twice.
8. Measure: sign-in time; app start time with runtimes inside the machine area against a plain directory; memory for two sessions; disk per user; space handed back to the data partition after runtimes are removed (discard through the loop file).
9. Machine area keyslots and attacks (swtpm):
   - Add two users and check each slot opens the area. Remove one and check their slot is gone.
   - Make the TPM refuse (clear swtpm): no shared items at the sign-in screen; the first sign-in opens the area and re-enrolls the TPM slot.
   - Build an area with a usual sealed TPM slot (`systemd-cryptenroll --tpm2-device-key`) for our policy, from outside, and confirm our boot does not open it (no token tried, no prompt), while a sealed-slot setup would have.
   - Put back an older copy and record what changes.
   - Fill the data partition while a runtime installs, and record what btrfs inside the area does.
10. Run every operation in section 10; afterwards search the data partition for the removed user's name and app IDs, and check the store against its manifest.

Success: steps 2 to 7 work without patching homed or NetworkManager (or with small carried patches); nothing persistent outside the five listed items; I/O cost within 20% (proposed threshold).

## 15. Questions only the owner can answer

1. **Q6, shared store contents:** confirm the list in section 3.5. In particular: should Settings refuse to share phones and computers (proposed), and should it suggest sharing headphones to screen-reader users?
2. **Q48, administration:** first account is an administrator; administrators add and remove users and change the update channel; any signed-in user installs updates; anyone at the sign-in screen can factory-reset, with confirmation. Admin status lives in signed account records, not in the store. Agreed?
3. **Account cards cache** (section 4.3): keep homed's host-side record copies and pictures as a third machine item, so the sign-in screen shows names, pictures, each user's language and the screen reader? Or keep "exactly two" and accept bare usernames after each reboot, at the cost of blind users pressing a shortcut every time, and of moving the administrator list into the store?
4. **Q53, container base images:** a machine-level read-only cache, or each user stores their own copy (several GB per user who runs agents)?
5. **Q50, before sign-in:** time sync, OS updates and runtime-cache updates only, nothing of any user's. Agreed, including the runtime-cache addition?
6. **Q55, the machine area** (section 3.6): one encrypted area for the machine, beside the users' folders, holding the shared store and the caches. It opens at boot through the TPM, and through any user's sign-in as a fallback. Agreed? And three choices within it:
   - **Rollback:** someone with the disk twice can put back an older copy, bringing back a removed shared device or older runtimes until the next update. Accept this in v1 (proposed), or add the generation-number check at sign-in?
   - **No TPM:** keep the area's key in a plain file, so the machine behaves the same but is unprotected offline (proposed)? Or open the area only at the first sign-in, so nothing shared works before it?
   - **Removing a user:** wipe their keyslot only (proposed)? Or also renew the area's key, so a former user who extracted it cannot read the area later?
7. **Agents after reboot:** is a one-time "restart and resume" for OS updates wanted?
8. **Hibernation:** dropped in v1?
9. **Logs:** volatile by default, persistent only in the debug image?
10. **Literal "exactly three":** are homed's hidden, system-owned `.identity` files in the folder root acceptable?
11. **Q31 leftovers:** does a user reset delete `~/user` snapshots (proposed: no), and do `apps` and `config` show in the file manager?
