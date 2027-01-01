# 20. Backup: everything that is yours, off the machine, automatically

Status: **Partly decided.** Decided: off-machine backup is a launch feature, as simple as Time Machine, built on filesystem snapshots (D100); one encrypted, deduplicating backup format (restic's) for every destination, read from the local snapshots, with an external drive and S3-compatible storage at launch (D116, 2026-12-11); retention on a backup destination tiered by age (D126, 2026-12-11). The rest is proposed; the questions left are in section 13 (Q102). Nothing is tested. This spec answers Q102. It relies on D22 and D28 (several users, each user's folder encrypted and unlocked by their password at sign-in), D25 (each folder holds exactly `apps/`, `config/` and `user/`), D34 (each user's app code and runtimes are a deletable cache inside their own folder), D35 (shared config is the hostname, Wi-Fi networks and Bluetooth devices), D36 (btrfs inside each user's folder) and D38 and D39 (continuous local history of all three folders). Local history is [09-agent-safety-snapshots.md](09-agent-safety-snapshots.md); the folder layout, shared config and resets are [04-state-model.md](04-state-model.md). See [open-questions.md](open-questions.md). Research date: 2026-12-10. Claims about outside projects carry links. Anything not checked is marked **(unverified)**.

## Summary: the recommended design on one page

**The promise.** Plug in a drive, or pick a cloud destination, once. From then on everything that is yours is backed up every hour, on its own. You can get back one file, one app's data, or your whole account on a new machine, with your password or your recovery key.

**How it works, in plain words.**

1. **What is backed up is exactly what has history.** Your files (`user/`), your apps' data (`apps/`) and your settings (`config/`), minus caches and anything you turned history off for. The OS and app code are not backed up: they are downloaded again.
2. **Each backup starts from a snapshot your machine already has.** Local history (spec 09) keeps frozen copies of your folder. Once an hour, if a destination is reachable, the newest one is copied off the machine. Because a snapshot does not change, the copy is consistent even while you keep working.
3. **The copy is made by one standard backup format, the same for every destination**: the repository format of restic, a mature open-source backup tool. It splits files into pieces, stores each piece once (deduplication: unchanged data is never sent twice), and encrypts everything before it leaves the machine. It works on a USB drive and on cloud storage alike, needs nothing special at the far end, and an interrupted backup picks up where it stopped.
4. **Every user has their own backup, encrypted with their own keys.** Several users can share one drive; none can read another's backup, and neither can the machine's administrator. Backups run for each user while that user is signed in (their folder is locked otherwise), and once more as they sign out.
5. **Three keys open your backup:** your password, a recovery key you keep on paper (the same one that opens your folder), and a hidden key on this computer so that backups run without asking. Changing your password updates the backup at the next run.
6. **Old backups are thinned** (decided, D126): every hour for 2 days, every day for 30 days, every week for a year, every month after that, and the oldest are deleted when the destination is full. Settings shows "Last backed up: 10 minutes ago" and warns you if it has been too long. There is nothing else to set.
7. **Restoring:** the file manager's "Versions" view shows one timeline that runs from local history back through the backup. "Restore this app's data to Tuesday" is one action. On a new or reset machine, first-time setup offers "Restore from a backup": connect the drive or sign in to the cloud destination, type your password, and your account comes back, after which your apps download again.
8. **Backups are checked**: a quick check after every run, a rotating full read of the stored data, and an alarm if the destination ever looks older than what this computer last wrote.

**At launch:** an external drive, and S3-compatible cloud storage. A network share and another computer at home come next (section 4).

**Why this and not btrfs send/receive.** btrfs can copy snapshots to another btrfs filesystem very efficiently, but its stream carries no encryption, cannot resume after an interruption, needs btrfs at the destination, and breaks its incremental chain in ways a user cannot fix. Using it would mean one mechanism for drives and a second for everything else. One format everywhere is simpler to explain, build and test (section 2).

## Terms used

