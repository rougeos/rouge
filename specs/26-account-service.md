# 26 — The account service, without systemd-homed

**Status: Design, 2026-12-14, for D134. Implementation and test results follow in sections 12 and 13.** Written by a delegated agent on the `base/accounts-own` branch. Nothing here changes a decision: choices made on the owner's behalf are in section 14, questions in section 15, and proposed edits to other specs and the tracker in section 16.

D134 replaces systemd-homed with our own code inside the account service that already wrapped it (`rouge-accounts`, [23-accounts-build.md](23-accounts-build.md) section 2.2). This spec is the design that code follows: where everything lives on disk, the user record, the key slots, every operation as an ordered list of durable steps, sign-in and sign-out, taking a folder back after a crash, and what is deliberately left out.

## 1. What is replaced and what is kept

| Kept | Replaced |
| --- | --- |
| LUKS2, through libcryptsetup (loaded at run time, as systemd does), one encrypted image file per user | homed's LUKS lifecycle, run in `homework` |
| The machine area of spec 04 section 3.6, opened at boot with its TPM-derived secret, unchanged | homed's three record copies and its signing key pair |
| systemd-logind for sessions; PAM as the entry point for sign-in | `pam_systemd_home` (our image's own PAM service, section 9) |
| systemd's user database interface: the rest of the OS learns about users from `io.systemd.UserDatabase` (Varlink) | homed's userdb service; nothing is written to `/etc/passwd` |
| The service's socket, its requests and its client (`list`, `status`, `create`, `signin`, `signout`, `signout-all`, `passwd`, `update`, `admin`, `wipe`, `reconcile`, `ping`) | The lock windows: nothing ever writes in the folder's root, so it is never made writable |
| The stress test of spec 04 section 14.1 and its fail conditions | |

homed's units stay in the image (they come with freedesktop-sdk's systemd and we do not patch it) but never start: a drop-in gives `systemd-homed.service`, `systemd-homed-activate.service` and `systemd-homed-firstboot.service` a condition that is never met. The homed wrapper stays buildable behind a build option (`accounts=homed`, section 12).

## 2. On disk

```
@homes (mounted at /var/lib/rouge/homes: nodev, nosuid, noexec; the directory root-only, 0700)
└── alice.home              the folder image: LUKS2, NOCOW, sparse; header region allocated
    └── LUKS2 header        key slots (section 4) and one token, "rouge-account": the signed
                              identity copy of the record (section 3)
    └── btrfs (label alice) top level, never visible to Alice:
        ├── home/           subvolume, mounted at /home/alice: owned by root, group alice, 0750
        │   ├── apps/ config/ user/      subvolumes, owned by Alice, 0700 (D25)
        └── rouge/          root-only: record.json, the in-folder copy of the record

/home                       tmpfs made at boot (0755, nodev, nosuid, 1 MiB): only mount points,
└── alice/                    made by the service at sign-in

@machine → machine.area (unchanged) → mounted at /var/lib/rouge/area
└── accounts/               root-only
    ├── key                 32 random bytes: the key that signs header copies
    ├── users/alice.json    the record (authoritative)
    ├── intents/alice.json  present only while a change to Alice is in progress
    └── revoked             the volume-key checks of wiped accounts (section 18.1)
```

- **Nothing on the users' partition is trusted for a path** (security review, finding 1). The partition is neither encrypted nor verified, so whoever has the disk can plant links, pipes or files on it. Mount points therefore live on `/home`, made in memory at boot, never on the partition. Images are opened once, without following links (`openat` with `O_NOFOLLOW`), checked to be regular files, and used through that descriptor: the loop device is set up from it (`LOOP_CONFIGURE`) and libcryptsetup works on `/dev/loopN`. Removing or renaming an image is by name within the images directory (`unlinkat`, `renameat2` with `RENAME_NOREPLACE`), never through a path that crosses a link. At start-up the service makes the images directory root-owned, 0700.
- **The inside of a folder is hostile too** (finding 5): it is the user's. The service reaches `home`, `apps`, `config`, `user` and its own `rouge/` only by descriptor, with `openat2` and `RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS`, checks each is a directory (or, for the in-folder copy, a regular file of at most 64 KiB), and mounts with the descriptor-based mount calls (`open_tree`, `move_mount`, `mount_setattr`). No path inside a folder is ever given to `chmod`, `mount`, `stat` or `open`, and nothing waits on a file the user made (a pipe in place of a folder is refused at once). Sign-out unmounts with `UMOUNT_NOFOLLOW` and closes the device the service opened.
- **The layout is chosen at build time.** The machine's mount generator (`rouge-data-mounts`) mounts `@homes` at `/var/lib/rouge/homes` and a tmpfs at `/home` when the image holds `/usr/lib/rouge/accounts-own` (installed by this service's element); otherwise it mounts `@homes` at `/home`, as the homed variant needs.

- **The root holds exactly `apps`, `config` and `user`.** The record is outside the three folders, in three places, none of them in the root: the machine area (authoritative, and the account card of D111), the LUKS2 header (so a folder can be taken back in when the area's records are lost, spec 04 section 14.1 Part F) and the folder's top level (so the display name survives that loss as well). homed's `.identity` and `.identity-blob` do not come back in any form.
- **The root is owned by root**, group the user, mode 0750, and mounted read-only. homed required the user to own it (spec 04 section 1.1); we do not. The user can list it and cannot add, rename or remove anything in it, with or without the mount; the read-only mount keeps root's own processes out as well. Nothing ever lifts it, so there is no window (D114's first exception goes away with its second).
- **Why the top level.** btrfs mounts the `home` subvolume at `/home/alice`; the top level is mounted only for a moment by the service at sign-in, at a root-only path. Snapshots (spec 09 section 7) will live there too.
- **The image.** A file on `@homes` (`/var/lib/rouge/homes/<user>.home`) with copy-on-write off (`FS_NOCOW_FL`), apparent size the folder's size, sparse. The first 16 MiB (the LUKS2 header and key-slot area) are allocated with `fallocate` before formatting, so header writes are in-place overwrites that need no new space on the partition. Disk use is section 10.

## 3. The user record

```json
{"version": 1, "userName": "alice", "uid": 1000, "gid": 1000, "realName": "Alice",
 "admin": true, "luksUuid": "…", "vkCheck": "…", "keys": [{"slot": 0, "kind": "password", "fp": "…"},
 {"slot": 1, "kind": "recovery", "fp": "…"}], "generation": 7, "provisional": false}
```

`vkCheck` and each key's `fp` bind the image to the account (section 18.1).

- **No secret, no password hash.** Passwords are checked by LUKS2 alone: a password is right if it opens a key slot. So the record and the key slots can never disagree about a password, which is the defect that locked users out with homed (spec 23 sections 6.6 and 6.12).
- **Copies, and which wins.** The machine area's copy is authoritative. Every change increments `generation` and writes the header copy before the area copy, under an intent (section 5), so after any interruption the two are made equal again from the intent. The header copy (a LUKS2 token of type `rouge-account`, bound to no key slot) holds the identity only: `userName`, `uid`, `gid`, `admin`, `vkCheck`, `keys` (with their fingerprints), `generation`, and an HMAC-SHA256 under the area's `key` over those fields and the volume's LUKS UUID. It has no display name, which D111 keeps unreadable offline. The in-folder copy is the whole record, written at sign-in when it is older than the area's (best effort: a failure is logged, the sign-in goes on).
- **Taking a folder back in** (the area has no record for an image in `/home`): the service reads the header copy, checks the HMAC, the UUID and that the name matches the file name, and writes a record marked `provisional`, with the display name equal to the user name. At that user's next sign-in the display name is read back from the in-folder copy and `provisional` is cleared. A header copy without `vkCheck` or with a key without a fingerprint, or whose `vkCheck` is in `revoked`, is not taken in either. A header copy whose HMAC does not verify is never taken in: an image planted on the disk by someone who cannot compute the key does not become an account, and its administrator flag cannot be forged.
- **Users and groups for the rest of the OS** come from the record through the userdb interface (section 9): a user record with `homeDirectory` `/home/<name>`, shell `/bin/bash`, disposition `regular`, `memberOf: ["wheel"]` for an administrator, and a group of the same name and ID.
- **IDs.** The lowest free ID from 1000 to 59999 that no record and no line of the image's `/etc/passwd` or `/etc/group` uses. The user's group has the same number.

