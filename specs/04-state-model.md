# 04. State model: users, folders, and a machine that holds no settings

Status: **Proposed revision, awaiting owner decision.** It replaces the 2026-12-10 draft, which recommended one owner plus extras, a data volume unlocked at boot by TPM plus PIN, and a root-owned machine config store shown as `~/config/system`. The owner has since decided against all three. This revision is written against D18 (from-source base, bootc), D21 (Flatpak), D22 (multi-user, no machine-wide settings), D23 (agent access), D24 and D26 (app access) and the three-folder layout below. It works on Q6, Q14, Q25, Q31, Q44 and Q45 in [open-questions.md](open-questions.md). Research date: 2026-12-10. Claims about outside projects carry links. Anything not checked is marked **(unverified)**.

## Summary

**The model.** The machine itself keeps only three kinds of thing: (a) the OS image, (b) state held by firmware or the TPM, and (c) caches that hold no settings and no secrets and can be deleted without losing anything. Everything else lives in some user's folder. Each user's folder is a separate encrypted volume, unlocked by that user's password at our own sign-in screen. Its root is read-only and contains exactly `apps/`, `config/` and `user/`. Wi-Fi, VPN, Bluetooth, display, locale and printers are settings in `~/config`. They come into effect when that user signs in, stay in effect while the user is signed in or locked, and stop when the user signs out. After power-on, the owner types one password at the sign-in screen and lands on an unlocked desktop. The disk is not unlocked separately first.

**Where it holds, and where it strains.** Most of the inventory fits without effort (section 3). Four things do not fit cleanly, and each needs an explicit decision:

1. **A Bluetooth keyboard or mouse at the sign-in screen** after a reboot. No variant fixes this without some pairing store that can be read before anyone signs in. **Recommended:** a narrow, declared machine-level list of "sign-in devices" (keyboards and mice only). Each entry is owned by one user and is removed with that user.
2. **Trust in accounts with no machine record.** Accounts can be discovered by scanning the disk, but something at machine level has to decide which account records are genuine and which users may administer the machine. **Recommended:** a machine signing key held by the TPM, plus an "admin" flag inside each user's signed record. There is no list of admins at machine level.
3. **Agents after a reboot.** An agent cannot resume until its user signs in, because its files are encrypted. **Recommended:** accept this as the default. Add a one-time "restart and resume" for OS updates, modeled on Android's Resume on Reboot and macOS's authenticated restart.
4. **Sharing app runtimes and container images between users.** Per-user encryption rules out reflinks across users. **Recommended:** a machine-level, content-addressed, read-only cache of public runtimes and images, written only by a privileged service. This is category (c), and it carries a garbage-collection caveat (section 4.4).

Smaller strains: the hostname, which is derived rather than set; a VPN brought up by one signed-in user, which carries every signed-in user's traffic; the sign-in screen's language before a user is picked; homed's host-side copy of each account record; logs and crash dumps, which become volatile; and hibernation, which is dropped from v1.

**Recommended implementation route.** systemd-homed with its LUKS backend (one LUKS2 image per user, btrfs inside) on a btrfs data partition, driven by our own sign-in screen and compositor. NetworkManager with wpa_supplicant, fed per-user in-memory profiles at sign-in. Flatpak with a per-user, per-app layout and a machine-level runtimes-only system installation. BlueZ as is, with its storage on tmpfs and a small session service that loads each user's pairings. Building our own account and unlock service stays the fallback if homed's assumptions get in the way (section 6.1).

**The owner's FileVault question** (section 2.3). Asking for a user's password at boot and then being already unlocked is what macOS does. It is also, in effect, what the recommended model already gives: one password after power-on, then an unlocked desktop. The difference is where the prompt runs and what it unlocks. The FileVault shape needs our sign-in UI inside the initrd and gives users no cryptographic separation from each other. Per-user encryption gives real separation and keeps the sign-in screen in the normal system. **Recommendation: per-user encryption.**

**What it costs the owner.** No network until the first sign-in after boot. Agents that wait for their user after a reboot. Per-user encryption that roughly doubles the work of the account system compared with plain Unix accounts. A few hundred megabytes to a few gigabytes of duplicated data per user unless the shared cache is accepted. Every app can read and change every user file (D26). Snapshots are the undo for that.

## Terms used

- **Image-based OS:** the OS ships as one read-only filesystem image (here a bootc OCI image) and is updated by swapping images.
- **bootc:** a tool that installs and updates a bootable OCI image. It keeps one or more image deployments, and each deployment records the image reference it came from.
- **TPM:** a chip that can hold keys and release them only if the measured boot chain matches a policy. **TPM-only unlock** means the TPM releases a disk key with no prompt.
- **LUKS2:** the standard Linux disk encryption format. Its header holds keyslots (the volume key wrapped by each password or token) and JSON **tokens** (metadata).
- **systemd-homed (homed):** a systemd service that manages each user's home as a self-contained, optionally encrypted unit that carries its own signed JSON **user record**.
- **fscrypt:** the kernel's per-directory encryption. It works on ext4 and f2fs. It is not in mainline btrfs.
- **btrfs subvolume:** an independently snapshottable tree inside a btrfs filesystem. **Reflink:** a copy that shares data blocks until either copy changes.
- **logind session:** a user's login as tracked by systemd-logind. A session is **active** when it is in the foreground on its seat.
- **Signed in / locked / signed out / suspended:** defined in section 1.3.
- **Category (a), (b), (c):** the three kinds of machine-level state the principle allows: OS image; firmware or TPM; deletable cache with no settings or secrets.

## 1. The model on one page

### 1.1 The user's folder

```
/home/alice/              read-only root: nothing can create, rename or delete here
├── apps/                 one folder per app (Flatpak installation, data, permission overrides)
├── config/               Alice's settings: network, Bluetooth, display, input, locale, keyring, ...
└── user/                 everything Alice thinks of as hers: documents, downloads, projects, ...
```

- Each of the three is a btrfs subvolume inside Alice's own encrypted filesystem. Snapshots, quotas and resets act on one subvolume at a time.
- The root directory is owned by root with mode 0755. The three children are owned by Alice. A user cannot create, rename or remove entries in a directory they cannot write, so nothing running as Alice can add a fourth entry or remove one of the three. Defense in depth: mount the root read-only and mount the three subvolumes read-write on top of it. Then even a root process needs a remount to write there.
- **One honest exception.** homed keeps a copy of the user record at `~/.identity` and the user's blob directory at `~/.identity-blob/` in the home root ([homed home directories](https://systemd.io/HOME_DIRECTORY/), [blob directories](https://systemd.io/USER_RECORD_BLOB_DIRS/)). Both are written by homed as root. Users never see or write them. If "exactly three" must be literal, that is a reason to build our own account service (section 6.1).
- A read-only root makes programs that ignore XDG variables fail loudly (`EACCES` when writing `~/.something`) instead of scattering dotfiles. Every host process is ours, so the CI drift test finds and fixes these.

### 1.2 Where it lives on disk

```
GPT disk
├── ESP                        systemd-boot, signed UKIs                       category (a)
├── system (btrfs)             bootc image store (composefs, verified);        category (a)
│                              /etc and /var rebuilt in memory at every boot
└── data (LUKS2, TPM-only unlock, no prompt; btrfs)
    ├── @homes  → /home
    │   ├── alice.home         Alice's folder: LUKS2 image, btrfs inside        user state
    │   └── bob.home
    ├── @cache  → /var/cache   runtimes, container images, fwupd metadata,      category (c)
    │                          homed's host record copies and blob directories
    └── @signin → /var/lib/rouge/signin   sign-in devices (declared exception, section 3.2)
```

- **OS image (a).** Public, verified and not encrypted: there is nothing secret in it. `/etc` and `/var` are tmpfs, built from the image at every boot, with a short allowlist of bind mounts into `@cache` and `@signin`. Nothing else persists. This keeps the allowlist idea from the previous draft, now with an even shorter list.
- **The outer data partition** is encrypted with a TPM-only key, so it never prompts. It does not separate users; their own encryption does that. Its purposes are to stop offline tampering with the shared caches and the sign-in device list, and to keep the list of usernames, the cache contents and freed blocks of deleted users unreadable to someone who takes the disk out. Cost: user data is encrypted twice. This is cheap on CPUs with AES instructions, but it is a cost (**unverified** figure; measure in the proof). Dropping the outer layer is a valid choice if the caches are integrity-checked instead (section 13, question 7).
- **Per-user encryption.** Each user's folder is a homed LUKS2 image. The volume key is wrapped by the user's password, and optionally by a FIDO2 security key and a recovery key. homed also supports PKCS#11 tokens. homed has no TPM unlock option ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)); this bears on Q25. Inside the image is btrfs, which homed can grow and shrink online ([homectl `--auto-resize-mode`](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)).

