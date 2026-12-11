# 04. State model: users, folders, and a machine that holds almost nothing

Status: **Proposed revision, awaiting owner decision**, except where marked decided. Decided so far: D28 (verified, unencrypted OS; per-user encrypted folders; the sign-in screen is the only prompt), D30 (a small shared config store, private by default), D31 (beyond the OS, the machine holds only the shared values and a Flatpak runtime cache), D26 (apps get read-write access to `~/user`). This revision also relies on D18, D21, D22, D23 and D24 in [open-questions.md](open-questions.md). It works on Q6, Q25, Q31, Q44, Q48, Q50 and Q53. Research date: 2026-12-10. Claims about outside projects carry links. Anything not checked is marked **(unverified)**.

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
- A TPM-resident key from which the machine ID, hostname, NetworkManager's address key and homed's signing key are derived. So no identity value is stored on disk.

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

| # | What | Status | Settings or secrets? | Deletable without loss? |
| --- | --- | --- | --- | --- |
| 1 | **The OS:** the ESP (bootloader, signed kernels, boot counters, systemd-boot's random seed, firmware update capsules in transit) and the bootc image store with its deployment records, which include the update channel | Part of the OS | No user settings | No (it is the OS) |
| 2 | **Shared store** (section 3) | Decided (D30, D31); contents Q6 | Yes: shared Wi-Fi passwords and Bluetooth keys, deliberately shared | No: deleting it forgets shared networks and devices. Wiped by factory reset. |
| 3 | **Flatpak runtime cache** (section 4.1) | Decided (D31) | No | Yes: runtimes are re-downloaded when needed |
| 4 | Container base-image cache (section 4.2) | **Proposal, Q53** | No | Yes |
| 5 | Account cards cache: homed's host-side record copies and blob directories (section 4.3) | **Proposal, new owner question** | Per-user public data: name, picture, language, layout, accessibility needs. Possibly password hashes **(unverified)**. | Mostly: the sign-in screen degrades until each user signs in again |

Not on writable storage at all: Secure Boot keys and boot entries (firmware NVRAM), and the TPM's own keys (TPM non-volatile memory). Kept in memory only, gone at reboot: system logs, crash backtraces, NetworkManager, BlueZ and CUPS runtime state, time-sync and timer stamps, fwupd metadata, everything under `/etc` and `/var` not listed above (section 4.4).

### 1.3 On disk

```
GPT disk
├── ESP                         systemd-boot, signed UKIs                                 item 1
├── system (btrfs)              bootc image store (composefs, verified); /etc, /var in RAM item 1
└── data (LUKS2, TPM-only unlock under our signed boot policy; btrfs)
    ├── @homes   → /home        alice.home, bob.home: one LUKS2 image per user, btrfs inside
    ├── @shared  → /var/lib/rouge/shared                                                   item 2
    ├── @runtimes → /var/lib/flatpak                                                       item 3
    ├── @images  → /var/lib/containers/shared   (if Q53 is accepted)                       item 4
    └── @cards   → /var/lib/systemd/home and /var/cache/systemd/home (if accepted)         item 5
```

- **The outer TPM-only layer** on the data partition protects items 2 to 5 at rest. The shared store holds passwords and link keys. The caches hold code that every user's apps run, so offline tampering with them would be dangerous. The layer is unlocked by the TPM, never by a prompt, and only under our signed boot policy. Cost: user images are encrypted twice. This is cheap with AES instructions (**unverified** figure, measured in the proof). D28 makes the OS unencrypted. This layer is not the OS. It is a recommendation, owner question 6. If it is dropped, the shared store gets its own small TPM-bound LUKS2 volume instead, because it must be encrypted either way. The caches would then need integrity checking.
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

1. Firmware, Secure Boot, signed kernel. The TPM unlocks the data partition with no prompt. The TPM-resident key derives the machine ID, hostname, NetworkManager's address key and homed's signing key into memory (section 8.4).
2. Shared Bluetooth devices are loaded and shared Wi-Fi networks become available. If a shared network or a cable is present, the machine goes online for OS updates, time sync and runtime-cache updates only (H7).
3. Our sign-in screen appears. Its language, layout and accessibility come from the image default and the account cards (H2, H6).
4. The user types their password. homed unlocks their folder. The session service adds their private networks and Bluetooth devices, unlocks their keyring and starts their agents.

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

**Where it lives and how it is protected.**
- The `@shared` subvolume on the TPM-unlocked data partition, mounted at `/var/lib/rouge/shared`, owned by root, mode 0700. If the outer layer is dropped, it becomes a small LUKS2 volume of its own, bound to the TPM under the same signed boot policy.
- It is readable before anyone signs in. Booting another OS, or our OS with Secure Boot off, cannot unlock it.
- **If the TPM refuses** (for example after a firmware change the policy did not anticipate), shared networks and devices are missing until an administrator signs in. The settings service keeps an escrow copy of the store's key in each administrator's own encrypted folder (`~/config/machine/`). It re-enrolls the TPM from that copy after the administrator signs in. No recovery key needs to be printed.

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
- An administrator's escrow copy of the store key goes with their folder. Others keep theirs.
- Nothing is owned by only one user, so nothing in the store is removed. Resetting a user changes nothing in the store.
- **Factory reset** erases the whole data partition and clears the TPM, so the store is gone (section 10).

### 3.5 The complete list of what the store holds

1. Wi-Fi networks a user deliberately shared: name, security type, password. Personal-password or open networks only.
2. Bluetooth devices a user deliberately shared: address, name, link or long-term keys. Not phones or computers.
3. On machines without a usable TPM only: homed's record-signing key pair.
4. The manifest listing the above.

Nothing else.

## 4. Caches and in-memory state

### 4.1 Flatpak runtime cache (decided, D31)

- Flatpak's own system installation, used for runtimes only (platforms, GL drivers, theme and locale extensions), on `@runtimes` mounted at `/var/lib/flatpak`. Apps are never installed there.
- Each user's apps live in per-app user installations in `~/apps/<id>/`. Flatpak falls through to system installations when looking up runtimes ([03](03-app-model.md) section 4).
- Written only by Flatpak's privileged system helper and checked against the remote's signatures. Flatpak's polkit policy makes `runtime-install` `auth_admin_keep` for active users ([policy](https://github.com/flatpak/flatpak/blob/main/system-helper/org.freedesktop.Flatpak.policy.in)). We ship a rule that allows runtime installs and updates for any active local user and denies app installs into the system installation.
- Remotes come from the image (`/etc/flatpak/remotes.d`, rebuilt each boot). Its overrides (the global `~/user` policy, section 9) come from the image too. So the cache contains no settings.
- **Garbage collection.** A signed-out user's needs are invisible, because their folder is encrypted. Recording them at machine level would reveal their apps. Rule: remove a runtime only when no signed-in user references it and it has been unused for N days. If a needed runtime was removed, the user's store re-downloads it at sign-in before launching the app. Deleting the whole cache loses nothing but download time.
- Sizes avoided: 0.67 to 1.12 GB per runtime (Freedesktop 25.08 about 671 MB, GNOME 51 about 1,119 MB, KDE 6.11 about 1,093 MB; [03](03-app-model.md)), roughly 2 to 4.5 GB per user.

### 4.2 Container base images (proposal, Q53)

- **Proposal.** A root-written, read-only image store on `@images`. Each user's rootless Podman reads it through `additionalimagestores` ([containers-storage.conf](https://man.archlinux.org/man/containers-storage.conf.5.en)). Images there appear read-only to users, and users' own pulls go to their own storage ([Red Hat](https://www.redhat.com/en/blog/image-stores-podman)). envd fills it with the public agent and dev base images we publish, and nothing else.
- **Without it.** Each user's Podman pulls every base image into their own folder (`~/apps/<agent-manager>/containers/`). Nothing breaks. Each user pays the full size: our agent base image is several GB (**estimate**: compositor, browser, toolchains, three harnesses), plus each dev image they use. Two users who both run agents store it twice.
- A rootless store that is not owned by the user can fail to start containers if permissions are wrong ([Red Hat KB](https://access.redhat.com/node/7016212)). This is to be checked in the proof.

### 4.3 Account cards (proposal, new owner question)

- **What it is.** homed keeps a host-side copy of each user record, and checks that it matches the in-home copy and is signed by a trusted key ([homed](https://systemd.io/HOME_DIRECTORY/)). It also keeps a host copy of each user's blob directory (avatar, sign-in background) in `/var/cache/systemd/home`, "so that the blob data is available while the home directory is encrypted" ([blob dirs](https://systemd.io/USER_RECORD_BLOB_DIRS/)). For LUKS homes, the copy inside the image's header is encrypted ([homed](https://systemd.io/HOME_DIRECTORY/)), so the host copy is the only readable source before sign-in.
- **Is it strictly required?** Not for signing in. homed discovers `/home/*.home` images and rescans on demand (v258). The username is in the image's partition label. `homectl adopt` (v258) re-registers an existing home ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)). Whether a LUKS home can be signed into from the image alone, with no host copy, is **(unverified)**; it is proof step 3.
- **Could it be kept in memory only?** Yes, if the proof passes. After every reboot the sign-in screen would then show bare usernames: no real names, no pictures, no per-user language or layout, no "someone here uses the screen reader" (H2, H6), until each user signs in once.
- **Does it count against "exactly two things"?** Yes, if kept: it is a third item. It is a cache of per-user public data, rebuilt at each sign-in and deleted with the user. Whether it holds password hashes (homed's privileged section) is **(unverified)**; if it does, those should be stripped from the host copy.
- **Recommendation:** keep it. It is small, holds no settings beyond each user's own public card, and without it the sign-in screen is worse for everyone and much worse for blind users.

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
| Trust anchor | homed's signing key, derived each boot from a TPM-resident key usable only under our signed boot policy. A forged record on the disk fails the signature check. | The store's encryption, which is also TPM-bound. A forged list cannot be written offline. |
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
  - `luks` with btrfs inside: per-user crypto and quotas. Costs a loop file on btrfs (mark it NOCOW) and double encryption under the outer layer.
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
  - the seed of homed's signing key pair, written to `/var/lib/systemd/home/` in memory.
- A factory reset clears the TPM, so every derived value changes and old account records stop being trusted.
- **Unverified:**
  - whether homed accepts a key pair we provide this way (its key type and format);
  - whether the machine ID can be derived early enough, given that PID 1 needs it at start (the initrd has TPM access, so it is plausible).
- Without a TPM: machine ID from the firmware UUID, hostname from the same, NetworkManager's key random per boot (addresses change at every boot), homed's key in the store.

### 8.5 BlueZ

- Device storage is files under one state directory per daemon ([settings storage](https://nest-open-source.googlesource.com/manifest_repos/bluez/+/0f58a92c1832a19f4dde9157887990db88e7c7fd/doc/settings-storage.txt)); the directory follows `STATE_DIRECTORY`.
- Our route: in-memory state directory, filled from the store and from users' folders, with a restart at each sign-in (section 3.4).
- Upstream: per-device load and unload over D-Bus.

## 9. Access rules

### 9.1 Apps (Flatpak), per D24 and D26

**Decided (D26):** apps get read-write access to everything in `~/user` by default, not per-file grants through the file picker.

| Need | Mapping |
| --- | --- |
| App reaches its own folder | Each app is its own Flatpak user installation at `~/apps/<id>/flatpak/`. Its private data moves from `~/.var/app/<id>` to `~/apps/<id>/data/` by the small patch or the symlink fallback in [03](03-app-model.md) section 4 (Q16). Flatpak 1.20 has not shipped and has no such option **(as far as I could find)**. |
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
5. At the next sign-in a fresh keyring is created (saved passwords are gone; warn) and the desktop starts with defaults. If the user was an administrator, their escrow copy of the shared store key is recreated at that sign-in.

**Remove a user** (administrator; the user is signed out first if needed):

1. Stop anything of theirs still running.
2. Erase the keyslots of `/home/<user>.home` (`cryptsetup luksErase`), then `homectl remove <user>`. That deletes the image, the host record copy and the blob directory (the account card). Whether `homectl remove` already erases the header is **(unverified)**; the explicit erase makes it moot.
3. Shared store: no entries are removed (none belongs to one user). "Shared by" entries naming them become "a former user". The last administrator cannot be removed.
4. Nothing else refers to them: subordinate ID ranges are derived, and runtimes are collected by the usual rule.

**Factory reset the machine:**

1. Requested from the sign-in screen (physical presence) or by an administrator; confirmed again after the reboot.
2. `systemd-factory-reset request` sets the request EFI variable. On the next boot, `factory-reset-now.target` runs in the initrd: `systemd-repart` erases and re-creates the data partition (`FactoryReset=yes`), and `systemd-tpm2-clear` asks the firmware to clear the TPM ([FACTORY_RESET](https://systemd.io/FACTORY_RESET), [systemd-factory-reset(8)](https://man7.org/linux/man-pages/man8/systemd-factory-reset.8.html)).
3. This removes the shared store, the runtime cache, any other cache and every user image. The TPM clear destroys the outer volume key and the TPM-resident key, so the machine ID, hostname and account-signing key all change, and surviving blocks are unreadable. The OS image, Secure Boot keys and our enrolled signing key stay.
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
| **Android** | "Device encrypted" storage available at boot and "credential encrypted" storage after the user's first unlock ([Direct Boot](https://developer.android.com/privacy-and-security/direct-boot)); [Resume on Reboot](https://source.android.com/docs/core/ota/resume-on-reboot) for updates. | The closest match: our TPM-unlocked data partition (shared store, caches) is "device encrypted"; each user folder is "credential encrypted". | Per-file encryption complexity; no btrfs fscrypt yet. |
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
| Loop-file LUKS on btrfs is slow (double copy-on-write, double encryption) | NOCOW image; measure; fscrypt when btrfs has it; drop the outer layer if the cost is high (owner question 6) |
| Forgotten password loses a user's data | Recovery key at account creation; optional FIDO2 key; said plainly at setup |
| The TPM refuses after a firmware change: shared store and derived values unavailable | Administrator escrow re-enrolls the store (section 3.4). Derived values change, which re-signs records and renames the machine. Disclosed as a rare event; tested with swtpm. |
| A user shares a network or device another user considers theirs | Sharing is visible to all with who and when; the sharer or an administrator can stop it |
| Private Bluetooth pairings by two users fight over one device | Clear error text; sharing suggested (section 3.3) |
| Bluetooth restarts at sign-in disturb the other user | Rare; upstream BlueZ per-device load |
| An app damages `~/user` (D26) | Snapshots, per-app write journal, mass-change freeze, curation (section 9.1) |
| A VPN carries the other user's traffic | Disclosure in v1; per-user routing later |
| Offline tampering with the runtime cache | Outer TPM-bound layer; signature checks on install; fs-verity on cache objects later |
| The runtime collector removes a signed-out user's runtime | Idle period; re-download at sign-in before launch |
| A service writes undeclared state | CI drift report on the in-memory `/etc` and `/var`, and a check that the store holds only manifest-listed items |
| No TPM present | Firmware UUID for identity values, random NetworkManager key per boot, homed key and store unencrypted or under the outer layer's fallback; disclosed at setup |

## 14. Proof experiment

Goal: show that per-user homed LUKS folders, the shared store, in-memory private network and Bluetooth state, derived identity values and the runtime cache work on our image, and measure the costs. QEMU with swtpm (D14), aarch64 first.

1. Image: freedesktop-sdk plus homed, NetworkManager with wpa_supplicant, BlueZ, Flatpak; `/etc` and `/var` in memory; data partition with TPM-only LUKS2 and the `@shared`, `@runtimes`, `@cards` subvolumes.
2. TPM-resident key: derive the machine ID, hostname, NetworkManager key and homed key pair at boot. Check that homed accepts the provided key and that the machine ID is ready before PID 1 needs it.
3. Two users with `homectl create --storage=luks --fs-type=btrfs`, root-owned read-only root, three subvolumes. Record what homed writes and where. Then empty `@cards`, reboot, and check whether both users can still sign in and what `homectl adopt` needs.
4. Wi-Fi (mac80211_hwsim): Alice joins privately, then shares; reboot with nobody signed in. Check that the machine is online before sign-in and that only time sync, update and runtime-cache units ran. Bob signs in, Alice signs out; check private and shared behavior.
5. Bluetooth (a virtual controller, if feasible): pair a keyboard as shared and a headset as private. Reboot; the keyboard works at the sign-in screen. Pair the same device privately as two users and confirm the first pairing breaks.
6. Accessibility: screen-reader shortcut on the sign-in screen; auto-start when one account has it on.
7. Flatpak: runtimes in the system installation only; per-app user installations; global `~/user;!home;!host` override; no runtime downloaded twice.
8. Measure: sign-in time, I/O inside the user image versus the outer volume, memory for two sessions, disk per user.
9. Run every operation in section 10; afterwards search the data partition for the removed user's name and app IDs, and check the store against its manifest.

Success: steps 2 to 7 work without patching homed or NetworkManager (or with small carried patches); nothing persistent outside the five listed items; I/O cost within 20% (proposed threshold).

## 15. Questions only the owner can answer

1. **Q6, shared store contents:** confirm the list in section 3.5. In particular: should Settings refuse to share phones and computers (proposed), and should it suggest sharing headphones to screen-reader users?
2. **Q48, administration:** first account is an administrator; administrators add and remove users and change the update channel; any signed-in user installs updates; anyone at the sign-in screen can factory-reset, with confirmation. Admin status lives in signed account records, not in the store. Agreed?
3. **Account cards cache** (section 4.3): keep homed's host-side record copies and pictures as a third machine item, so the sign-in screen shows names, pictures, each user's language and the screen reader? Or keep "exactly two" and accept bare usernames after each reboot, at the cost of blind users pressing a shortcut every time, and of moving the administrator list into the store?
4. **Q53, container base images:** a machine-level read-only cache, or each user stores their own copy (several GB per user who runs agents)?
5. **Q50, before sign-in:** time sync, OS updates and runtime-cache updates only, nothing of any user's. Agreed, including the runtime-cache addition?
6. **Outer TPM-only layer** on the data partition: keep it (protects the store and caches against offline reading and tampering; costs double encryption of user data), or drop it and give the store its own small encrypted volume?
7. **Agents after reboot:** is a one-time "restart and resume" for OS updates wanted?
8. **Hibernation:** dropped in v1?
9. **Logs:** volatile by default, persistent only in the debug image?
10. **Literal "exactly three":** are homed's hidden, system-owned `.identity` files in the folder root acceptable?
11. **Q31 leftovers:** does a user reset delete `~/user` snapshots (proposed: no), and do `apps` and `config` show in the file manager?
