# 04. State model: users, filesystem layout, statelessness

Status: **Proposed, awaiting owner decision.** Nothing here is decided. Related open questions: Q2 (single or multi-user), Q6 (machine-wide and pre-login state), Q7 (agent access). Written 2026-12-10.

## Summary

**Recommendation.**

1. **User model: one owner plus optional extra users (design b), built on ordinary Unix accounts.** The whole data partition is encrypted and unlocked once at boot by the TPM plus a PIN, the way macOS FileVault or a phone works. The owner is then logged in automatically. Extra users and an ephemeral guest are optional. They are separated by file permissions, not by separate encryption keys. Strictly single-user (a) saves little and closes doors. Conventional per-user encrypted homes (c) break pre-login state, background agents and auto-login, and the main Linux implementation of them (systemd-homed) is still the item blocking GNOME OS's stable release.
2. **"~/config" is a view, not a writable folder that holds system state.** Settings that belong to the whole machine (Wi-Fi, Bluetooth pairings, accounts, time zone, printers) live in a root-owned machine config store on the same encrypted volume. They are shown under `~/config/system` and changed only through the settings service. Per-user settings live in `~/config` itself. This keeps the user-facing promise that everything mutable is in three places and that deleting config and apps gives an as-new machine. It also avoids two real problems: system services need some of this before any user exists or logs in, and agents with full read-write access to `~` must not be able to rewrite system configuration or read Wi-Fi passwords.
3. **The rest of the filesystem is stateless by allowlist.** `/usr` is a verified, read-only image. `/etc` and the root filesystem are rebuilt in memory at every boot. A short, declared list of paths is persisted, by bind mount, into either the machine config store (things the user chose) or a disposable state store (logs, caches, timer stamps). Anything a service writes outside the list disappears at reboot, and CI reports it as drift. This is the NixOS "impermanence" pattern applied to an image-based OS, and it is what makes "reset" testable.
4. **Two reset levels.** *Reset settings and apps* deletes the machine config store, the per-user `config/` and `apps/` folders, and all caches, and keeps user files. *Factory reset* uses systemd's built-in factory reset (added in systemd 258) to erase and re-create the data partition and clear the TPM.

**What would flip it.**