## 4. Key slots

- **Kinds.** `password` (exactly one), `recovery` (one at creation), and any kind added later. A slot's kind is recorded in the record's `keys` (both copies), not in the LUKS2 format, so a new kind (the planned cloud-held recovery key, a TPM-bound slot for D120) is a new value in that list and needs no format change. Operations change only the slots of their own kind and leave every other slot alone; an unknown kind is kept as it is.
- **Key derivation.** The password slot: argon2id, cryptsetup's benchmark targeting 1 s, at most 512 MiB and 4 threads. The recovery slot: PBKDF2-SHA256 at cryptsetup's minimum (1,000 iterations); the recovery key is 256 random bits, so a slow derivation adds nothing, and a wrong password then costs one argon2id run rather than two.
- **The recovery key** is 64 "modhex" characters in eight groups (the format homed used), shown once, at creation. It opens the folder at sign-in like a password.
- **A password change needs the current password only.** It replaces the password slot and leaves the recovery slot untouched (spec 23 question 1 goes away).
- **Sign-in tries the record's password slot, then its recovery slot**, and no other slot: `crypt_volume_key_get` on that slot, then the full check of section 18.1. So the recovery key signs in too, and a slot the record does not name is never tried. A password change authenticates the current password against the password slot only, with the same check.

## 5. Durable writes and intents

