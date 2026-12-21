---
id: T262
title: Updates and the space reserve: an update asks the account service for the room it needs
status: in-progress
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-21T10:17Z
---

## Goal

An update always finds the room it needs on the disk.

Found on 2026-12-19 (T214's measurement, after the update test went red on a branch that added 49 MB to the image):
- the account service gives a signed-in person's folder all the free space above the system reserve (D155),
- the reserve is the smaller of 4 GiB and an eighth of the partition,
- and bootc refuses to stage an update unless the whole compressed image's size is free (2.0 GB today, although an update of a few files fetches 45 MB).

So on a 16 GiB disk every update is refused once someone is signed in, and on any disk every update will be refused the day the compressed image passes 4 GB.

D155 already says a system update that needs more than the reserve gets it when the service takes space back; nothing asks the service to.

## Done when

- [ ] Before an update is staged, the room it needs is asked of the account service, which takes it back from open folders (D155), and the update goes on;
  - a test: a 16 GiB disk with a person signed in updates
- [ ] The reserve has a floor that follows what an update of the running image needs, so that a small update needs no taking back; the rule and its numbers are in spec 31
- [ ] What bootc requires against what it fetches is written down with the measurement, and whether asking only for what it will fetch is something to raise upstream is put to the owner (we do not file it ourselves)
- [ ] The update test's disk goes back to a size chosen for a reason, and each update case's free space before the update is in its evidence

## Log

- 2026-12-21T00:51Z Coordinator: measured in the desktop's run 50492398636 on the 24G disk: the TEST image is 1.87 GiB compressed;
  - the smallest free space right before an update is 2.87 GiB (the F cases, with the test account signed in), against 16.8 to 17.3 GiB in the cases with nobody signed in.
  - So about 1 GiB of image growth is left before updates are refused on that disk
- 2026-12-21T09:46Z started
- 2026-12-21T09:46Z Coordinator: started, with the delivery agent. Shape asked for: one update command of ours (the one T265 extends) whose first steps are to compute what the updater will refuse without and to ask the account service for that room; a root-only method on the account service that takes space back from open folders; the reserve's floor proposed with measurements. First thing to measure before anything is built on it: whether a mounted folder can be made smaller while its owner is signed in, at what cost, and what a power cut in the middle leaves. Branch base/update-room
- 2026-12-21T09:51Z Delivery agent: plan, on branch base/update-room (worktree build/worktrees/update-room, from origin/main 43875937).
  - What bootc refuses without (read at our pin, v1.17.6, bootc_composefs/update.rs do_upgrade then deploy.rs check_disk_space_composefs): statvfs of the composefs objects folder, f_bavail times f_bsize, must be at least the sum of the sizes of every layer in the target's manifest (compressed, all layers, those already on the disk included; no minimum kept free). What it then writes is only the objects it does not hold yet, uncompressed.
  - The command: rouge-update, in /usr/bin, Python, in the product image (python3 is there: machine-secret uses it). Its steps are a list that T265 can add to: find what the update needs (the target manifest through skopeo inspect, the same sum bootc makes, plus a margin), get that room (the account service), hand over to bootc upgrade. A unit and a timer of ours call it; install.md's update step becomes rouge-update.
  - The service method: one op, room, root only (the socket is already 0600 in a 0700 folder; the op also reads SO_PEERCRED and refuses any caller that is not user 0). It holds a floor of free space for as long as the caller keeps its connection open (the reply first, then the service waits for the caller to close; a ceiling bounds it): every plan uses max(reserve, the floor) while held, so the open folders give back down to it now and do not grow into it during the fetch. Nothing written to disk; a restart of the service drops the floor. When the folders cannot give enough (they hold that much data) it says so with the numbers and nothing is held.
  - Measured first, before any of this is built: in a VM on the Mac, main's published aarch64 disk on a 16 GiB disk, a person signed in and writing, the folder shrunk under them (the service already does this to keep its reserve): the time, what the writer sees, and a power cut in the middle of a shrink that moves chunks (the files' checksums, the folder's check, the partition's space after).
- 2026-12-21T10:05Z Failing form seen on main's image, before anything is built (2026-12-21 10:05 UTC):
  - main's aarch64 TEST image of base run 50765496408 (d3345665), in a VM on the Mac on a 16 GiB disk (mac-vm make --size 16G), dev signed in, its folder open at 8.38 GB.
  - Partition 16,104,030,208 B; free 2,003,558,400 B against a reserve of 2,012,217,344 B (an eighth): everything above the reserve is the folder's.
  - bootc switch ghcr.io/rougeos/rouge-dev:latest: 'Insufficient free space for ghcr.io/rougeos/rouge-dev:latest (available: 2.0 GB required: 2.1 GB)', exit 1, after 1.3 s, nothing fetched.
  - The 2.1 GB is the sum of the 103 layer sizes of the target's arm64 manifest (skopeo inspect: 2,137,320,344 B), as read in bootc's source.
- 2026-12-21T10:09Z Measured (1 of 2): a signed-in person's folder shrunk while they write. VM on the Mac (main's aarch64 TEST image, 16 GiB disk), dev signed in, folder 7991 MiB holding 2 GiB of data in its later chunks (5 files of 1 GiB written, the first three deleted).
  - A writer as dev: 16 MiB files of random data, each written then fsync'd, its sha256 logged (fsync'd), one every 0.5 s.
  - The reserve eaten three times by 1.5 GiB (a file allocated on the partition, outside the folders): the service's loop took it back each time, as built today.
  - Shrinks: 7991 to 6434 MiB in 1.95 s, 6434 to 4884 MiB in 2.48 s, 4884 to 3346 MiB in 0.73 s.
  - What the writer saw: no error during any shrink; a write took at most 0.47 s, during the first shrink (median 0.03 s).
  - After the third shrink the folder had 278 MB free and the writer filled it: 37 plain 'No space left on device' at write(), from 10 s after the last shrink, none before.
  - All 70 files written read back identical; scrub of the folder clean; no btrfs or loop error in the kernel log; rule_gap 0.
  - Next: a power cut in the middle of a shrink that moves data.
- 2026-12-21T10:17Z Measured (2 of 2): a power cut in the middle of a take-back. Same VM; before each round the folder back to about 7.9 GiB holding 2 GiB in its highest chunks, a writer as dev (16 MiB files, fsync'd, one every 0.3 s), then 1.9 GiB of the reserve eaten so that the service shrinks the folder; QEMU killed through its monitor (quit: what the guest had not flushed may be lost) a set time after the shrink's btrfs program appeared.
  - Round 1, cut 0.5 s into the shrink (it was relocating): after the restart the folder's file system was at its old size (8336179200 B: the shrink was not committed), its image still allocated in full; the sign-in opened it, and the service's loop shrank it again 7 s after start (7950 to 6073 MiB in 2.72 s, relocating two block groups) and gave the space back.
  - Rounds 2 and 3, cut 1.2 s and 2.0 s in: the shrink had already completed and its tail been punched before the cut; the folder came back at its new size.
  - Every round: the two 1 GiB files and every file the writer had logged as written read back identical (9, 14 and 23 files), scrub clean, device error counters 0, rule_gap 0, what the open folder holds on the partition equal to its image (no leak).
  - Not caught: a cut between the shrink's commit and its punch (the window is milliseconds); by the design it leaves the tail allocated until the next shrink, as round 1 left the whole image.
  - So: a folder can be made smaller while its owner is signed in and writing, at about 1 to 3 s per 1.5 to 2 GiB here, with writes delayed to at most 0.5 s and none refused, and a cut in the middle leaves it consistent at one size or the other. Building on it.
