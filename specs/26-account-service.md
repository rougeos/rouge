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
- **Every record is checked for what it names,** on every parse of the area copy and of the header copy, and userdb serves no other: IDs from 1000 to 59999, and no user name or ID of the image's `/etc/passwd`, `/etc/group`, `/usr/lib/passwd` or `/usr/lib/group`. The machine area's secret does not depend on our boot policy (spec 04 section 3.6), so another system booted on the machine can write a record; this check keeps such a record from making a root or system account (security re-review finding 1; unit `a_record_cannot_name_a_system_account`, `a_system_id_is_never_served`; O20). It does not stop that system from writing an ordinary account, an administrator flag, or an older copy of the area (section 18.3).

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
- **Nothing read from the area is acted on before it is durable.** A service killed between a `rename` and the `fsync` of its directory leaves a name the next process sees and a power cut can still undo; acting on it (destroying a slot, removing an image) could then persist while the name it acted on does not (crash re-review, finding 1). So:
  - at start-up, before reconciling and before serving anything, the service `fsync`s `intents/`, `users/` and the area's root, whether or not an intent is visible;
  - recovery `fsync`s `intents/` right after reading an intent, before acting on it, on every path (start-up and before a request);
  - a slot is destroyed on the strength of a record only after `users/` has been `fsync`ed (finishing a password change, undoing one);
  - `revoke` `fsync`s the area's root when the entry is already there, and a signing `key` found at start-up is made durable before it signs anything;
  - each of the area's directories is made durable by an `fsync` of its parent at every start, not only by the process that made it: one killed between the `mkdir` and that `fsync` leaves the name for the next start to make durable (crash re-check, finding 3; the first-start search of section 19 failed without it);
  - the revoked list's read-modify-write is serialized inside the service, and each entry is checked: a damaged list is an error (no image is taken back in), never read as empty. A missing list is read as empty (section 18.3).
- **At start-up, and before any request for a user who has one,** the service finishes or undoes each intent (section 6), then deletes it. Each intent says in advance which: a change is undone if it had not reached its commit point and finished if it had. Finishing and undoing are made of the same idempotent steps, so an interruption during recovery is recovered the same way at the next start.
- **Nothing is retried in a loop to make a state right.** Kernel state (open devices, mounts) is not durable: after a power cut nothing is open, and after the service is killed the start-up pass closes or locks what it finds (section 7).

## 6. Operations, step by step

After each step: what a power cut there leaves behind, and what the next start does.

### 6.1 Password change (`passwd USER`, current and new password)

Precondition: the current password opens the password slot `M` (`crypt_volume_key_get` on `M` gives the volume key). `N` is the lowest free slot.

| # | Step (each durable) | A cut after it: LUKS accepts | passes the full check now | after recovery |
| --- | --- | --- | --- | --- |
| 1 | Intent `{passwd, old M, new N, phase: adding, before: active slots, luksUuid}` | old | old | old (undo: nothing to remove) |
| 2 | Add slot `N` with the new password from the volume key; `fsync` | old, new | old | old (undo: destroy `N`) |
| 3 | Check that the new password, on `N`, gives the same volume key; read `N`'s fingerprint `F` | old, new | old | old (undo: destroy `N`) |
| 4 | **Commit:** intent phase `verified`, with `F` | old, new | old | new (finish: steps 5 to 8) |
| 5 | Header copy of the record: password slot `N` with fingerprint `F`, generation + 1 | old, new | old | new |
| 6 | Area copy, the same | old, new | new | new |
| 7 | Destroy slot `M`; `fsync` | new (cut inside it: see below) | new | new |
| 8 | Delete the intent | new | new | new |

**Three different things.** "LUKS accepts" is whether a slot opens with the secret. "Passes the full check now" is whether a sign-in at that instant, before any recovery, would pass the check of section 18.1: it tries only the slots the area record names, with their fingerprints, and the record names one password slot at a time, so exactly one password passes it at every instant. "After recovery" is the state once recovery has run, however often it was itself interrupted; recovery runs before every request, so a sign-in in practice sees this column. An earlier version of this section said that both passwords pass the full check during steps 2 to 6. That was wrong (crash re-review, section G): LUKS accepts both, the full check only the one the record names. The recovery key passes the full check throughout. From the commit on, recovery writes `N` and `F` before anything else, and `F` is checked against slot `N` before it is used (a committed intent whose `F` is missing or differs is stale and changes nothing).

**Tested over every reachable state.** The unit test `every_reachable_state_of_a_password_change_keeps_a_password` runs the change against a model that keeps, for each name in the area, what is visible and what is durable: a kill keeps the visible state, a power cut restores any subset of what was renamed or removed since its directory's last `fsync`. It kills the change at every point (every write, rename, `fsync` and slot operation, and between each rename and its directory's `fsync`), then runs start-up recovery and request recovery, each killed at every point or cut by every power cut, in any order and any number of times, until no new state appears. In every state reached it asserts, at that instant and without running any recovery, that the old or the new password and the recovery key pass the full check; in every state where a start-up completes, that exactly one password passes, no intent is left and the record and the header agree. A start-up in the search opens the area itself (its directories and key, as the service does), and one more process is "a start-up, then the same operation asked for again", once on each path. The model also keeps the images folder's names (an image made, renamed into place, or removed) visible and durable apart until that folder's `fsync`. The same search covers creation, record change, wipe, the repair below, and a first start (the area made, then a first account), section 19.

