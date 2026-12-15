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
@homes (mounted at /home)
├── alice.home              the folder image: LUKS2, NOCOW, sparse; header region allocated
│   └── LUKS2 header        key slots (section 4) and one token, "rouge-account": the signed
│                             identity copy of the record (section 3)
│   └── btrfs (label alice) top level, never visible to Alice:
│       ├── home/           subvolume, mounted at /home/alice: owned by root, group alice, 0750
│       │   ├── apps/ config/ user/      subvolumes, owned by Alice, 0700 (D25)
│       └── rouge/          root-only: record.json, the in-folder copy of the record
└── alice/                  the mount point, root-owned, empty while signed out

@machine → machine.area (unchanged) → mounted at /var/lib/rouge/area
└── accounts/               root-only
    ├── key                 32 random bytes: the key that signs header copies
    ├── users/alice.json    the record (authoritative)
    └── intents/alice.json  present only while a change to Alice is in progress
```

- **The root holds exactly `apps`, `config` and `user`.** The record is outside the three folders, in three places, none of them in the root: the machine area (authoritative, and the account card of D111), the LUKS2 header (so a folder can be taken back in when the area's records are lost, spec 04 section 14.1 Part F) and the folder's top level (so the display name survives that loss as well). homed's `.identity` and `.identity-blob` do not come back in any form.
- **The root is owned by root**, group the user, mode 0750, and mounted read-only. homed required the user to own it (spec 04 section 1.1); we do not. The user can list it and cannot add, rename or remove anything in it, with or without the mount; the read-only mount keeps root's own processes out as well. Nothing ever lifts it, so there is no window (D114's first exception goes away with its second).
- **Why the top level.** btrfs mounts the `home` subvolume at `/home/alice`; the top level is mounted only for a moment by the service at sign-in, at a root-only path. Snapshots (spec 09 section 7) will live there too.
- **The image.** A file on `@homes` with copy-on-write off (`FS_NOCOW_FL`), apparent size the folder's size, sparse. The first 16 MiB (the LUKS2 header and key-slot area) are allocated with `fallocate` before formatting, so header writes are in-place overwrites that need no new space on the partition. Disk use is section 10.

## 3. The user record

```json
{"version": 1, "userName": "alice", "uid": 1000, "gid": 1000, "realName": "Alice",
 "admin": true, "luksUuid": "…", "keys": [{"slot": 0, "kind": "password"},
 {"slot": 1, "kind": "recovery"}], "generation": 7, "provisional": false}