- **Atomic file write:** write a temporary file in the same directory, `fsync` it, `rename` it over the target, `fsync` the directory. **Removal:** `unlink`, `fsync` the directory. Used for every file in the area's `accounts/` and for the in-folder copy.
- **LUKS2 header writes are atomic.** libcryptsetup 2.8.9 writes the primary header, syncs, then the secondary, syncs (`LUKS2_disk_hdr_write`, `lib/luks2/luks2_disk_metadata.c`), each with a sequence number and checksum; on load the valid copy with the higher sequence number wins. A cut mid-write leaves the old header or the new one. Adding a key slot writes its key material before the header that refers to it; destroying one wipes the material, then writes the header. (Read in cryptsetup's source; not tested by us.) After every header change the service also `fsync`s the image file.
- **Intents.** Every change made of more than one durable write first writes an intent, `accounts/intents/<user>.json`, which says what the change is and how far it got. Requests for one user are served one at a time, so a user has at most one intent.
- **At start-up, and before any request for a user who has one,** the service finishes or undoes each intent (section 6), then deletes it. Each intent says in advance which: a change is undone if it had not reached its commit point and finished if it had. Finishing and undoing are made of the same idempotent steps, so an interruption during recovery is recovered the same way at the next start.
- **Nothing is retried in a loop to make a state right.** Kernel state (open devices, mounts) is not durable: after a power cut nothing is open, and after the service is killed the start-up pass closes or locks what it finds (section 7).

## 6. Operations, step by step

After each step: what a power cut there leaves behind, and what the next start does.

### 6.1 Password change (`passwd USER`, current and new password)

Precondition: the current password opens the password slot `M` (`crypt_volume_key_get` on `M` gives the volume key). `N` is the lowest free slot.

| # | Step (each durable) | A cut after it leaves | The next start |
| --- | --- | --- | --- |
| 1 | Intent `{passwd, old M, new N, phase: adding, before: active slots, luksUuid}` | old opens | undo: nothing to remove |
| 2 | Add slot `N` with the new password from the volume key; `fsync` | old and new open | undo: destroy `N`; old opens |
| 3 | Check that the new password, on `N`, gives the same volume key; read `N`'s fingerprint `F` | old and new open | undo: destroy `N` |
| 4 | **Commit:** intent phase `verified`, with `F` | old and new open | finish: steps 5 to 8; new opens |
| 5 | Header copy of the record: password slot `N` with fingerprint `F`, generation + 1 | old and new open | finish |
| 6 | Area copy, the same | old and new open | finish |
| 7 | Destroy slot `M`; `fsync` | new opens; cut inside it: see below | finish |
| 8 | Delete the intent | new opens | nothing |

"Opens" in this table means passes the full check of section 18.1, not only that LUKS accepts it. Until step 6 the area record names `M` with its fingerprint, which nothing has touched; from the commit on, recovery writes `N` and `F` before anything else, and `F` is checked against slot `N` before it is used (a committed intent whose `F` is missing or differs is stale and changes nothing). So the full check never refuses the winning password as a mismatch at any cut, and the recovery slot and its fingerprint are never touched. The unit test `the_full_check_holds_at_every_interruption_of_a_password_change` checks this at every step, and at every step of a recovery interrupted in turn, for both passwords and the recovery key.

At every instant at least one of the two opens the folder: `M` is untouched until step 7, and `N` is verified and on disk before the commit at step 4. After recovery exactly one does: the old one if the cut came before step 4, the new one after. The recovery slot is never touched. The folder may be open or closed; nothing in it is written.

**A cut inside step 7.** libcryptsetup destroys a slot by wiping its key material (and syncing), then writing the header without it (`LUKS2_keyslot_wipe`). A cut in between leaves `M` listed in the header with its material wiped, so it opens nothing; the reverse order (header written, material still there) does not occur, and would leave unreachable material that also opens nothing. Either way the old password no longer opens the folder and the new one does. Recovery is at the commit point's side, so it finishes: it sees `M` still listed and destroys it again, which is the same call. A unit test leaves the destruction half-done in the model; Part P aims real interruptions inside step 7 (section 12).

**Recovery never touches a slot this change did not add or replace.** The intent records the active slots when it was written (`before`) and the image's LUKS UUID. Before the commit, undo destroys `N` only if `N` is active now, was not active in `before`, and no record names it. After the commit, finish destroys `M` only if the record no longer names it. A committed intent for which `N` is not active, `N` was already active in `before`, `M` was not, or the record's password slot is neither `M` nor `N`, is stale: it is dropped and nothing is touched. An intent whose UUID is not the image's (the account was wiped and made again) is dropped. Requests for a user are served one at a time and recovery runs before each, so a stale intent should never exist; these checks make sure it cannot do harm if it does. Unit tests cover each case.

### 6.2 Record change (`update`, `admin`)

1. Intent `{update, record: the new record}`. 2. Header copy. 3. Area copy. 4. Delete the intent. Recovery always finishes (steps 2 to 4 from the intent's record). No key slot is involved, and the folder is not touched. `admin off` is refused for the last administrator before any step (D131).

### 6.3 Creating an account

1. Intent `{create, user, uid}`. 2. `<user>.home.new` in the images directory: created (`O_EXCL`, no links followed), NOCOW, size set, the header region allocated. 3. A random volume key; LUKS2 format (label the user name), the password slot, the recovery slot with a new recovery key, their fingerprints and the volume key's check, header copy. 4. Opened as `home-<user>`; btrfs made; `home`, `home/apps`, `home/config`, `home/user` as subvolumes with their owners and modes, the XDG folders and an empty git config under `config` (spec 04 section 9.3), the in-folder copy; closed. 5. `fsync` the image; rename it to `<user>.home` (`RENAME_NOREPLACE`); `fsync` the directory. 6. Area record. 7. Delete the intent.

Every account gets a recovery key at creation; the request has no way to leave it out (crash review, finding 3). The volume key exists only in memory from step 3 until the slots are written, and is zeroed then.

Recovery: if the area record exists, delete the intent (it was complete); otherwise close any device the creation opened, and remove the image (`.new` or renamed) and the intent. A create cut short is undone, never finished: its recovery key was never shown to anyone.

**The window.** From step 6 (the area record) until the reply reaches the client, the account exists and its recovery key has not been shown. A cut in that window leaves an account whose key nobody saw: the client sees no answer, and a retry says the account exists. Nothing closes the window today; section 15 question 2 asks whether to.

### 6.4 Wiping an account (D128)

After the last-administrator check (D131) and sign-out: 1. Intent `{wipe}`. 2. The record's `vkCheck` and UUID added to `revoked` (atomic write; skipped if already there). 3. Destroy every key slot; `fsync`. 4. Close any device left, remove the image; `fsync` the directory; remove the mount point from `/home`. 5. Remove the area record. 6. Delete the intent. Recovery always finishes: once the intent exists the account is going away. An entry at the image's name that is not a regular file (a link, a pipe) is treated as no image: nothing is followed, and it is removed by name.

### 6.5 Sign-in

1. Finish any intent of the user. 2. If the folder is open: the full check of section 18.1 on the image now at the user's name, without opening anything; lock the root if it is not; answer. 3. Otherwise clear what an interrupted sign-in or sign-out left (an open `home-<user>` with nothing mounted from it). 4. Open the image file (section 2), read the header from it, and run the full check of the password (section 18.1). Nothing is opened, mounted or done as the user before it passes. 5. Open the volume as `home-<user>` with the volume key the check gave (`crypt_activate_by_volume_key`, discards allowed); zero the key. 6. Mount the top level at `/run/rouge/accounts/mnt/<user>` (root-only), refresh or read the in-folder copy, make `/home/<user>` on the tmpfs, attach `home` there (`open_tree` and `move_mount` from a descriptor beneath the top level), attach each of `apps`, `config`, `user` onto itself the same way, make `/home/<user>` read-only (`mount_setattr`), unmount the top level. Mount options: `nodev,nosuid,compress=zstd:1,discard=async`.

Nothing here is durable, so a power cut at any point leaves a closed folder. A service killed between steps 5 and 6 leaves an open device with nothing mounted, which the next start closes; the client saw no answer and signs in again.

### 6.6 Sign-out

1. End the user's programs (SIGTERM to the user's slice and processes, 5 s, then SIGKILL; each signal sent through a pidfd, after checking the process still belongs to the user, so a reused process ID is never signalled). Trim the folder (`FITRIM` on its file system), so the blocks it freed go back to the partition now rather than when btrfs's delayed discard gets to them (section 10). 2. Unmount `apps`, `config`, `user`, then `/home/<user>` (retried for up to 5 s while busy). 3. Close `home-<user>` (retried for up to 10 s; the loop device goes with it). 4. Check that nothing is mounted and the device is gone. The root is never made writable on the way.

### 6.7 Start-up

In order, before the socket accepts anything: make the images directory root-owned 0700; create the area's `accounts/` folders and its `key` if missing; then, for every name that has an intent, an image, an unfinished `.home.new` or a record, under that user's lock: close and remove an unfinished image without an intent; take the image back in if it has no record (section 3; also when its intent is a password or record change, so that recovery then has a record to work from); recover the intent; rewrite the header copy if its generation differs from the record read under the same lock. Then, for each user, close an open device with nothing mounted and lock every open folder whose lock is missing; then start the userdb socket and the service's socket. A step that fails for one user (a bad image, an unreadable header) is logged and costs only that user.

### 6.8 Test hook

The test image needs cuts at exact steps (section 12). If `/run/rouge/accounts/test-pause` (root-only, in memory) names an operation, a user and a step, the service removes the file at that step, writes `/run/rouge/accounts/test-paused`, logs a line and waits until that file is removed (or it is killed, or the power is cut). **The hook is not in the product binary.** It is compiled only with the cargo feature `test-hook`. The test image alone gets a second build, `test/accounts-test-hook.bst`: the binary at `/usr/libexec/rouge/rouge-accounts-test-hook` and a drop-in that makes `rouge-accounts.service` run it. The product image's service has no hook (checked: the path is not in its binary).

## 7. Taking a folder back after a crash

- **Power cut:** nothing is open after the reboot. Intents are recovered at start-up. btrfs replays its log at the next mount; nothing like homed's "dirty" state exists.
- **The service killed or restarted:** systemd restarts it (no start limit). Open folders stay open and signed in; the start-up pass locks any whose lock was not complete and closes any device that was opened but not mounted. The interrupted request is answered by nobody; the client sees an error, and the same request then succeeds.
- **The area's records lost:** every folder is taken back in from its header copy (section 3), administrator flag included, before the first request; display names come back at each user's next sign-in.
- **The area lost** (TPM cleared or another machine): its `key` is gone, so no header copy verifies and no folder is taken back in automatically. Taking in a folder from another machine is not built (section 11).

## 8. Errors that are not interruptions

A step that fails with an error (a full disk, an I/O error) stops the operation, and the service runs the same recovery for that user at once and answers with the error. A password change that fails before its commit point leaves the old password; after it, the new one. A partition so full that the header copy or the area cannot be written leaves the intent in place, and the next request or start finishes it.

## 9. userdb, PAM, and who may ask what

- **userdb.** The service listens on `/run/systemd/userdb/io.rouge.Accounts` (mode 0666; the records hold nothing secret) and answers `io.systemd.UserDatabase.GetUserRecord`, `GetGroupRecord` and `GetMemberships`, single and enumerated, from an in-memory copy of the records refreshed after every change. It never waits for a user's lock, so name lookups do not stall while a password changes. Because any program can connect, it is bounded (security review, finding 3): a request may be at most 64 KiB and must arrive within 30 s; a reply must be taken within 10 s; one UID may hold 16 connections at once, root 64, everyone together 256, and a connection over a cap is closed at once. Each connection is a thread with a 256 KiB stack, so the caps bound the threads and their memory too. The numbers are about ten times what a busy desktop needs (a sign-in opens a handful of lookups) and small enough that a flood costs a few megabytes. The unit adds `LimitNOFILE=4096` (descriptors well above the caps). The service is built with `panic = "abort"`, so a bug that panics ends the process and systemd restarts it, rather than leaving it alive without its listener. nss-systemd is in the image's name service configuration (`passwd: files systemd`, from systemd's factory copy of `nsswitch.conf`), so `getent`, `id`, `ls` and logind see our users. A user record has no password hash; nss-systemd gives such a user a locked shadow entry (`!*`), so `pam_unix` cannot sign them in with an empty password (checked by test O2).
- **PAM.** Our own PAM service, `/etc/pam.d/rouge-signin`, for the sign-in screen and anything else that signs a user in: `auth` runs `pam_exec expose_authtok` with `rouge-accounts pam`, which sends the password to the service as a `signin` (opening the folder, or checking the password if it is open), then `pam_permit` (so that setting credentials, which `pam_exec` ignores, succeeds); `account` checks the account exists; `password` is `pam_deny` (a password change goes to the service, which needs the current password); `session` runs `pam_keyinit`, `pam_limits` and `pam_systemd` (logind). freedesktop-sdk's `system-auth`, with `pam_systemd_home`, is left as it is: no PAM service we use includes it, and with homed never started `pam_systemd_home` has nobody to call. Sign-out is a request to the service, not a PAM session close.
- **Secrets in memory.** Passwords and recovery keys are zeroed after use in the request, the reply and the client; the volume key is held only between the check and the open (section 18.1) and zeroed on every path. The service turns off core dumps (`prctl(PR_SET_DUMPABLE, 0)`, `LimitCORE=0`). The client never prints a recovery key when its output goes to the journal.
- **Parsing.** Every parse of something read from disk or a folder (the header copy, the record, the intent, the in-folder copy) returns an error on bad input, never panics: lengths, slot numbers and counts are bounded, IDs are checked to fit, hex is decoded byte by byte. A bad image or record costs only its own account (tested by `hostile_tokens_and_records_are_errors_not_panics`).
- **Root only.** The service's socket is root-only (0600), as before: only root asks it anything, the future sign-in screen through PAM or the socket. Who else may ask what is still spec 23 question 5.

## 10. Disk use (Q121)

**Chosen: sparse images whose size defaults to the whole partition, with discard.** A folder takes on the partition what it holds, and gives back what it frees: btrfs inside discards freed blocks (`discard=async`), dm-crypt passes them on (discards allowed), and the loop device punches them out of the image file. btrfs's asynchronous discard waits before it discards, so sign-out also trims the folder (section 6.6). Free space is shared between users as D101 intends, and no size is fixed: by default each folder may grow to the whole partition. `create --size` still caps a folder (the tests use 1 GiB).

**Why this is safe here and was not with homed.** With homed a full partition reached the folder's file system during a password change, which then failed after the key slots were replaced (spec 23 section 6.6). Here a password change or record change writes only into the header's region (allocated at creation, overwritten in place, copy-on-write off) and into the machine area (a preallocated image), so a full partition cannot make either fail half-way; and if it did, the intent finishes or undoes it. What a full partition still does: writes inside a folder fail, and btrfs inside may turn read-only until the folder is closed and space is freed. That is lost unsaved work, not a lockout. Part C measures it.

**The alternatives and what they cost:**

| Layout | Free space shared | Cost |
| --- | --- | --- |
| Sparse, discard (chosen) | Yes | A full partition makes writes in every open folder fail; no reserve keeps one user from filling the disk for all |
| Allocated in full (the homed wrapper's) | No: every folder holds its whole size from the day it is made | Against D101 |
| Allocated in full at sign-in, given back at sign-out (homed's default) | Partly | Lost about 256 MiB of partition per sign-in on btrfs (spec 23 section 6.7) |
| Sparse plus a reserve the service keeps free | Mostly | A reserve file or quota to manage; not built |
| One btrfs subvolume per user with fscrypt | Fully, with no image | Not in a released kernel, nor in mainline: see below. When it ships it removes the image file and the loop device; it would be a new storage backend behind the same record and slots |

**btrfs and fscrypt, checked 2026-12-15.** At the [v7.3 tag](https://github.com/torvalds/linux/tree/v7.3/fs/btrfs) (our kernel is 7.3.8) and on mainline at [741be8d](https://github.com/torvalds/linux/tree/741be8d29b7ed4f9410ff8e70589e93b816f150a/fs/btrfs) (7.4-rc7), `fs/btrfs` has no `fscrypt.c`. Its `super.c`, `ioctl.c` and `Kconfig` have no `fscrypt_operations`, no `s_cop`, no `FS_ENCRYPTION` and no encryption-policy ioctl. `inode.c` uses `struct fscrypt_str` and `fscrypt_name` 47 times at both refs: those are name-handling helpers btrfs has used for years, not encryption. A first check on 2026-12-14 read those 47 uses as encryption support on mainline; that was wrong. The conclusion stands either way: no kernel we can ship encrypts btrfs with fscrypt.

Measurements: section 13.

## 11. Deliberately not built

- Locking folders at sleep, the TPM-bound slot of D120, restart-and-resume, a cloud-held recovery key: the key-slot kinds leave room for each.
- Resetting a forgotten password with the recovery key (signing in with it works; replacing the password with it is a user-facing flow for the owner to decide).
- Making a new recovery key, renaming an account, resizing a folder, pictures (homed's blob directories).
- Taking in a folder made on another machine, or after the machine area was lost (section 7).
- A rate limit or back-off on wrong passwords (homed had 30 a minute per user). Requests for one user are served one at a time, and a wrong password costs one argon2id run (about 1 s, up to 512 MiB and 4 threads) plus one minimal PBKDF2 run. So the online guess rate is about one per second per user. Guesses against different users run in parallel, each with its own argon2id run, limited by the processor and memory. Only root can ask (the socket is 0600), so the guesser is whatever root program takes passwords, such as the future sign-in screen. Offline, against a stolen disk, each guess costs the same argon2id run. Section 15, question 4.
- Per-user key slots on the machine area (spec 04 section 3.6), unchanged from spec 23.
- Signing out when the last PAM session ends.

## 12. Build and tests

- **Build switch.** A BuildStream option `accounts` in `os/project.conf` (`own`, the default; `homed`), passed by `base.yml` from its `accounts-service` input. `own` builds `rouge/accounts.bst`: the service without homed, its unit, the PAM service and a drop-in (`ConditionPathExists` on a path that never exists) that keeps `systemd-homed`, `systemd-homed-activate` and `systemd-homed-firstboot` from starting; homed's binaries stay in the image, as part of freedesktop-sdk's systemd, which we do not patch. `homed` builds `rouge/accounts-homed.bst`: the same crate with the cargo feature `homed`, the wrapper's unit and drop-ins (moved from `files/machine-area/` to `os/accounts/homed/`), and freedesktop-sdk's `systemd-homed-firstboot`, as on `main`. Both share their pinned crate list (`os/include/accounts-sources.yml`). The machine area no longer makes or binds homed's `cards/` unless the homed variant sets `ROUGE_AREA_HOMED_CARDS=1` (a drop-in that variant installs). The harness is written for `own`; the homed variant is kept buildable, not tested.
- **Unit tests** (`cargo test`, no VM): the password change, record change, create and wipe against an in-memory model of a LUKS2 header with atomic writes, with a crash injected after each step and an error injected at each step; after each, recovery runs and the test checks that at least one password opened the folder throughout, that exactly the intended one does afterwards, and that the recovery key still does. The same LUKS2 calls against real libcryptsetup 2.8.9 on an image file, where the machine allows it.
- **The harness** (os/tests/accounts.py, accounts-guest.py) runs against this service. Changes, none loosening a fail condition or lowering a count:
  - Part B "homed killed" becomes **B-restart**: the service restarted with `systemctl restart` at a random moment of a request (its stop signs everyone out while a request is in flight). "Service killed" (SIGKILL) stays as B-frontend. Same counts.
  - Two parts added for password changes: **P-power**, power cuts during a password change, every second one at an exact point of section 6.1 by the test hook (section 6.8): after step 1, 2, … 7 in turn, and an eighth point inside step 7 (the service held after step 6, let go, and interrupted a random 0 to 5 ms later, aimed at the old slot's destruction; whether a given one landed inside it is not observable from outside, and the recovery log line says whether slot M was still listed). The others come at random moments into the request; **P-kill**, the same with the service killed (SIGKILL) instead. Full counts: 300 power cuts (three jobs of 100, P-power-1 to -3) and 350 kills (two jobs of 175, P-kill-1 and -2); short: 14 of each. An interruption that comes after the request ended is not counted and is tried again, as in Part B. After each, both passwords are tried on the closed folder: one must open it (fail condition 1), never both, and after a step boundary the one section 6.1 says (old before the commit at step 4, new from it): new fail condition X. The recovery key must still open it. Then the usual check of every user. The results give, per point, the interruptions landed and which password opened afterwards (old, new, both, neither). With B-power's 34 password changes, a full run interrupts 334 password changes by power cuts and 350 by kills, against homed's 1 lockout in 34.
  - Fail condition 5's probe still runs; with no window, any file it gets into the root fails the part.
  - O2 expects exactly `apps`, `config`, `user`, and checks the user through NSS (`getent passwd`, `id -Gn` with `wheel` for an administrator and not for the other, a locked or absent shadow entry). O1, O5, O6 and O8 look at the area's `accounts/` (and its signing key) instead of homed's directories and key pair, and no longer expect homed to be active. O10 also fails if homed, homework or homectl ran at all: checked at every boot of every part (a run fails the part like a crash). New: O11, sign-in through PAM (`rouge-signin`, by `pam_authenticate` and `pam_acct_mgmt` through libpam), with a wrong and a right password; O12, disk use (section 10): 256 MiB written in a folder must take at least 200 MiB on the partition and give at least 200 MiB back by sign-out.
  - The pace the tests keep (25 authenticating requests per user per minute, under homed's limit) is kept, so counts and timings stay comparable; our service has no such limit.
  - A password change no longer passes the recovery key.
  - Part B's random moments, the probe of fail condition 5, and every count of spec 04 section 14.1 are unchanged.
  - Part F empties the area's `accounts/users/` instead of homed's records (the signing `key` is kept, as homed's key pair was).
  - Crash scan: also lines of `rouge-accounts` (Rust panics), as before.
  - After the reviews of 2026-12-15 (section 19), none loosening a fail condition:
    - Setup creates its accounts without asking for a recovery key and fails if one is not returned.
    - Part P: a password check after an interruption that fails for any reason other than a wrong password (an I/O error, an unreadable header) was counted as "neither opens"; it is now its own outcome, "inconclusive", which also fails the part. An interruption counts as landed only if it came after the request started and before the reply, and the request did not succeed before it.
    - Part P: a sign-in refused with `ImageMismatch` after an interruption, for either password or the recovery key, is counted on its own and fails the part (`image_mismatch` in the results).
    - The unit test of the recovery of an interrupted password change also checks which steps each recovery reached.
    - B-restart keeps the earlier landing rule: a restart lands if it was asked for while the request was running. A restart is a clean stop: `ExecStop` signs everyone out, which waits for the request in flight, so the request ends, usually with success, and only then does the service stop. The journal of short run 49513126860 shows this: each stop started during a password change and completed after it. Requiring the request to fail, as for a kill, made B-restart unable to land at all (0 of 21 in that run). Its fail conditions are unchanged. Its results line reports the in-flight requests that completed and those that failed (`inflight_completed`, `inflight_failed`). A request that fails during a clean stop is a finding: it is an event that fails the part, listed with its error. The full run 49542166157 started before this count was added, so its line does not have it.
    - P-kill, after full run 49542166157: its one job reached the six-hour limit of a hosted runner at 217 of 350 landed kills (480 attempts), with no fail. The kills aimed inside step 7 rarely landed: `systemctl kill` takes a few milliseconds, longer than steps 7 and 8 together (about 7 ms from the hold after step 6 to the reply), so the change usually finished first and the attempt was tried again. The harness now sends SIGKILL straight to the service's main process (read before the request) and then runs `systemctl kill` as before; the aim is 0 to 5 ms after the hold; and the 350 kills are split over two jobs of 175. Counts and fail conditions are unchanged.
    - **What B-restart no longer shows: an interrupted request.** It shows that a clean stop, at any moment of a request, leaves every account working. A request cut short is Part P-kill's case (and B-frontend's), including the one where systemd's stop timeout turns a slow stop into a kill: the unit's `TimeoutStopSec` is 5 minutes, after which systemd sends SIGKILL. A stop lasts as long as the request in flight (a password change takes about 5 to 7 s, almost all of it key derivation) plus signing everyone out (up to about 5 s per signed-in user to end programs, then the unmount and close retries of section 6.6). A password change cannot outlast 5 minutes unless the machine is stalled, for example swapping hard during the 512 MiB key derivation. If it does, the kill comes in the middle of the change, which is exactly what P-kill covers: an interrupted password change recovered at the next start.
    - Two harness bugs fixed after short run 49513126860: Part C freed the partition at the old path (`/home/.ag-fill`) after the images moved, so the partition stayed full and the sign-in "after freeing space" was refused; and Part D's report of a request that still fails crashed the driver (a clash of argument names), which ended Parts C, D and E as a harness error.
    - New ordinary-path tests: O13 to O15 (section 19, security finding 1: a link at a mount point, a link at the image's place during a creation, a wipe through a link) and O16 to O19 (section 18.1: another image under the name, an earlier copy restored, a key slot added with the right volume key, a wiped account's image put back), each closed and, where it applies, already open.

## 13. Results

All numbers below were read from the results files of the runs named (`stress-results.txt`, `results.json`), x86_64 under Secure Boot with throwaway test keys, image from base run 49452993304.

**Ordinary path** (O, in base run 49452993304 and again in run 49464475666): O1 to O12 pass.
- O2: `getent`, `id` and `id -Gn` know both users through userdb, `u1` is in `wheel` and `u2` is not, and the shadow entry is `!*`. The header shows argon2id (512 MiB, 4 threads) for the password slot, PBKDF2 for the recovery slot, and the `rouge-account` token.
- O10: no crash, and homed did not run at any boot.
- O11: PAM refuses a wrong password (`pam_authenticate` 4) and opens the folder with the right one.

**Disk use (O12, Q121).** A new 1 GiB folder takes 16.5 MiB on the partition (the allocated header region plus btrfs's own metadata). Writing 256 MiB of random data in it grew the image by 256 MiB. Deleting it gave all 256 MiB back within 30 s, before sign-out (asynchronous discard). The trim at sign-out reported 952 MiB (the free part of the folder) and left the image at 16.5 MiB. Part C (partition full) is below. Not measured: performance of the loop and dm-crypt path against a full-size image, and space over many weeks of use.

**Stress test, full counts** (run 49464475666):

| Part | Verdict | Counts |
| --- | --- | --- |
| A | pass | 1000/1000 rounds, 3200 requests, 0 failed; probe 880,127 attempts, 0 writes in the root; median password change 6.8 s, sign-in 1.5 s, sign-out 0.13 s |
| B-power | pass | 100/100 landed in 107 attempts (34 password changes, 22 sign-ins, 22 record changes, 22 sign-outs), 108 boots; recovery key opened 107/107 |
| B-restart | pass | 100/100 landed in 106 attempts, same split; recovery key 106/106 |
| B-frontend | pass | 100/100 landed in 100 attempts, same split; recovery key 100/100 |
| C | pass | 2 cases. Folder full: password change, record change, sign-out and sign-in all succeeded. Partition full: password change and record change succeeded; sign-in refused with `NoDiskSpace` (btrfs could not mount), then succeeded with the new password once space was freed; recovery key 2/2 |
| D | pass | 200/200 concurrent pairs, 0 refused or failed |
| E | pass | 100/100 sign-outs with files open, a bwrap sandbox and a podman container running in every one; device closed in at most 0.02 s; programs ended in at most 5.14 s |
| F | pass | 100/100 restarts (50 with the area's records emptied, 10 power cuts); 50/50 taken back in from the header copy with the administrator flag right at once (0 needed a sign-in first) |

Fail conditions 1 to 5 counted 0 in every part.

**Part P, interrupted password changes.** In run 49464475666 every part met its count with every fail count 0, but each was marked as a harness error. At the point inside step 7, the change often ended before the interruption came, and the harness wrongly reported that as the step not being reached (section 12). Those attempts were retried, as intended. Numbers from that run (landed: old opens / new opens / both / neither):

| Point | P-kill | P-power-1 | P-power-2 | P-power-3 |
| --- | --- | --- | --- | --- |
| after step 1 | 22: 22/0/0/0 | 7: 7/0/0/0 | 7: 7/0/0/0 | 7: 7/0/0/0 |
| after step 2 | 22: 22/0/0/0 | 7: 7/0/0/0 | 7: 7/0/0/0 | 7: 7/0/0/0 |
| after step 3 | 22: 22/0/0/0 | 6: 6/0/0/0 | 6: 6/0/0/0 | 6: 6/0/0/0 |
| after step 4 (commit) | 22: 0/22/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 |
| after step 5 | 22: 0/22/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 |
| after step 6 | 22: 0/22/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 |
| after step 7 | 22: 0/22/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 |
| inside step 7 (aimed) | 21: 0/21/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 |
| random moment | 175: 175/0/0/0 | 50: 50/0/0/0 | 50: 50/0/0/0 | 50: 50/0/0/0 |
| total | 350 (429 attempts) | 100 (118) | 100 (131) | 100 (116) |

The recovery key opened the folder after every one (350/350, 100/100 ×3). Interrupted password changes in this run: 300 by power cut in Part P plus 34 in B-power, 350 by SIGKILL in Part P plus 34 in B-frontend, and 34 by restart in B-restart. None left both passwords opening, none left neither, and none at an exact point left the wrong one.

Random moments all landed before the commit. A change takes about 6.8 s, most of it argon2id work: checking the old password, libcryptsetup's benchmark and derivation for the new slot, and checking the new slot (inferred from the steps, not timed one by one). The commit comes after all of it. So the random half exercised mostly steps 1 to 3. The exact points cover the rest.

Whether an "inside step 7" interruption fell inside the slot's destruction, rather than just before or after it, cannot be seen from outside. Each did fall between step 6 and the reply.

The rerun with the harness fixed: run 49505739820 (Part P only), section 13.1.
## 14. Choices made on the owner's behalf

1. The record holds no password hash; LUKS2 is the only password check.
2. The root is owned by root (group the user, 0750) and always read-only; homed's ownership requirement is gone.
3. Three copies of the record (area, header identity copy, in-folder copy), with the area authoritative.
4. The header copy carries the administrator flag in clear (HMAC-protected); the display name only inside the folder and the area.
5. Sparse images, size defaulting to the whole partition, discards on (section 10).
6. Key derivation: argon2id about 1 s and at most 512 MiB for passwords, PBKDF2 at the minimum for the recovery key.
7. IDs from 1000 to 59999; user's group with the same ID.
8. Sign-in accepts the recovery key; a password change does not.
9. Recovery of a create always undoes it.
10. A test hook in the service, compiled only into the test image's binary (section 6.8).
11. The userdb service name `io.rouge.Accounts` and the PAM service name `rouge-signin`.
12. A trim (`FITRIM`) of the folder at every sign-out, so freed space returns at once.
13. Administrators are the members of `wheel`, through userdb memberships (as with homed's `--member-of=wheel`).
14. The pace the tests keep under homed's old rate limit is kept, for comparable counts.
15. Records without `vkCheck` (made before section 18.1 was built; test machines only) are refused, not trusted at their next sign-in. Such accounts must be made again.
16. The users' partition is mounted at `/var/lib/rouge/homes` and `/home` is a tmpfs of mount points (section 2).
17. userdb's limits (section 9): 64 KiB per request, 30 s to send it, 16 connections per UID, 64 for root, 256 in all.
18. Sign-in tries only the slots the record names, password first; an image that is not the account's is refused as `ImageMismatch`, which does not say which check failed.
19. A wiped account's volume-key check is kept in the area for good (`revoked`), so its image is never taken back in.

## 15. Questions for the owner

1. **Shared free space, no reserve.** All accounts share the disk's free space; no account has a fixed share. The cost: one user, or one runaway app, can fill the disk. Then saving fails in every other signed-in user's folder too, until space is freed. Nobody is locked out and nothing already saved is lost, but unsaved work can be. Do we want a reserve? Each user could keep some space nobody else can take, or the system could keep a reserve that only sign-in and the account service may use.
2. **An account whose recovery key was never shown.** If the power is cut, or the service stops, after an account is created but before the screen shows its recovery key, the account exists and nobody has seen its key. Should the service notice this, from a mark it keeps until the key has been shown, and offer a new recovery key at the user's first sign-in?
3. **Forgotten password.** Signing in with the recovery key works today, but a user who forgot their password cannot set a new one with it: a password change asks for the current password. Should "I forgot my password", with the recovery key, set a new password?
4. **Wrong passwords.** There is no limit on how many wrong passwords can be tried. Each try takes about a second, so about 3,600 tries an hour per account (section 11). Should the service slow down or pause after, say, 5 or 10 wrong passwords in a row? If so, what should the sign-in screen show: "Wait 30 seconds before trying again", a growing wait, or a lock until an administrator unlocks it?
5. **What someone with the disk in hand can still do** (section 18.3, to be read as written there): deny service, roll back a folder's contents under its current header, read metadata, read old copies with a secret they once held, and replay a wiped account if the area loses `revoked` but keeps its key. Are these accepted as limits?

## 16. Proposed edits to other specs and the tracker

The orchestrator makes these. Nothing below has been edited.

- **Spec 04 section 1.1.** The folder's root is owned by root (group the user, 0750) and always mounted read-only. homed's two exceptions to D25 (`.identity`, `.identity-blob`) and the write windows are gone.
- **Spec 04 section 3.6.** The machine area holds `accounts/` (records, intents, the signing key) instead of homed's `cards/`.
- **Spec 04 section 8.** The account service owns the folders directly (LUKS2 through libcryptsetup), not through homed. Users reach the system through userdb and the PAM service `rouge-signin`.
- **Spec 04 section 14.1.**
  - Part B "homed killed" becomes "service restarted".
  - Add Part P (interrupted password changes, by power cut and by kill, at each step and at random moments) and fail condition X (after an interrupted password change, both passwords open, or the wrong one does).
  - Name the counts of section 12.
- **Spec 23.** Point to this spec for the service as built after D134. Section 2.2 (the homed wrapper) becomes history. Questions 1 (the recovery key needed for a password change) and 3 (full-size images) are answered by sections 4 and 10 here.
- **Tracker.**
  - Q121: proposed answer, sparse images with discard and a trim at sign-out, with the measurements of section 13. The reserve question is section 15, question 1.
  - D134: link this spec and its results.
  - New questions: section 15, questions 1 to 4.
- **Spec 04, for the move of the images to `/var/lib/rouge/homes`** (section 2; security finding 1):
  - Section 1.3, the layout diagram: `@homes → /var/lib/rouge/homes` (nodev, nosuid, noexec; root-only), and a new line `/home → tmpfs` holding only the mount points `/home/<user>`, made by the service at sign-in. The `cards/` lines go (section 3.6).
  - Section 1.3, "Today's build": the users' subvolume is mounted at `/var/lib/rouge/homes`, and `/home` is in memory.
  - Section 1.5 (boot to desktop), step 1: `@homes` is mounted at `/var/lib/rouge/homes`; `/home` is a tmpfs; homed's signing key is no longer derived (the area's `accounts/key` replaces it).
  - Section 1.1: `/home/alice` is a mount point on an in-memory `/home`, not a directory on the partition, so nothing on the disk can stand in for it. Nothing changes for what the user sees.
  - The account list (the table in section 5 and H4 in section 6): accounts come from the service's records, not from discovering `/home/*.home`. The images are in `/var/lib/rouge/homes/*.home`, read by the service only.
  - Section 10 (wiping an account), step 2: the service destroys the key slots and removes `/var/lib/rouge/homes/<user>.home`; there is no `homectl remove`.
  - The factory reset (section 10) is unchanged: it recreates `@homes` whatever it is mounted on.
  - Agent containers and Flatpak sandboxes (section 9) keep `HOME=/home/<user>`; nothing there names the partition.
- **The homed variant's known exposure** (section 19), to note where spec 23 describes the wrapper.
- **Files outside this spec's own list, edited because the build needed them** (for review):
  - `os/project.conf` (the `accounts` option);
  - `os/elements/oci/test/stack.bst` (the test-hook element, own variant only);
  - `os/files/machine-area/` (the cards binding made conditional; the homed drop-ins moved to `os/accounts/homed/`);
  - `os/elements/rouge/system.bst` and `machine-area.bst`;
  - `os/files/bootc/rouge-data-mounts` (the layout of section 2, chosen by a marker file the service's element installs; directed by the coordinator);
  - `os/tests/integrity.py`: E1, U1 and U2 now look for `@homes` at `/var/lib/rouge/homes`; E1 also checks that a file written in `/home` (now in memory) is gone after a reboot. They failed in base run 49513126860 only because they looked for `@homes` at `/home`. The homed variant is not tested by them.

## 17. What can be deleted once this is accepted

- `os/accounts/src/server.rs`, `homed.rs` and `dbus.rs`, and the `homed` cargo feature with its `cfg` gates in `main.rs`, `mounts.rs` and `util.rs`. The functions gated there (`lock`, `release`, `open_root`, `kill_root_writers`, `points_of_source`, `window`) go too.
- `os/accounts/rouge-accounts.service` (the wrapper's unit) and `os/accounts/homed/`.
- `os/elements/rouge/accounts-homed.bst`, the `accounts` option in `os/project.conf`, the conditionals in `system.bst` and `oci/test/stack.bst`, and the `accounts-service` input of `base.yml`.
- The `ROUGE_AREA_HOMED_CARDS` branch of `os/files/machine-area/rouge-machine-area`, and `Before=systemd-homed.service` in its unit.
- In the harness:
  - the windows log reading (`windows()`), kept only so fail condition 5 still counts any probe write;
  - the pacing under homed's rate limit;
  - mentions of homed in comments.

## 18. Binding an image to its account, replay, and who is asking

Written in answer to the security review of 2026-12-15 (findings 2 and 6, and "who may call what"). Sections 18.1 to 18.3 were agreed by the coordinator and are built; section 18.4 is still a proposal, not built.

**The problem.** The partition that holds the images is neither encrypted nor verified. Today a password is right if it opens *any* key slot of *whatever file* is at the image's name. Someone with the disk in hand can put there an image they made, with their own passphrase, under an administrator's name, and sign in as that account (finding 2). They can also copy a signed header copy today and plant it after the account is wiped, to have it taken back in as an administrator (finding 6). Comparing the LUKS UUID does not help: the UUID and the header copy are plaintext and can be copied into a forged image.

**What the disk holder cannot copy** is the volume key of a real image (it is only ever in a key slot, encrypted under a password or the recovery key) and anything in the machine area (TPM-encrypted). The binding rests on those two.

### 18.1 The binding

- **Volume-key check.** At creation the record gets `vkCheck` = SHA-256("rouge-account vk v1" ‖ LUKS UUID ‖ volume key). The volume key is 512 random bits, so the hash reveals nothing usable.
- **Slot fingerprints.** Each entry of the record's `keys` gets `fp` = SHA-256 over that key slot's KDF parameters, salt and encrypted key material, as read from the header (`crypt_dump_json` for the slot's JSON, then the slot's area read from the image). A slot that opens with a secret has exactly one fingerprint, and the fingerprint cannot be matched by a slot made for another secret, even by someone who knows the volume key: matching the encrypted key material under the same salt means knowing the secret.
- **Exactly what the fingerprint hashes,** in order: the bytes `rouge-account slot v1` and a newline; the slot's entry from the header's JSON (`crypt_dump_json`), reduced to `type`, `key_size`, `af` (`type`, `stripes`, `hash`), `area` (`type`, `encryption`, `key_size`, `size`) and `kdf` (`type` and `salt`, with `hash` and `iterations` for PBKDF2, or `time`, `memory` and `cpus` for Argon2), written as compact JSON with sorted keys; a newline; then the slot's whole binary area (offset and length from `crypt_keyslot_area`), read from the image file. The area's offset is left out, so the same slot moved within the header would match; its encrypted material would not change. The `vkCheck` hashes `rouge-account vk v1`, a newline, the LUKS UUID, a newline and the volume key.
- **Nothing else rewrites those bytes.** Read in libcryptsetup 2.8.9's source: a slot's material and parameters are written only by adding a slot (`LUKS2_keyslot_store`, from `crypt_keyslot_add_by_*` into a free slot) and by `crypt_keyslot_change_by_passphrase`; destroyed only by `crypt_keyslot_destroy`; and changed otherwise only by `crypt_keyslot_set_priority` (priority, not hashed), re-encryption and conversion to LUKS1, none of which the service calls. The automatic repair at load (`LUKS2_hdr_repair`, run only when the JSON fails validation) removes `kdf` keys that do not belong to the slot's type and changes no hashed value; restoring a damaged header copy from the good one copies the same content. The real-library test checks that a slot's fingerprint is unchanged by writing the token, reloading, and adding and destroying other slots.
- **The check at every sign-in and every password check** (including the "already open" path and a password change's check of the current password): `crypt_volume_key_get` with the secret, on the record's password slot and then its recovery slot only (a slot the record does not name is never tried), gives the volume key. It is accepted only if (1) the volume key's check equals the record's `vkCheck`, and (2) that slot is in the record, with a password or recovery kind, and its fingerprint equals the record's. Then the device is opened with `crypt_activate_by_volume_key`, so the KDF still runs once. Nothing is mounted and no user ID is used before the check passes. A failure is reported as `ImageMismatch: this folder's image cannot be used for this account`, distinct from `BadPassword`, the same whichever check failed, and logged.
- **The volume key in memory.** It is held in a buffer that is zeroed when dropped, on every path, success or error: at sign-in, from `crypt_volume_key_get` until `crypt_activate_by_volume_key` returns; in a password change, from checking the current password until the new slot is checked (step 3); at creation, from its generation until the slots are written. It never goes into a log line, an error, an intent or a record; only its hash does. libcryptsetup keeps its own copies inside its context and wipes them when the context is freed.
- **Interruptions never cause `ImageMismatch`** (section 6.1 for the password change). Creation writes `vkCheck` and both fingerprints into the header copy and the area record together, after the slots exist, and its recovery only undoes; recovery of a password change writes `N`'s fingerprint, checked against the slot, before it drops `M`. Unit tests check, at every interruption point of a password change, of its recovery, and of a creation, that the winning password and the recovery key pass the full check and that no secret gets `ImageMismatch`. Part P counts `ImageMismatch` on its own and fails if it ever appears.
- **Where the check lives.** In the area record (authoritative) and in the header copy, inside the HMAC-signed identity. The header copy must carry it so that taking a folder back in (the records lost, the area's key kept) restores a record that binds. A disk holder who reads it learns nothing they can use (as above).
- **Password change.** Step 2 adds slot N, then its fingerprint is computed. The intent records it, and steps 5 and 6 write it in both copies with the key list. Nothing else in section 6.1 changes. In particular the commit point and what a cut leaves are the same. After the change the old password's slot is gone *and* its fingerprint is gone from the record. A restored old image (an earlier copy of the file, with the old slot in it) is therefore refused for the old password, even though its volume key is the same.
- **Wipe.** The record goes, and the image's `vkCheck` goes into a revocation list in the area (`accounts/revoked`, one line per wiped account: UUID and `vkCheck`). Taking back in refuses any image on that list.

### 18.2 Consequences

- **Taking a folder back in after the records are lost** works as today, and the restored record binds. If the area's key is lost too (TPM cleared, another machine), nothing is taken back automatically, as today (section 7).
- **The recovery key** is a slot like the password: fingerprinted, accepted by the same check. Nothing changes for the user.
- **An account moved to another machine** needs an import flow (not built, section 11). The importing machine would verify the secret, re-sign the header copy with its own key, and write a fresh record with the same `vkCheck` and fingerprints. A copied image is never trusted on its own.
- **Records made before this change** have no `vkCheck`. Only test machines have them. They are refused (accounts are made again) rather than trusted at the first sign-in after the update (section 14, choice 15).

### 18.3 What someone with the disk in hand can still do

Stated as limits, not solved:

- **Deny service.** Delete, truncate or corrupt an image or its header, or fill the partition. The account cannot sign in, and its data may be gone. The check makes this a refusal, never a sign-in to something else.
- **Roll back the folder's contents.** dm-crypt gives no integrity. Data blocks from an earlier copy of the image, under the current header, open with the current password and show old contents, undetected. Detecting it would need dm-integrity or an authenticated mode, which costs space and write speed; not proposed now.
- **Read metadata.** User names (file names, header label), UIDs and the administrator flag (header copy), the folders' sizes and when they changed. No display name, no file names inside.
- **Someone who once held a secret** (an old password, or the recovery key from before) knows the volume key, and so can read any copy of the image they get, before or after a password change. LUKS does not re-key on a password change. Signing in with that old secret is refused (above), but the data is readable to them offline. Re-keying is not proposed.
- **Replay by a former owner** of a wiped account, with that account's own old secret, is refused while the revocation list exists. If the area keeps its key but loses `revoked`, such a replay is taken back in.

### 18.4 Who is asking (caller identity)

Today only root reaches the service, so "a user wipes only their own account unless an administrator" is enforced nowhere (security review, item 1). The proposal, not to build yet:

- **A second socket**, `/run/rouge/accounts/user.socket` (0666), for programs that run as a user (the settings app). The service reads the caller's UID and PID with `SO_PEERCRED` and acts for that UID. The root socket stays for the sign-in screen and the system.
- **On the user socket**, a user may:
  - change their own password (the current password is needed, as today);
  - change their own display name;
  - wipe their own account, with their password.
- **Administrator requests** on the user socket (create, wipe another account, administrator on or off) need a caller in `wheel` and the caller's own password in the same request, checked as in section 18.1. Being in `wheel` is not enough on its own, so a session left open is not enough either. polkit is not used: the image does not need it for anything else yet, and the check above is the same rule without it.
- **First line of defence: the socket is not reachable at all** from a Flatpak sandbox, from an agent's or a developer's container, or from an agent's own processes (agents run as the user). It is not exposed into those sandboxes and containers, and the agent manager's confinement gives agents no path to it. A test shows this when it is built: from each kind of sandbox and container, and as an agent, connecting fails.
- **Second: the caller's cgroup.** A caller whose cgroup is an app sandbox's (Flatpak's `app-flatpak-*`, our container apps' scopes) or an agent's is refused on the user socket, in case the first line ever leaks. Only the system's own settings app, outside any sandbox, may ask.
- **The PAM helper** stays on the root socket. Callers are limited per UID, as for userdb (section 9).

## 19. The reviews of 2026-12-15

Two reviews of this branch, a crash-consistency review and a security review, found defects that were fixed with a test that failed before each fix (unit tests, the root-only folder tests, or guest tests O13 to O19). The finding-by-finding account, with runs, is in the report to the coordinator; this section keeps what the spec must say.

**Finding by finding.** Commits: 9f72a1a (crash review), e8a82ec (security part A), 4276ca4 (security findings 2 and 6, section 18.1), 419db8d (a harness fix). "Unit" tests run with `cargo test`; "root" ones in a private mount namespace as root; O-tests in the VM. Each listed test was run on the code before its fix and failed there (O5 and O13 to O19 in run 49513187482, on the image of base run 49452993304), and passes after it.

Crash-consistency review:

| # | Finding | Status | Commit | Test |
| --- | --- | --- | --- | --- |
| 1 | Missing records can block recovery for good | Fixed: start-up takes an image back in before recovering a password or record change that has no record | 9f72a1a | unit `lost_records_during_a_password_change_are_taken_back_then_recovered` |
| 2 | Image existence checks drop storage errors | Fixed: a failed lookup is an error, and no intent is dropped on it | 9f72a1a | unit `a_failed_image_lookup_drops_no_intent`, `a_failed_image_lookup_is_an_error_not_absent` |
| 3 | An account can be committed without its recovery key reaching anyone | Fixed in part: every account gets a recovery key, with no way to leave it out. The window from step 6 to the reply stays and is stated (section 6.3); closing it is question 2 | 9f72a1a | unit `every_account_gets_a_recovery_key`; O5 and the harness's set-up (a creation without a recovery key fails) |
| 4 | Recovery can take a visible rename for a durable one | Fixed: recovery `fsync`s the image on every path before it drops the intent, and the intent is removed only after an `fsync` of the records' directory | 9f72a1a | unit `recovery_makes_what_it_found_durable_before_dropping_the_intent` |
| 5 | Reconciliation can write an obsolete record into the header | Fixed: the header is rewritten only under the user's lock, from the record read under it | 9f72a1a | unit `reconcile_never_writes_an_older_record_to_the_header` |
| 6 | An interrupted creation can leave a device open | Fixed: undoing a creation closes its device first | 9f72a1a | unit `a_creation_cut_with_its_device_open_leaves_no_device` |
| 7 | Repairing the lock is not repeatable | Fixed: every folder mount is made writable, whether it was just made or already there, before the root is made read-only | 9f72a1a, e8a82ec | root `lock_repair_makes_a_read_only_folder_writable` |
| 8 | Part P can accept an inconclusive check | Fixed in the harness: any refusal other than a wrong password is its own outcome and fails the part; `ImageMismatch` too | 9f72a1a, 4276ca4 | **No test of the harness itself.** The Part P runs after the fix show the outcome counted (section 13) |
| 9 | The model does not establish real storage durability | Accepted as a limit, stated above. The recovery test now checks which steps each recovery reached; a kill counts only if it came before the reply | 9f72a1a | **No test for torn writes, failed `fsync` or reordering** |

Security review:

| # | Finding | Status | Commit | Test |
| --- | --- | --- | --- | --- |
| 1 | Links on the users' partition followed as root (bind over a system path, chmod, wipe of another account) | Fixed: the partition moved off `/home`; images opened without links and used by descriptor; mount points on a tmpfs (section 2) | e8a82ec | O13, O14, O15 |
| 2 | An image is not bound to its account | Fixed (section 18.1) | 4276ca4 | unit `only_the_accounts_own_image_and_slots_pass`, `the_full_check_holds_at_every_interruption_of_a_password_change`, `…_of_a_creation`; O16, O17, O18 |
| 3 | Anyone can stall sign-in through the userdb socket | Fixed: request size and time, connection caps per UID and in all, small thread stacks, `LimitNOFILE`, abort on panic (section 9) | e8a82ec, 4276ca4 | unit `an_endless_request_is_cut_off`, `one_user_holds_a_bounded_number_of_connections`. **No test** of a flood against the running service in the VM, nor of a panic ending the process |
| 4 | A crafted header copy panics the service at every start | Fixed: every parse returns an error; a bad image costs only its account | e8a82ec | unit `hostile_tokens_and_records_are_errors_not_panics` (a table of bad tokens and records). **No VM test** with a crafted header on the partition |
| 5 | The inside of a folder is trusted by root code | Fixed: descriptors only, `openat2` beneath without links, file types checked, no waits on user files (section 2) | e8a82ec | root `a_folder_that_is_a_link_is_refused_and_binds_nothing`, `a_fifo_in_place_of_a_folder_is_refused_without_waiting`, `the_folder_copy_never_follows_a_link`. **No VM test** with a folder changed offline |
| 6 | Header copies can be replayed; nothing revokes a wiped account | Fixed: `revoked` in the area. Limit: if the area loses `revoked` but keeps its key, a replay is taken in (section 18.3) | 4276ca4 | unit `a_wiped_accounts_image_is_not_taken_back`; O19 |
| 7 | Display name from the folder unchecked | Fixed: checked on every parse and every request (no control character, no `:`, at most 256 characters) | e8a82ec | unit `hostile_tokens_and_records_are_errors_not_panics` (its `realName` rows) |
| 8 | Secrets in memory and output | Fixed: passwords and recovery keys zeroed in requests, replies and the client; volume key zeroed on drop; no core dumps; the client keeps a recovery key out of the journal | e8a82ec, 4276ca4 | **No test.** Read in code only |
| 9 | Sign-out signals PIDs that may be reused | Fixed: signals go through a pidfd, after the owner is checked again | e8a82ec | **No test** |
| — | Who may call what (item 1) | Not built: proposal in section 18.4 | — | — |
| — | The unit has no hardening (item 5) | In part: `LimitCORE=0`, `LimitNOFILE=4096`. No `ProtectSystem`, capability bounding or `TasksMax`; not proposed here | e8a82ec | — |

**What the tests establish about real storage** (crash review, finding 9). The unit tests model each durable write as atomic and each `fsync` as reaching the disk: they show that the order of steps is right under those assumptions, at every cut point, and at every cut point of a recovery. They do not show what a torn write, a lost `fsync` or a disk that reorders writes does; the atomicity of each write rests on `rename` and on libcryptsetup's two header copies (section 5), read in source, not tested. Part P's power cuts are real, on a virtual disk (QEMU, cache mode of the harness) that may not reorder or tear writes the way a real drive would. An "inside step 7" cut can be aimed but not proved to land inside the slot's destruction (section 12).

**The homed variant's exposure, from reading only, not tested.** homed itself mounts with `O_NOFOLLOW` and `mount_nofollow` (`homework-luks.c`, `homework.c`), so a link planted at `/home/<user>` is refused by homed. The homed wrapper on `main`, though, locks a folder by binding `/home/<user>/apps`, `config` and `user` onto themselves by path (`mounts::lock`), through the user's own folder: the same class as security finding 5, a link there is followed. Whether homed binds an image to its account the way section 18.1 does was not established. This is a known exposure of the homed variant, and it ends when this service replaces homed. It was not fixed: the homed variant is kept buildable only.