**What the search does not cover.** Only one user, and only the operation under test and its recoveries: no other operation on the same account after an interrupted one, other than the same one asked again. No record lost or damaged and no take-back of an image without a record (unit tests cover those one at a time). No I/O error during the search (the error-injection tests run separately). Inside the model, a LUKS2 header call is one atomic step: `format`, `add_slot`, `destroy_slot` and the population of a new folder are not split further (libcryptsetup's own ordering, section 5, is read, not tested). Kernel state (devices, mounts) is reduced to "open or not".

At every instant at least one of the two opens the folder: `M` is untouched until step 7, and `N` is verified and on disk before the commit at step 4. After recovery exactly one does: the old one if the cut came before step 4, the new one after. The recovery slot is never touched. The folder may be open or closed; nothing in it is written.

**A cut inside step 7.** libcryptsetup destroys a slot by wiping its key material (and syncing), then writing the header without it (`LUKS2_keyslot_wipe`). A cut in between leaves `M` listed in the header with its material wiped, so it opens nothing; the reverse order (header written, material still there) does not occur, and would leave unreachable material that also opens nothing. Either way the old password no longer opens the folder and the new one does. Recovery is at the commit point's side, so it finishes: it sees `M` still listed and destroys it again, which is the same call. A unit test leaves the destruction half-done in the model; Part P aims real interruptions inside step 7 (section 12).

**Recovery never touches a slot this change did not add or replace.** The intent records the active slots when it was written (`before`) and the image's LUKS UUID. Before the commit, undo destroys `N` only if `N` is active now, was not active in `before`, and no record names it. After the commit, finish destroys `M` only if the record no longer names it. A committed intent for which `N` is not active, `N` was already active in `before`, `M` was not, or the record's password slot is neither `M` nor `N`, is stale: it is dropped and nothing is touched. An intent whose UUID is not the image's (the account was wiped and made again) is dropped. Requests for a user are served one at a time and recovery runs before each, so a stale intent should never exist; these checks make sure it cannot do harm if it does. Unit tests cover each case.

**Undo never destroys `N` without `M`.** Before the commit, undo destroys `N` only while `M` is active and its fingerprint is still the one the record holds (wiped key material changes the fingerprint). Otherwise recovery keeps the intent and both slots, and reports `NeedsRepair` (crash re-review, section B; unit `undo_never_destroys_the_new_slot_without_the_old_one`). No sequence of kills and power cuts reaches this state (the search above); only a change made to the image from outside, or a storage fault, does. What the user sees then:
- the new password is refused as `BadPassword` (sign-in tries only the slots the record names, and the record does not name `N`; an earlier version of this section said `ImageMismatch`, which was wrong);
- the old password is refused as `BadPassword` when its slot is gone or its key material wiped; only if slot `M` is there, changed from outside but still opening with the old password, is it refused as `ImageMismatch`;
- the recovery key signs in; sign-out, sign-out of everyone (the service's stop) and an administrator's wipe work; a password or record change is refused with `NeedsRepair`.

**The way out: `repair USER`, with the recovery key and a new password** (crash re-check, finding 4). Root only, like every operation but sign-in. It is refused unless the record's password slot is not intact (not listed, or its fingerprint differs from the record's), so it is not a way to reset a forgotten password (section 15, question 3). The recovery key is checked against the record's recovery slots only, with the full check of section 18.1; the volume key comes from there. Then the same steps as 1 to 8 above, with one difference: the intent's `before` is the active slots plus `M` even if `M` is gone, so recovery recognises the commit as this change's. Its intent replaces the stale one. Before the commit, recovery still refuses to undo (the password slot is not intact) and the account stays in need of repair, with the recovery key working; the repair can be asked again. From the commit, recovery finishes: the record names the new slot, `M` is destroyed if still listed, and then every other slot listed in `before` that no record names (the slot `N` of the change that was cut) is destroyed, before the intent is deleted. A normal password change does the same with its own `before`, which holds only named slots. Unit `the_recovery_key_repairs_an_account_in_need_of_repair` and the search `every_reachable_state_of_a_repair_keeps_the_recovery_key` (old slot wiped, and gone): in every state the recovery key passes, and after every completed start-up the account is either repaired (the new password passes, the record and the active slots agree, no intent) or still in need of repair.

### 6.2 Record change (`update`, `admin`)

1. Intent `{update, record: the new record}`. 2. Header copy. 3. Area copy. 4. Delete the intent. Recovery always finishes (steps 2 to 4 from the intent's record). No key slot is involved, and the folder is not touched. `admin off` is refused for the last administrator before any step (D131).

### 6.3 Creating an account

1. Intent `{create, user, uid}`. 2. `<user>.home.new` in the images directory: created (`O_EXCL`, no links followed), NOCOW, size set, the header region allocated. 3. A random volume key; LUKS2 format (label the user name), the password slot, the recovery slot with a new recovery key, their fingerprints and the volume key's check, header copy. 4. Opened as `home-<user>`; btrfs made; `home`, `home/apps`, `home/config`, `home/user` as subvolumes with their owners and modes, the XDG folders and an empty git config under `config` (spec 04 section 9.3), the in-folder copy; closed. 5. `fsync` the image; rename it to `<user>.home` (`RENAME_NOREPLACE`); `fsync` the directory. 6. Area record. 7. The intent rewritten with `published: true`. 8. Delete the intent.

Every account gets a recovery key at creation; the request has no way to leave it out (crash review, finding 3). The volume key exists only in memory from step 3 until the slots are written, and is zeroed then.

Recovery: if the area record exists, delete the intent (it was complete). If the intent says `published` and the record is missing, the image is kept and taken back in like any image without a record (section 3), then the intent is deleted: a creation intent whose removal a power cut undid can come back after the account was in use, and if the record was lost as well, removing the image would delete a live account (crash re-review, finding 4; unit `a_creation_intent_brought_back_after_use_never_removes_the_image`). Otherwise close any device the creation opened, and remove the image (`.new` or renamed) and the intent. A create cut short before step 6 is undone, never finished: its recovery key was never shown to anyone.

**The window.** From step 6 (the area record) until the reply reaches the client, the account exists and its recovery key has not been shown. A cut in that window leaves an account whose key nobody saw: the client sees no answer, and a retry says the account exists. Nothing closes the window today; section 15 question 2 asks whether to.

### 6.4 Wiping an account (D128)

After the last-administrator check (D131) and sign-out: 1. Intent `{wipe, luksUuid, vkCheck}`, both read from the record, or, when the record cannot be read, from the image's header copy if it verifies with the area's key (crash re-check, finding 1). 2. That UUID and `vkCheck` added to `revoked` (atomic write; if already there, the area's root is `fsync`ed). 3. Destroy every key slot, only if the image at the name has that UUID; `fsync`. 4. Close any device left, remove the image; `fsync` the directory; remove the mount point from `/home`. 5. Remove the area record, only if its `luksUuid` is the intent's. 6. Delete the intent. Recovery always finishes, from the intent: every replay revokes the image the intent names, even if the record was lost meanwhile (crash re-review, finding 3; unit `a_pending_wipe_revokes_its_image_without_the_record`), and touches no other image. An entry at the image's name that is not this image (a link, a pipe, a file with a second name, an image with another UUID or a data segment that is not ours) is not destroyed: only its name is removed (security re-review, finding 7; unit `a_wipe_touches_no_other_image`, `a_hard_linked_image_is_not_an_image`; O15). An intent written before it held the identity is replayed from the record, as before.

**A record that cannot be read.** The identity comes from the header copy (its UUID, `vkCheck`, user ID and administrator flag), which is signed by the area's key and checked against the image's UUID; the record's other checks (section 3) are not needed for this. The last-administrator check uses the header copy's flag. If the header copy does not verify either (it is missing, damaged, or signed by another area), the wipe revokes nothing: there is no identity it can trust, so it removes the image (only if it is a single-named regular file, as always), the record and the intent, and logs that the image could not be revoked. That is safe for take-back: an image is taken back in only on the strength of a header copy that verifies with the area's key (section 3), and this image's did not. It is not safe against an older copy of the same image whose header copy still verified, kept elsewhere and put back: that copy would be taken back in. Revoking by a value nobody can read is not possible. Unit `a_wipe_with_an_unreadable_record_revokes_from_the_header` (the record made unreadable, the account wiped, a copy of the image put back: not taken back in).

**A record with no usable image** (no image, or no slot that passes the check, and no intent): no kill or power cut reaches it (section 6.1's search covers the wipe too), but a storage fault or a change from outside can. The account stays listed, every sign-in is refused (`BadPassword`, `ImageMismatch`, or no image), and an administrator's wipe removes it cleanly (crash re-review, finding 2; unit `a_record_without_a_usable_image_is_wiped_cleanly`).

### 6.5 Sign-in

1. Finish any intent of the user. 2. If the folder is open: the full check of section 18.1 on the image now at the user's name, without opening anything; lock the root if it is not; answer. 3. Otherwise clear what an interrupted sign-in or sign-out left (an open `home-<user>` with nothing mounted from it). 4. Open the image file (section 2; refused if the file has more than one name), read the header from it, check that its data segment is exactly ours, and run the full check of the password (section 18.1). The data segment must be one segment of type `crypt`, `aes-xts-plain64`, 4096-byte sectors, offset 16 MiB, `iv_tweak` 0, dynamic size, with no integrity, no flags and no mandatory requirement; anything else is `ImageMismatch` (security re-review, finding 3: the slot checks bind the volume key, but the segment says how the key is used, so a segment set to a null cipher would mount data the account never wrote; unit `a_real_header_with_a_changed_segment_is_refused`, `only_our_data_segment_is_accepted`; O21). Nothing is opened, mounted or done as the user before it passes. 5. Open the volume as `home-<user>` with the volume key the check gave (`crypt_activate_by_volume_key`, discards allowed); zero the key. 6. Mount the top level at `/run/rouge/accounts/mnt/<user>` (root-only), refresh or read the in-folder copy, make `/home/<user>` on the tmpfs, attach `home` there (`open_tree` and `move_mount` from a descriptor beneath the top level), attach each of `apps`, `config`, `user` onto itself the same way, make `/home/<user>` read-only (`mount_setattr`), unmount the top level. Mount options: `nodev,nosuid,compress=zstd:1,discard=async`.

Nothing here is durable, so a power cut at any point leaves a closed folder. A service killed between steps 5 and 6 leaves an open device with nothing mounted, which the next start closes; the client saw no answer and signs in again.

### 6.6 Sign-out

1. End the user's programs (SIGTERM to the user's slice and processes, 5 s, then SIGKILL; each signal sent through a pidfd, after checking the process still belongs to the user, so a reused process ID is never signalled). Trim the folder (`FITRIM` on its file system), so the blocks it freed go back to the partition now rather than when btrfs's delayed discard gets to them (section 10). 2. Unmount `apps`, `config`, `user`, then `/home/<user>` (retried for up to 5 s while busy). 3. Close `home-<user>` (retried for up to 10 s; the loop device goes with it). 4. Check that nothing is mounted and the device is gone. The root is never made writable on the way.

### 6.7 Start-up

In order, before the socket accepts anything: make the images directory root-owned 0700; create the area's `accounts/` folders and its `key` if missing (each made durable); `fsync` `intents/`, `users/` and the area's root (section 5); then, for every name that has an intent, an image, an unfinished `.home.new` or a record, under that user's lock: close and remove an unfinished image without an intent; take the image back in if it has no record (section 3; also when its intent is a password or record change, so that recovery then has a record to work from); recover the intent; rewrite the header copy if its generation differs from the record read under the same lock. Then, for each user, close an open device with nothing mounted and lock every open folder whose lock is missing; then start the userdb socket and the service's socket. A step that fails for one user (a bad image, an unreadable header) is logged and costs only that user. So does a record that cannot be read: records are listed by name and each is read on its own (crash re-review, finding 8; unit `one_unreadable_record_does_not_stop_the_others`). Its ID is taken from its header copy if that verifies; if not, no image is taken back in during that start, since the unknown ID could be the one it would get. Such a record is left out of userdb and of every listing (the other users stay known to the system); its ID is taken from its header copy so a new account does not get it, and while a record's header copy does not verify either, no account is created, since its ID is unknown; an administrator's wipe removes it (unit `one_unreadable_record_does_not_hide_the_others`, `an_unreadable_record_is_wiped`).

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

- **userdb.** The service listens on `/run/systemd/userdb/io.rouge.Accounts` (mode 0666; the records hold nothing secret) and answers `io.systemd.UserDatabase.GetUserRecord`, `GetGroupRecord` and `GetMemberships`, single and enumerated, from an in-memory copy of the records refreshed after every change. It never waits for a user's lock, so name lookups do not stall while a password changes. Because any program can connect, it is bounded (security review, finding 3): a request may be at most 64 KiB and must arrive within 30 s; a reply must be taken within 10 s; one UID may hold 16 connections at once, root 64, every UID but root together 256 (root is not counted against the others, so users holding every connection they may still leave logind and the sign-in their own: security re-review, finding 6; unit `users_at_every_cap_do_not_lock_out_root`), and a connection over a cap is closed at once. If `systemd-userdbd` runs, lookups through nss-systemd reach us from its root workers, and the per-UID caps then see root; O22 records whether it runs on the image (section 13). Each connection is a thread with a 256 KiB stack, so the caps bound the threads and their memory too. The numbers are about ten times what a busy desktop needs (a sign-in opens a handful of lookups) and small enough that a flood costs a few megabytes. The unit adds `LimitNOFILE=4096` (descriptors well above the caps). The service is built with `panic = "abort"`, so a bug that panics ends the process and systemd restarts it, rather than leaving it alive without its listener. nss-systemd is in the image's name service configuration (`passwd: files systemd`, from systemd's factory copy of `nsswitch.conf`), so `getent`, `id`, `ls` and logind see our users. A user record has no password hash; nss-systemd gives such a user a locked shadow entry (`!*`), so `pam_unix` cannot sign them in with an empty password (checked by test O2).
- **PAM.** Our own PAM service, `/etc/pam.d/rouge-signin`, for the sign-in screen and anything else that signs a user in: `auth` runs `pam_exec expose_authtok` with `rouge-accounts pam`, which sends the password to the service as a `signin` (opening the folder, or checking the password if it is open), then `pam_permit` (so that setting credentials, which `pam_exec` ignores, succeeds); `account` checks the account exists; `password` is `pam_deny` (a password change goes to the service, which needs the current password); `session` runs `pam_keyinit`, `pam_limits` and `pam_systemd` (logind). freedesktop-sdk's `system-auth`, with `pam_systemd_home`, is left as it is: no PAM service we use includes it, and with homed never started `pam_systemd_home` has nobody to call. Sign-out is a request to the service, not a PAM session close.
- **Secrets in memory.** Passwords and recovery keys are zeroed after use in the request, the reply and the client; the volume key is held only between the check and the open (section 18.1) and zeroed on every path. The service reads each request straight into a buffer sized up front and zeroed after the parse (no reader's buffer keeps a copy); a new recovery key and its random bytes are built in buffers that are zeroed, and the key is moved into the reply, which is zeroed once sent. serde_json's own scratch buffer for escaped strings is not zeroed. The service and the PAM helper turn off core dumps and ptrace by others (`prctl(PR_SET_DUMPABLE, 0)`; `LimitCORE=0`); the PAM helper moves the password into its request and zeroes it. Memory is not locked (`mlock`), so a secret can reach swap (spec 04 puts swap on zram) or a hibernation image (not checked). The client never prints a recovery key when its output goes to the journal (security re-review, finding 9; read in code, no test).
- **Programs and logs.** The service runs its helper programs (`mkfs.btrfs`, `btrfs`, `sync`, `systemctl`) from `/usr/bin` or `/usr/sbin` only, never through `PATH`. User names from requests are quoted in log lines, so a name typed at a sign-in prompt cannot forge one. libcryptsetup's external token plugins are turned off at start (`crypt_token_external_disable`), so a planted header's tokens are parsed by libcryptsetup alone (security re-review, finding 8).
- **The unit** (security re-review, finding 12): `NoNewPrivileges`, a capability bounding set (`CAP_SYS_ADMIN`, `CAP_MKNOD`, `CAP_CHOWN`, `CAP_FOWNER`, `CAP_FSETID`, `CAP_DAC_OVERRIDE`, `CAP_DAC_READ_SEARCH`, `CAP_KILL`, `CAP_SYS_PTRACE` to read users' `/proc` entries, `CAP_IPC_LOCK`, `CAP_SYS_RESOURCE`), `RestrictAddressFamilies=AF_UNIX AF_NETLINK AF_ALG`, `SystemCallArchitectures=native`, `LockPersonality`, `RestrictRealtime`, `TasksMax=1024` (userdb's 320 threads, the requests and their children) and `MemoryMax=75%` (each password derivation takes up to 512 MiB; the cap leaves room for several at once and bounds a runaway). **`RestrictSUIDSGID` is out:** systemd builds it as a seccomp filter that makes every `openat2` fail with `ENOSYS` (it cannot look at the flags `openat2` passes in a structure, so it refuses the call and expects programs to fall back to `openat`). The service opens everything inside a folder with `openat2` (`RESOLVE_BENEATH`, no links followed) and has no fallback, on purpose. With the option, base run 49633797294 refused every account creation (`open rouge … Function not implemented (os error 38)`), which failed O2 and every stress part's setup; checked by running an `openat2` call under `systemd-run` with each of the new options in turn: only `RestrictSUIDSGID` gives `ENOSYS`. **Options that create a mount namespace are out:** `ProtectSystem`, `ProtectHome`, `PrivateTmp`, `ReadOnlyPaths`, `ProtectKernelModules` and the like would put the service in a namespace of its own, and the folders it mounts must appear in the system's.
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
- Resetting a forgotten password with the recovery key (signing in with it works; replacing the password with it is a user-facing flow for the owner to decide). Only the way out of `NeedsRepair` is built (section 6.1); it is refused while the password slot is intact.
- Making a new recovery key, renaming an account, resizing a folder, pictures (homed's blob directories).
- Taking in a folder made on another machine, or after the machine area was lost (section 7).
- A rate limit or back-off on wrong passwords (homed had 30 a minute per user). Requests for one user are served one at a time, and a wrong password costs one argon2id run (about 1 s, up to 512 MiB and 4 threads) plus one minimal PBKDF2 run. So the online guess rate is about one per second per user. Guesses against different users run in parallel, each with its own argon2id run, limited by the processor and memory. Only root can ask (the socket is 0600), so the guesser is whatever root program takes passwords, such as the future sign-in screen. Offline, against a stolen disk, each guess costs the same argon2id run. Section 15, question 4.
- Per-user key slots on the machine area (spec 04 section 3.6), unchanged from spec 23.
- Signing out when the last PAM session ends.
- Re-keying a folder (a new volume key), so that a former holder of a secret with the disk can no longer read or write it (section 18.3).
- Anything against another user's namespaces holding a folder's mounts after sign-out (security re-review, finding 5): measured by O22 first, not fixed (section 15, question 7).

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
  - After the second reviews (section 19), none loosening a fail condition or lowering a count:
    - **How a reply is read.** A password counts as refused only if the client printed a whole JSON answer with a boolean `ok` and an error that begins `BadPassword:`. A truncated reply, an answer of another shape, or an error that merely contains the word is "inconclusive", which fails the part (crash re-review, finding 9).
    - **When a kill counts.** The kill was carried out (the signal reached the service's main process, or `systemctl kill` succeeded), was asked for after the request started and before it ended, and the request did not succeed. A restart counts if it was carried out while the request ran.
    - **When a power cut counts.** The guest asked for it and no reply to the request reached the console before QEMU died. Before asking, the guest now freezes the service's cgroup (`cgroup.freeze`), so the service makes no progress between the chosen moment and the cut, which the host carries out 5 to 60 ms later; without it, record changes and sign-outs (a few milliseconds each) always finished first. What the kernel already holds still reaches the disk or not, as in a cut at any later moment.
    - These rules are functions of the harness (`parse_reply`, `wrong_password`, `landed`, `power_landed`) with their own tests, `os/tests/test_harness.py`, which the accounts workflow runs before any machine. Each test reproduces a case the review found accepted.
    - O15 also replaces the image with a hard link to another account's image. O19 now requires the wipe and the service's restart to succeed. New: O20, a record naming UID 0 planted in the area (with a control that signs in with the account's own ID); O21, an image whose data segment was changed to a null cipher at another offset with both header checksums fixed (the test also records whether libcryptsetup itself activates that header with the volume key); O22, recorded only: another user's user and mount namespaces made before and after a sign-in, and whether `systemd-userdbd` runs.
    - Unit: the exhaustive search of section 6.1 for password change, creation, record change and wipe, over a model that keeps the visible and the durable state of each name in the area (section 19).
  - After the crash re-check of 2026-12-15 (section 19), none loosening a fail condition or lowering a count:
    - **When a power cut counts, decided by the service's own record.** The service writes a `start` line to `/run/rouge/accounts/ops.log` before it acts on a request and an `end` line before it replies (each with the time, the operation and the user; the end names its start). Once the guest has frozen the service's cgroup, it waits until the kernel reports it frozen (`cgroup.events`, `frozen 1`), reads that log, and writes its verdict in the cut mark: `OP CUT <id> inflight=<0|1> froze=<0|1>`. The cut counts only if the request was started by the service and not yet ended (`inflight=1`), the freeze took (`froze=1`), and no `OP END` for exactly that request reached the console. This rules out the two cases the earlier rule still counted: the service had replied but the guest had not yet written its end mark, and the timer fired before the request reached the service. The mark is matched exactly (`Ppower-1` is not `Ppower-10`). A cut that does not count is tried again, as before. A failed freeze is noted in the results (`info-freeze-failed`), and so is a cut with no request in flight (`info-cut-not-in-flight`); neither fails the part.
    - **When a kill counts:** also the time just after the signal was sent must come before the request's end (the time before the kill was already required to come after its start).
    - A missing cut mark was meant to be a harness error but was recorded on the state that was then thrown away; it is now kept, so it ends the part as a harness error.
    - `os/tests/test_harness.py` has 27 tests (11 new: the in-flight reading of the service's log, the cut mark with its verdict, a kill sent after the end).
    - New: O23, the way out of `NeedsRepair` on the real service: a password change held by the test hook after step 2, the old password slot destroyed from outside meanwhile (`cryptsetup luksKillSlot`), the service killed; then what the user sees (section 6.1), `repair` with a password refused and with the recovery key accepted, the new password working, two slots left, a second repair refused.

## 13. Results

All numbers below were read from the results files of the runs named (`stress-results.txt`, `results.json`), x86_64 under Secure Boot with throwaway test keys.

**Full run on the final code** (accounts run 49717331294, on the image of base run 49688300642, whose tree is that of 097587f on `base/accounts-own-2`; the test code is that tree plus a fix to the workflow's verdict for O22's "recorded"). Every part passed; fail conditions 1 to 5 and X counted 0 in every part. Every power cut was counted under the rule of section 12 (the service's own log read while frozen).

| Part | Counts |
| --- | --- |
| O | O1 to O21 and O23 pass; O22 recorded (below) |
| A | 1000/1000 rounds, 3200 requests, 0 failed; probe 902,671 attempts, 0 in the window; median password change 6.3 s, sign-in 1.3 s, sign-out 0.09 s |
| B-power | 100/100 landed in 108 attempts (34 password changes, 22 sign-ins, 22 record changes, 22 sign-outs); the 8 others were cuts with no request in flight (`info-cut-not-in-flight`), 0 failed freezes; recovery key 108/108 |
| B-restart | 100/100 in 100; in-flight requests 100 completed, 0 failed; recovery key 100/100 |
| B-frontend | 100/100 in 124; recovery key 124/124 |
| C | pass: sign-in while the partition was full refused, after freeing space 1/1; recovery key 2/2 |
| D | 200/200 pairs, 0 refused or failed |
| E | 100/100 sign-outs with programs running in every one; device closed in at most 0.03 s, programs ended in at most 5.17 s |
| F | 100/100 restarts (50 with the records emptied, 10 power cuts); 50/50 taken back in, administrator flag right at once |

Part P (landed: old opens / new opens / both / neither; inconclusive and `ImageMismatch` 0 in every job; recovery key opened after every one):

| Point | P-kill-1 | P-kill-2 | P-power-1 | P-power-2 | P-power-3 |
| --- | --- | --- | --- | --- | --- |
| after step 1 | 11: 11/0/0/0 | 11: 11/0/0/0 | 7: 7/0/0/0 | 7: 7/0/0/0 | 7: 7/0/0/0 |
| after step 2 | 11: 11/0/0/0 | 11: 11/0/0/0 | 7: 7/0/0/0 | 7: 7/0/0/0 | 7: 7/0/0/0 |
| after step 3 | 11: 11/0/0/0 | 11: 11/0/0/0 | 6: 6/0/0/0 | 6: 6/0/0/0 | 6: 6/0/0/0 |
| after step 4 (commit) | 11: 0/11/0/0 | 11: 0/11/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 |
| after steps 5, 6, 7 (each) | 11: 0/11/0/0 | 11: 0/11/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 |
| inside step 7 (aimed) | 11: 0/11/0/0 | 11: 0/11/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 |
| random moment | 87: 87/0/0/0 | 87: 87/0/0/0 | 50: 50/0/0/0 | 50: 50/0/0/0 | 50: 50/0/0/0 |
| total | 175 (175 attempts) | 175 (175) | 100 (100) | 100 (100) | 100 (100) |

Interrupted password changes in this run: 300 by power cut in Part P plus 34 in B-power, 350 by SIGKILL in Part P plus 34 in B-frontend, 34 by restart in B-restart: 752. None left both passwords opening, none left neither, none at an exact point left the wrong one, and none gave `ImageMismatch`.

**O21:** the sign-in refused the edited header (`ImageMismatch … (the data segment: offset)`) and no device was mapped. What libcryptsetup itself would do with that header is not shown: `cryptsetup open --volume-key-file` failed at the device-mapper reload ("No such file or directory", exit 5; probably no null cipher in this kernel, not checked), and the volume-key dump came back empty.
**O22 (recorded):** while another user's processes held user and mount namespaces made before and after u12's sign-in, u12's sign-out, next sign-in and the administrator's wipe all failed (`close home-u12: Device or resource busy … holders: …:sleep`); after those processes ended, `home-u12` was still in the device-mapper list. A local user can keep another user's folder decrypted and block their sign-in and wipe (section 15, question 7). `systemd-userdbd` runs (socket and service active) and our `io.rouge.Accounts` is in `/run/systemd/userdb`.
**O23:** as section 6.1 says: after the old slot was destroyed during a held change, start-up kept slots 1 and 2 and the intent; a password change was refused with `NeedsRepair`; both passwords refused as `BadPassword`; the recovery key signed in; `repair` with a password refused, with the recovery key done; the new password then signed in, the cut change's did not, two slots (1 and 3), no intent; a second repair refused as intact.

The short run of base run 49688300642 (same image) passed every part as well.

**Earlier runs.** The numbers below are for the code before the second reviews' fixes (the service of the image of base run 49513126860, which is the service at cd6a0d5); the full run on the fixed code is pending and will be added here.

**Ordinary path** (run 49542166157): O1 to O19 pass.
- O2: `getent`, `id` and `id -Gn` know both users through userdb, `u1` is in `wheel` and `u2` is not, and the shadow entry is `!*`. The header shows argon2id (512 MiB, 4 threads) for the password slot, PBKDF2 for the recovery slot, and the `rouge-account` token.
- O10: no crash, and homed did not run at any boot.
- O11: PAM refuses a wrong password (`pam_authenticate` 4) and opens the folder with the right one.

**Disk use (O12, Q121).** A new 1 GiB folder takes 16.5 MiB on the partition (the allocated header region plus btrfs's own metadata). Writing 256 MiB of random data in it grew the image by 256 MiB. Deleting it gave all 256 MiB back within 30 s, before sign-out (asynchronous discard). The trim at sign-out reported 952 MiB (the free part of the folder) and left the image at 16.5 MiB (run 49464475666). Part C (partition full) is below. Not measured: performance of the loop and dm-crypt path against a full-size image, and space over many weeks of use.

**Stress test, full counts** (run 49542166157; P-kill in run 49617781632, same image):

| Part | Verdict | Counts |
| --- | --- | --- |
| A | pass | 1000/1000 rounds, 3200 requests, 0 failed; probe 888,395 attempts, 0 writes in the root; median password change 5.8 s, sign-in 1.4 s, sign-out 0.08 s |
| B-power | pass | 100/100 landed in 103 attempts (34 password changes, 22 sign-ins, 22 record changes, 22 sign-outs), 104 boots; recovery key opened 103/103. **Under the corrected rule, at most 56** (below) |
| B-restart | pass | 100/100 landed in 110 attempts, same split; recovery key 110/110. From the guest's marks in its journal: 100 restarts asked for while a request ran, 100 of those requests completed, 0 failed |
| B-frontend | pass | 100/100 landed in 120 attempts, same split; recovery key 120/120 |
| C | pass | 2 cases. Folder full: password change, record change, sign-out and sign-in all succeeded. Partition full (4,096 bytes free): the sign-in while full refused with `NoDiskSpace`; after freeing space, the sign-in succeeded with the new password (1/1); recovery key 2/2 |
| D | pass | 200/200 concurrent pairs, 0 refused or failed |
| E | pass | 100/100 sign-outs with files open, a bwrap sandbox and a podman container running in every one; device closed in at most 0.03 s; programs ended in at most 5.17 s |
| F | pass | 100/100 restarts (50 with the area's records emptied, 10 power cuts); 50/50 taken back in from the header copy with the administrator flag right at once |

Fail conditions 1 to 5 and X counted 0 in every part.

**Part P, interrupted password changes** (landed: old opens / new opens / both / neither; inconclusive and `ImageMismatch` were 0 in every job):

| Point | P-kill-1 | P-kill-2 | P-power-1 | P-power-2 | P-power-3 |
| --- | --- | --- | --- | --- | --- |
| after step 1 | 11: 11/0/0/0 | 11: 11/0/0/0 | 7: 7/0/0/0 | 7: 7/0/0/0 | 7: 7/0/0/0 |
| after step 2 | 11: 11/0/0/0 | 11: 11/0/0/0 | 7: 7/0/0/0 | 7: 7/0/0/0 | 7: 7/0/0/0 |
| after step 3 | 11: 11/0/0/0 | 11: 11/0/0/0 | 6: 6/0/0/0 | 6: 6/0/0/0 | 6: 6/0/0/0 |
| after step 4 (commit) | 11: 0/11/0/0 | 11: 0/11/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 |
| after step 5 | 11: 0/11/0/0 | 11: 0/11/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 |
| after step 6 | 11: 0/11/0/0 | 11: 0/11/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 |
| after step 7 | 11: 0/11/0/0 | 11: 0/11/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 |
| inside step 7 (aimed) | 11: 0/11/0/0 | 11: 0/11/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 | 6: 0/6/0/0 |
| random moment | 87: 87/0/0/0 | 87: 87/0/0/0 | 50: 50/0/0/0 | 50: 50/0/0/0 | 50: 50/0/0/0 |
| total | 175 (176 attempts) | 175 (175) | 100 (100) | 100 (101) | 100 (102) |

The recovery key opened the folder after every one (175/175 ×2, 100/100 ×3). Interrupted password changes: 300 by power cut in Part P plus 34 in B-power, 350 by SIGKILL in Part P plus 34 in B-frontend, and 34 by restart in B-restart. None left both passwords opening, none left neither, and none at an exact point left the wrong one. Random moments all landed before the commit: a change takes about 6 s, almost all of it argon2id work before step 4 (inferred from the steps, not timed one by one), so the exact points cover the rest.

**The same runs read with the corrected landing rules** (section 12; crash re-review, finding 9), from the guest's marks in each job's journal:
- B-power: 44 of the 100 counted cuts, every record change (22) and every sign-out (22), came after the request had replied on the console. Under the corrected rule at most 56 count, short of 100. The figure was inflated. The freeze added to the harness is meant to let these short requests be cut while they run.
- P-power-2: 4 of its 6 cuts aimed inside step 7 came after the reply: 96 count. P-power-1 and P-power-3: no change.
- P-kill-1 and -2: every counted kill came before the request's end, and every such request failed: 350 count, no change. B-restart and B-frontend: no counted interruption came after the request's end.
- Whether each kill was delivered was not recorded in these runs; a failed request after the kill is the only evidence.
- The earlier full run 49464475666 used the same power-cut rule and was likely inflated the same way; it was not re-read.
- **Re-read with the rule of the crash re-check** (section 12: counted only if the service had started the request and not ended it). The service's `ops.log` lives in memory and was lost at each cut, so it can only be approached from the journal: a line of `rouge-accounts` between the guest's start mark and its cut mark shows the request reached the service. Not every attempt's marks reached the persistent journal before the cut (B-power: 99 of 103 attempts; P-power-1: 95 of 100). B-power: of the 56 cuts left above, one password change had no service line before its cut (the request had not reached the service): at most 55 count. P-power-1: all 95 visible had reached the service: between 95 and 100 count. P-power-2: 93 of the 96 left are visible and all had reached the service: between 93 and 96. P-power-3: 95 visible, all had reached the service: between 95 and 100. The other case, the service having replied but the guest not yet having written its end mark, cannot be told from these logs (the service's replies are not in the journal). The full run on the final code (pending) uses the new rule.

**History.** Run 49464475666 (image of base run 49452993304) gave the same verdicts with its own counts; in it Part P was marked a harness error because the change often ended before the interruption at the point inside step 7, and its single P-kill job of 350 needed 429 attempts. In run 49542166157 that one P-kill job reached the six-hour limit at 217 landed (outcomes 150 old, 67 new, 0 both, 0 neither, 0 inconclusive), which led to the direct kill and the two jobs of section 12.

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
20. A record or header copy naming an ID outside 1000 to 59999, or a name or ID of the image's own users and groups, is refused outright, not served (section 3).
21. An image whose LUKS2 data segment is not exactly ours is refused as `ImageMismatch` at every load. The segment is not added to `vkCheck`; its format is unchanged (section 19, the opinion asked for).
22. When undoing a password change would leave no password slot, the account is left as it is and reported `NeedsRepair`: sign-in with the recovery key, sign-out and wipe still work, and `repair` with the recovery key sets a new password (section 6.1). `repair` is root only and refused while the password slot is intact.
23. A creation intent records that its account was published, and a published account's image is never removed by recovery (section 6.3).
24. While a record cannot be read, no image is taken back in at that start (section 6.7).
25. The unit's limits: `TasksMax=1024`, `MemoryMax=75%` of the machine's memory, and the capability set of section 9.
26. The machine area's folder (`/var/lib/rouge/machine`, the `@machine` subvolume's root) is made root's alone, 0700, at every boot before the area is opened, and a link or a non-regular file in place of the area's image is refused (security re-review, finding 2; in `rouge-machine-area`).
27. A wipe of an account whose record and header copy both cannot be read revokes nothing and says so in the log (section 6.4).
28. An account whose record cannot be read, but whose header copy verifies, does not stop new accounts from being made: its ID is taken from the header copy (section 6.7).

## 15. Questions for the owner

1. **Shared free space, no reserve.** All accounts share the disk's free space; no account has a fixed share. The cost: one user, or one runaway app, can fill the disk. Then saving fails in every other signed-in user's folder too, until space is freed. Nobody is locked out and nothing already saved is lost, but unsaved work can be. Do we want a reserve? Each user could keep some space nobody else can take, or the system could keep a reserve that only sign-in and the account service may use.
2. **An account whose recovery key was never shown.** If the power is cut, or the service stops, after an account is created but before the screen shows its recovery key, the account exists and nobody has seen its key. Should the service notice this, from a mark it keeps until the key has been shown, and offer a new recovery key at the user's first sign-in?
3. **Forgotten password.** Signing in with the recovery key works today, but a user who forgot their password cannot set a new one with it: a password change asks for the current password. Should "I forgot my password", with the recovery key, set a new password? The steps exist: `repair` (section 6.1) does exactly this, but only for an account whose password slot is damaged, and is refused otherwise. Allowing it always is a one-line change to that refusal; who may ask for it (the user at the sign-in screen, an administrator) is the question.
4. **Wrong passwords.** There is no limit on how many wrong passwords can be tried. Each try takes about a second, so about 3,600 tries an hour per account (section 11). Should the service slow down or pause after, say, 5 or 10 wrong passwords in a row? If so, what should the sign-in screen show: "Wait 30 seconds before trying again", a growing wait, or a lock until an administrator unlocks it?
5. **What someone with the disk in hand can still do** (section 18.3, to be read as written there): deny service, roll back a folder's contents under its current header, read metadata, read and write a folder with a secret they once held, roll the whole machine area back to an older copy, and, from another system booted on the machine, write accounts into the area. Are these accepted as limits? The area rollback and the writes from another system are the larger two; each needs a change outside this service (a counter off the disk; binding the area's secret to the signed boot policy of spec 04 section 3.6.2).
6. **Re-keying a folder.** Someone who once knew a password or the recovery key, and gets the disk, can read and write that folder offline for good: a password change does not change the volume key. Should a password change, or a new recovery key, or an explicit "my password leaked" action, re-encrypt the folder with a new key (it rewrites the whole folder and takes minutes per 10 GB)?
7. **Another user keeping a folder decrypted** (security re-review, finding 5; measured by O22): if another local user's namespaces keep copies of a folder's mounts, sign-out may not be able to close the folder, and the next sign-in and an administrator's wipe may fail until those namespaces end. The coordinator leans towards mounting with detached mounts (`fsopen`/`fsmount`), which would not propagate. To be decided once O22's numbers are in.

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
- **Spec 04 section 3.6** (security re-review, findings 1 and 2): state that the area's contents (accounts, administrator flags, the revoked list) are writable by any system booted on the machine while the secret is not bound to the boot policy, and that an older copy of the area brings back old accounts, passwords, administrator flags and the revoked list; only a counter kept off the disk (a TPM NV counter) stops that.
- **Tracker:** new questions from section 15, questions 5 to 7.
- **Files outside this spec's own list, edited because the build needed them** (for review):
  - `os/project.conf` (the `accounts` option);
  - `os/elements/oci/test/stack.bst` (the test-hook element, own variant only);
  - `os/files/machine-area/` (the cards binding made conditional; the homed drop-ins moved to `os/accounts/homed/`);
  - `os/elements/rouge/system.bst` and `machine-area.bst`;
  - `os/files/bootc/rouge-data-mounts` (the layout of section 2, chosen by a marker file the service's element installs; directed by the coordinator);
  - `os/tests/integrity.py`: E1, U1 and U2 now look for `@homes` at `/var/lib/rouge/homes`; E1 also checks that a file written in `/home` (now in memory) is gone after a reboot. They failed in base run 49513126860 only because they looked for `@homes` at `/home`. The homed variant is not tested by them.
  - `os/files/machine-area/rouge-machine-area`: the area's folder made root's alone at every boot, and a link in place of the area's image refused (choice 26).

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
- **Someone who once held a secret** (an old password, or the recovery key from before) knows the volume key, and so can read **and write** any copy of the image they get, the current one included, before or after a password change: `cryptsetup open` with the volume key never meets our check. They can plant files in `config` (autostart entries, shell start-up files) that run as the user at the next sign-in, as an administrator if the user is one, or rewrite the file system for the kernel to parse at the next sign-in (below). LUKS does not re-key on a password change. Signing in with that old secret is refused (above). Re-keying is the owner's question (section 15, question 6).
- **Replay by a former owner** of a wiped account, with that account's own old secret, is refused while the revocation list exists. If the area keeps its key but loses `revoked`, such a replay is taken back in.
- **An older copy of the machine area** (security re-review, finding 2). The area is a file on the unencrypted `@machine`. Put back with the images of the same time, it brings back old records (wiped accounts, old passwords, old administrator flags) and the old revoked list; every check of section 18.1 passes, because the record and the image agree. Nothing in this service can tell: only a counter kept off the disk, such as a TPM NV counter raised at every area write and stored in the area, would. The area's folder is now made root's alone at every boot, so this needs the disk offline, not a local user.
- **Another system booted on the machine** (security re-review, finding 1). The area's secret is the TPM's HMAC of a fixed label, not bound to our signed boot policy, so any system booted on the machine computes it, opens the area, and can read and rewrite everything in it: records, the HMAC key, the revoked list. The checks of section 3 keep it from making a root or system account; it can still make an ordinary account or an administrator, with an image it made. Binding the secret to the boot policy (spec 04 section 3.6.2) is the fix, outside this service.
- **Old header copies** (security re-review, finding 10). Taking a folder back in accepts any header copy the area's key signed, whatever its generation; an undone creation's image is not revoked. Both matter only once the area's records are lost. Not fixed.
- **A hostile file system** (security re-review, finding 11). Whoever knows a folder's volume key can give the kernel's btrfs driver any file system at that user's sign-in, as root. The service cannot check a btrfs before the kernel mounts it; `nodev` and `nosuid` limit what it can contain. A crafted btrfs reusing another user's file-system ID might make that user's mount fail (suspected, not tested).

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

**What the tests establish about real storage** (crash reviews, findings 9 and H). The unit model now keeps, for each name in the area, what is visible and what is durable: a kill keeps what is visible, and a power cut undoes any subset of the renames and removals made since their directory's last `fsync`. It still treats each file's contents, once `fsync`ed, and each LUKS2 header write as atomic, and image writes as durable at once. So the search of section 6.1 shows the order of steps is right under those assumptions, for every order of kills and power cuts. It does not show what a torn write, a failed or lying `fsync`, or a disk that reorders writes does; the atomicity of each write rests on `rename` and on libcryptsetup's two header copies (section 5), read in source, not tested. The VM's power cuts kill the QEMU process. The disk is a qcow2 overlay with QEMU's default cache mode (writeback): every write the guest had issued is in the host's page cache and survives the kill, whether or not the guest flushed it. So a VM power cut loses only what the guest had not yet written out; it never loses an issued write, never tears a sector and never reorders writes, all of which a real drive's volatile cache can do. An "inside step 7" cut can be aimed but not proved to land inside the slot's destruction (section 12).

### The second reviews, at cd6a0d5

A second crash-consistency review and a security re-review of cd6a0d5. Commit: 599309d. Every test named below was run on the code of cd6a0d5 (the test copied onto it) and failed there, unless marked "passed before"; all pass after. "Search" is the exhaustive search of section 6.1.

Second crash-consistency review:

| # | Finding | Status | Test that failed before |
| --- | --- | --- | --- |
| 1 | Repeated recovery can destroy both password slots | Fixed: the durability rule (section 5) and the undo guard (section 6.1) | Search `every_reachable_state_of_a_password_change_keeps_a_password`: on cd6a0d5, 59 states and 40 violations, the reviewer's sequence among them ("op killed at 6; start-up killed at 4; start-up cut at 3; start-up done: neither password passes the full check"); after, 18 states, 0. Unit `undo_never_destroys_the_new_slot_without_the_old_one` |
| 2 | Recovery can destroy an account before its wipe is durable | Fixed: intents made durable before recovery acts; the state of a record with no usable image is defined (section 6.4) | Search `every_reachable_state_of_a_wipe_is_the_account_or_nothing_revoked`: on cd6a0d5, 64 states and 25 violations (for example "op killed at 2; start-up cut at 4: a record, no wipe in progress, and the account does not sign in"); after, 14 states, 0. Unit `a_record_without_a_usable_image_is_wiped_cleanly` (passed before: it specifies the outcome) |
| 3 | A completed wipe can lose its revocation | Fixed: the wipe intent carries the UUID and `vkCheck`, every replay revokes from it, an existing entry is made durable, and slots and record are touched only if they are that image's | The wipe search ("wiped, but not revoked" on cd6a0d5); unit `a_pending_wipe_revokes_its_image_without_the_record`, `a_wipe_touches_no_other_image` |
| 4 | A surviving creation intent can delete a used image after record loss | Fixed: start-up makes intents durable; a published creation never removes its image (section 6.3) | Unit `a_creation_intent_brought_back_after_use_never_removes_the_image`. The creation search passed before (29 states, 0 violations: it has no record loss); after, 37 states, 0 |
| 5 | An account can be committed with a recovery key nobody received | The owner's question (section 15, question 2) | The creation test now checks the recovery key the creation made at every cut, whatever the creation returned |
| 6 | `revoked`: inconsistent outcomes, unserialized writes | Fixed: the read-modify-write is serialized; every entry checked; a damaged list is an error. A missing list is read as empty (section 18.3) | Unit `a_damaged_revoked_list_is_an_error`. The serialization: read in code, no test |
| 7 | Directory creation and a found signing key lack barriers | Fixed: parents `fsync`ed after each directory is made; a found key is made durable before use. Completed after the crash re-check (below): the parents are `fsync`ed at every start | At the time, no test. Now the first-start search (below) |
| 8 | One damaged record stops recovery for all | Fixed: records read one by one (section 6.7); directory listing errors returned, not skipped. Found while fixing it: one unreadable record also emptied userdb (every user unknown to the system) and stopped every listing; now it costs only itself (commit c809165) | Unit `one_unreadable_record_does_not_stop_the_others` (a truncated record, a pending verified password change, an account needing adoption); `one_unreadable_record_does_not_hide_the_others`, `an_unreadable_record_is_wiped`; O20 checks another user stays listed |
| 9 | The harness accepts an inconclusive check and late interruptions | Fixed (section 12) | `os/tests/test_harness.py`, 16 tests, each reproducing a case the review found accepted. Run 49542166157 re-read: section 13 (B-power inflated, 44 of 100; P-power-2, 4 of 100) |
| 10 | The tests overstate interruption coverage | Fixed in part: the search, with visible and durable state, for all four operations; the always-true assertion at `folder.rs` (the image lookup test) and the creation test that skipped the recovery key fixed. Not changed: Part F still empties intents with the records; the real-library test has no loop device and no crash injection | — |
| G | Section 6.1 said both passwords pass the full check during steps 2 to 6 | Corrected (section 6.1) | — |
| H | What the VM's power cuts establish about real storage | Stated above | — |

Security re-review:

| # | Finding | Status | Test that failed before |
| --- | --- | --- | --- |
| 1 | The machine area opens for any system booted on the machine, and a record can name UID 0 | Fixed in part: IDs and names checked on every parse and before userdb serves (section 3). The area's key derivation is unchanged; binding it to the boot policy is outside this service (section 18.3) | Unit `a_record_cannot_name_a_system_account`, `a_system_id_is_never_served`. O20 (VM): passed in runs 49688300642 and 49717331294 |
| 2 | An older copy of the machine area brings back old accounts and passwords | Stated (section 18.3, section 15 question 5). The area's folder is made root's alone at every boot, so a local user cannot do it while the system runs | **No test** of the rollback; the boot script change runs at every boot of every VM test |
| 3 | The LUKS2 data segment is not bound | Fixed: the segment is checked at every load (section 6.5). Whether libcryptsetup 2.8.9 itself activates a null-cipher segment with the volume key was not shown by O21 (section 13) | Unit `a_real_header_with_a_changed_segment_is_refused` (real libcryptsetup 2.8.9 on aarch64: on cd6a0d5 the edited header loaded and was used), `only_our_data_segment_is_accepted`. O21 (VM): passed |
| 4 | A former holder of a secret can write the folder, not only read it | Stated (section 18.3); re-keying is section 15, question 6 | — |
| 5 | Another user's namespaces can keep a folder decrypted after sign-out | Not fixed. O22 recorded it: sign-out, the next sign-in and the wipe all fail while the other user's namespaces live, and the device stays after they end (section 13); section 15, question 7 | — |
| 6 | The global userdb cap counts root | Fixed (section 9). `systemd-userdbd` runs (O22) | Unit `users_at_every_cap_do_not_lock_out_root` |
| 7 | A wipe destroys slots of whatever file is at the name, a hard link included | Fixed: an image with more than one name is refused; a wipe destroys slots only in the image its intent names (section 6.4) | Unit `a_hard_linked_image_is_not_an_image`, `a_wipe_touches_no_other_image`. O15 extended with a hard link (VM): passed |
| 8 | libcryptsetup's external token plugins not disabled | Fixed (section 9) | **No test** |
| 9 | Copies of secrets in freed memory | Fixed in part (section 9): the request buffer, the recovery key, the PAM helper. `mlock` is not used | **No test**: read in code |
| 10 | Old header copies and undone creations | Stated (section 18.3) | — |
| 11 | A hostile file system | Stated (section 18.3) | — |
| 12 | The unit has no hardening | Built (section 9) | The O-tests and the full stress test pass on the hardened unit (runs 49688300642, 49717331294). One option, `RestrictSUIDSGID`, broke every creation (base run 49633797294) and was dropped (section 9). The others were not tried one at a time |
| — | User names logged raw; helper programs through `PATH` | Fixed (section 9) | — |
| — | `clear_stale` on any `home-<name>` device; the folder root's contents not checked at sign-in | Unchanged | — |

**Putting the segment into `vkCheck`** (asked by the coordinator). Not done. The check at load already requires one exact segment; hashing it into `vkCheck` would bind nothing more while only one segment shape is allowed. It would matter once more than one is (another sector size, an online re-encryption in progress): then the record should say which. The cost is a new `vkCheck` version, and with it a migration of every record and header copy, or a second format kept forever.

**The homed variant's exposure, from reading only, not tested.** homed itself mounts with `O_NOFOLLOW` and `mount_nofollow` (`homework-luks.c`, `homework.c`), so a link planted at `/home/<user>` is refused by homed. The homed wrapper on `main`, though, locks a folder by binding `/home/<user>/apps`, `config` and `user` onto themselves by path (`mounts::lock`), through the user's own folder: the same class as security finding 5, a link there is followed. Whether homed binds an image to its account the way section 18.1 does was not established. This is a known exposure of the homed variant, and it ends when this service replaces homed. It was not fixed: the homed variant is kept buildable only.

### The crash re-check, at 357d9bd

A re-check of the fixes above. "Search" is the exhaustive search of section 6.1, now with the images folder's names, the area's creation, and a start-up followed by the operation asked again. Run with `cargo test every_reachable_state -- --nocapture` on the shared OrbStack build machine (aarch64, Linux), at the commit that made these changes and, for "before", on the code of cd6a0d5 with the same tests copied onto it (the tests that need code that did not exist then, the repair and the first start, left out).

| # | Finding | Status | Test that failed before |
| --- | --- | --- | --- |
| 1 | A wipe of an account whose record cannot be read revokes nothing and skips the last-administrator check | Fixed: identity and administrator flag from the header copy; with neither, stated (section 6.4) | Unit `a_wipe_with_an_unreadable_record_revokes_from_the_header` (fails without the header fallback: not revoked) |
| 2 | Power cuts still counted after the service had replied, or before the request reached it | Fixed in the harness: the verdict comes from the service's own log, read while it is frozen (section 12). Run 49542166157 re-counted as far as its logs allow (section 13). In the full run 49717331294, B-power needed 108 attempts for 100 (8 cuts with no request in flight), Part P none extra, 0 failed freezes | `test_harness.py`, 11 new tests |
| 3 | Directory barriers only for the process that made them; images listing drops errors; the stop skips a user in need of repair | Fixed | First-start search: with the parents synced only by the process that made the directory, 194,869 states and 48,276 violations ("op killed at 2; start-up and the operation again cut at 31: an image whose account is gone and cannot be taken back in"); after, 6,848 states, 0. The listing and the stop: read in code, no test |
| 4 | `NeedsRepair` is a dead end; section 6.1 said the new password gives `ImageMismatch` | Fixed: `repair` with the recovery key (section 6.1); the wording corrected (`BadPassword`) | Unit `the_recovery_key_repairs_an_account_in_need_of_repair`, search `every_reachable_state_of_a_repair_keeps_the_recovery_key` (34 states with the old slot wiped, 32 with it gone, 0 violations; 38 and 35 completed start-ups end repaired); O23 in the VM (passed, run 49717331294). New code: no "before" |
| 5 | The model leaves out the images folder and the area's creation; the spec overstated the search | Fixed: both modelled; what the search does not cover is stated (section 6.1); "with recovery run first" corrected | The search's own counts below |
| 6 | Evidence | Below | — |

The searches at the end of this change: creation 1,558 states, first start 6,848, password change 33, record change 17, repair 34 and 32, wipe 22; 0 violations in each. On cd6a0d5's logic with the same model: creation 1,341 states, 0 violations; password change 117 states, **102 violations**, among them the lockout of the second crash review ("op killed at 6; start-up killed at 4; start-up cut at 3: neither password passes the full check"); record change 39 states, 0; wipe 105 states, **34 violations** ("wiped, but not revoked"; "a record, no wipe in progress, and the account does not sign in"). The counts differ from the second review's table (59 and 40, 64 and 25) because the model now also covers the images folder and the repeated operation.