### 1.3 What each state means for one user

| State | Folder | Network (this user's profiles) | Apps | Containers and agents | Audio, input, screen |
| --- | --- | --- | --- | --- | --- |
| **Signed out** | Encrypted, not mounted. Key not in memory. | None. Profiles are removed from NetworkManager. | Not running | Stopped. Cannot start. | None |
| **Signed in, active** (in front) | Mounted | Up, autoconnecting | Running | Running | Has the devices |
| **Signed in, in background** (another user in front) | Mounted | Up. Shared with the user in front (section 4.2). | Running, no display or input | Running | Loses audio and input devices to the active session (logind device ACLs) |
| **Locked** | Mounted, key in memory | Up | Running | Running | Screen covered; no input except to the lock screen |
| **Suspended** | Mounted, key in memory (recommended default) or locked by homed | Down while asleep; reconnects on resume | Frozen | Frozen. Model API streams drop and resume through the harness's resume path (05). | — |

- **Locking is not signing out.** The hypothesis holds: network and agents keep running while the screen is locked.
- **Suspend.** homed's `lock-all` is used on suspend: it drops the key from memory and freezes the home's processes ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)). That protects against reading memory from a stolen, sleeping laptop. The cost is a password before anything in that home runs again. **Recommended default: keep the key in memory during suspend**, as most desktop systems do, with "secure suspend" as an option. Whether homed can be told per user not to lock on suspend is **(unverified)**; the proof checks it.
- **Signed out is final** for that user's background work. That is the owner's direction (D22) and the honest consequence of per-user encryption.

### 1.4 Boot to desktop

1. Firmware, then Secure Boot, then UKI. The TPM releases the outer data key, with no prompt.
2. The system boots to our sign-in screen, which runs as a separate session of our own compositor. It lists the accounts found on disk (section 3.3).
3. The user picks their tile and types the password. homed unlocks and mounts their folder. A logind session starts. The session service pushes the user's network profiles and Bluetooth pairings, unlocks the keyring with the same password, and starts their agents.
4. From here on the user locks and unlocks. They do not sign in again until the next reboot or sign-out.

**Does "no network before sign-in" cost only the gap between boot and first sign-in?** Mostly yes, with three exceptions:

- **Agents after a reboot** wait for the sign-in (section 4.5).
- **Overnight unattended updates followed by a reboot** leave the machine at the sign-in screen without network. They are harmless, but nothing can be fetched until someone signs in.
- **A user who signs out while another user stays signed in** takes their own network profiles away. The remaining user keeps network only if one of their own profiles matches (section 4.2).

## 2. Why per-user encryption, and the FileVault question

### 2.1 Three shapes considered

| | (A) FileVault shape: one volume, every user's password unlocks it at boot | (B) Per-user encryption, OS verified but not encrypted, sign-in screen is the only prompt (**recommended**) | (C) One volume, TPM-only, users separated by permissions only |
| --- | --- | --- | --- |
| Prompts after power-on | One, in the initrd. Then that user is signed in. | One, at the sign-in screen. It signs that user in. | One, at the sign-in screen (unlock is silent) |
| Separation between users | Permissions only. Once one user unlocks, the system can read everyone. | Cryptographic | Permissions only |
| Stolen while off | Protected (password needed) | Protected per user | Protected only by OS integrity and the sign-in screen (TPM releases the key to anyone who boots it) |
| Where the prompt UI runs | initrd (before the root volume) | Normal system | Normal system |
| Other users' background work after a reboot | Possible: once anyone unlocks, everyone's files are readable | Not possible until each user signs in | Possible at once, with no sign-in |
| Machine-level state it allows | Anything, on the encrypted volume | Only (a), (b), (c) and declared exceptions | Anything |
| Effort and maturity | Mature parts (cryptsetup keyslots), but a new initrd UI | homed LUKS: mature code, little desktop deployment | Lowest |

Shape (C) is the old design (b) without the PIN. It is listed only to show the trade-off. It contradicts D22, because nothing forces settings into users' folders.

### 2.2 How macOS actually does it