```

- **No secret, no password hash.** Passwords are checked by LUKS2 alone: a password is right if it opens a key slot. So the record and the key slots can never disagree about a password, which is the defect that locked users out with homed (spec 23 sections 6.6 and 6.12).
- **Copies, and which wins.** The machine area's copy is authoritative. Every change increments `generation` and writes the header copy before the area copy, under an intent (section 5), so after any interruption the two are made equal again from the intent. The header copy (a LUKS2 token of type `rouge-account`, bound to no key slot) holds the identity only: `userName`, `uid`, `gid`, `admin`, `keys`, `generation`, and an HMAC-SHA256 under the area's `key` over those fields and the volume's LUKS UUID. It has no display name, which D111 keeps unreadable offline. The in-folder copy is the whole record, written at sign-in when it is older than the area's (best effort: a failure is logged, the sign-in goes on).
- **Taking a folder back in** (the area has no record for an image in `/home`): the service reads the header copy, checks the HMAC, the UUID and that the name matches the file name, and writes a record marked `provisional`, with the display name equal to the user name. At that user's next sign-in the display name is read back from the in-folder copy and `provisional` is cleared. A header copy whose HMAC does not verify is never taken in: an image planted on the disk by someone who cannot compute the key does not become an account, and its administrator flag cannot be forged.
- **Users and groups for the rest of the OS** come from the record through the userdb interface (section 9): a user record with `homeDirectory` `/home/<name>`, shell `/bin/bash`, disposition `regular`, `memberOf: ["wheel"]` for an administrator, and a group of the same name and ID.
- **IDs.** The lowest free ID from 1000 to 59999 that no record and no line of the image's `/etc/passwd` or `/etc/group` uses. The user's group has the same number.

## 4. Key slots

- **Kinds.** `password` (exactly one), `recovery` (one at creation), and any kind added later. A slot's kind is recorded in the record's `keys` (both copies), not in the LUKS2 format, so a new kind (the planned cloud-held recovery key, a TPM-bound slot for D120) is a new value in that list and needs no format change. Operations change only the slots of their own kind and leave every other slot alone; an unknown kind is kept as it is.
- **Key derivation.** The password slot: argon2id, cryptsetup's benchmark targeting 1 s, at most 512 MiB and 4 threads. The recovery slot: PBKDF2-SHA256 at cryptsetup's minimum (1,000 iterations); the recovery key is 256 random bits, so a slow derivation adds nothing, and a wrong password then costs one argon2id run rather than two.
- **The recovery key** is 64 "modhex" characters in eight groups (the format homed used), shown once, at creation. It opens the folder at sign-in like a password.
- **A password change needs the current password only.** It replaces the password slot and leaves the recovery slot untouched (spec 23 question 1 goes away).
- **Sign-in tries every slot** (`CRYPT_ANY_SLOT`), so the recovery key signs in too. A password change authenticates the current password against the password slot only (`crypt_volume_key_get` on that slot).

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
| 3 | Check that the new password opens `N` | old and new open | undo: destroy `N` |
| 4 | **Commit:** intent phase `verified` | old and new open | finish: steps 5 to 8; new opens |
| 5 | Header copy of the record: password slot `N`, generation + 1 | old and new open | finish |
| 6 | Area copy, the same | old and new open | finish |
| 7 | Destroy slot `M`; `fsync` | new opens; cut inside it: see below | finish |
| 8 | Delete the intent | new opens | nothing |

At every instant at least one of the two opens the folder: `M` is untouched until step 7, and `N` is verified and on disk before the commit at step 4. After recovery exactly one does: the old one if the cut came before step 4, the new one after. The recovery slot is never touched. The folder may be open or closed; nothing in it is written.

**A cut inside step 7.** libcryptsetup destroys a slot by wiping its key material (and syncing), then writing the header without it (`LUKS2_keyslot_wipe`). A cut in between leaves `M` listed in the header with its material wiped, so it opens nothing; the reverse order (header written, material still there) does not occur, and would leave unreachable material that also opens nothing. Either way the old password no longer opens the folder and the new one does. Recovery is at the commit point's side, so it finishes: it sees `M` still listed and destroys it again, which is the same call. A unit test leaves the destruction half-done in the model; Part P aims real interruptions inside step 7 (section 12).

**Recovery never touches a slot this change did not add or replace.** The intent records the active slots when it was written (`before`) and the image's LUKS UUID. Before the commit, undo destroys `N` only if `N` is active now, was not active in `before`, and no record names it. After the commit, finish destroys `M` only if the record no longer names it. A committed intent for which `N` is not active, `N` was already active in `before`, `M` was not, or the record's password slot is neither `M` nor `N`, is stale: it is dropped and nothing is touched. An intent whose UUID is not the image's (the account was wiped and made again) is dropped. Requests for a user are served one at a time and recovery runs before each, so a stale intent should never exist; these checks make sure it cannot do harm if it does. Unit tests cover each case.

### 6.2 Record change (`update`, `admin`)

1. Intent `{update, record: the new record}`. 2. Header copy. 3. Area copy. 4. Delete the intent. Recovery always finishes (steps 2 to 4 from the intent's record). No key slot is involved, and the folder is not touched. `admin off` is refused for the last administrator before any step (D131).

### 6.3 Creating an account

1. Intent `{create, user, uid}`. 2. `/home/<user>.home.new`: created, NOCOW, size set, the header region allocated. 3. LUKS2 format (label the user name), password slot, recovery slot, header copy. 4. Opened as `home-<user>`; btrfs made; `home`, `home/apps`, `home/config`, `home/user` as subvolumes with their owners and modes, the XDG folders and an empty git config under `config` (spec 04 section 9.3), the in-folder copy; closed. 5. `fsync` the image; rename it to `/home/<user>.home`; make the mount point; `fsync` `/home`. 6. Area record. 7. Delete the intent.

Recovery: if the area record exists, delete the intent (it was complete); otherwise remove the image (`.new` or renamed), the mount point and the intent. A create cut short is undone, never finished: its recovery key was never shown to anyone. If the cut falls between steps 7 and the reply, the account exists and its recovery key was not shown; the client sees no answer and a retry says the account exists (section 15).

### 6.4 Wiping an account (D128)

After the last-administrator check (D131) and sign-out: 1. Intent `{wipe}`. 2. Destroy every key slot; `fsync`. 3. Remove the image and the mount point; `fsync` `/home`. 4. Remove the area record. 5. Delete the intent. Recovery always finishes: once the intent exists the account is going away.

### 6.5 Sign-in

1. Finish any intent of the user. 2. If the folder is open: check the password against the key slots without opening anything (`crypt_activate_by_passphrase` with no name), lock the root if it is not, and answer. 3. Otherwise clear what an interrupted sign-in or sign-out left (an open `home-<user>` with nothing mounted from it). 4. Open the image as `home-<user>` (`crypt_activate_by_passphrase`, any slot, discards allowed): this is the password check. 5. Mount the top level at `/run/rouge/accounts/mnt/<user>` (root-only), refresh or read the in-folder copy, bind `home` onto `/home/<user>`, bind each of `apps`, `config`, `user` onto itself, remount `/home/<user>` read-only, unmount the top level. Mount options: `nodev,nosuid,compress=zstd:1,discard=async`.

Nothing here is durable, so a power cut at any point leaves a closed folder. A service killed between steps 4 and 5 leaves an open device with nothing mounted, which the next start closes; the client saw no answer and signs in again.

### 6.6 Sign-out

1. End the user's programs (SIGTERM to the user's slice and processes, 5 s, then SIGKILL; unchanged from the homed wrapper). Trim the folder (`FITRIM` on its file system), so the blocks it freed go back to the partition now rather than when btrfs's delayed discard gets to them (section 10). 2. Unmount `apps`, `config`, `user`, then `/home/<user>` (retried for up to 5 s while busy). 3. Close `home-<user>` (retried for up to 10 s; the loop device goes with it). 4. Check that nothing is mounted and the device is gone. The root is never made writable on the way.

### 6.7 Start-up

In order, before the socket accepts anything: create the area's `accounts/` folders and its `key` if missing; recover every intent; remove `/home/*.home.new` left without an intent; take back in every image without a record (section 3); rewrite any header copy whose generation differs from the area's; for each user, close an open device with nothing mounted and lock every open folder whose lock is missing; then start the userdb socket and the service's socket.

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

- **userdb.** The service listens on `/run/systemd/userdb/io.rouge.Accounts` (mode 0666; the records hold nothing secret) and answers `io.systemd.UserDatabase.GetUserRecord`, `GetGroupRecord` and `GetMemberships`, single and enumerated, from an in-memory copy of the records refreshed after every change. It never waits for a user's lock, so name lookups do not stall while a password changes. nss-systemd is in the image's name service configuration (`passwd: files systemd`, from systemd's factory copy of `nsswitch.conf`), so `getent`, `id`, `ls` and logind see our users. A user record has no password hash; nss-systemd gives such a user a locked shadow entry (`!*`), so `pam_unix` cannot sign them in with an empty password (checked by test O2).
- **PAM.** Our own PAM service, `/etc/pam.d/rouge-signin`, for the sign-in screen and anything else that signs a user in: `auth` runs `pam_exec expose_authtok` with `rouge-accounts pam`, which sends the password to the service as a `signin` (opening the folder, or checking the password if it is open), then `pam_permit` (so that setting credentials, which `pam_exec` ignores, succeeds); `account` checks the account exists; `password` is `pam_deny` (a password change goes to the service, which needs the current password); `session` runs `pam_keyinit`, `pam_limits` and `pam_systemd` (logind). freedesktop-sdk's `system-auth`, with `pam_systemd_home`, is left as it is: no PAM service we use includes it, and with homed never started `pam_systemd_home` has nobody to call. Sign-out is a request to the service, not a PAM session close.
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
  - Two parts added for password changes: **P-power**, power cuts during a password change, every second one at an exact point of section 6.1 by the test hook (section 6.8): after step 1, 2, … 7 in turn, and an eighth point inside step 7 (the service held after step 6, let go, and interrupted a random 0 to 30 ms later, aimed at the old slot's destruction; whether a given one landed inside it is not observable from outside, and the recovery log line says whether slot M was still listed). The others come at random moments into the request; **P-kill**, the same with the service killed (SIGKILL) instead. Full counts: 300 power cuts (three jobs of 100, P-power-1 to -3) and 350 kills; short: 14 of each. An interruption that comes after the request ended is not counted and is tried again, as in Part B. After each, both passwords are tried on the closed folder: one must open it (fail condition 1), never both, and after a step boundary the one section 6.1 says (old before the commit at step 4, new from it): new fail condition X. The recovery key must still open it. Then the usual check of every user. The results give, per point, the interruptions landed and which password opened afterwards (old, new, both, neither). With B-power's 34 password changes, a full run interrupts 334 password changes by power cuts and 350 by kills, against homed's 1 lockout in 34.
  - Fail condition 5's probe still runs; with no window, any file it gets into the root fails the part.
  - O2 expects exactly `apps`, `config`, `user`, and checks the user through NSS (`getent passwd`, `id -Gn` with `wheel` for an administrator and not for the other, a locked or absent shadow entry). O1, O5, O6 and O8 look at the area's `accounts/` (and its signing key) instead of homed's directories and key pair, and no longer expect homed to be active. O10 also fails if homed, homework or homectl ran at all: checked at every boot of every part (a run fails the part like a crash). New: O11, sign-in through PAM (`rouge-signin`, by `pam_authenticate` and `pam_acct_mgmt` through libpam), with a wrong and a right password; O12, disk use (section 10): 256 MiB written in a folder must take at least 200 MiB on the partition and give at least 200 MiB back by sign-out.
  - The pace the tests keep (25 authenticating requests per user per minute, under homed's limit) is kept, so counts and timings stay comparable; our service has no such limit.
  - A password change no longer passes the recovery key.
  - Part B's random moments, the probe of fail condition 5, and every count of spec 04 section 14.1 are unchanged.
  - Part F empties the area's `accounts/users/` instead of homed's records (the signing `key` is kept, as homed's key pair was).
  - Crash scan: also lines of `rouge-accounts` (Rust panics), as before.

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

## 15. Questions for the owner

1. **Shared free space, no reserve.** All accounts share the disk's free space; no account has a fixed share. The cost: one user, or one runaway app, can fill the disk. Then saving fails in every other signed-in user's folder too, until space is freed. Nobody is locked out and nothing already saved is lost, but unsaved work can be. Do we want a reserve? Each user could keep some space nobody else can take, or the system could keep a reserve that only sign-in and the account service may use.
2. **An account whose recovery key was never shown.** If the power is cut, or the service stops, after an account is created but before the screen shows its recovery key, the account exists and nobody has seen its key. Should the service notice this, from a mark it keeps until the key has been shown, and offer a new recovery key at the user's first sign-in?
3. **Forgotten password.** Signing in with the recovery key works today, but a user who forgot their password cannot set a new one with it: a password change asks for the current password. Should "I forgot my password", with the recovery key, set a new password?
4. **Wrong passwords.** There is no limit on how many wrong passwords can be tried. Each try takes about a second, so about 3,600 tries an hour per account (section 11). Should the service slow down or pause after, say, 5 or 10 wrong passwords in a row? If so, what should the sign-in screen show: "Wait 30 seconds before trying again", a growing wait, or a lock until an administrator unlocks it?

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
- **Files outside this spec's own list, edited because the build needed them** (for review):
  - `os/project.conf` (the `accounts` option);
  - `os/elements/oci/test/stack.bst` (the test-hook element, own variant only);
  - `os/files/machine-area/` (the cards binding made conditional; the homed drop-ins moved to `os/accounts/homed/`);
  - `os/elements/rouge/system.bst` and `machine-area.bst`.

## 17. What can be deleted once this is accepted

- `os/accounts/src/server.rs`, `homed.rs` and `dbus.rs`, and the `homed` cargo feature with its `cfg` gates in `main.rs`, `mounts.rs` and `util.rs`. The functions gated there (`lock`, `release`, `open_root`, `kill_root_writers`, `points_of_source`, `window`) go too.
- `os/accounts/rouge-accounts.service` (the wrapper's unit) and `os/accounts/homed/`.
- `os/elements/rouge/accounts-homed.bst`, the `accounts` option in `os/project.conf`, the conditionals in `system.bst` and `oci/test/stack.bst`, and the `accounts-service` input of `base.yml`.
- The `ROUGE_AREA_HOMED_CARDS` branch of `os/files/machine-area/rouge-machine-area`, and `Before=systemd-homed.service` in its unit.
- In the harness:
  - the windows log reading (`windows()`), kept only so fail condition 5 still counts any probe write;
  - the pacing under homed's rate limit;
  - mentions of homed in comments.

## 18. Proposal, not built: binding an image to its account, replay, and who is asking

Written in answer to the security review of 2026-12-15 (findings 2 and 6, and "who may call what"). Nothing in this section is implemented yet; it is for review first.

**The problem.** The partition that holds the images is neither encrypted nor verified. Today a password is right if it opens *any* key slot of *whatever file* is at the image's name. Someone with the disk in hand can put there an image they made, with their own passphrase, under an administrator's name, and sign in as that account (finding 2). They can also copy a signed header copy today and plant it after the account is wiped, to have it taken back in as an administrator (finding 6). Comparing the LUKS UUID does not help: the UUID and the header copy are plaintext and can be copied into a forged image.

**What the disk holder cannot copy** is the volume key of a real image (it is only ever in a key slot, encrypted under a password or the recovery key) and anything in the machine area (TPM-encrypted). The binding rests on those two.

### 18.1 The binding

- **Volume-key check.** At creation the record gets `vkCheck` = SHA-256("rouge-account vk v1" ‖ LUKS UUID ‖ volume key). The volume key is 512 random bits, so the hash reveals nothing usable.
- **Slot fingerprints.** Each entry of the record's `keys` gets `fp` = SHA-256 over that key slot's KDF parameters, salt and encrypted key material, as read from the header (`crypt_dump_json` for the slot's JSON, then the slot's area read from the image). A slot that opens with a secret has exactly one fingerprint, and the fingerprint cannot be matched by a slot made for another secret, even by someone who knows the volume key: matching the encrypted key material under the same salt means knowing the secret.
- **The check at every sign-in and every password check** (including the "already open" path and a password change's check of the current password): `crypt_volume_key_get` with the secret on any slot gives the volume key and the slot that opened. It is accepted only if (1) the volume key's check equals the record's `vkCheck`, and (2) that slot is in the record, with a password or recovery kind, and its fingerprint equals the record's. Then the device is opened with `crypt_activate_by_volume_key`, so the KDF still runs once. Nothing is mounted and no user ID is used before the check passes. A failure is reported as `ImageMismatch`, distinct from `BadPassword`, and logged.
- **Where the check lives.** In the area record (authoritative) and in the header copy, inside the HMAC-signed identity. The header copy must carry it so that taking a folder back in (the records lost, the area's key kept) restores a record that binds. A disk holder who reads it learns nothing they can use (as above).
- **Password change.** Step 2 adds slot N, then its fingerprint is computed. The intent records it, and steps 5 and 6 write it in both copies with the key list. Nothing else in section 6.1 changes. In particular the commit point and what a cut leaves are the same. After the change the old password's slot is gone *and* its fingerprint is gone from the record. A restored old image (an earlier copy of the file, with the old slot in it) is therefore refused for the old password, even though its volume key is the same.
- **Wipe.** The record goes, and the image's `vkCheck` goes into a revocation list in the area (`accounts/revoked`, one line per wiped account: UUID and `vkCheck`). Taking back in refuses any image on that list.

### 18.2 Consequences

- **Taking a folder back in after the records are lost** works as today, and the restored record binds. If the area's key is lost too (TPM cleared, another machine), nothing is taken back automatically, as today (section 7).
- **The recovery key** is a slot like the password: fingerprinted, accepted by the same check. Nothing changes for the user.
- **An account moved to another machine** needs an import flow (not built, section 11). The importing machine would verify the secret, re-sign the header copy with its own key, and write a fresh record with the same `vkCheck` and fingerprints. A copied image is never trusted on its own.
- **Records made before this change** have no `vkCheck`. Only test machines have them. The proposal is to refuse them (accounts are made again) rather than trust the first sign-in after the update. The owner may prefer the latter.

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
- **Sandboxed callers.** A caller whose cgroup is an app sandbox's (Flatpak's `app-flatpak-*`, our container apps' scopes) is refused on the user socket. Only the system's own settings app, outside any sandbox, may ask.
- **The PAM helper** stays on the root socket. Callers are limited per UID, as for userdb (section 9).