- If the device must be shared by people who need cryptographic separation from each other and from the owner (families on one laptop, managed fleets, compliance), switch to design (c) with per-user encrypted homes. Accept that most machine state then cannot live in anyone's home.
- If the owner prefers the literal wording "system config lives in `~/config`" over the security point above, system config can physically live in the owner's home. Agents would then need a mount that hides `~/config`, and system services would need to read a user-owned folder at boot. This document argues against it.
- If btrfs gains per-directory encryption (fscrypt) in mainline, per-user encryption inside design (b) becomes cheap, and the gap between (b) and (c) narrows. As of December 2026 the patches are still under review ([v7 series, May 2026](https://lkml.iu.edu/hypermail/linux/kernel/2605.1/09933.html); [Phoronix, Linux 7.3 fscrypt cleanup](https://phoronix.com/news/Linux-7.3-FSCRYPT)).

## Terms used

- **Immutable base, image-based OS:** the OS is shipped as one whole, read-only filesystem image (here an OCI image turned into a disk image). It is updated by swapping images, not by changing files in place.
- **`/usr` merge and hermetic `/usr`:** all vendor files live under `/usr`. `/etc` and `/var` start empty and are built from `/usr` at boot. See Lennart Poettering's ["Stateless systems"](https://0pointer.net/blog/projects/stateless.html).
- **dm-verity:** kernel feature that checks every block read from a read-only partition against a signed hash tree.
- **composefs:** a way to mount a read-only filesystem image whose file contents are verified with fs-verity (per-file hashes). bootc uses it as the backend of its "sealed" images.
- **UKI (Unified Kernel Image):** kernel, initrd and kernel command line in one signed EFI binary.
- **TPM (Trusted Platform Module):** a chip that can hold a disk key and release it only if the measured boot chain matches a policy (PCR values). "TPM plus PIN" also requires a short PIN, which the TPM rate-limits.
- **LUKS2:** the standard Linux disk encryption format.
- **systemd-homed:** systemd service that manages a user's home as a self-contained, optionally encrypted unit that also carries the user's account record.
- **btrfs subvolume:** an independently snapshottable directory tree inside a btrfs filesystem. A snapshot is a near-instant copy-on-write copy.
- **Pre-login state:** anything a system service needs before a user logs in, for example to show the login screen, use a Bluetooth keyboard, join Wi-Fi or install updates overnight.

## 1. Inventory of mutable state

A real Linux desktop accumulates the state below. "Pre-login" and "machine-wide" are the two properties that strain the "everything in `~/config`" rule. Each item gets a proposed home using these four stores, detailed in section 6:

- **MC** (machine config): the machine config store. Root-owned, persistent, shown to the owner as `~/config/system`, wiped by "reset settings".
- **MS** (machine state): disposable machine state such as logs and timer stamps. Persistent across reboots, never needed for correctness, wiped by any reset.
- **UC**, **UA**, **UF**: per-user `~/config`, `~/apps/<app>`, and user files.
- **IMG**: shipped in the read-only image, so it is not state at all.
- **HW**: state held outside the disk, in firmware variables (NVRAM) or in the TPM.

| Item | Where it lives on a conventional distro | Pre-login? | Machine-wide? | Proposed home | Notes |
| --- | --- | --- | --- | --- | --- |
| Machine ID | `/etc/machine-id` | **Yes**, early boot | **Yes** | MC (generated at first boot) | The journal, D-Bus and DHCP identifiers depend on it. A reset must regenerate it so the reset machine is a new machine. |
| SSH host keys | `/etc/ssh/ssh_host_*` | Yes, if sshd runs | **Yes** | MC, generated on first use | Probably only in the debug image (Q10). Secret. |
| System users and groups (daemons) | `/etc/passwd`, `/etc/group` | Yes | Yes | IMG, declared through `sysusers.d` and recreated at every boot | Not state if declared. |
| Human user accounts, password hashes, groups | `/etc/passwd`, `/etc/shadow`; or homed records | **Yes** (the login screen needs the user list) | **Yes** | MC (userdb records) | The reset semantics matter. See section 3. |
| User avatar and display name shown at login | `/var/lib/AccountsService` | **Yes** | Yes | MC | Often forgotten. |
| Fingerprint enrollments | `/var/lib/fprint` | **Yes** | Yes (per user, held by a system daemon) | MC | Biometric data. Wipe on reset. |
| Wi-Fi networks and passwords, wired 802.1X | `/etc/NetworkManager/system-connections/` | **Yes** (network at the login screen, overnight updates, background agents after reboot) | **Yes** | MC, secrets root-only | NetworkManager can store secrets per user in the user's keyring instead, but then the network only comes up after login. |
| VPN profiles and credentials | Same folder, or per-user keyring | Usually no | Usually per user | UC for personal VPNs; MC only for "always-on" VPNs | |
| Bluetooth pairings and link keys | `/var/lib/bluetooth/<adapter>/<device>/` | **Yes** (Bluetooth keyboard and mouse at the login screen and at the disk PIN) | **Yes** | MC | Caution: the disk PIN is entered in the initrd, before bluetoothd runs. A Bluetooth-only keyboard cannot type it. Same as every TPM+PIN design. |
| Time zone | `/etc/localtime` | Yes | Yes | MC | A per-user override is possible but rarely worth it. |
| System locale, console keymap, login-screen keyboard layout | `/etc/locale.conf`, `/etc/vconsole.conf` | **Yes** | Yes | MC | Per-user locale goes in UC. |
| Hostname | `/etc/hostname` | Yes | Yes | MC | |
| Clock state (NTP) | `/var/lib/systemd/timesync/clock` | Yes | Yes | MS | |
| Printers and queues | `/etc/cups/` | No | Yes | MC | Driverless IPP printing keeps this small. Print jobs go to MS. |
| Display layout (resolution, scale, arrangement) | Per user (for example `~/.config/monitors.xml`); the login screen keeps a copy | The login screen wants it | Per user, plus a machine default | UC; the owner's layout is copied to MC for the login screen | Our compositor owns this format. |
| Backlight and rfkill state | `/var/lib/systemd/backlight`, `/var/lib/systemd/rfkill` | Yes | Yes | MS | Restored at boot. Harmless to lose. |
| Color profiles | `/var/lib/colord` | No | Yes | MC | |
| Firmware update history and metadata | `/var/lib/fwupd`, `/var/cache/fwupd` | No | Yes | MS | |
| Secure Boot keys (db, dbx, MOK), boot order | UEFI NVRAM | **Yes** | **Yes** | HW | A reset must leave the shipped keys in place. Our own signing keys are enrolled once and never changed by a reset. |
| TPM-sealed disk key, PCR policy | LUKS2 header tokens; TPM NV indexes; `/var/lib/systemd/pcrlock.json` if pcrlock is used | **Yes**, before anything else | **Yes** | HW, plus the LUKS header on disk | The factory reset clears the TPM ([systemd FACTORY_RESET](https://systemd.io/FACTORY_RESET)). |
| Encrypted system credentials | `/etc/credstore.encrypted` (systemd-creds) | Yes | Yes | MC | A good place for machine secrets that must be bound to this TPM. |
| Logs (journal) | `/var/log/journal` | No | Yes | MS, size-capped | Contains user activity. Wiped by both resets. |
| Crash dumps | `/var/lib/systemd/coredump` | No | Yes, but the contents are user memory | MS, short retention | Core dumps of user processes can contain secrets. Keep them few and short-lived. |
| systemd unit enablement | Symlinks in `/etc/systemd/system` | Yes | Yes | IMG (presets) | Users do not enable system units. Presets in the image decide. |
| systemd runtime state: persistent timer stamps, random seed | `/var/lib/systemd/timers`, `/var/lib/systemd/random-seed` | Yes | Yes | MS | |
| User systemd units | `~/.config/systemd/user` | No | No | UC, written only by the system (app autostart) | Hand-written units come from dev containers, not the host. |
| OS image and update state: A/B slots, boot counting, pinned or rollback image | ESP, `/sysroot` or bootc storage, `/var/lib/...` | **Yes** | **Yes** | Outside the data volume: on the ESP and OS partitions | Not wiped by "reset settings". The update channel choice is in MC. |
| App runtimes and app images (Flatpak runtimes or OCI layers) | `/var/lib/flatpak` or `~/.local/share/flatpak` | No | Shared by all users | A machine app store outside `~`, reference-counted | Re-downloadable, so cache-like. `~/apps/<app>` holds data only (see [03-app-model.md](03-app-model.md)). |
| Per-app data and settings | `~/.var/app/<id>` (Flatpak) or scattered dotfiles | No | No | UA: `~/apps/<id>/` | The vision's iOS-style container. |
| App permission grants (portals, camera, location, background) | `~/.local/share/flatpak/db` and similar | No | No | `~/apps/<id>/.grants` or UC, keyed by app ID | Must be removable per app. |
| Caches | `~/.cache`, `/var/cache` | No | Both | Separate cache subvolume, outside snapshots and backups | Deletable at any time. |
| Fonts | System: in the image. User: `~/.local/share/fonts` | Login screen: system fonts only | Both | IMG; user-installed fonts in UC (`~/config/fonts`) | The fontconfig cache goes in the cache. |
| Keyrings and secrets (Secret Service) | `~/.local/share/keyrings` | No | No | UC (`~/config/secrets`) | **Unlock problem:** today the keyring is unlocked by the login password through PAM. With auto-login after the disk PIN there is no login password. See section 2. |
| Container images and layers (dev and agent environments) | `~/.local/share/containers/storage` (rootless Podman), `/var/lib/containers` | No; yes if agents resume before login | Per user, very large | A per-user containers subvolume, outside `~`'s visible tree and outside snapshots | Cache-like: images can be pulled again. Must not inflate snapshots or backups. |
| Container volumes and environment homes | Same | No | Per user | `~/apps/<env-manager>/envs/<env>/` or a dedicated environments subvolume | Not cache. This is work in progress. See [05-agent-runtime.md](05-agent-runtime.md). |
| Agent transcripts, harness configs, agent credentials | `~/.claude`, `~/.codex`, `~/.gemini` and keyrings | No (unless agents resume before login) | Per user | Inside each environment's home, under the agent manager's app folder | Credentials should not sit in the shared user-files tree that every agent can read. |

What the table shows:

- About a dozen items are needed before login and belong to the machine, not to a user: accounts, network, Bluetooth, locale and keymap, time zone, hostname, machine ID, avatars, fingerprints, disk-unlock material and update state. None of them can live in a per-user home that is locked until login. All of them are too sensitive to live in a folder that agents can write to.
- Several "per-user" items are actually held by system daemons (fingerprints, avatars, Bluetooth). They follow the daemon, not the user.
- The largest items by size (container storage, app runtimes, caches) are cache-like. They must stay out of snapshots, backups and the visible `~`, or the "one tidy folder" story turns into "one 200 GB folder".

## 2. Single-user or multi-user

Q2 is open. The owner says "mostly single user" and is skeptical of 100% single user. Three realistic designs:

### (a) Strictly single-user, phone style

There is one human account. The data partition is the home. It is unlocked at boot by the TPM (optionally plus a PIN), and the user lands on the desktop. A lock screen protects the running session. This is the phone model: on Android, data is split into "device encrypted" storage, available at boot, and "credential encrypted" storage, available only after the first unlock ([Android Direct Boot](https://developer.android.com/privacy-and-security/direct-boot)).

- `~/config` and pre-login state: the simplest case. There is only one user, so machine config can be treated as that user's config. It must still be root-owned and kept out of agents' reach (see section 4).
- Encryption and unlock: one LUKS2 volume, TPM-sealed key, optional PIN, recovery key.
- "Reset to clean": wipe the data volume, or wipe config and apps and keep files.
- Complexity: lowest.
- What users lose: there is no way to lend the machine without handing over everything, no guest session, and no clean way to test as a second user (useful for developers of this OS). Many apps assume a Unix user other than root anyway, so a "user account" still exists under the hood. The real saving is UI, not plumbing.

### (b) One owner, optional extra users and a guest

The machine has an owner, created at first boot, who administers it. The data partition is encrypted and unlocked once at boot (TPM plus PIN, the PIN being the owner's or any enrolled user's, as with macOS FileVault). Extra users are ordinary Unix accounts with their own home subvolume. A guest account gets a throw-away home, deleted at logout.

- `~/config` and pre-login state: machine config is a separate root-owned store, available as soon as the disk is unlocked. Each user's `~/config` holds only their own settings. The owner sees and edits machine settings, shown as `~/config/system`. Other users see them read-only, or not at all.
- Encryption and unlock: one disk key. Extra users are protected from each other by file permissions and by the OS, not by separate keys. If the machine is stolen while powered off, everything is protected by the disk encryption. If it is stolen while running, or if the owner turns malicious, the extra users have no cryptographic protection. This is the same trade-off as FileVault on a shared Mac.
- Optional upgrade path: a specific extra user can get an encrypted home of their own (systemd-homed with a LUKS image file inside the data volume). This gives real per-user encryption for the user who needs it, at the cost of that user's home being unavailable before their login.
- "Reset to clean": as in (a), plus "remove user", which deletes the user's account record and home subvolume.
- Complexity: moderate. User switching in the compositor, per-user agent managers and per-user container storage add work, but no exotic machinery.
- What users lose compared with (c): cryptographic separation between people on the same machine.

### (c) Conventional multi-user, per-user encrypted homes

Every user has an encrypted home (systemd-homed, LUKS2 or fscrypt backend) unlocked by their own password at login. The disk may or may not also be encrypted as a whole.

- `~/config` and pre-login state: this design forces the issue. A user's home is unreadable until they log in, so everything in the pre-login column of section 1 must live outside every home. "System config in `~/config`" becomes false in practice.
- Encryption and unlock: the user's password unlocks their home at login. Auto-login is impossible for encrypted homes. Background work after a reboot (agents resuming, syncing) cannot touch the home until the user logs in. homed can also lock a home on suspend. Unless that is configured off, a sleeping laptop freezes every agent working in that home.
- "Reset to clean": per-user removal is clean (delete one image or directory). Machine reset still needs a separate mechanism.
- Complexity: highest. homed still has integration gaps. GNOME OS, the most homed-forward desktop, reports that its stable release is waiting on homed integration ([GNOME Discourse, 2026](https://discourse.gnome.org/t/gnome-os-stable-version-for-daily-use/34347); reported, not independently verified). Using a LUKS home inside an already encrypted disk means double encryption.
- What users gain: real per-person confidentiality, portable homes (a homed home carries its own user record and can move between machines).

### Comparison

| | (a) Single-user | (b) Owner plus optional users | (c) Per-user encrypted homes |
| --- | --- | --- | --- |
| Pre-login state | Trivial | Separate machine config store, available at boot | Must be outside all homes; available at boot only if the disk is separately unlocked |
| Prompts at boot | One PIN, or none | One PIN, then auto-login of the owner (optional) | Disk unlock (if any), then the user password; no auto-login |
| Agents after a reboot | Can resume at once | Can resume at once | Wait for the user's login |
| Separation between people | None | Permissions only; optional homed for one user | Cryptographic |
| Reset settings and apps, keep files | Easy | Easy (per user and per machine) | Easy per user; separate machine reset |
| Effort | Low | Medium | High |
| Upgrade path | Hard to add users later without redesign | Can add per-user encryption later (homed per user, or fscrypt when btrfs gets it) | |

### Recommendation

Design (b). It costs little more than (a). It keeps the phone-like "unlock once and everything works" flow that a mostly single-user device wants, and it leaves room for a second person, a guest, and per-user encryption later.

Two open points inside (b):

- **One prompt or two.** With TPM plus PIN at boot and automatic owner login, there is one prompt. The weak point is the Secret Service keyring, which normally derives its key from the login password. Options: seal the keyring key to the TPM through systemd credentials, or pass the disk PIN through to the session. The first is simpler and standard. Both need validation (see the proof experiment).
- **TPM only, no PIN.** This is the most convenient option, and it is the ChromeOS and Windows BitLocker default. A stolen powered-off laptop then boots to the lock screen, and the protection rests on the OS's integrity and on the lock screen. Recommended only as an opt-in. TPM plus PIN is supported by `systemd-cryptenroll` ([man page](https://man.archlinux.org/man/core/systemd/systemd-cryptenroll.1.en)). Binding the key to a signed policy for our UKIs (systemd-measure, PCR 11) lets OS updates proceed without re-enrolling ([systemd-measure](https://www.freedesktop.org/software/systemd/man/latest/systemd-measure.html)). Combining signed PCR policies with pcrlock had limits as of 2024 ([systemd-devel thread](https://lists.freedesktop.org/archives/systemd-devel/2024-May/050317.html)); current status is unverified.

## 3. Making the rest of the filesystem stateless

### What each top-level directory becomes

| Path | Becomes | Mechanism |
| --- | --- | --- |
| `/usr` (and `/opt` if used) | Read-only, verified OS image | dm-verity partition (A/B), or composefs with fs-verity (bootc "sealed" images). bootc's composefs backend is still marked experimental ([bootc composefs docs](https://bootc-dev.github.io/bootc/experimental-composefs.html)). Fedora has published test builds of sealed Atomic desktops ([April 2026](https://planet.kde.org/siosms-blog-2026-04-27-sealed-fedora-atomic-desktop-bootable-container-images/)). |
| `/` (root) | tmpfs, or a read-only image with a tmpfs overlay | `systemd.volatile=yes`, or bootc `root.transient` ([bootc filesystem docs](https://bootc.dev/bootc/bootc-filesystem.7.html)) |
| `/etc` | Rebuilt at every boot from `/usr/share/factory/etc` and the image's defaults, plus allowlisted bind mounts from MC | tmpfs and `systemd-tmpfiles` (`C` lines copy factory trees in). bootc offers `etc.transient` for the same purpose. Its docs call it "a great way to reduce the amount of possible state drift". |
| `/var` | tmpfs, plus allowlisted bind mounts: `/var/lib/<x>` from MC or MS, `/var/log` and `/var/cache` from MS | systemd `StateDirectory=`, `LogsDirectory=`, `CacheDirectory=` per service; `tmpfiles.d` to pre-create directories |
| `/home` | The data volume: per-user homes | btrfs subvolumes |
| `/srv`, `/mnt`, `/media` | Empty, or runtime mount points only | |

This is the "stateless system" design systemd has pursued since 2014 ([0pointer.net](https://0pointer.net/blog/projects/stateless.html)): vendor data only in `/usr`; system users declared in `sysusers.d`; unit enablement from presets on an empty `/etc`; and `ConditionNeedsUpdate=` to run migrations once after an update.

**Persist by allowlist, not by overlay.** There are two ways to keep `/etc` changes:

- **Overlay** (an upper directory on disk that captures every write). This is what OSTree's three-way merge does, along with Vanilla OS-style designs and others. It is convenient, but it accumulates whatever any service writes. It turns into the "small files scattered around" the vision wants to avoid, and nobody can tell which of those files matter.
- **Allowlist** (tmpfs plus explicit bind mounts of specific files and directories). This is the NixOS [impermanence](https://github.com/nix-community/impermanence) pattern. Every persisted path is declared in the image, and each one is assigned to MC or MS. Anything else vanishes at reboot.

Recommendation: the allowlist. It turns "is the machine clean?" from a judgment call into a property of the image: the list is the full definition of what state can exist.

### Services that insist on writing

In order of preference:

1. **Declare it.** Most daemons already support systemd's `StateDirectory=`, `ConfigurationDirectory=` or a path option. Point them at the allowlisted location.
2. **Symlink or bind mount in the image.** For example `/etc/NetworkManager/system-connections`, bound from `MC/network/`.
3. **Use systemd credentials** for secrets that services read at start (`LoadCredentialEncrypted=`).
4. **Use a confext** (a systemd configuration extension image) for admin or debug configuration that must be layered onto `/etc` without becoming state.
5. **Patch upstream** where a daemon hard-codes paths or rewrites its own config files.
6. **Accept volatility** where losing the data is harmless. It is rebuilt next boot.

CI must catch the rest. After the boot-and-exercise tests, compare the writable filesystems against the allowlist and fail the build on new, undeclared writes. This "drift report" is the single most valuable test for this pillar.

### OS updates and rollbacks

- The OS image is swapped atomically: A/B partitions with systemd-sysupdate, or a bootc deployment. Boot counting rolls back automatically if the new image fails to boot.
- **State compatibility is the hard part.** A newer daemon can migrate its state (for example a NetworkManager or BlueZ format) to something the older image cannot read after a rollback. Proposal: take a btrfs snapshot of the MC subvolume before each update and tag it with the image version. Rolling back the OS also rolls back MC to that snapshot, and the user is told which settings changes since the update were reverted. MS is simply discarded on rollback. User files and `~/apps` are never rolled back with the OS.
- Migrations run once per update, through `ConditionNeedsUpdate=/etc` or `/var` units.
- bootc's `/var` is "seeded once" at install, and later image changes to `/var` are not applied ([bootc docs](https://bootc.dev/bootc/bootc-filesystem.7.html)). With the allowlist design this stops mattering, because `/var` content comes from tmpfiles at every boot.

### "Reset settings and apps" (keep files)

1. Request it from Settings (owner only). The machine reboots into a reset target in the initrd. This is the same pattern as ChromeOS powerwash, which performs the wipe at boot time ([ChromeOS powerwash design](https://chromium.org/chromium-os/chromiumos-design-docs/powerwash)).
2. Delete the MC and MS subvolumes, every user's `config/` and `apps/` subvolumes, the cache and container-storage subvolumes, and the app image store.
3. Keep each user's files subvolume, and keep a minimal record of which user files belong to which uid. Accounts themselves are config, so they are deleted.
4. Boot into first-boot setup. The person creates the owner account again (`homectl firstboot`-style prompting exists in systemd since v256: [systemd-homed-firstboot](https://www.freedesktop.org/software/systemd/man/devel/systemd-homed-firstboot.service.html)) and is offered to adopt each orphaned files subvolume.

Open choice: should "reset settings" keep user accounts? Keeping them is friendlier. Deleting them is cleaner and closer to "as-new". This document leans to deleting accounts but keeping files for adoption.

### Factory reset (erase everything)

Use systemd's factory-reset machinery (v258 and later): `systemd-factory-reset request` sets an EFI variable. On the next boot `factory-reset-now.target` runs in the initrd. `systemd-repart` erases and re-creates partitions marked `FactoryReset=yes`, and `systemd-tpm2-clear` asks firmware to clear the TPM, which makes old keys useless ([systemd.io/FACTORY_RESET](https://systemd.io/FACTORY_RESET); [systemd-factory-reset(8)](https://man7.org/linux/man-pages/man8/systemd-factory-reset.8.html)). Because the data volume is encrypted, destroying its key is the actual erasure ("crypto-erase"). Overwriting blocks is not needed. The old repart `FactoryReset` EFI variable was deprecated in favor of `FactoryResetRequest`, with removal planned for v260 ([v258-rc3 notes](https://newreleases.io/project/github/systemd/systemd/release/v258-rc3)).

Lessons from ChromeOS: offer the reset from the login screen too, not only from Settings, and require confirmation after a reboot when someone is logged in, "to limit the risk of a single compromised account from being used to wipe a machine" ([powerwash design](https://chromium.org/chromium-os/chromiumos-design-docs/powerwash)). Google also warns that a powerwash does not necessarily erase every trace ([support page](https://support.google.com/chrome/a/answer/16966499)). The crypto-erase approach is what makes our claim honest.

### "Remove one app completely"

An app's footprint must be fully addressable by its app ID:

- `~/apps/<id>/` (data, settings, cache, and permission grants kept inside it, or in an index keyed by ID)
- the app image or runtime reference in the app store, removed by reference-count garbage collection
- exported desktop entries, MIME associations, autostart entries and notification settings, generated from the app's manifest at runtime rather than written as files
- keyring items, stored in a per-app collection or tagged with the app ID
- document-portal grants

Removing the app deletes `~/apps/<id>`, drops the image reference and purges every index entry with that ID. **Verification:** a CI test installs each test app, exercises it, removes it, then searches the whole data volume for the app ID and for files created during the test window outside the user-files tree. A clean result means no matches. This only works if apps cannot write outside their container. That is an app-model requirement ([03-app-model.md](03-app-model.md)), and both Flatpak and an OCI model can meet it.

## 4. How `~` looks to the user and to apps

### What the user sees

```
~/                        user files (Documents, Pictures, Projects, ...)
~/apps/<app>/             one folder per app (data the app owns)
~/config/                 personal settings (display, input, keyring, fonts, ...)
~/config/system/          machine settings view (owner: editable via Settings; others: read-only)
```

The file manager shows `apps` and `config` as special folders. The vision implies they are visible. They should be read-only in the file manager by default, because editing an app's private files by hand is how users break apps.

### What an app sees

A sandboxed app sees `~/apps/<id>/` as its `$HOME`, with the XDG variables pointing inside it:

| Variable | Points to |
| --- | --- |
| `HOME` | `~/apps/<id>/` |
| `XDG_CONFIG_HOME` | `~/apps/<id>/config` |
| `XDG_DATA_HOME` | `~/apps/<id>/data` |
| `XDG_STATE_HOME` | `~/apps/<id>/state` |
| `XDG_CACHE_HOME` | cache subvolume, `<id>/` (outside `~`; deletable) |
| `XDG_RUNTIME_DIR` | a per-app tmpfs |

This is what Flatpak already does with `~/.var/app/<id>` ([Flatpak sandbox docs](https://docs.flatpak.org/en/latest/sandbox-permissions.html)), with the location moved to `~/apps`. Because `$HOME` is redirected, apps that write dotfiles (`~/.foo`) land inside their own container automatically. User files reach the app only through portals: a file chooser that grants access to specific files, or a declared permission for a folder.

If the app model is OCI rather than Flatpak, the same mapping is done with bind mounts. Either way, the user-files tree is never the app's `$HOME`.

### Dev containers and agents

There is no host terminal (pillar 6). Shells exist only inside containers:

- **Human dev environments** mount the user's projects (by default `~/Projects`, or the folders the user picks) at the same absolute path inside the container, so paths in errors and editors match. The container has its own `$HOME` (in the environment's storage), so tools that scatter dotfiles (`.npm`, `.cargo`, `.bashrc`) stay out of the user-files tree. Selected dotfiles the user wants everywhere (git identity, shell profile) are copied from a "dotfiles" folder in `~/config/dev` at creation.
- **Agents** get the user-files tree read-write (per the vision; see Q7 and [05-agent-runtime.md](05-agent-runtime.md)). They do not get `~/apps` or `~/config`. Those hold browser cookies, keyrings, Wi-Fi passwords and every app's private data, which is exactly what credential theft and exfiltration target. "Full access to the user folder" should be read as full access to user files. This is a design proposal the owner should confirm.

That is the strongest practical reason for the split in the summary. If system config physically lived in a user-writable `~/config`, any agent could rewrite NetworkManager profiles or plant configuration that a root service later reads, so a compromised agent could escalate to root.

## 5. Prior art

| System | What it does | Learn | Avoid |
| --- | --- | --- | --- |
| **iOS** | Each app gets a data container; app data is deleted with the app; the OS volume is sealed (signed system volume); "Erase All Content and Settings" destroys the volume key. | Per-app containers as the unit of removal; crypto-erase for a fast, honest reset. | iOS's lack of a user-visible file tree; we want a real `~`. |
| **Android** | Per-app data dirs keyed by package; file-based encryption with "device encrypted" (available at boot) and "credential encrypted" (after first unlock) storage ([Direct Boot](https://developer.android.com/privacy-and-security/direct-boot)); multi-user with secondary users and a guest. | The explicit split between pre-unlock and post-unlock storage is the cleanest answer to Q6. Our MC is Android's device-encrypted storage. Secondary and guest users on an owner device are model (b). | Per-file encryption complexity; not available on btrfs yet. |
| **ChromeOS** | Verified read-only rootfs; one "stateful" partition. Parts of `/var` and `/home/chronos` sit in an encrypted blob whose key needs the TPM. Per-user "cryptohome" vaults unlocked at login. Powerwash wipes stateful at boot, keeping only install attributes and TPM blobs ([boot design](https://www.chromium.org/chromium-os/chromiumos-design-docs/boot-design); [powerwash](https://chromium.org/chromium-os/chromiumos-design-docs/powerwash); [cryptohome](https://chromium.googlesource.com/chromiumos/platform2/+/HEAD/cryptohome/docs/architecture.md)). | Machine state and user state in separate encrypted containers; reset at boot time, not from a running system; a reset that is one keypress away from the login screen. | Per-user cryptohomes force a cloud identity and complicate background work; ChromeOS is effectively model (c) with cloud-backed users. |
| **Fedora Silverblue / Atomic, bootc** | Read-only `/usr` via OSTree or composefs; `/etc` persistent with a three-way merge on update; `/var` persistent; homes under `/var/home`. bootc can make `/etc` and root transient ([bootc filesystem](https://bootc.dev/bootc/bootc-filesystem.7.html)). Sealed images with UKI, composefs and Secure Boot are in testing. | The OCI-image-to-disk pipeline fits pillar 2 directly. `etc.transient` and `root.transient` are the switches we need. | The default persistent `/etc` and `/var` accumulate state silently: the opposite of our goal. "Reset to clean" is not a first-class operation (the composefs backend does not yet implement `bootc install reset`, per [bootc-composefs(7)](https://www.mankier.com/7/bootc-composefs)). |
| **NixOS with impermanence** | Root on tmpfs, or a btrfs root rolled back to a blank snapshot at boot; persisted paths declared in configuration ([impermanence](https://github.com/nix-community/impermanence)). | The allowlist model, and the discipline it forces: you learn exactly what each service writes. | It is opt-in and per-user configured, and breaks when an undeclared path matters. We must ship the allowlist and test it in CI, not leave it to users. |
| **systemd stateless and factory-reset work** | Hermetic `/usr`, empty `/etc` on first boot, `sysusers.d`, `tmpfiles.d`, presets, `ConditionNeedsUpdate`; `systemd-repart` to create data partitions at first boot; factory reset with TPM clear since v258 ([FACTORY_RESET](https://systemd.io/FACTORY_RESET)); homed for portable homes. | This is the toolkit. Almost everything in section 3 is configuration of existing systemd parts, not new code. | homed's lock-on-suspend and login-time unlock conflict with background agents (see section 2). |
| **GNOME OS** | Image-based, built with BuildStream; moving from OSTree to systemd-sysupdate and system extensions; a safe mode added in 2026 ([Phoronix](https://phoronix.com/news/GNOME-OS-Safe-Mode)); stable release reported to be waiting on homed ([GNOME Discourse](https://discourse.gnome.org/t/gnome-os-stable-version-for-daily-use/34347)). | The closest living example of "systemd-native desktop OS". Watch its homed and TPM work. | Do not tie our first release to homed maturity. |
| **Vanilla OS (Orchid)** | ABRoot: two root partitions (A/B) built from OCI images, with a dedicated `/var` partition; user package changes are built into a local OCI image layered on the base ([ABRoot](https://www.github.com/Vanilla-OS/ABRoot)); apps via Flatpak; dev tooling in containers (Apx). | OCI images as the update unit, applied to A/B partitions; containers for CLI tools. | Local package layering is a second source of system state. Our model has no layering on the host by design. How ABRoot handles `/etc` could not be verified from its docs. |
| **macOS FileVault** | One encrypted volume unlocked at pre-boot by any enabled user's password, then that user is logged in automatically; users separated by permissions. | Exactly the unlock flow recommended for model (b). | |

## 6. Proposed layout

### Partitions

```
GPT disk
├── ESP (FAT32, ~1 GiB)           systemd-boot, signed UKIs for slots A and B
├── usr-A  (verity data + hash + signature)   OS image, read-only
├── usr-B  (verity data + hash + signature)   OS image, read-only (update target)
└── data   (LUKS2, TPM2+PIN token, recovery key; btrfs)
           created and sized by systemd-repart at first boot, FactoryReset=yes
```

Open choice: A/B partitions with dm-verity (systemd-sysupdate style), or a single partition holding a composefs/bootc image store. A/B is simpler to verify and more mature. The bootc store is closer to pillar 2's OCI-native pipeline and supports more than two versions. This depends on the base choice (Q3, [01-base-system.md](01-base-system.md)).

### Subvolumes on the data volume

```
data (btrfs, inside LUKS2)
├── @machine/config          MC: root-owned; bind-mounted into /etc and /var/lib per the allowlist
│   ├── accounts/            userdb records (users, groups), avatars, fprint
│   ├── network/             NetworkManager system connections
│   ├── bluetooth/           BlueZ pairings
│   ├── locale/  time/  hostname  machine-id
│   ├── printers/  color/
│   ├── credstore/           systemd-creds, TPM-bound
│   └── update/              channel, policy
├── @machine/config-snapshots/<os-version>   MC snapshot before each OS update
├── @machine/state           MS: journal, coredumps (capped), timer stamps, fwupd, backlight
├── @cache                   all caches (machine and per-user), never snapshotted
├── @appstore                app runtimes and images, shared, ref-counted
├── @users/<user>/files      user files  → mounted at /home/<user>
├── @users/<user>/apps       per-app containers → /home/<user>/apps
├── @users/<user>/config     personal settings → /home/<user>/config
├── @users/<user>/containers rootless container storage (images, layers); never snapshotted
├── @users/<user>/envs       dev and agent environment homes and volumes
└── @users/<user>/snapshots  read-only snapshots of files (agent undo, see 05)
```

Separate subvolumes per class make every reset a short list of `btrfs subvolume delete` operations. They also let snapshots cover user files without dragging in caches and container layers, and allow quotas per class (btrfs quota groups, with a performance cost to measure).

`~/config/system` is a read-only bind mount of a rendered, non-secret view of `@machine/config`, or a FUSE view generated by the settings service. Secrets (Wi-Fi keys, credentials) are never exposed in it.

### Open choices to call out

1. Filesystem: btrfs is the only mainline choice with subvolumes and snapshots. bcachefs left the mainline kernel in 6.18 and now ships as a DKMS module ([LWN](https://lwn.net/Articles/1040120)), so it is not a base for a shipped product. XFS or ext4 with LVM thin snapshots is the fallback.
2. A/B dm-verity or composefs image store (above).
3. Whether "reset settings" keeps accounts.
4. Whether machine config is editable as files at all (through the debug image) or only through the settings service.
5. Whether the journal is persistent (capped) or volatile. Volatile is cleaner. Persistent is needed to debug failures after a reboot.
6. Where the Secret Service key comes from under auto-login (TPM-sealed credential or the disk PIN).

## Risks and mitigations

| Risk | Mitigation |
| --- | --- |
| A service writes state outside the allowlist, and features silently break after reboot. | CI drift report after scripted exercise of every feature; fail the build on undeclared writes. |
| A rollback leaves migrated state the old image cannot read. | Snapshot MC per OS version; roll it back with the image; tell the user what was reverted. |
| A TPM policy breaks after a firmware update and the user is locked out. | A recovery key generated at setup, shown once and printable; signed PCR policies (PCR 11) instead of brittle firmware PCRs; test firmware updates in CI with swtpm. |
| An agent or compromised app modifies machine config to escalate. | MC is root-owned and only the settings service writes it; agents never mount `~/config` or `~/apps`. |
| Auto-login weakens the keyring. | Seal the keyring key to the TPM; require the PIN at boot by default. |
| Container storage fills the disk. | A separate subvolume with quota; cache-style eviction of unused images; a clear "storage" panel. |
| "Reset" is promised but leaves traces. | Crypto-erase for factory reset; per-class subvolumes for settings reset; a CI test that compares a reset machine with a fresh install by file hash. |
| Extra users assume a level of privacy they don't have in model (b). | Say so plainly in the add-user flow; offer homed encryption for that user. |

## Proof experiment

Goal: show that an image-based system with transient `/etc` and root, a declared allowlist, and per-class subvolumes runs a normal desktop session, survives update and rollback, and resets to a state identical to a fresh install.

1. Build a minimal image with mkosi or bootc (whichever Q3 favors) with GNOME or any existing compositor as a stand-in. Use a UKI, systemd-boot, verity `/usr`, a LUKS2 data partition created by systemd-repart, TPM2+PIN via swtpm. OrbStack machines do not boot custom UEFI images with a TPM, so this needs QEMU (UTM on the Mac, or a cloud VM with a vTPM). That is a tooling gap to note for Q8.
2. Configure `/` and `/etc` as tmpfs, and write the allowlist (start from the inventory table).
3. Script the exercise: create the owner, set the time zone and locale, add a Wi-Fi profile (simulated with mac80211_hwsim), pair a virtual Bluetooth device if feasible, add a printer (IPP Everywhere mock), install and remove a Flatpak, run a rootless Podman container.
4. Reboot. Check every setting persisted. Produce the drift report: files written outside the allowlist.
5. Update to a second image version that changes one daemon's state format, then roll back. Check the MC snapshot logic.
6. Run "reset settings" and "factory reset". Hash the resulting filesystem trees and compare with a fresh install (excluding machine ID and keys). Time both.

Success: an empty or explained drift report; settings persist; identical hashes after reset; reset under 30 seconds on the VM.

## Questions only the owner can answer

1. **Q2:** Is design (b), one owner with optional extra and guest users, acceptable? Or do you want per-person cryptographic separation (design c) from day one?
2. **Q6:** Are you happy for machine-wide settings to live outside your home, shown as `~/config/system`, rather than physically inside `~/config`? The main argument is that agents with full access to `~` must not be able to rewrite system configuration.
3. **Q7, as it touches this spec:** Does "agents have full access to the user folder" include `~/apps` and `~/config`? This document proposes it means user files only.
4. At boot: a PIN by default (more secure), or TPM-only unlock as the default (more convenient, ChromeOS-like)?
5. Should "reset settings and apps" keep user accounts, or delete them and offer to adopt the files?
6. Should `~/apps` and `~/config` be visible in the file manager at all?
7. Should the journal persist across reboots by default?