- On Macs with Apple silicon or the T2 chip, FileVault wraps the volume key with a key-encryption key protected by "a combination of the user's password and hardware UID". After FileVault is on, "their credentials are required during the boot process" ([Apple Platform Security: FileVault](https://support.apple.com/guide/security/volume-encryption-with-filevault-sec4c6dc1b6e/web)). Any FileVault-enabled user's password unwraps the same volume key.
- The prompt runs before macOS proper, from a small preboot environment that shows user tiles and pictures. After unlock, the chosen user is signed in without a second prompt. Both points are standard macOS behavior that the cited page does not spell out **(partly unverified)**. One volume key covers all users. Users are then separated by permissions, not by keys.
- **Bluetooth at the FileVault prompt** is unreliable even on macOS. Logitech tells users that with FileVault on, Bluetooth mice and keyboards "will only re-connect after login", and recommends a USB receiver ([Logitech support](https://support.logi.com/hc/pl-pl/articles/360037899233)). Users report the same on Apple silicon and macOS 26 for third-party devices ([Apple Community](https://discussions.apple.com/thread/256151756)). Older reports say macOS keeps the pairing for pre-boot use in NVRAM ([Apple Community, 2016](https://discussions.apple.com/thread/7226079?page=1); anecdotal, Intel-era, **unverified** on Apple silicon). Apple's own keyboards seem to get special handling. So the orchestrator's belief holds: macOS solves this, where it does, with a store readable before unlock, held in firmware.
- **Restarting without the prompt.** macOS has an "authenticated restart" (`fdesetup authrestart`) that unlocks once after an update **(from memory, unverified)**. Android's [Resume on Reboot](https://source.android.com/docs/core/ota/resume-on-reboot) does the same for over-the-air updates. Both are relevant to section 4.5.

### 2.3 The two variants the owner asked about

**(A) The FileVault shape, built on Linux.** One LUKS2 data volume with one keyslot per user. LUKS2 has 32 keyslots, so the user count is not a constraint.

- **Where the prompt runs.** In the initrd, before the data volume is open. That means either our compositor, toolkit, fonts, input methods, accessibility and translations inside the initrd, or a much simpler prompt (Plymouth style) that does not look or behave like our sign-in screen. Supporting several languages, keyboard layouts and screen readers in the initrd is real work. The initrd is built at image-build time, so it cannot know the users. The tiles, names and pictures would have to come from LUKS2 header tokens, which are unencrypted JSON, so that metadata is readable to anyone with the disk.
- **Signing in without a second prompt.** systemd-cryptsetup does not report which keyslot matched. We would need our own unlock tool that tries one user's slot at a time, then auto-signs in that user and passes the password on to unlock their keyring. GDM does something similar today, reading the cached disk passphrase from the kernel keyring to unlock GNOME Keyring under auto-login **(from memory, unverified)**. Password changes must keep the keyslot and the account password in step.
- **Input devices.** USB and built-in keyboards work if the initrd has the drivers. A Bluetooth keyboard needs bluetoothd and the pairing keys in the initrd, before any disk is open. Those keys must be in firmware (an EFI variable) or on the unencrypted ESP. So the problem is not solved, only moved.
- **Machine-level state.** Once unlocked, the volume can hold machine settings again (Wi-Fi at machine level, a machine admin list). The owner's direction (D22) still rules them out, so (A) enables state the owner does not want rather than removing the need for any.
- **Other users after a reboot.** Their files are readable once anyone unlocks, so their agents could resume. But per D22 their network profiles are theirs, and their keyrings would still be locked by their own passwords. In practice their agents would start without network or credentials unless we break those rules too.
- **Separation between users.** None at the encryption level. Any user who becomes root through a bug, or any root service, reads everyone.

**(B) Per-user encryption with a verified, unencrypted OS** (the recommended model in section 1, optionally with the outer TPM-only layer).

- **Does it already give what the owner asked for?** Yes. After power-on the machine boots to our normal sign-in screen. The user types one password, which unlocks their folder and signs them in at once. They land on an unlocked desktop. No second prompt.
- **What differs from (A):**
  - Users are cryptographically separate: Bob's files stay encrypted while Alice is signed in.
  - The prompt is our ordinary sign-in screen in the full system, with every language, layout, accessibility feature and input method we ship.
  - Left unencrypted at machine level: the OS image (public) and, without the outer layer, the caches and the sign-in device list. The outer TPM-only layer covers the last two against offline reading.
  - Effort: homed's LUKS backend exists and has been in systemd since v245. Few desktops ship it yet: GNOME OS's stable release has been waiting on homed integration since at least February 2026 ([Adrian Vovk, FOSDEM 2026 hackfest](https://blogs.gnome.org/adrianvovk/2026/02/18/gnome-os-hackfest-fosdem-2026/)). (A) uses mature cryptsetup but needs a new initrd UI, which is larger and riskier.

**Hard cases, by variant**

| Hard case | (A) FileVault shape | (B) Per-user encryption |
| --- | --- | --- |
| Bluetooth keyboard or mouse at the prompt | **Not solved.** Needs a pre-unlock store (EFI variable or ESP) read by the initrd. | **Not solved.** Needs a pre-unlock store, which can be on the TPM-unlocked outer volume (section 3.2). |
| Sign-in screen language and layout | Worse: the initrd must carry it, from header tokens or a machine default | Solved per user once a tile is chosen (section 3.3). Before that, the image default. |
| Hostname | Unchanged | Unchanged (derived, section 3.1) |
| Who may add users, update, reset | Unchanged: still needs a trust anchor | Unchanged: TPM-held signing key and signed admin flags |
| Shared runtimes between users | **Solved** naturally: one filesystem, reflinks or a shared pool | Needs the machine-level cache (section 4.4) |
| Agents after a reboot | Partly: files readable, network and credentials still per user | Not solved without "restart and resume" |
| Wi-Fi before sign-in | Not needed: sign-in happens at the prompt | Not needed |

**Recommendation: (B).** It already gives the one-prompt experience. It is the only shape that makes "Bob's data is Bob's" literally true, which is the spirit of D22. Its prompt is our real sign-in screen, not a second UI in the initrd. (A) solves only the shared-runtime case, which the machine cache solves too.

## 3. Inventory, item by item

Legend for **Fit**: ✅ fits the principle with no machine state. ⚠️ strains it: needs a cache, a derived value or a small compromise. ❌ breaks it: needs a declared machine-level exception or an owner decision.

### 3.1 Table

| Item | Conventional location | Handling under this model | Fit |
| --- | --- | --- | --- |
| **Wi-Fi networks and passwords** | `/etc/NetworkManager/system-connections/` | Profiles in `~/config/network/`, secrets in the user's keyring. At sign-in, the session service adds each profile to NetworkManager in memory only (`AddConnection2` with `IN_MEMORY`; [NM Settings API](https://networkmanager.dev/docs/api/latest/gdbus-org.freedesktop.NetworkManager.Settings.html)), with `connection.permissions = user:alice` and agent-owned secrets that NetworkManager asks the user's secret agent for. NetworkManager documents that such a connection "can be active only when one of the specified users is logged into an active session" ([NM settings](https://networkmanager.dev/docs/api/latest/settings-connection.html)). Its source checks for any session, active or not, and binds the connection's lifetime to the profile's visibility: "the moment the user logs out, the connection becomes invisible and disconnects" (`nm-manager.c` and `nm-settings-connection.c`, read 2026-12-10). Nothing is written at machine level. | ✅ |
| Wired network, no credentials | Auto-created "Wired connection 1" | NetworkManager's automatic default wired profile is generated at run time and needs no stored state. It could bring Ethernet up before anyone signs in. Whether it should is an owner question (section 13). Wired 802.1X is per user, like Wi-Fi. | ✅ (policy question) |
| NetworkManager's own state | `/var/lib/NetworkManager/` (`secret_key`, timestamps, leases, Wi-Fi on/off) | tmpfs. `secret_key` seeds stable IPv6 privacy addresses and stable MAC randomization (`nm-core-utils.c`). If it changes every boot, addresses and randomized MACs change every boot, and captive portals forget the machine. **Proposed:** derive it at boot from a TPM-held key (section 6.4), so it is stable without being stored. Wi-Fi on/off follows the active user's setting. | ⚠️ |
| **VPN profiles and credentials** | Same as Wi-Fi | Same as Wi-Fi. **Strain:** routes and DNS are machine-wide, so Alice's full-tunnel VPN also carries Bob's traffic while both are signed in. Linux can route by user ID range (`ip rule … uidrange`), but NetworkManager support for that on VPNs is **(unverified)**. v1: show "Alice's VPN is active on this device" to Bob. Later: per-user policy routing. | ⚠️ |
| **Bluetooth pairings** | `/var/lib/bluetooth/<adapter>/<device>/` (link keys) | Pairings in `~/config/bluetooth/`. bluetoothd's storage is tmpfs. bluetoothd reads `STATE_DIRECTORY` ([BlueZ patch, 2022](https://lore.kernel.org/all/165032641205.24068.15560750776902412548.git-patchwork-notify@kernel.org/)), so its location is ours to choose, but it is one directory for the whole daemon. BlueZ has no D-Bus call to import a pairing **(unverified; none found)**, and it reads stored devices at start. Loading a user's pairings therefore means writing files and restarting bluetoothd, which briefly drops the other signed-in user's Bluetooth devices. See section 4.3 and hard case H1. | ⚠️ |
| **Bluetooth keyboard or mouse at the sign-in screen** | Same | ❌ Needs a store readable before anyone signs in: hard case H1. | ❌ |
| **Sign-in screen keyboard layout and language** | `/etc/vconsole.conf`, `/etc/locale.conf`, greeter config | Before a tile is chosen: the image default, with a visible language and layout switcher whose choice is not stored. After a tile is chosen: that user's language (`preferredLanguage` is in the user record, [user records](https://systemd.io/USER_RECORD/)) and layout (no `keyMap` field exists, so we add one under our own namespace in the record). With one user, which is the common case, the tile is preselected, so the screen is in that user's language from the start. Hard case H2. | ⚠️ |
| **Hostname** | `/etc/hostname` | Derived, not stored: a fixed prefix plus a short hash of the TPM-derived machine key or the firmware product UUID. Hard case H3. | ⚠️ |
| **Time zone** | `/etc/localtime` | System clock and system services run in UTC. Each user's session sets `TZ` from their own setting (`timeZone` is in the user record). The sign-in screen's clock uses the selected user's time zone. Cost: system logs are in UTC, and system timers expressed in local time (for example "update at 3 a.m.") have no local time. Use relative times or the active user's zone. | ✅ |
| **Locale** | `/etc/locale.conf` | System services: `C.UTF-8` from the image. Users: from their own config and record. | ✅ |
| **Machine ID** | `/etc/machine-id` | Not stored. `systemd.machine_id=firmware` derives it from the firmware ([machine-id(5)](https://www.freedesktop.org/software/systemd/man/latest/machine-id.html)). Or our early-boot service derives it from a TPM-held key, so that a TPM clear (factory reset) gives a new machine. An ID that is new at every boot is also allowed, but it breaks journal continuity and DHCP stability. **Recommended:** TPM-derived, with firmware UUID as the fallback when there is no TPM. | ⚠️ |
| **Account list** | `/etc/passwd`, `/etc/shadow`, AccountsService | Each user's record is inside their folder (`~/.identity` and, for LUKS, a copy encrypted inside the LUKS2 header). The account list is derived by scanning `/home/*.home`. Hard case H4 covers what still needs machine state. | ⚠️ |
| **Credentials (passwords, FIDO2, recovery key)** | `/etc/shadow` | The LUKS keyslots of the user's own image, plus hashes in the record's privileged section. Nothing at machine level. | ✅ |
| **Who is an administrator** | `wheel` group in `/etc/group` | `memberOf` in each user's signed record ([user records](https://systemd.io/USER_RECORD/)). Trust in that signature is hard case H5. | ❌ (needs a trust anchor) |
| Avatars, sign-in backgrounds | AccountsService, `/var/lib/AccountsService` | homed blob directory: kept in `~/.identity-blob` and copied to `/var/cache/systemd/home` so it is readable before unlock ([blob dirs](https://systemd.io/USER_RECORD_BLOB_DIRS/)). It is a cache of per-user data, regenerated at the next sign-in. | ⚠️ (cache of user data) |
| Fingerprints | `/var/lib/fprint` | Not used to unlock an encrypted folder: a fingerprint cannot derive a key. Templates live in `~/config/fingerprint/` and are loaded into fprintd at sign-in, for unlocking the lock screen and confirming prompts only. Sensors that match on the chip keep templates on the sensor, which counts as hardware state. | ✅ |
| **Printers** | `/etc/cups/` | Driverless IPP printers are discovered on the network and need no stored state. Saved printers and defaults live in `~/config/printers/`. CUPS 3's per-user "local server" design fits exactly, but has not shipped as a stable release **(unverified as of December 2026)**; libcups 3 is stable ([OpenPrinting 2026](https://events.canonical.com/event/154/contributions/1013/attachments/535/865/talk-openprinting-2026.pdf), [libcups 3.0.0](https://openprinting.github.io/libcups-3.0.0)). Until then: CUPS 2 with spool and configuration on tmpfs, and temporary queues created from the user's config. | ✅ |
| **Display configuration** | `~/.config/monitors.xml`; greeter keeps a copy | Per user in `~/config/display/`. The sign-in screen uses heuristics (preferred mode, scale from DPI, lid state), no stored layout. Optional: a non-secret hint in the selected user's blob directory. | ✅ |
| Backlight, rfkill | `/var/lib/systemd/backlight`, `rfkill` | Not persisted: firmware defaults at boot, then the user's setting at sign-in. | ✅ |
| Color profiles | `/var/lib/colord` | Per user, `~/config/display/`. | ✅ |
| **Logs (journal)** | `/var/log/journal` | **Volatile by default** (RAM only). journald already splits per-user journals, but it cannot write into an encrypted user folder. A persistent machine log would hold user activity outside any user's encryption. Debug image or opt-in: a capped persistent system journal in `@cache` (system units only). | ⚠️ |
| **Crash dumps** | `/var/lib/systemd/coredump` | User process dumps contain user secrets. **Default:** keep only the backtrace in the volatile journal (`Storage=journal` on a volatile journal, or `none`). A full dump can be saved into the user's own `~/config/crashes/` by a session-side handler (**to build**). | ⚠️ |
| **Time sync** | `/var/lib/systemd/timesync/clock` | Server list from the image. The clock-file timestamp, which stops time going backwards, sits in `@cache`. Deleting it is harmless. With no network before sign-in, the clock comes from the RTC until then. | ✅ (cache) |
| **Firmware, Secure Boot, TPM** | UEFI NVRAM, TPM NV | Category (b): Secure Boot db/MOK, boot entries, TPM storage root key. fwupd metadata in `@cache`. fwupd's pending-update record survives one reboot in `@cache` **(check that fwupd tolerates losing it)**. | ✅ |
| **OS update state and update channel** | bootc deployments; repo config | Category (a). bootc records the image reference each deployment came from, so the **channel is the image reference itself**: switching channel is `bootc switch` to another tag. It is not a separate setting. Who may switch is H5. Downloads need network, so they run while some user is signed in. | ✅ |
| **Swap and hibernation** | Swap partition or file | **zram only**: compressed swap in RAM, no state. **No hibernation in v1.** A hibernation image holds every signed-in user's decrypted memory and keys. It needs persistent encrypted swap with a TPM-sealed key, and kernel lockdown under Secure Boot disables hibernation anyway **(from memory, unverified for our kernel config)**. | ⚠️ (feature dropped) |
| **Flatpak apps** | `/var/lib/flatpak`, `~/.local/share/flatpak` | Per user, per app: `~/apps/<id>/flatpak/` (its own Flatpak user installation, as in [03](03-app-model.md)). | ✅ |
| **Flatpak runtimes** | Same | Machine-level, read-only, runtimes-only system installation in `@cache` (section 4.4). | ⚠️ (cache) |
| **Container images and layers** (agents, dev environments) | `~/.local/share/containers` | Writable storage per user in `~/apps/<agent-manager>/containers/`. Public base images in a machine-level read-only store that each user's Podman reads through `additionalimagestores` ([containers-storage.conf](https://man.archlinux.org/man/containers-storage.conf.5.en), [Red Hat](https://www.redhat.com/en/blog/image-stores-podman)). Section 4.4. | ⚠️ (cache) |
| Container volumes and environment homes | Same | `~/apps/<agent-manager>/envs/<env>/`. Not a cache: this is work. | ✅ |
| **Subordinate UID ranges** (rootless containers) | `/etc/subuid`, `/etc/subgid` | Generated at boot from a deterministic rule on the user's UID into tmpfs `/etc`. Not stored. | ✅ |
| **Fonts** | Image; `~/.local/share/fonts` | Image fonts are (a). User-installed fonts in `~/config/fonts/`, shown to Flatpaks at `/run/host/user-fonts`. fontconfig caches in the user's cache. | ✅ |
| **Keyrings** | `~/.local/share/keyrings` | `~/config/secrets/`, unlocked at sign-in with the same password. Apps using the Secret portal keep their secrets inside their own `~/apps/<id>/`. Agent credentials stay with the agent manager (05). | ✅ |
| Machine signing key for account records | `/var/lib/systemd/home/local.{private,public}` | Hard case H5: TPM-sealed. | ❌ (declared exception) |
| homed's host copies of user records | `/var/lib/systemd/home/` | homed keeps a host-side copy of each record and checks that it matches the in-home copy and is signed by a recognized key ([homed](https://systemd.io/HOME_DIRECTORY/)). Treated as a cache in `@cache`. Whether it contains the record's privileged section (password hashes) is **(unverified)**. | ⚠️ |
| SSH host keys | `/etc/ssh` | No sshd in the product. Debug image only, generated each boot. | ✅ |
| System users | `/etc/passwd` | `sysusers.d` from the image, rebuilt each boot. | ✅ |
| Unit enablement | `/etc/systemd/system` | Presets in the image. | ✅ |
| Random seed, timer stamps | `/var/lib/systemd/` | Random seed: firmware and TPM entropy plus the kernel, no file needed (systemd-boot also keeps a seed on the ESP). Timer stamps: `@cache`. | ✅ |

### 3.2 What the machine actually holds

- **(a)** ESP and UKIs; bootc image store with deployment origins (the update channel).
- **(b)** Secure Boot keys, boot entries, TPM storage root key. The outer volume's TPM-bound keyslot and the machine signing key are blobs on disk that only this TPM can unseal.
- **(c)** `@cache`: Flatpak runtimes, public container images, fwupd metadata, the time-sync stamp, homed's host record copies and blob directories, an optional capped system journal.
- **Declared exceptions:** the **sign-in device list** (`@signin`, H1) and the **machine signing key** (H5). Both are small, visible in every user's settings, owned per user where that makes sense, and wiped by factory reset.

## 4. Multi-user mechanics

### 4.1 Two users at once and fast switching

- Each signed-in user has their own logind session and their own instance of our compositor on its own virtual terminal. The sign-in screen is a third compositor instance owned by a system user. Switching is a logind session switch: the GPU's DRM master and input devices move to the new active session. Smithay supports this through libseat (02).
- A background session keeps running: its apps, agents and network profiles stay up. It loses audio output, microphone, input devices and the screen to the active session. That is logind's device ACL handling (`uaccess`).
- Memory: two full desktop sessions plus agents. The design target for two signed-in users is to measure, not guess (proof, section 12).

### 4.2 Who owns the network when two users are signed in

- At the kernel level the network is shared: Bob's apps use whatever link is up, even if Alice's profile brought it up. Bob cannot see or edit Alice's profile or secrets, because NetworkManager hides profiles whose `permissions` exclude him.
- **When Alice signs out**, NetworkManager deactivates her profiles (verified in source, section 3.1). It then autoconnects any profile visible to a remaining session. If Bob has his own profile for the same or another available network, he reconnects within seconds. If not, Bob loses network.
- **Options**
  1. **Strict (recommended default).** As above. Bob sees "Network provided by Alice will disconnect when she signs out" on the network indicator.
  2. **Handover with consent.** When Alice signs out while Bob is signed in, ask Alice: "Keep this network connected for Bob until he signs out?" If she agrees, her profile is re-added in memory with `permissions = user:bob` and system-held secrets. It lives in NetworkManager's memory only, so it is gone at reboot. Bob still cannot read the password through the API, though root on the machine could. Nothing is written to disk.
  3. **Shared profiles.** Rejected: that is machine-wide shared data, which the owner rejected.
- VPN and DNS: see the VPN row in section 3.1.

### 4.3 Shared hardware

- **Audio.** Per-user PipeWire. Only the active session gets the devices. WirePlumber's logind integration releases Bluetooth audio for inactive sessions **(unverified for the current WirePlumber version)**.
- **Bluetooth.** One bluetoothd for the machine. Each user's pairings are loaded at their sign-in (write the files into the tmpfs store, then restart bluetoothd) and removed at their sign-out. A restart drops the other signed-in user's Bluetooth connections for a few seconds. Fine for v1, since two simultaneous Bluetooth users is rare. The proper fix is upstream: a BlueZ D-Bus method to load and unload one device's keys without a restart.
- **A Bluetooth device used by two users** (orchestrator's note, not yet verified in a test). A pairing is a key shared between this machine's adapter and the device, and a device keeps one key per machine. If a second user pairs a keyboard or speaker that the first user already paired, the device replaces the key and the first user's stored copy stops working. Per-user pairings therefore make users take a shared device from each other. Options: keep pairings per user and accept this; let the pairing user mark a device as shared with everyone on the machine, which puts it in the same machine-level list as the sign-in devices; or treat all Bluetooth pairings as machine-level. This is an owner question (Q47).
- **Printers, cameras, USB devices.** Follow the active session (logind ACLs).

### 4.4 Disk quotas and sharing runtimes

**Quotas.** Each homed LUKS image has a size. homed grows and shrinks the inner btrfs at sign-in and sign-out (`--auto-resize-mode`, default `shrink-and-grow` for LUKS2 with btrfs), and can rebalance free space between active homes by weight (`--rebalance-weight`, `homectl rebalance`) ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)). That is a working per-user quota with no extra machinery. Inside a user's folder, btrfs quota groups can limit snapshots and agent environments (cost to measure, as in 05).

**Sharing runtimes and images.** Per-user encryption means each user's data sits in a separate filesystem, so blocks cannot be shared across users by reflinks. The three options:

| Option | How | Cost |
| --- | --- | --- |
| 1. **Accept duplication** | Each user keeps their own runtimes in `~/apps/.shared/` (or one per app) | Runtimes are 0.67 to 1.12 GB each installed (Freedesktop 25.08 about 671 MB, 26.08 about 724 MB, GNOME 51 about 1,119 MB, KDE 6.11 about 1,093 MB; [03](03-app-model.md)). A typical user needs 2 to 4 runtimes plus the GL extension: roughly 2 to 4.5 GB. The agent base image is several GB more (**estimate**). Three users: roughly 5 to 15 GB duplicated. |
| 2. **Reflinks** | Copy from a machine pool into each user's tree with reflinks | Only works if users share a filesystem without per-user encryption. It does not work with homed LUKS (separate filesystems) and would not work with fscrypt either (no sharing between encrypted and unencrypted files). It only helps with shapes (A) or (C). |
| 3. **Machine-level content-addressed cache** (**recommended**) | Flatpak's own system installation, used for runtimes only, on `@cache` and bind-mounted at `/var/lib/flatpak`. Users' per-app installations find runtimes there, because runtime lookup falls through to system installations ([03](03-app-model.md) section 4). Written only by Flatpak's privileged system helper and verified against the remote's signatures. Same pattern for container images: a root-written read-only store, which each user's Podman reads as an additional image store. | Pure cache: public content, no settings or secrets, re-downloadable. |

Details of option 3:

- **Who may write.** Flatpak's polkit actions require admin authentication for system-wide installs (`runtime-install` is `auth_admin_keep` for active users; [policy file](https://github.com/flatpak/flatpak/blob/main/system-helper/org.freedesktop.Flatpak.policy.in)). We ship a polkit rule that allows `runtime-install` and `runtime-update` for any active local user, and keeps `app-install` to the system installation denied. Apps never go into the shared cache.
- **Remotes** come from the image (`/etc/flatpak/remotes.d`, generated each boot). A user who wants a runtime from a remote the image does not know gets it inside their own app folder, duplicated.
- **Garbage collection is the catch.** A signed-out user's folder is encrypted, so the collector cannot see which runtimes that user's apps need. Recording each user's runtime list at machine level would be per-user data outside their encryption (it reveals their apps). **Proposed:** collect a runtime only when no signed-in user references it *and* it has not been used for N days (a per-runtime last-used stamp, which does not identify a user). If a signed-out user's runtime was collected, their store re-downloads it at their next sign-in before launching the affected app. The cache stays deletable without loss, at the cost of a re-download.
- **Privacy.** The cache shows which runtimes and base images exist on the machine (for example "someone uses KDE apps"). The outer TPM-only layer hides this from disk thieves but not from other users. Accepted as minor.

**Recommendation:** option 3. It is exactly the category (c) the principle allows. If the owner rejects machine-level caches (Q14), option 1 works, at the sizes above.

### 4.5 Agents and reboots

The hypothesis is right: without automatic sign-in, nothing can mount a user's folder after a reboot, so agents wait. Options:

1. **Accept it** (the default). After an OS update, the manager shows "3 agents will resume when you sign in". Harnesses resume their conversations natively (05).
2. **Restart and resume, once** (recommended as an addition). When a signed-in user starts an update reboot, the session enrolls a single-use random unlock secret for their folder, seals it to the TPM under the *next* boot's signed policy, and reboots. At boot, the secret unlocks that folder, starts the user's agents and network, and shows the lock screen. The secret is then removed. This is Android's [Resume on Reboot](https://source.android.com/docs/core/ota/resume-on-reboot) and macOS's `fdesetup authrestart`. homed does not offer it. It could be approximated by adding and later removing a temporary password **(unverified that homed allows several passwords on one LUKS home)**, or done properly in our own unlock service. While the secret exists, a thief who steals the laptop mid-reboot gets the same protection as from a locked screen.
3. **TPM-only unlock for a user who opts in.** Their folder unlocks at boot like a phone with no PIN. This weakens their protection to "OS integrity plus lock screen". homed has no TPM option, so this too would need our own service. Q25.

## 5. Hard cases: options and recommendations

**H1. Bluetooth keyboard or mouse at the sign-in screen.**

1. **No Bluetooth before sign-in.** Built-in or USB keyboard needed after every reboot. Breaks desktop PCs that only have a Bluetooth keyboard.
2. **Declared "sign-in devices" list** (recommended). Any user can mark a paired keyboard or mouse "use at sign-in screen". Its pairing (address and link key) goes into `@signin` on the TPM-unlocked outer volume, tagged with the owning user. At boot, bluetoothd loads only these devices, limited to the HID input profile. Entries are dropped when the owning user removes them or is removed from the machine. They are not dropped at sign-out, since the list exists for the moments when nobody is signed in. It is machine-level state, but it is narrow, owned, visible and reset with its user.
3. **Firmware store**, as macOS seems to: keep the same list in an EFI variable under our own vendor GUID. This satisfies the letter of category (b), but not the spirit: it is the same data with fewer protections (readable by root, limited NVRAM space and wear).

**H2. Sign-in screen language and layout.**

1. Image default only, with a switcher. Simple. Non-English users see English until they pick a layout.
2. **Selected user's settings** (recommended): the preselected or chosen tile switches language and layout to that user's. Language and time zone are standard user record fields. Keyboard layout goes into our own record extension. With homed LUKS, the record is encrypted in the header and also kept as a host-side copy, so the greeter reads the host copy (the cache).
3. A machine-wide default. Rejected: it is a machine setting.

**H3. Hostname.**

1. **Derived** (recommended): `rouge-` plus four characters from a hash of the TPM-derived machine key (or the firmware UUID). Stable, never stored, changes after factory reset. NetworkManager does not send it in DHCP by default for privacy **(to configure)**.
2. Per-user "device name", applied as the transient hostname while that user owns the active network. Confusing with two users, and the name changes on the network.
3. Machine setting. Rejected.

**H4. Account list with no machine record.**

1. **Scan the disk** (recommended). homed discovers homes placed in `/home` and rescans on `SIGUSR1` (v258). The greeter reads names and pictures from homed's host copies and blob directories. If those caches are deleted, the list can be rebuilt from the images' GPT labels (homed labels each image with the username; [homed](https://systemd.io/HOME_DIRECTORY/)), and the full record is restored at the user's next successful sign-in, through `homectl adopt` (v258) **(the regeneration path is unverified: to test)**.
2. Record each account in a small unencrypted sidecar next to the image (our own service). Cleaner, but not homed.
3. Machine user database. Rejected.

**H5. Who may add a user, update the OS, change channel, factory-reset.**

The disk is writable offline, and a forged record could claim admin. Something at machine level must anchor trust. homed already works this way: records are signed, and only keys in `/var/lib/systemd/home/` are trusted ([homed](https://www.freedesktop.org/software/systemd/man/latest/systemd-homed.service.html)).

1. **TPM-sealed machine signing key, admin flag in each record** (recommended). The private key is stored as a systemd credential encrypted to the TPM. homed signs records with it. A record is admin if it is signed by this key and has `memberOf: wheel`. The first account created at setup is admin. There is no list of admins at machine level: each admin's status lives in their own record.
   - **Add or remove a user:** an admin authenticates.
   - **Update the OS:** any signed-in user can install a pending update. Updates are vendor-signed, as on phones.
   - **Change channel:** admin only.
   - **Factory reset:** from the sign-in screen by anyone physically present, with a confirmation after reboot (the ChromeOS powerwash pattern, [design](https://chromium.org/chromium-os/chromiumos-design-docs/powerwash)), or by an admin from Settings. Wiping reveals nothing, and anyone with physical access can reinstall anyway. No remote or app path can request it.
2. **No admins.** Everyone can do everything except read others' data. Simplest, but any user can delete another user.
3. **Physical presence only** for every machine-level action. Secure, but awkward.

Note: with no TPM, there is nowhere to seal the key. Fallback: an unsealed key in `@signin`, with the weaker offline guarantee stated in the UI.

## 6. Implementation routes (verified December 2026)

### 6.1 Accounts and unlock: systemd-homed or our own

- **systemd-homed, current state.** The current systemd release is 262; 263 is in development ([homectl, v262](https://www.freedesktop.org/software/systemd/man/latest/homectl.html); [devel](https://www.freedesktop.org/software/systemd/man/devel/systemd-homed-firstboot.service.html)).
  - Storage backends: `luks`, `fscrypt`, `directory`, `subvolume`, `cifs`.
  - Inner filesystems: btrfs, ext4, xfs; online resize only with btrfs.
  - Unlock: password, PKCS#11, FIDO2, recovery key. No TPM.
  - Recent additions: `firstboot` (v256), `adopt`/`register`/`unregister` and signing-key management (v258), rescan on `SIGUSR1` (v258).
  - Discovery: homes placed as `/home/<user>.home` (LUKS) or `/home/<user>.homedir` are picked up automatically ([HOME_DIRECTORY](https://systemd.io/HOME_DIRECTORY/)).
  - Deployment: GNOME OS named homed its main blocker for a stable release in February 2026 ([Vovk](https://blogs.gnome.org/adrianvovk/2026/02/18/gnome-os-hackfest-fosdem-2026/)). I found no report that it has landed since **(unverified after July 2026)**. freedesktop-sdk's desktop example already enables homed first-boot (07 section 4.7).
- **Backend choice.**
  - `luks`: per-user crypto, quotas by image size, everything we need. Costs: a filesystem on a loop file on btrfs (copy-on-write twice unless the image is NOCOW), and double encryption under the outer layer.
  - `fscrypt`: would be ideal (one filesystem, per-directory keys), but btrfs support is not in mainline. The 43-patch series reached v7 in May 2026 and was still under review in June ([v7 cover](https://lkml.iu.edu/hypermail/linux/kernel/2605.1/09925.html), [review, June 2026](https://lkml.iu.edu/2606.0/01796.html)); btrfs-progs support reached v3 in July ([progs v3](https://lkml.iu.edu/2607.0/13896.html)). I found no merge **(unverified after July)**. homed's fscrypt backend on ext4 works but loses subvolumes and snapshots, which the agent undo in 05 needs.
  - `subvolume` on one encrypted volume: no per-user crypto. That is shape (C).
- **Our own service** would reimplement homed's core: LUKS image lifecycle, record signing, resize, lock on suspend. Reasons it could still be worth it: the literal three-entry root (no `.identity` files), TPM-sealed "restart and resume", TPM opt-in unlock, sidecar account metadata. Estimate: several engineer-months **(my estimate)**.
- **Recommendation:** homed `luks` with btrfs inside, for v1. Prototype "restart and resume" against it. Switch to fscrypt if btrfs gains it, because that removes the loop file and the double encryption. Keep our own service as the fallback if the proof (section 12) shows homed's layout or suspend behavior cannot be bent to the model.

### 6.2 Our own sign-in screen versus GDM and PAM

Owning the greeter and compositor makes several things easier:

- The greeter can talk to homed directly over D-Bus or Varlink: list homes, read blob directories, show password hints, offer the recovery key, ask for a FIDO2 touch. It does not need to go through a generic PAM conversation.
- Per-user language and layout switching as tiles are selected (H2). Factory reset from the sign-in screen (H5). Sign-in device pairing UI (H1).
- Session start still goes through PAM (`pam_systemd_home`, `pam_systemd`) so logind and homed agree. A small login daemon (greetd, or our own) plus our greeter is enough. No GDM, and no AccountsService, which freedesktop-sdk does not ship (07 section 11).
- The compositor handles session switching itself (libseat), so fast user switching is ours to make smooth.

### 6.3 NetworkManager or iwd

- **NetworkManager with wpa_supplicant** (recommended). It has the three pieces this model needs, all verified: per-user `permissions`, in-memory profiles (`AddConnection2` with `IN_MEMORY`), and agent-owned secrets fetched from the user's secret agent. It also disconnects a user's connections when their last session ends.
- **iwd** stores networks as files in its own state directory and has no notion of a user. Used as NetworkManager's Wi-Fi backend, profiles flow through NetworkManager, but iwd's own storage must stay on tmpfs **(unverified how NetworkManager's iwd backend mirrors profiles)**. No benefit here. Both are in freedesktop-sdk (07 section 11).

### 6.4 TPM-derived machine values

The machine ID, the NetworkManager `secret_key` and the hostname suffix can all be derived at early boot from one TPM-held secret (for example an HMAC with a key under the TPM's storage hierarchy, which persists until the TPM is cleared), so nothing is stored on disk. Factory reset clears the TPM, and the machine becomes new. The construction needs a short design note and a test on swtpm **(proposal, unverified)**.

### 6.5 BlueZ

Pairings are files under bluetoothd's state directory, which follows `STATE_DIRECTORY` ([BlueZ](https://lore.kernel.org/all/165032641205.24068.15560750776902412548.git-patchwork-notify@kernel.org/)) or the build-time `localstatedir` ([settings storage](https://nest-open-source.googlesource.com/manifest_repos/bluez/+/0f58a92c1832a19f4dde9157887990db88e7c7fd/doc/settings-storage.txt)). There is one directory per daemon, so it cannot be redirected per user. Route: tmpfs storage; a privileged helper writes the sign-in devices at boot and each user's pairings at sign-in, then restarts bluetoothd; at sign-out it removes them through the D-Bus `RemoveDevice` call and from the store. New pairings made during a session are copied back into `~/config/bluetooth/`. Upstream goal: import and remove a device's keys over D-Bus without a restart.

## 7. Access rules

### 7.1 Apps (Flatpak), per D24 and D26

**Decided (D26):** apps get read-write access to everything in `~/user` by default, not per-file grants through the file picker.

| Need | Mapping |
| --- | --- |
| App reaches its own folder | Each app is its own Flatpak user installation at `~/apps/<id>/flatpak/`. Its private data moves from `~/.var/app/<id>` to `~/apps/<id>/data/` by the small patch or the symlink fallback in [03](03-app-model.md) section 4 (Q16). Flatpak 1.20 has not shipped and has no such option **(as far as I could find)**. |
| App reaches `~/user` read-write | A system-wide override, generated from the image into the runtimes installation's `overrides/global`: `filesystems=~/user;!home;!host;!host-etc;!host-os`. Flatpak merges system-global, system-per-app, user-global and user-per-app overrides in that order (`flatpak-dir.c`, read 2026-12-10), so an app's own `--filesystem=home` request is cancelled by the global `!home`, and `~/user` is granted to all. |
| App does not reach other apps or `~/config` | Nothing but `~/user` and its own data directory is mounted into its sandbox. `home` and `host` are denied as above. Apps asking for `org.freedesktop.Flatpak` (host command escape) are refused by store policy (Q15). |
| XDG user directories | `~/config/xdg/config/user-dirs.dirs` sets `XDG_DOCUMENTS_DIR=$HOME/user/documents`, `XDG_DOWNLOAD_DIR=$HOME/user/downloads`, and so on. Flatpak resolves `xdg-documents`-style permissions through these, so apps that ask for "Documents" get `~/user/documents`. |
| What the app sees as home | `HOME=/home/alice` (Flatpak keeps the real path). Inside the sandbox, that directory contains only `user/` (bind mount) and the app's own data directory, with `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME` and `XDG_STATE_HOME` pointing into it. `~/apps/<other>` and `~/config` do not exist there. |
| Extra permissions | Static changes: the app's own `~/apps/<id>/flatpak/overrides/<id>`, mirrored in `~/apps/<id>/app.toml` as the source of truth. Dynamic portal grants (camera, location, background, screenshots): the portal permission store at `~/config/xdg/data/flatpak/db`, keyed by app ID. Both are removed with the app (section 8). |

**What D26 costs, and what limits the damage.** Any installed app can read, change, encrypt or delete every document. That covers ransomware-style damage, exfiltration (61% of Flathub apps have network access, [03](03-app-model.md)) and silent corruption. Mitigations, in order of value:

1. **Snapshots of `~/user`** inside the user's own filesystem: periodic (proposed hourly, plus at app install and update), read-only, kept within a disk budget. This is the same mechanism as agent undo (05). Restoring one file or the whole folder is a Settings action.
2. **A per-app write journal.** Each Flatpak runs in its own cgroup (`app-flatpak-<id>-<n>.scope`). fanotify reports the writing process, so the desktop can record "files changed by app X" and offer "undo everything this app changed since …" **(design idea; cost to measure)**.
3. **Mass-change detection.** If one app rewrites or deletes many files quickly, freeze its cgroup and ask the user. Cheap, and stops the worst case early.
4. **Store policy and curation:** verified apps first, network access shown on install, no host escapes (Q15).
5. **Per-app tightening** for apps the user distrusts: a "files only through the picker" switch that sets `!~/user` for that app. Some apps will break; that is the user's choice.
6. **Backup** of `~/user` off the machine, later.

What none of these stop: an app with network access reading documents and sending them out. Only per-app tightening, or per-app network policy (Q17), reduces that.

### 7.2 Agents, per D23

- The agent container mounts `/home/alice/user` read-write at the same absolute path, and nothing else from the folder. Its own home, harness credentials and nested container storage live in `~/apps/<agent-manager>/envs/<env>/`, mounted at a container-only path. `~/config`, other apps' folders, `/run/user`, the session bus and the host Wayland socket are not mounted (05).
- **Extra permissions** ("this agent may read `~/apps/org.gnome.TextEditor`", "this agent may use the Wi-Fi settings") are entries in the environment's policy file, `~/apps/<agent-manager>/envs/<env>/policy.toml`. Each entry names a path, read-only or read-write, and when it was granted and by whom. envd, which runs as root, reads it and adds the mounts. Agents cannot write their own policy, because it is outside what they mount.
- Agents exist only while their user is signed in (section 1.3).

### 7.3 Keeping the root unwritable, and where XDG points for the session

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

## 8. Reset and removal, as exact operations

**Remove one app** (`org.example.App`, user signed in):

1. Stop it: `flatpak kill org.example.App`.
2. Delete `~/apps/org.example.App/`: code, private repository, overrides, exports, data, cache and state.
3. `flatpak permission-reset org.example.App` against the user's permission store: portal grants and document-portal entries.
4. Delete the files keyed by the app ID that the desktop generated: `~/config/xdg/config/autostart/org.example.App.desktop` (Background portal), `~/config/xdg/data/applications/org.example.App*` (DynamicLauncher), notification and default-app entries in `~/config/desktop/`.
5. The machine cache collector drops any runtime no signed-in user references and that has passed its idle period (section 4.4).
6. Files the app wrote into `~/user` stay: they belong to the user.

**Reset one user** (keep the account and `~/user`; done from the user's session, which signs out and does it on the way out, or by an admin while the user is signed out with the user's password):

1. Sign the user out. Stop their agents and environments.
2. With the folder activated by homed, delete the `apps` and `config` subvolumes and recreate them empty, owned by the user.
3. Remove the user's entries from `@signin`. Restart bluetoothd if a sign-in device was removed.
4. Leave `~/user` and its snapshots, the account record, the password and the avatar.
5. At the next sign-in: a fresh keyring is created from the password (old saved passwords are gone; warn), and the desktop starts with default settings. Apps are gone. Their runtimes in the machine cache are collected later.

Open (Q31): whether reset also deletes `~/user` snapshots. Proposed: no.

**Remove a user** (admin, user signed out):

1. Stop anything of theirs still running. A user who is signed in is signed out first.
2. Erase the LUKS2 keyslots of `/home/<user>.home` (`cryptsetup luksErase`), so freed blocks cannot be decrypted later even with the outer key. Then `homectl remove <user>`, which deletes the image, the host record copy and the blob directory. Whether `homectl remove` already erases the header is **(unverified)**; the explicit erase makes it not matter.
3. Remove their `@signin` entries.
4. Nothing else at machine level refers to them. Subordinate ID ranges are derived. The cache collector handles runtimes.

**Factory reset the machine:**

1. Requested from the sign-in screen (physical presence) or by an admin. Confirmed again after the reboot.
2. `systemd-factory-reset request` sets the request EFI variable. On the next boot, `factory-reset-now.target` runs in the initrd: `systemd-repart` erases and re-creates the data partition (marked `FactoryReset=yes`), and `systemd-tpm2-clear` asks the firmware to clear the TPM ([FACTORY_RESET](https://systemd.io/FACTORY_RESET), [systemd-factory-reset(8)](https://man7.org/linux/man-pages/man8/systemd-factory-reset.8.html)).
3. The TPM clear destroys the outer volume key, the machine signing key and the derivation key behind the machine ID and hostname. Every user image is unreadable even if blocks survive (crypto-erase). The OS image, the Secure Boot keys and our enrolled signing key are untouched.
4. First-boot setup creates the first (admin) account.

## 9. The flat variant versus the `user/` level (Q44)

The owner first sketched `documents/` and `downloads/` directly beside `apps/` and `config/`.

| | Flat: `~/documents`, `~/downloads`, … beside `apps`, `config` | One level down: `~/user/…` |
| --- | --- | --- |
| Read-only root | Only works if the set of user folders is fixed. A user who wants `~/projects` must be allowed to write the root, which lets anything create entries next to `apps` and `config`. | Root fixed at three entries. Users create anything inside `user/`. |
| App and agent access | "Everything except `apps` and `config`": either mount the root and mask two folders, or enumerate every user folder and keep the list current | One bind mount: `~/user` |
| Snapshots, quota, backup, reset | One subvolume per user folder, or a root subvolume with `apps`/`config` carved out | One subvolume, one snapshot, one quota, one backup set. Reset = delete the two siblings. |
| Future system folders | Collide with user-chosen names | Room for them at the root |
| Cost | Shorter paths | One more path segment (`/home/alice/user/documents`). The file manager shows `user/` as "Home", so users see the same thing as the flat layout. |

The extra level turns every rule in this document into "exactly this one folder". The owner's own "nothing can write to the root" rule effectively requires it.

## 10. Prior art, updated for this model

| System | What it does | Learn | Avoid |
| --- | --- | --- | --- |
| **Android** | File-based encryption with "device encrypted" storage, available at boot, and "credential encrypted" storage, available after the user's first unlock ([Direct Boot](https://developer.android.com/privacy-and-security/direct-boot)). Secondary users each have their own credential-encrypted storage. [Resume on Reboot](https://source.android.com/docs/core/ota/resume-on-reboot) unlocks once after an update. | The closest match to this model: our outer TPM-only volume is "device encrypted", each user folder is "credential encrypted". Resume on Reboot is the pattern for section 4.5. | Per-file encryption complexity; btrfs has no fscrypt yet. |
| **macOS FileVault** | One volume key, unwrapped at boot by any enabled user's password, then that user is signed in; users separated by permissions ([Apple](https://support.apple.com/guide/security/volume-encryption-with-filevault-sec4c6dc1b6e/web)). Bluetooth at the prompt is unreliable for third-party devices. | The one-prompt experience the owner wants, which shape B also gives. | One key for all users (section 2). |
| **ChromeOS** | Verified rootfs; per-user "cryptohome" vaults unlocked at sign-in; powerwash from the sign-in screen, performed at boot ([cryptohome](https://chromium.googlesource.com/chromiumos/platform2/+/HEAD/cryptohome/docs/architecture.md), [powerwash](https://chromium.org/chromium-os/chromiumos-design-docs/powerwash)). | Per-user vaults on a verified OS is shape B. Reset from the sign-in screen with confirmation (H5). | ChromeOS keeps device policy and Wi-Fi at machine level; we deliberately do not. |
| **iOS** | Per-app data containers deleted with the app; sealed system volume; erase by destroying the key. | Per-app folders as the unit of removal; crypto-erase for reset. | No user-visible file tree. |
| **systemd stateless, homed, factory reset** | Hermetic `/usr`, empty `/etc`, `sysusers.d`, `tmpfiles.d`; homed's self-describing homes ("the home directory is the user account"); factory reset with TPM clear since v258 ([FACTORY_RESET](https://systemd.io/FACTORY_RESET)). | Almost all of this model is configuration of existing systemd parts. | homed's machine signing key and host record copies are machine state; we treat them as a declared exception and a cache. |
| **GNOME OS** | Image-based, BuildStream-built, systemd-sysupdate, `/etc` as a confext; homed integration still pending in 2026 ([Vovk](https://blogs.gnome.org/adrianvovk/2026/02/18/gnome-os-hackfest-fosdem-2026/)). | The nearest living desktop attempting homed; watch its integration work. | Do not tie our first release to homed maturity without the proof. |
| **NixOS impermanence** | Root wiped at boot; persisted paths declared ([impermanence](https://github.com/nix-community/impermanence)). | The allowlist discipline, now with an even shorter list. | Opt-in and user-configured; we ship and test the list. |

## 11. Risks and mitigations

| Risk | Mitigation |
| --- | --- |
| homed's assumptions (home root ownership, `.identity`, suspend locking) conflict with the read-only root or with keeping agents running through suspend | Proof experiment first. Fallback: our own account service (section 6.1). |
| Loop-file LUKS on btrfs performs poorly (copy-on-write twice, double encryption) | Mark the image NOCOW; measure; fscrypt on btrfs when it lands; drop the outer layer if the measured cost is high and the caches are integrity-checked |
| A forgotten password loses everything for that user | Recovery key generated at account creation and shown once; optional FIDO2 key; say so plainly at setup |
| Users expect Wi-Fi on the sign-in screen (for example a captive network or a network account) | Wired DHCP allowed before sign-in (owner question); explain "network starts when you sign in" |
| Bluetooth restarts disturb the other signed-in user | Rare in practice; upstream BlueZ import API |
| An app damages `~/user` (D26) | Snapshots, per-app write journal, mass-change freeze, curation (section 7.1) |
| A VPN leaks the other user's traffic or hides it | UI disclosure in v1; per-user routing later |
| The shared runtime cache is tampered with offline | Outer TPM-encrypted volume; OSTree verification on deploy; optionally fs-verity on cache objects |
| Garbage collection deletes a signed-out user's runtime | Idle period; re-download at sign-in before launch; never delete while referenced by a signed-in user |
| A service writes undeclared state | CI drift report on the tmpfs `/etc` and `/var` after a scripted run, as before |
| Volatile logs make post-reboot debugging hard | Debug image or opt-in capped persistent journal in `@cache` |
| No TPM present | Fallbacks: firmware UUID for the machine ID, an unsealed signing key, no outer volume encryption; disclosed in setup |

## 12. Proof experiment

Goal: show that per-user homed LUKS folders with the three-entry read-only root, in-memory NetworkManager profiles, and a shared runtime cache work on our image, and measure the costs. Run in QEMU with swtpm (D14), on aarch64 first.

1. Image: freedesktop-sdk plus homed, NetworkManager with wpa_supplicant, BlueZ and Flatpak, with `/etc` and `/var` on tmpfs and the allowlist above. Data partition with TPM-only LUKS2 and btrfs.
2. Create two users with `homectl create --storage=luks --fs-type=btrfs`. Make the root root-owned and read-only, with the `apps`, `config` and `user` subvolumes. Record exactly what homed writes to the root and to `/var/lib/systemd/home`, and whether activation fights the ownership.
3. Delete `/var/lib/systemd/home/*` and `/var/cache/systemd/home/*` except the signing key. Reboot. Check that homed rediscovers both homes, that the greeter list can be rebuilt, and what `homectl adopt` needs.
4. Sign in as Alice. Push a Wi-Fi profile in memory (mac80211_hwsim) with `permissions=user:alice` and agent-owned secrets. Check that `/etc` and `/var/lib/NetworkManager` contain nothing persistent. Sign Bob in, switch, sign Alice out: time the disconnect and Bob's autoconnect.
5. Suspend and resume with homed. Record whether homes lock and whether that can be turned off per user.
6. Flatpak: runtimes in the system installation on `@cache`; one app per user in per-app user installations; the global override `~/user;!home;!host`. Confirm the app sees only `~/user` and its data, and that no runtime is downloaded twice.
7. Measure: sign-in time; sequential and random I/O on the inner btrfs versus the outer volume; memory for two signed-in sessions; disk use per user with and without the shared cache.
8. Test a temporary second password for "restart and resume" on a LUKS home.
9. Run the reset and remove operations from section 8, then search the data partition for the removed user's name and app IDs.

Success: steps 2 to 6 work without patching homed or NetworkManager (or with patches small enough to carry); nothing persistent outside `@homes`, `@cache` and `@signin`; I/O cost within 20% of the outer volume (proposed threshold).

## 13. Questions only the owner can answer

1. **Per-user encryption (shape B) over the FileVault shape (A):** agreed? Both give one password after power-on. B separates users cryptographically and keeps the prompt in our real sign-in screen.
2. **H1, Bluetooth keyboards at the sign-in screen:** accept a declared machine-level "sign-in devices" list, owned per user? Or require a wired or built-in keyboard after a reboot?
3. **H5, administration:** first account is admin; admins add and remove users and change the update channel; any signed-in user can install updates; anyone at the sign-in screen can factory-reset, with confirmation. Agreed?
4. **Q14, shared caches:** is a machine-level, read-only, deletable cache of public runtimes and container images acceptable? Without it, each user stores roughly 2 to 5 GB of runtimes, plus agent images.
5. **Agents after reboot:** is a one-time "restart and resume" for OS updates wanted, knowing it means a short window where a user's folder unlocks without their password?
6. **Wired network before sign-in:** may plain DHCP on Ethernet come up before anyone signs in? It stores nothing, but it is "network before a user".
7. **The outer TPM-only layer** on the data partition: keep it (protects caches and the sign-in list against offline reading and tampering; costs double encryption of user data), or drop it?
8. **Two users and one network:** strict (Alice's network goes when she signs out) or handover with Alice's consent?
9. **Hibernation:** acceptable to drop it in v1?
10. **Logs:** volatile by default, with a persistent journal only in the debug image or as an opt-in?
11. **Literal "exactly three":** are homed's hidden, system-owned `.identity` files in the root acceptable, or is that a reason to write our own account service?
12. **Q31 items still open:** whether a user reset deletes `~/user` snapshots, and whether `apps` and `config` show in the file manager.