- **Snapshot, subvolume, history area:** as in [09](09-agent-safety-snapshots.md). A snapshot is a frozen, read-only copy of a folder that costs almost nothing to make.
- **Destination:** where backups go: a drive, a network share, a cloud bucket.
- **Repository:** the folder or bucket at the destination that holds one user's backups. One per user per destination.
- **Backup point:** one complete, restorable state of a user's folder at the destination (restic calls it a snapshot; this spec says "backup point" to avoid confusion with local snapshots).
- **Deduplication:** storing identical pieces of data once, however many files or backup points contain them.
- **Master key:** the random key that actually encrypts a repository. It never leaves the machine in clear. **Key slot:** one way to unlock the master key (a password, the recovery key, the computer's key), like a LUKS2 keyslot.
- **KDF (key derivation function):** the deliberately slow computation that turns a password into a key, so that guessing passwords is expensive.
- **Incremental chain:** a series of transfers in which each one only makes sense on top of the previous one.
- **backupd:** the root system service that runs backups and restores. It may be part of envd ([05](05-agent-runtime.md), [09](09-agent-safety-snapshots.md)), which already owns snapshots; the name is a placeholder.

## 1. What is backed up and what is not

### 1.1 The rule

**What has history is backed up; what has no history is not.** Backup reads from local history snapshots, and snapshots are not recursive (a nested subvolume appears empty, [09](09-agent-safety-snapshots.md) section 1.3), so anything excluded from history is excluded from backup with no second list. One rule for the user to learn: "Turn off history for this folder" also means "not backed up", and the folder's properties say so.

| Item | Backed up? | Why |
| --- | --- | --- |
| `user/` | **Yes**, all of it | The person's files |
| `apps/<app>/data/` and `apps/<app>/app.toml` | **Yes** | Restore durable data and the record used to reinstall the app. |
| `apps/<app>/cache/` and `apps/<app>/tmp/` | **No** | Exclude these app directories automatically from history and backups ([D513](../decisions/D513-app-data-cache-and-temporary-folders.md), T756). Files regenerates thumbnails after a restore. A folder named `cache` inside app data or a person’s documents is outside this rule. |
| `config/` | **Yes**, except the three below | Settings, keyring, VPNs, fonts, the account card (name, picture, language) |
| `config/cache/` and `config/flatpak/` | No | Rebuildable caches and the user’s downloadable apps and runtimes (D34). Already excluded from history ([09](09-agent-safety-snapshots.md) section 5.4) |
| `config/machine/` (the key to the machine's shared-config area, [04](04-state-model.md) section 3.6) | No | Belongs to this machine only; useless elsewhere and a needless copy of a secret |
| `config/backup/` (this computer's backup key and backup state) | No | Belongs to this computer; a restored account gets a new one |
| Agent manager container images and nested container storage | No | Re-downloadable; already excluded from history |
| Agent environment homes (`apps/<agent-manager>/envs/<env>/`) | Yes | Part of `apps/`; the agent's own work and settings |
| Folders the user turned history off for (VM images, datasets) | No | Same rule; shown in the folder's properties |
| The OS image | No | Downloaded again; verified and identical for everyone |
| Shared config (name, language, keyboard, time zone, Wi-Fi, Bluetooth) | No (section 1.3) | |
| The answers about what an app may do (`rouge-answers`) | No | They lie in the machine area, one file a person. After a restore a reinstalled app asks again |
| Local history itself | No | Backup keeps its own, thinned history (section 6) |

### 1.2 How a restored account gets its apps back

- Each `apps/<id>/app.toml` already records the app and its permissions ([04](04-state-model.md) section 9.1). It must also record **where the app came from and which version was installed**: the remote, the ref and branch, and the commit. That is the edit to [03](03-app-model.md) (section 14).
- After a restore, the store reads every `app.toml` and installs those apps into the new, empty Flatpak installation in `config/flatpak/`, using the existing reconciliation of [03](03-app-model.md) section 4.2. Runtimes follow as dependencies. Apps are installed at their **current** version, not the backed-up one; Flatpak can install an older commit if a user asks, but that is not the default.
- The user can sign in and work while apps download. Each app's icon shows "downloading" until it is ready. An app no longer available from its source is listed as "could not be reinstalled", and its data stays in `apps/<id>/` in case it comes back.
- Container images for agents and dev environments are pulled again the first time an environment starts.
- **Cost of this choice:** after a restore, a user with many apps downloads several gigabytes (runtimes are 0.67 to 1.12 GB each, [03](03-app-model.md) section 3). The alternative, backing up `config/cache/`, would make every backup and every restore several gigabytes larger and store code that is identical for every user on earth. Not proposed.

### 1.3 Shared config

Not backed up. Each item is either asked for or cannot travel anyway:

- **Hostname:** first-time setup asks for one. A restored account does not carry a machine's name.
- **Bluetooth devices:** a pairing is tied to the machine's Bluetooth adapter address ([04](04-state-model.md) section 3.2, [Arch Wiki](https://wiki.archlinux.org/title/Bluetooth)), so restoring keys onto a new machine does not give a working pairing. Devices are paired again.
- **Wi-Fi networks:** setup needs a network before it can reach a cloud backup anyway, so the user types at least one password. The others are typed again as they are met. Saving each user's own networks into their backup is possible (owner question 6) but complicates things: shared config does not record who added a network, and a backup would then hold networks other users added.

The [04](04-state-model.md) "machine area" itself is never copied.

### 1.4 What is in the backup besides files

- The user's account card (username, real name, picture, language, keyboard layout, accessibility needs), so a restore can recreate the account as it was. Administrator status is **not** restored: on a machine that already has an administrator, a restored account is a standard user until an administrator promotes it; on a fresh machine it is the first account, which is an administrator anyway ([04](04-state-model.md) H5).
- The OS version and the version of each settings format at the time of the backup point (section 7.5).
- Ownership is stored by number but ignored on restore: everything restored is owned by the new account.

## 2. The transfer mechanism

### 2.1 Option A: btrfs send and receive of snapshots

**How it works.** `btrfs send` turns a read-only snapshot into a stream; `btrfs receive` rebuilds it on another btrfs filesystem. With a parent (`-p`) the stream holds only the differences, so each hourly backup sends only what changed, at block level, without scanning files ([btrfs docs: send/receive](https://btrfs.readthedocs.io/en/latest/Send-receive.html), [btrfs-send](https://btrfs.readthedocs.io/en/latest/btrfs-send.html)).

**Current state (December 2026).**

- **Stream versions.** Version 1 is the default. Version 2 (Linux 6.0 and btrfs-progs 6.0 on both sides) adds fallocate, file attributes, and `ENCODED_WRITE`, which lets `--compressed-data` send data still compressed as it is on disk; the receiver writes it directly if its kernel supports encoded writes ([btrfs-send](https://btrfs.readthedocs.io/en/latest/btrfs-send.html), [stream format](https://btrfs.readthedocs.io/en/latest/dev/dev-send-stream.html)). A version 3 adding fs-verity was merged in 2022 but is still gated as experimental in btrfs-progs; a 2024 test change notes that progs default to version 2 and that the maximum version was not properly gated ([patch](https://lore.kernel.org/all/0561e8a33f991fa15053054b7b089d176fde6523.1660596577.git.boris@bur.io/T/), [fstests discussion](https://patchwork.kernel.org/comment/25760304/)). Whether v3 is the default today is **(unverified)**.
- **Encryption.** The stream is not encrypted. `ENCODED_WRITE` reserves an encryption field for btrfs's own file encryption ([stream format](https://btrfs.readthedocs.io/en/latest/dev/dev-send-stream.html)), but btrfs fscrypt support is still not in mainline: the v7 series was posted in May 2026, btrfs-progs support reached v3 in July, and only generic fscrypt groundwork landed in 7.1 and 7.3 ([v7 review](https://lkml.iu.edu/2606.0/01796.html), [progs v3](https://lkml.iu.edu/2607.0/13896.html), [Phoronix on 7.3](https://phoronix.com/news/Linux-7.3-FSCRYPT)). No merge found **(unverified after August 2026)**. There is no equivalent of ZFS's raw encrypted send. So the far end must provide encryption (a LUKS-encrypted drive) or the stream must be wrapped (btrbk encrypts stream files with GnuPG; its OpenSSL mode is "very experimental", [btrbk.conf](https://man.archlinux.org/man/extra/btrbk/btrbk.conf.5.en)).
- **Resumability.** None. The man pages say nothing about resuming, and the btrfs list's answer is that an interrupted send cannot be resumed: delete the partial subvolume and start again ([linux-btrfs](https://lore.kernel.org/all/0413c2c6-5574-24f8-cdbd-a5b7e7d1a19d@mendix.com/T/)). btrbk detects such "garbled" backups by their missing `received_uuid` and deletes them ([btrbk man page](https://manpages.debian.org/buster/btrbk/btrbk.1.en.html)). For a first backup of 200 GB to the cloud over a home connection (about a day at 20 Mbit/s), any interruption restarts the whole day.
- **What breaks an incremental chain.**
  - Deleting, locally, the last snapshot that also exists at the destination. Local history thins snapshots (spec 09 section 5.1), so backup must pin its parent snapshot, and a user freeing space by deleting history can force a full resend.
  - Making a received snapshot writable, which clears or invalidates its `received_uuid`; btrfs now requires force to do so because it "could potentially break the incremental send use case" ([btrfs-subvolume](https://btrfs.readthedocs.io/en/latest/btrfs-subvolume.html)).
  - Duplicate or stray received UUIDs, and reversing the direction of transfer, the most common causes of "cannot find parent subvolume" on the list ([linux-btrfs thread](https://lore.kernel.org/linux-btrfs/9eefd0b24436350452e993dce3cf02c4f6284b71.camel@duxsco.de/), [another](https://lore.kernel.org/all/20220112113709.GX14046@twin.jikos.cz/T/)).
  - **Restoring a whole account**: the restored folder's subvolumes have new UUIDs, so the first backup after a restore is a full one.
  - When the stream is stored as files rather than received (btrbk's "raw" target, the only way to reach cloud storage), "as soon as a single incremental backup file is lost or corrupted, all later incremental backups become invalid", and old files cannot be deleted without a new full backup ([btrbk.conf](https://man.archlinux.org/man/extra/btrbk/btrbk.conf.5.en)).
- **Safety of receive.** `btrfs receive` "does not adequately check that an incremental stream is consistent"; a crafted stream can reflink arbitrary files on the receiving filesystem, so streams from untrusted sources must not be received ([btrfs-receive](https://btrfs.readthedocs.io/en/latest/btrfs-receive.html)). That matters for restore from a destination someone else controls.
- **Tools.** btrbk 0.32.7 (July 2026) is the standard btrfs backup tool; raw targets are experimental ([btrbk.conf](https://man.archlinux.org/man/extra/btrbk/btrbk.conf.5.en)). snapper now ships `snbk` (snapper-backup, 0.13.0 man page dated April 2025), which sends snapper snapshots to local or SSH targets with `--proto` and `--compressed-data` when both sides support them; its own man page warns that restoring "using btrfs send and receive is a bit tricky" ([snbk(8)](https://man.archlinux.org/man/extra/snapper/snbk.8.en), [Fedora user report](https://discussion.fedoraproject.org/t/how-i-use-snbk-for-automated-snapper-backups-with-btrfs-send-receive/198841)). Synology's Snapshot Replication does the same between Synology boxes, on btrfs only, encrypted in transit ([Synology](https://www.synology.com/en-us/dsm/feature/snapshot_replication)); whether it uses `btrfs send` internally is **(unverified)**.

**Strengths.** Fastest possible incremental: no scan, block-level, compressed data sent as is. Restoring gives a real btrfs subvolume with reflinks and extents preserved. Changes in the middle of a huge file send only the changed blocks.

**Weaknesses for us.** No encryption of its own; no resume; btrfs required at the far end, so no cloud storage except as fragile raw stream files; chains that break for reasons the user cannot see or fix; one repository per user means one LUKS container per user on a shared drive (section 2.5); receive is unsafe on untrusted data.

### 2.2 Option B: a deduplicating, encrypting backup tool reading from a snapshot

**How it works.** The tool reads the files of a read-only snapshot, cuts them into content-defined pieces, stores each new piece once, encrypted and authenticated, and records the tree as a backup point. Unchanged files are skipped by comparing metadata with the previous backup point; unchanged pieces of changed files are not stored again.

| Tool | State, December 2026 | Format and encryption | Notes |
| --- | --- | --- | --- |
| **restic** (Go) | 0.19.0 (June 2026), 0.19.1 (July) ([0.19.0](https://restic.net/blog/2026-06-09/restic-0.19.0-released/), [0.19.1](https://restic.net/blog/2026-07-05/restic-0.19.1-released/)). Used by Déjà Dup for new backups in its Flathub builds ([GNOME Discourse](https://discourse.gnome.org/t/deja-dup-backups-roadmap-restic-edition/27349)) | Documented format, versions 1 and 2 (v2 adds zstd compression). AES-256-CTR with Poly1305-AES on every file; files named by their SHA-256. Each password is a key file in `keys/` holding scrypt parameters and the encrypted master key; "a repository can have several different passwords… the password can be changed without having to re-encrypt all data" ([design](https://restic.readthedocs.io/en/latest/100_references.html)) | Backends: local folder, SFTP, REST server, S3 and other object stores, rclone. Files are never modified after writing, so several clients can share a repository. Interrupted backups resume: packs already uploaded are reused, and "restic will resume interrupted backups when they are re-run" ([FAQ](https://restic.readthedocs.io/en/latest/faq.html)); unreferenced packs from an interrupted run are harmless until pruned ([forum](https://forum.restic.net/t/does-restic-actually-resume-initial-backups/7453)) |
| **rustic** (Rust) | 0.12.0 (November 2026) ([releases](https://github.com/rustic-rs/rustic/releases)). Reads and writes restic's format; "the restic project is older and more mature than rustic" ([README](https://github.com/rustic-rs/rustic)). Its core is a library crate, `rustic_core` | Same as restic | Earlier releases called themselves beta; its 0.12.0 notes fix a chunker that "did differ from the restic chunker" and list breaking changes. Not yet the one to trust with users' only copy **(judgment)** |
| **Borg** (Python and C) | 1.4.x stable (1.4.4, March 2026; 1.4.5 listed July 2026); 2.0 still in beta (2.0.0b25, October 2026), "do not use it in production" ([borgbackup.org](https://www.borgbackup.org/releases/borg-2.0.html), [Debian tracker](https://tracker.debian.org/pkg/borgbackup2)) | Own format; 2.0 breaks compatibility repeatedly before release | Needs borg at the far end for remote repositories (SSH), no native object storage in 1.x. Pika Backup is built on it ([GNOME Apps](https://apps.gnome.org/PikaBackup/)) |
| **Kopia** (Go) | 0.23.1 (June 2026), a fix for "a rare race condition which might lead to a data loss" ([releases](https://github.com/kopia/kopia/releases)) | Envelope encryption: the password wraps a generated master key; AES-256-GCM or ChaCha20-Poly1305; no unencrypted repositories ([encryption](https://kopia.io/docs/advanced/encryption), [features](https://kopia.io/docs/features/)) | Fast in older benchmarks (2022: first backup 10 s versus restic 23 s and Borg 41 s on one data set, [backup-bench](https://github.com/deajan/backup-bench)); one password per repository; the 2026 data-loss fix argues for caution |
| **Duplicity** | Déjà Dup's original backend | Full plus incremental tar archives, GnuPG | Same full-and-chain weakness as raw btrfs streams; Déjà Dup is moving off it |

**Speed.** No benchmark newer than 2022 was found; those showed Kopia fastest, restic in between, Borg slowest on first backups, and restic using about twice Borg's memory on one test ([backup-bench](https://github.com/deajan/backup-bench), [summary](https://dev.to/selfhostingsh/restic-vs-kopia-vs-borgbackup-2lmn)). Numbers for our data must be measured (section 11). For hourly runs what matters is the "nothing much changed" case: restic considers a file unchanged when mtime, ctime, size and inode number match the previous backup point ([restic backup docs](https://restic.readthedocs.io/en/latest/040_backup.html)), so an hourly run costs one metadata scan of the snapshot. For 200,000 files that should be seconds **(to measure)**.

**Two traps to design around**, both from restic's own documentation:

- Change detection fails if the path changes between runs ("the change detection in restic will not be able to detect unmodified files" when paths differ, [backup docs](https://restic.readthedocs.io/en/latest/040_backup.html)). Each local snapshot lives at its own path. backupd therefore mounts the snapshot being backed up at one fixed path per user (for example `/run/backup/<user>/user`) and passes `--parent` explicitly. Whether a btrfs snapshot keeps the inode numbers and ctimes of the live subvolume, so that unchanged files match, is expected from how snapshots work but **(unverified)**; proof step 2.
- A repository on an SMB (CIFS) mount has a history of problems: Go runtime interaction with CIFS on Linux (restic issue [#2659](https://www.github.com/restic/restic/issues/2659)), read errors ([#2968](https://www.github.com/restic/restic/issues/2968)), and in 0.18.0 a `chmod` failure when locking on SMB that broke Déjà Dup users ([GNOME Discourse](https://discourse.gnome.org/t/deja-dup-alpha-unable-to-create-lock-in-backend-chmod/28461)). This is why the network share is not in the launch set (section 4).

**Strengths.** Any destination. Built-in, authenticated encryption with several key slots (exactly what section 3 needs). Resumes after interruption. Deleting any backup point is independent of the others (no chains). Verification built in (`check`, `--read-data-subset`, [restic docs](https://restic.readthedocs.io/en/latest/045_working_with_repos.html)). The format is documented and has two independent implementations, so no single program holds the user's data hostage.

**Weaknesses.** Each run scans metadata instead of being told what changed. Restore produces ordinary files: reflinks between files in the user's folder are not preserved (deduplication in the repository keeps the backup small, but a restored folder may be larger on disk than the original if it used many reflinked copies **(to measure)**). Pruning old backup points rewrites pack files, which costs I/O and, on cloud storage, money. File sizes and timing leak roughly through pack sizes; names and contents do not.

### 2.3 Option C: back up the encrypted home image itself

Each user's folder is one LUKS2 image file in the `@homes` subvolume of the machine's btrfs partition ([04](04-state-model.md) section 1.3). The host could snapshot the `@homes` subvolume and send changed blocks of the image files.

- **For it:** works while the user is signed out, since nothing needs to be decrypted; encryption is literally the user's own LUKS, so it cannot be weaker; one mechanism covers every user without their keys.
- **Against it:**
  - Restoring one file means fetching and opening a whole image; "restore one app's data" and the file manager timeline become impossible to do quickly.
  - A snapshot of an image that is mounted and being written is crash-consistent at best, through loop and dm-crypt layers **(unverified that write ordering holds across a host snapshot)**.
  - The image's key slots are the ones at backup time: after a password change, old backups open only with the old password; a password the user had forgotten is the one that is needed.
  - The image includes free space handling, caches (`config/cache/`, gigabytes of runtimes) and all of local history unless trimmed; it cannot exclude anything.
  - It needs btrfs at the destination for incremental transfer, or whole-image copies.
  - homed's own docs say a LUKS home image can be copied whole to another device ([homed](https://systemd.io/HOME_DIRECTORY/)), which is a migration tool, not a backup.
- **Verdict:** rejected as the backup mechanism. Worth keeping in mind for one narrow use: moving an account to a new machine over a cable or network, which needs no history.

### 2.4 Other options considered

- **rsync or plain file copy to an encrypted drive** (the old Time Machine model with hard links): no deduplication of moved or renamed files, no encryption off the machine except by the drive, and per-file copies to the cloud are slow and leak names. Rejected.
- **File sync services** (Drive-style sync, Syncthing): sync is not backup; a deletion or ransomware syncs too. Rejected as the mechanism; users can still sync folders with their own apps.
- **Raw btrfs streams stored as files with our own encryption**: all of option A's chain fragility, plus our own crypto format. Rejected.
- **Content-addressed image tools** (casync and descendants): aimed at OS images and software delivery, not at per-file history. Not pursued.
- **Option A for drives, option B for the cloud:** the fastest of both, at the cost of two mechanisms, two restore paths, two encryption stories and two test matrices. Rejected for v1 for simplicity; revisit only if measurements show option B too slow on drives (section 11).

### 2.5 Comparison and the pick

| | A: btrfs send/receive | B: restic-format repository from a snapshot | C: encrypted image |
| --- | --- | --- | --- |
| Destinations | btrfs only (drive, another Linux box); cloud only as fragile stream files | Any: drive, SFTP, REST, S3, others | btrfs for incremental, else whole images |
| Encryption | None in the stream; needs LUKS at destination or GnuPG wrapping | Built in, authenticated, several key slots | The user's own LUKS |
| Interruption | Start the transfer over | Resumes | Start over, or block-level resume with extra work |
| Chains | Break on thinning, restores, UUID mishaps | None: each backup point stands alone | Per image |
| Hourly cost when little changed | Very low (no scan) | One metadata scan (seconds, to measure) | Low (changed blocks) |
| Restore one file | Easy (browse received snapshot) | Easy (read one file) | Hard (fetch and open the image) |
| Works signed out | No (keys in folder) for user-level sends; yes for host-level | No | Yes |
| Untrusted destination | Receive is unsafe on crafted streams | Every piece authenticated | Image authenticated by LUKS only for confidentiality, not integrity |
| What we build | Chain management, LUKS per user on the drive, plus a second path for cloud | Scheduling, keys, UI; the engine exists | Image handling, a restore viewer |

**Pick: option B**, the restic repository format, reading from local history snapshots. It is the only option that covers every destination with one mechanism, meets the encryption requirement with key slots that map onto password, recovery key and computer key, survives interruptions, and has no chains to break. It keeps D100's "built on filesystem snapshots": the snapshot is what makes the copy consistent and lets the user keep working; the format is what makes it portable and safe.

**Which program.** The format is the decision; the program can change. For launch: **restic**, driven by backupd through its JSON output, because it is the mature implementation. Plan to move to **rustic_core** (Rust, a library rather than a subprocess) when it has a track record, with the proof experiment checking that both read each other's repositories. Whether Go is available as a BuildStream element in freedesktop-sdk, which building restic needs (D18), is **(unverified)**; if not, a Go toolchain element is one more element of ours.

## 3. Encryption and keys

### 3.1 The requirement

The user's folder is encrypted at rest (D28), so a backup must be encrypted before it leaves the machine, and must not be easier to break than the folder. "Not weaker" means: the master key is random and as long as the folder's (256 bits); every key slot is either high-entropy (a random key) or protected by a slow KDF at least as costly as the folder's; nothing in clear at the destination besides what section 3.6 lists.

### 3.2 Three key slots per repository

| Slot | Secret | Where it lives | Used for |
| --- | --- | --- | --- |
| **This computer** | 32 random bytes | `config/backup/` in the user's encrypted folder, readable by root only (the pattern of `config/machine/area.key`, [04](04-state-model.md) section 3.6.2). Excluded from backup | Every scheduled backup, with no prompt. A cheap KDF is fine: the secret is random |
| **Password** | The user's sign-in password | Nowhere; a key file computed from it | Restoring on a new machine; opening the backup from another computer |
| **Recovery key** | The account's recovery key, the same one that unlocks the folder ([04](04-state-model.md) section 13; homed generates one, [homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)) | On paper or in the user's password manager | Restoring when the password is forgotten |

All three wrap the same master key ([restic design](https://restic.readthedocs.io/en/latest/100_references.html)). Each user has their own master key per repository: nothing is shared between users.

**KDF strength.** restic's key files use scrypt with parameters stored per key file; restic calibrates them to about 500 ms on the machine that writes the key, with no floor ([forum](https://forum.restic.net/t/what-should-be-reasonable-default-parameters-for-the-kdf-part-of-crypto/5941), [design](https://restic.readthedocs.io/en/latest/100_references.html)). backupd writes the password key file itself with fixed, strong parameters chosen to cost at least as much as the folder's LUKS2 keyslot (argon2id by default) **(target to set from measurement; whether restic accepts large scrypt parameters, for example 1 GiB of memory, is unverified, proof step 6)**. The format only supports scrypt, not argon2id.

**One honest difference.** The folder's LUKS header sits on the user's own disk; the backup's password key file sits at the destination, which for cloud storage is reachable by the provider and by anyone who gets the bucket's credentials, without stealing anything. A strong password plus a strong KDF makes guessing expensive, but the exposure is wider than for the laptop. Owner question 2 offers the stricter choice: no password slot on cloud destinations, recovery key only.

### 3.3 Password change

1. The user changes their password in Settings (the account service changes the folder's key slot).
2. In the same step, backupd computes a new password key file for each repository, using the master key it can unlock with the computer key, and stores it in `config/backup/pending/`. The password itself is never stored.
3. At the next backup run to each destination, backupd uploads the new key file and deletes the old one.
4. Until then, the backup at that destination still opens with the old password, and Settings says so ("Your drive backup will switch to your new password the next time it is connected").

**Limit, stated plainly.** Deleting a key file does not revoke a copy someone already took: an old copy of the repository, or a cloud provider's object versioning, still opens with the old password. The same is true of an old copy of a LUKS header. Changing the master key means re-encrypting the repository (restic's `copy` into a new repository); offered as "Start a new backup" for the case of a suspected compromise, not done automatically.

### 3.4 Recovery key reset

If the user generates a new recovery key, the same rule applies: new key file computed now, old one removed at the next run.

### 3.5 Restoring on a new machine with only the backup and a secret

1. First-time setup: "Restore from a backup". Connect the drive, or enter the cloud destination (section 4).
2. Setup lists the backups found (section 3.6) and the user picks theirs.
3. The user types the password they had at the last backup, or their recovery key. backupd tries it against the password and recovery key slots.
4. The account is created with the username and card from the backup. Its sign-in password is the one just typed (if the recovery key was used, setup asks for a new password). The recovery key is enrolled in the new folder if the account service can take an existing one; otherwise a new one is generated and shown, and the backup's recovery slot is updated **(unverified whether homed can enroll a given recovery key)**.
5. A new computer key is added to the repository; the old computer's key stays and is listed in Settings as "Alice's old laptop, last backup on …", with "Forget this computer".
6. Restore runs (section 7.4); subsequent backups continue into the same repository, so history before the move is kept.

### 3.6 What others can see and do

- **Other users of the machine** cannot read a user's backup: they hold none of its keys. On a shared drive, repositories are written by backupd as root into per-user folders that ordinary users cannot open.
- **The machine's administrator** cannot read it either. Administrators have no key to a user's folder or backup (D28). Root on the running machine can read a signed-in user's files and the computer key, which is no more than root can already do to the live folder.
- **Anyone holding the drive or the bucket** sees, in clear: that it is a backup, each repository's label (proposed: username, machine name and time of the last backup, so setup can list them; owner question 7), the number and size of encrypted files, and timestamps. Not names, not contents, not folder structure.
- **Anyone holding the drive or the bucket can delete or damage backups.** Encryption does not prevent that. Section 8 covers detecting it; append-only cloud storage (S3 object lock) is a later hardening.

### 3.7 The keyring after a restore

`config/secrets/` is unlocked with the sign-in password ([04](04-state-model.md) section 9.3). If the password changed between the backup point and the restore, the restored keyring is wrapped with an older password. Two fixes: wrap the keyring with a key stored inside the encrypted folder instead of the password itself (the folder's encryption already protects it), or ask once for the old password. The first is simpler and is proposed as an edit to [04](04-state-model.md) (section 14).

## 4. Destinations

### 4.1 What each needs

| Destination | What the user does | What we build | Problems |
| --- | --- | --- | --- |
| **External drive** (USB, Thunderbolt) | Plugs it in; answers "Use this drive for backups?"; confirms erasing it | Format as btrfs (checksums catch silent corruption on the drive; no encryption at drive level, since each repository is encrypted), a marker file naming it a backup drive, detection on plug-in, safe-eject handling | Drive asleep or unplugged mid-run (restic resumes); drive full (section 6) |
| **S3-compatible object storage** (Backblaze B2, Cloudflare R2, Wasabi, AWS, a self-hosted MinIO or Garage) | Enters endpoint, bucket, access key and secret, or scans a setup code (later) | Credential storage in the user's keyring, a connection test, cost-aware checks (section 8) | First backup is slow (200 GB at 20 Mbit/s is about a day); costs money; credentials on the machine can delete backups (object lock later) |
| **Network share** (SMB on a NAS or another computer) | Picks the share, types credentials | Mounting as root per run, server quirks, sleep handling | restic on CIFS mounts has a history of failures (section 2.2); Time Machine's own worst problems in 2025 and 2026 are SMB and NAS ones, from stalls at "Preparing" to kernel panics in smbfs ([Apple Community](https://discussions.apple.com/thread/256137390), [another](https://origin-discussions2-us-dr-prz.apple.com/thread/256175913), [Tahoe 26.2 and Synology](https://discussions.apple.com/thread/256228316)) |
| **Another computer at home** (a Rouge machine or a NAS running a small receiver) | Pairs the two | A receiver (restic's REST server in append-only mode is the obvious choice), discovery, pairing | Needs software on the other end |
| **A hosted service** (ours or a partner's) | Signs in | A service, billing, an S3-compatible front | A business decision (owner question 9) |

### 4.2 The launch set: external drive and S3-compatible storage

- **External drive:** the Time Machine case. Cheap, fast, understood by everyone, no account.
- **S3-compatible:** the only way to get a copy out of the house (fire, theft, a flood that takes laptop and drive together), it is one protocol that covers many providers and self-hosted servers, restic's S3 backend is mature, and any future hosted service would speak it. Building it now builds the hosted path.
- **Network share next.** Most home NAS users have SMB, but it is where both restic and Time Machine are least reliable. When it comes, use a REST server or SFTP on the NAS where possible rather than a CIFS mount, and test against the NAS models people own.
- **Another Rouge machine after that**, as a REST server receiver in append-only mode.

## 5. Several users on one machine

### 5.1 One destination, several users

- **A drive is used by every user who turns it on, each with their own repository.** The drive carries a marker; when a backup drive is plugged in, each signed-in user who has not used it yet is asked once, "Also back up your files to this drive?". Nothing about the drive is stored in shared config: each user's choice is in their own `config/backup/`, keyed by the drive's filesystem identifier. D35's list of shared items stays as it is.
- **Cloud destinations are per user.** The credentials are a person's, stored in their keyring.
- No deduplication across users. Two users with the same photo store it twice. The alternative, one shared repository, would need one shared master key, so every user could read every other user's backup. Not proposed.

### 5.2 Backups only while signed in

A user's folder is locked while they are signed out, and the computer key is inside it, so nothing can be backed up then. What this means:

- **While signed out, nothing changes either.** Nothing of the user's runs when they are signed out (D28; [04](04-state-model.md) section 1.4): no apps, no agents. So the only unprotected changes are those made between the last hourly backup and signing out.
- **Close that gap at sign-out.** If a destination is reachable and anything changed since the last backup point, sign-out runs one more backup first, with a progress bar and a "Sign out now" button that skips it. Shutdown and restart do the same.
- **Users in the background** (signed in, switched away) keep being backed up.
- **Locked and suspended:** a locked user is backed up; a suspended machine backs up nobody.
- **A user who rarely signs in** is backed up rarely, which is fine: their folder changes only when they are signed in.
- **What is lost:** the ability to back up a machine at night with nobody signed in, and the "back up when the drive is plugged in while I'm away" case. **Acceptable:** it is the direct consequence of D28, and the sign-out backup covers the real risk. Option C (section 2.3) is the only design that would back up signed-out users, and it was rejected for its restore story.

### 5.3 Space on a shared drive

Each user's repository can only be thinned while that user is signed in (thinning needs their keys). Rule: a user's backup run that finds the drive full deletes **its own** oldest backup points first (section 6.2). If it still cannot fit while keeping at least the last month, it stops and tells that user "The backup drive is full". Settings shows each user's share of the drive to every user of it (sizes only, no names of files). A fairer split (a quota per user) is an owner question (8).

## 6. Schedule, retention and space

### 6.1 Schedule

- **Every hour**, for every signed-in user, when a destination is reachable. backupd uses the newest local history snapshot of each subvolume, taking one first if anything changed since ([09](09-agent-safety-snapshots.md) section 1.4).
- **When a drive is plugged in** and the last backup is more than an hour old.
- **At sign-out, shutdown and restart** (section 5.2).
- **"Back up now"** in the menu.
- **Power and network:** on battery, run unless the battery is below 20%; on a metered connection, skip cloud backups and say so. Users on one machine are backed up one at a time.
- No settings beyond "Back up now", "Pause backups" and the list of destinations.

### 6.2 Thinning (retention), as Time Machine does it

Time Machine keeps hourly backups for the past 24 hours, daily backups for the past month, weekly backups for all previous months, and "the oldest backups are deleted when your disk becomes full" ([Apple Community, quoting Time Machine's setup screen](https://discussions.apple.com/thread/253211764), [Wikipedia](https://en.wikipedia.org/wiki/Time_Machine_(macOS))). Proposed, the same:

- every backup point from the last 24 hours;
- one per day for the last 30 days;
- one per week before that, **until the destination is full**, then the oldest weeks are deleted.

**Decided (D126, 2026-12-11), in place of the above, as a starting point the owner expects to adjust.** The owner's direction: tiers by age, with more kept on the backup disk than locally ([09](09-agent-safety-snapshots.md) section 5.1). The numbers are the orchestrator's, accepted by the owner ("Yes. We'll tweak later."):

- one per hour for the last 2 days;
- one per day for the last 30 days;
- one per week for the last year;
- one per month after that, **until the destination is full**, then the oldest are dropped first.

On a drive, "full" means free space below a margin (proposed: 10% of the drive or 20 GB, whichever is smaller). In the cloud there is no "full"; whether a size limit applies there is open (owner question 5).

**Unlike Time Machine, tell the user before the oldest backups go.** Time Machine deletes old backups without warning, and users report months disappearing unnoticed ([Apple Community](https://discussions.apple.com/thread/254427898)). Proposed: the first time thinning-because-full deletes anything, a notification says "Your backup drive is full. Backups older than March 2026 are being removed to make room." Afterwards, Settings shows "Oldest backup: …".

**Pruning cost.** Deleting backup points frees space only after a prune, which rewrites partly used pack files. backupd prunes after thinning, allowing some unused space to remain (restic's `--max-unused`) so it rewrites little, and only after a successful backup. On cloud storage, prune reads and rewrites data, which costs money; a weekly prune is proposed there **(cost to measure)**.

### 6.3 Status

- Settings, Backup: "Last backed up: 10 minutes ago" per destination; "Oldest backup: 3 March 2026"; space used; a list of computers with keys to this backup.
- The system menu shows a small backup indicator while a backup runs, and a warning badge when something is wrong.
- **Warnings that do not go away by themselves:** no successful backup to any destination for 7 days (proposed); a destination that fails verification (section 8); a full drive that can no longer hold a month; a cloud destination whose credentials stopped working.
- A plain line in Settings: "Local history is on this computer. Backups protect you if this computer is lost or broken." (spec 09 risk table).

## 7. Restore

### 7.1 One timeline in the file manager

The file manager's "Versions" view ([09](09-agent-safety-snapshots.md) section 9) shows one list per file or folder: recent versions from local history, older ones from backup, each marked with its source only by a small icon. Picking an older version that exists only in the backup reads it from the destination: instant on a drive, a download in the cloud. If the drive is not connected, those entries show as "On your backup drive, connect it to open". Deleted files appear in "Show deleted files" the same way.

Restoring is the same action as in spec 09: "Restore" (replace, after a local snapshot, so it can be undone) or "Restore as a copy".

### 7.2 One app's data

Settings, Apps, an app, "Restore data…": pick a date. backupd closes the app, takes a local snapshot of `apps/<id>/`, replaces it with the chosen version (from local history if old enough, else from backup), and starts the app. If the app has been updated since, the dialog says "This data is from version 3.2; you now have version 4.0" and offers to install the older app version too (Flatpak can deploy an older commit; [09](09-agent-safety-snapshots.md) section 6). Settings areas (`config/network`, `config/display`, …) restore the same way, per area.

**Open:** whether an app is told that its data was put back. The place for a window's state (`reserved/`) is in no backup, so an old database without it looks like an app's first upgrade. For windows that does no harm: they come back as they were that day. An app must not go on by itself with work that the old data calls unfinished, such as a transfer (T2090). If one needs to know, the restore can leave a fact beside the app's record. Nothing of this is built.

### 7.3 A whole folder, or "go back to Tuesday"

As in [09](09-agent-safety-snapshots.md) section 4.5, per file, after a snapshot. From the backup, this is the path after a disaster inside the folder (mass deletion found too late for local history).

### 7.4 A whole account on a new or factory-reset machine

During first-time setup (section 3.5 for the keys):

1. Restore `config/` and `apps/` first (small), then `user/`.
2. Setup shows progress and an estimate. **Proposed:** the user can sign in once `config/` and `apps/` are back; `user/` keeps arriving in the background, with folders marked "restoring" until they are complete, and apps reinstall at the same time. The simpler alternative, wait until everything is back, is owner question 10.
3. Once complete, a local snapshot is taken and the first backup after the restore runs.

Adding a second account from a backup works the same way from Settings, "Add a person, from a backup". A restore never merges into an existing account: to bring old files into an existing account, use the Versions view or "Browse backup".

### 7.5 When the backup and the OS differ in version

- **Backup older than the OS** (the common case: a new machine runs a newer OS): the restored `config/` goes through the same migrations an OS update would apply to it. Each settings area records its format version; migrations are one-way and tested in CI from every release still supported.
- **Backup newer than the OS** (an installer image older than the machine that made the backup): setup checks for and applies OS updates **before** offering restore, which is the normal flow anyway. If it cannot (offline), it restores `user/` and `apps/` but not the settings areas whose format is newer than it understands, and finishes those after the first update.
- **Apps:** reinstalled at their current version (section 1.2); an app's data from a newer version than is now available is restored as is, and the app may refuse it; the dialog says so.

## 8. Integrity

| Threat | Check | Response |
| --- | --- | --- |
| A backup that "succeeded" but cannot be restored | After every run, a structural check of the new backup point (restic `check` without data, [docs](https://restic.readthedocs.io/en/latest/045_working_with_repos.html)); periodically, a test restore of a few random files compared byte for byte with the local snapshot they came from | Warning in Settings; the next run writes a fresh backup point |
| Data rotting on the drive | Weekly, read a rotating share of the stored data (`--read-data-subset n/t`) so that all of it is read every 8 weeks on a drive (proposed); in the cloud, a smaller share to limit download costs (owner question 5). The btrfs format of our drives also checksums every block | `repair` where possible; otherwise "Start a new backup", keeping the damaged one readable for what it still holds |
| Tampering with stored data | Every stored file is authenticated (Poly1305) and named by its hash; tampered data fails to decrypt ([design](https://restic.readthedocs.io/en/latest/100_references.html)) | Reported as damage |
| Rollback or deletion: someone deletes recent backup points or puts back an older copy of the repository | backupd keeps, in `config/backup/`, the ID and time of the last backup point it wrote to each destination. If that point is missing at the next run, or the newest point there is older, it raises an alarm instead of carrying on silently | "This backup is missing your latest backups. It may have been changed by someone else." The run continues and writes a new point |
| A destination swapped for a different one | The repository's ID is recorded in `config/backup/`; a different ID with the same label is not used | Asks the user |
| Ransomware on the machine deleting cloud backups with the stored credentials | Not covered by checks | Later: append-only REST server, S3 object lock. Owner question 9 |

Time Machine shows what to avoid: its network backups can end in "Time Machine must create a new backup", which locks the old one and discards history ([WD support](https://support.wdc.com/knowledgebase/answer.aspx?ID=15033)), and its verification is documented so vaguely that third-party tools are the only way to check the data inside ([Eclectic Light](https://eclecticlight.co/2023/02/01/backing-up-to-network-storage-checks-and-balances/)). Here, damage never silently deletes history: a damaged repository stays readable for what it still holds, and a new one starts beside it only with the user's consent.

## 9. Prior art

| System | What it does | Take | Avoid |
| --- | --- | --- | --- |
| **Time Machine (macOS)** | Hourly backups; each run starts from a local APFS "stable" snapshot, finds changes (usually from FSEvents rather than by comparing snapshots), copies them to an APFS backup volume and records the result as a snapshot there ([Eclectic Light](https://eclecticlight.co/2023/03/01/how-does-time-machine-make-a-backup/), [APFS backups](https://eclecticlight.co/2021/03/11/time-machine-to-apfs-understanding-backups/)). Hourly for a day, daily for a month, weekly until full; local snapshots kept 24 hours or until space is needed ([Apple](https://support.apple.com/guide/mac-help/back-up-your-mac-with-time-machine-mh35860/mac)). Encrypted backups need the backup password to restore (forum-reported, **unverified** against Apple's own docs) | Snapshot as the consistent starting point; the retention tiers; one timeline; no settings; restore in setup (Migration Assistant) | Network backups through sparse bundles that get corrupted and force a new backup ([WD](https://support.wdc.com/knowledgebase/answer.aspx?ID=15033)); repeated SMB and NAS breakage in macOS 26 ([Apple Community](https://discussions.apple.com/thread/256228316)); deleting the oldest backups without telling the user ([Apple Community](https://discussions.apple.com/thread/254427898)); verification no one can inspect; backups tied to APFS at the destination |
| **Windows File History** | Hourly copies of changed user files to another drive; no longer has a Settings page in Windows 11, only Control Panel ([Thurrott](https://www.thurrott.com/books/windows-11-field-guide/archived-22h2/274993/backup)); a September 2026 update broke it for some users until a fix ([TechRadar](https://www.techradar.com/computing/windows/microsoft-admits-it-broke-windows-11-backup-feature-in-september-update-heres-how-to-fix-it-but-you-might-want-to-hold-off)) | Per-file version browsing | A feature left to decay; plain file copies |
| **Windows Backup** | Backs up known folders to OneDrive and settings, apps list and Wi-Fi to the Microsoft account; offered at setup of a new PC by signing in with the same account ([Microsoft](https://support.microsoft.com/en-us/help/4028749)) | Restore offered during first-time setup; the app list, not the apps, travels | Tied to one vendor's cloud and account; no local destination; folders not "everything" |
| **Déjà Dup** | GNOME's simple backup; moving from Duplicity to restic, restic the default for new backups in the Flathub build ([GNOME Discourse](https://discourse.gnome.org/t/deja-dup-backups-roadmap-restic-edition/27349)) | Validates restic as an engine for a simple desktop backup; restore from the file manager | It backs up the home folder as a user process with user permissions; SMB problems inherited from restic ([GNOME Discourse](https://discourse.gnome.org/t/deja-dup-alpha-unable-to-create-lock-in-backend-chmod/28461)) |
| **Pika Backup** | GNOME app on Borg; 0.8 in March 2026, focus on stability ([Open Collective](https://opencollective.com/pika-backup/updates/version-0-8-released)) | Simple scheduling UI | Borg needs borg at the remote end; Borg 2 still beta |
| **Synology Snapshot Replication** | Replicates btrfs snapshots of shared folders to another Synology box or volume, as often as every 5 minutes, with optional encryption in transit and seeding from a drive ([Synology](https://www.synology.com/en-us/dsm/feature/snapshot_replication), [KB](https://kb.synology.com/en-me/DSM/help/SnapshotReplication/replication?version=7)) | Seeding the first backup from a drive (later idea for slow uplinks) | Same-vendor, btrfs-only destinations |
| **btrbk, snbk** | btrfs send/receive automation ([btrbk.conf](https://man.archlinux.org/man/extra/btrbk/btrbk.conf.5.en), [snbk](https://man.archlinux.org/man/extra/snapper/snbk.8.en)) | Retention syntax; cleaning up garbled partial receives | Chain management exposed to users; experimental raw and encrypted targets |
| **ChromeOS** | No full backup; settings and apps sync to the Google account, local files are lost on powerwash unless in Drive ([Google](https://support.google.com/chromebook/answer/1281195?hl=en)); the Linux container has a manual export that restores only on the same architecture ([Google](https://support.google.com/chromebook/answer/9592813?hl=en)) | Restoring the app list and reinstalling apps rather than copying them | No backup of local files at all |
| **iOS and Android device backup** | (from memory, **unverified** in detail) Encrypted device backups to the vendor cloud or a computer; apps reinstalled from the store, their data restored | The model of section 1.2 | Vendor cloud only |

## 10. Risks

| Risk | Mitigation |
| --- | --- |
| restic's metadata scan is too slow for hourly runs on large folders | Measure (proof step 2); if needed, feed it the list of changed paths from the snapshot comparison of spec 09 section 3.2, or revisit option A for drives |
| restic memory use on large repositories | Measure; 0.19 reduced index and check memory ([0.19.0](https://restic.net/blog/2026-06-09/restic-0.19.0-released/)) |
| A restic regression corrupts or breaks backups (as 0.18.0 did on SMB) | Pin the version as every input is pinned (D10); run the proof's restore tests in CI on every restic update; keep rustic as a second reader |
| Users lose both password and recovery key | Recovery key shown at setup and in Settings, with a reminder; stated plainly that nobody can recover the backup without one |
| Password slot at a cloud destination invites offline guessing | Strong KDF; owner question 2 (recovery key only on cloud) |
| A shared drive fills up because one user's backups are large | Each user thins their own; shares shown; quota per user is owner question 8 |
| First cloud backup takes days | It resumes; progress shown; drive first is suggested |
| Restore reinstalls many gigabytes of apps | Background download; sign in early (section 7.4) |
| Keyring unreadable after restore with a changed password | Edit to 04 (section 3.7) |
| Flatpak apps not reinstallable (removed from source) | Data kept; app listed as unavailable |
| Reflinked files grow on restore | Measure (proof step 5); restore large duplicates with reflinks where the repository says contents are identical **(possible later work)** |
| Users think local history is a backup | Plain wording in Settings; nag after 7 days without an off-machine backup, and on first sign-in if none is set up |

## 11. Proof experiment

Another agent runs these. Environment: an aarch64 Linux VM (OrbStack is fine) with a current kernel; a btrfs filesystem inside a LUKS2 image standing in for a user's folder, with `apps` and `config` subvolumes, a `files` folder and a history area as in [09](09-agent-safety-snapshots.md) section 11; restic 0.19.x and rustic 0.12.x; a second virtual disk as the "external drive"; MinIO or Garage in a container as the S3 destination, with traffic shaping to 20 Mbit/s up. All scratch files under the project's gitignored `build/`. Record every number.

1. **First backup.** 200,000 files, 50 GB, a realistic mix (source trees, photos, a 5 GB video, SQLite databases, a git repository). Back up a read-only snapshot to the drive and to S3. **Pass:** completes; restic `check --read-data` clean; record time, CPU, peak memory, repository size.
2. **Hourly backup, little changed.** Change 200 files (1 GB), take a new snapshot, mount it at the same fixed path as the previous one, back up with `--parent`. **Pass:** restic reports unchanged files as unchanged (proves inode numbers and ctimes survive snapshots); under 30 s to the drive and under 2 min to S3 for the scan and upload excluding bandwidth-bound time; record numbers. Repeat with a 2 million-file folder and record.
3. **Interruption.** Kill the first S3 backup at 50%, at 90%, and pull the drive mid-run. **Pass:** the next run reuses uploaded data (bytes sent recorded), completes, and `check` is clean; no repository lock left that blocks the next run for more than restic's stale-lock window.
4. **Keys.** Create a repository with three key slots (random computer key, password with our own scrypt parameters, recovery key). Change the password via a pre-computed key file uploaded later. **Pass:** each slot opens; the old password stops opening after the swap; the data was not rewritten (repository bytes unchanged apart from `keys/`).
5. **Restore whole account.** On a fresh VM: create the account from the backup with the password; restore `config`, `apps`, `files`; reinstall three Flatpak apps from their `app.toml` records. **Pass:** `files/` byte-identical to the source snapshot (checksums of every file, permissions and timestamps); SQLite databases pass `PRAGMA integrity_check`; the git repository passes `git fsck`; the apps start with their data; record restore time from drive and S3, and how much larger the restored folder is on disk than the original (reflinks).
6. **KDF.** Write password key files with scrypt parameters matching the cost of the LUKS2 keyslot's argon2id on the same VM (measure both). **Pass:** restic and rustic both open it; record the unlock time; record the largest parameters each accepts.
7. **Single file and app restore.** Restore one file from a backup point no longer in local history; restore one app's folder to a point a week old. **Pass:** the file identical; the app's folder identical to that backup point and the app running; a local snapshot existed before the restore.
8. **Thinning and full drive.** Simulate 90 days of hourly backups with daily churn on a small drive until full. **Pass:** retained points match section 6.2; free space recovered after prune; the user notified on the first deletion; a backup never fails with "no space" while older weekly points exist.
9. **Tampering and rollback.** Flip bytes in a pack file; delete the newest backup point; replace the repository with a copy from two weeks earlier. **Pass:** the first is reported by the data check; the second and third raise the rollback alarm at the next run.
10. **Two users, one drive.** Two accounts back up to the same drive. **Pass:** neither can list or read the other's repository as their own Unix user; each can be restored separately; backupd never holds both users' master keys unless both are signed in.
11. **Cross-reader.** A repository written by restic is read and checked by rustic, and the reverse. **Pass:** both restore identical trees. Record any incompatibility.
12. **Sign-out backup.** Change files, sign out with the drive attached. **Pass:** the final backup completes before the folder locks; skipping it signs out within 2 s.

## 12. What must be built and what is reused

**Reused:** restic (engine, repository format, S3 and local backends, `check`, `prune`); btrfs snapshots and local history (spec 09); our account service for the account and recovery key; Flatpak and the store's reconciliation for app reinstall; NetworkManager's metered flag.

**Built:**

- backupd: scheduling, per-user runs, the fixed snapshot mount, driving restic through its JSON output, thinning and prune policy, the rollback alarm, test restores.
- Key handling: writing key files ourselves (computer key, password key with strong parameters, recovery key), pre-computed password-change key files.
- Drive handling: formatting, marker, detection, per-user opt-in, ejection.
- S3 destination setup and credential storage.
- Settings, Backup page; status indicator and warnings.
- File manager: merged timeline, "Browse backup", restore from backup.
- Settings, Apps: "Restore data…".
- First-time setup: "Restore from a backup", account creation from a backup, background restore of `user/`.
- Store: reinstall from `app.toml` records, including origin and version.
- Settings format versions and migrations for `config/` areas.
- A Go toolchain element if freedesktop-sdk has none (D18).

## 13. Questions only the owner can answer

Questions 1 and 3 were decided on 2026-12-11 (D116), and part of question 5 (D126); they are kept for the record. The rest are Q102.

1. **Mechanism:** one standard encrypted backup format (restic's) for every destination, read from local snapshots (recommended), or btrfs snapshot transfer to drives with a second mechanism for the cloud? **Decided (D116): one format, restic's, read from local snapshots.**
2. **Password on cloud backups:** may a backup in the cloud be opened with the user's password (recommended: yes, with a strong KDF, so restoring needs only what the user remembers), or only with the recovery key, which is safer against someone guessing passwords at the provider but is lost more often?
3. **Launch destinations:** external drive and S3-compatible storage (recommended), with network shares next? Or network shares at launch as well, accepting more support burden? **Decided (D116): external drive and S3-compatible storage at launch.** When network shares come is open.
4. **Backups only while signed in,** plus a final backup at sign-out (recommended): acceptable?
5. **Cloud retention and cost:** keep weekly backups for one year in the cloud by default, with an optional size limit? How much of the stored data may the weekly check download? **Retention tiers decided (D126)**; a size limit in the cloud and the check's download budget are open.
6. **Wi-Fi in backups:** leave shared config out of backups entirely (recommended), or save the Wi-Fi networks a user added into their backup?
7. **Labels on the destination:** show each backup's username, machine name and last backup time in clear, so setup can list them (recommended, as Time Machine shows machine names), or keep everything opaque and find a user's backup by trying their password?
8. **Shared drive space:** each user thins only their own backups when the drive is full (recommended), or a fixed share of the drive per user?
9. **Hosted service and hardening:** do we plan to offer our own hosted backup storage, and should append-only (ransomware-resistant) cloud backups be a launch requirement or later?
10. **Restore on a new machine:** let the user sign in while their files are still arriving (recommended), or wait until everything is back?
11. **Removing a user:** keep their backups on shared drives (to be deleted first when space is needed), or delete them with the account?

## 14. Edits other specs would need

**[open-questions.md](open-questions.md):** Q102 moves to "owner" with the questions of section 13. Spec 09's owner question 8 ("is off-machine backup of `user/` in scope for v1") is answered by D100 and can be removed.

**[09-agent-safety-snapshots.md](09-agent-safety-snapshots.md):**
- Section 6 boundaries and section 8 table, row "The disk itself": replace "Off-machine backup is a later item" with a pointer to this spec.
- Section 5: thinning must never delete a snapshot that backupd has pinned as the source of a backup in progress, and "Turn off history for this folder" must say it also excludes the folder from backup.
- Section 9: the Versions view merges backup points (section 7.1 here).
- Section 12 risk "Users trust undo as a backup": point here.
- Section 15 question 8: answered by D100.

**[04-state-model.md](04-state-model.md):**
- Section 1.1 and section 9.3: add `config/backup/` (this computer's backup key and state, root-only, excluded from history and backup), alongside `config/machine/`.
- Section 9.3: the keyring should be wrapped by a key held inside the encrypted folder, not by the sign-in password directly, so a restored keyring opens after a password change (section 3.7 here).
- Section 10: removing a user says what happens to their backups (question 11); factory reset leaves backup drives and cloud repositories untouched; first-time setup gains "Restore from a backup".
- Section 13 and account service notes: the recovery key also opens backups; check whether the account service can enroll a given recovery key.
- Section 3: shared config is not backed up (section 1.3 here).

**[03-app-model.md](03-app-model.md):**
- `app.toml` must record the app's origin (remote, ref, branch) and installed commit, so a restored account can reinstall it.
- Reconciliation (section 4.2) covers the "restored data, no app installed" case and reports apps that cannot be reinstalled.
- "Restore this app's data" and rolling back an update use backup points as well as local history.

**[05-agent-runtime.md](05-agent-runtime.md):** container image storage is excluded from backup (already excluded from history); environment homes are backed up with `apps/`.

**[07-from-source-base.md](07-from-source-base.md):** restic as an element of the image, and a Go toolchain element if freedesktop-sdk lacks one.

**[02-desktop-environment.md](02-desktop-environment.md):** the backup status indicator, the Backup settings page, the merged Versions timeline, and the restore flow in first-time setup.

**[README.md](README.md):** add this spec to the index.

## 15. What is unverified

- Whether restic's change detection sees files in a fresh btrfs snapshot as unchanged (same inode numbers and ctimes) when mounted at a fixed path (proof step 2).
- Hourly scan and upload times, memory use, and restore times for restic on our data (no benchmark newer than 2022 found).
- Whether restic and rustic accept scrypt parameters large enough to match LUKS2's argon2id cost (proof step 6).
- Whether the account service can enroll a recovery key we provide.
- Whether Go is available in freedesktop-sdk for building restic.
- Whether btrfs fscrypt was merged after August 2026, and whether btrfs send protocol version 3 is now the default.
- Whether Synology's Snapshot Replication uses `btrfs send` internally.
- Time Machine's encrypted-backup behavior beyond forum reports; iOS and Android backup details (from memory).
- How much larger a restored folder is on disk when the original used reflinks.
- Write ordering of a host snapshot of a mounted LUKS loop image (only relevant to the rejected option C).
- Cloud costs of weekly verification and pruning.
