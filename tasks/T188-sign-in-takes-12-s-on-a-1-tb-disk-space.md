---
id: T188
title: Sign-in takes 12 s on a 1 TB disk: space is set aside in 1 MiB pieces
status: done
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T13:43Z
---

## Goal

Found on the lab machine on 2026-12-18 (1 TB NVMe), not visible on the small disks of the VM tests:
- signing in takes 12.7 s,
- of which 11.3 s is the account service setting the folder's space aside,
- because it allocates the image in 1 MiB pieces (about 965,000 calls; a single call for 900 GiB takes 0.15 s on that disk).

The pieces were chosen because one large allocation left about 256 MiB unusable per sign-in on btrfs (spec 31, experiment E6).

Also seen there:
- right after sign-in the service reports the machine below its reserve (2.1 GiB free against 4 GiB) until the next rebalance;
- a rebalance that shrinks the folder by 2 GiB and grows it back 10 s later;
- a sign-out whose deactivate step takes 3.4 s.

## Done when

- [x] Sign-in's space step takes well under a second on a 1 TB disk, with nothing leaked per sign-in
- [x] A VM test on a large sparse disk bounds the time of sign-in and sign-out, so this cannot come back unseen
- [x] The reserve reading after sign-in, the 2 GiB back-and-forth and the 3.4 s deactivate are explained, and fixed if they are faults
- [x] Measured again on the lab machine by the coordinator

## Log

- 2026-12-18T10:03Z started
- 2026-12-18T10:07Z Started in worktree build/worktrees/signin (branch base/signin). Read the code: the sign-in's 11.25 s is space::before_mount's allocate_upto in 1 MiB pieces;
  - the sign-out's 'deactivate_seconds' (3.44 s) is not the deactivation but the rebalance after the close (own.rs signout_locked: t1 is taken after space::sign_out), whose partition commit runs the frees of the ~965,000 punched extents.
  - E6's leak was the trim punching holes inside large preallocated extents (a disk extent stays whole while any part is referenced).
  - Without the trim, the same leak comes back only where a punch cuts through an extent: first measurement (new experiment E7, 64 GiB partition, 30 cycles) with 64 MiB pieces: 29.6 MiB a cycle when the punch starts at the exact end, 0 when it starts at the next 64 MiB boundary.
- 2026-12-18T10:13Z Waiting for a heavy-lock slot since 02:07 machine time (about 10 minutes): all three held by kit jobs in rouge-de-ts.
  - Queued: the experiment E7 (piece size against time and leak) and the crate's test build.
- 2026-12-18T10:22Z E7 (build machine, kernel 7.2, outer btrfs on a sparse 1 TB file): setting aside 1017 GiB takes 12.7 s in 1 MiB pieces (1,041,375 calls; the lab's 11.3 s reproduced), 0.83 s in 16 MiB, 0.22 s in 64 MiB, 0.19 s in 128 MiB, 0.065 s in 256 MiB, 0.04 s in one call.
  - Metadata for it: 157 MiB in 1 MiB pieces, 2 MiB in 64 MiB. The commit after punching it back: 5.8 s in 1 MiB pieces (the lab's 3.4 s after sign-out), 0.08 s in 64 MiB.
  - Leak over 30 cycles on 64 GiB, punch at the exact end: 0 (1 MiB), 8.0 MiB a cycle (16), 29.6 (64), 60.4 (128), 131 (256), 248 (one call);
  - with the punch started at the next multiple of the piece: 0 for every size.
  - Chosen: calls that never cross a multiple of 64 MiB, punch from the next multiple of 64 MiB (a closed folder keeps at most 63 MiB beyond its file system).
  - Code written; root measurement on 1 TB running.
- 2026-12-18T10:27Z Reproduced without the lab machine (root test a_large_partition_signs_in_and_out_quickly, build machine, real dm-crypt and btrfs, 1 TB sparse partition): main's code signs in in 14.0 s, its space step 13.5 s (lab: 12.7 and 11.25 s);
  - sign-out 0.41 s, then the rebalance after it 5.1 s (lab: 3.44 s reported as deactivate_seconds). With 64 MiB pieces: sign-in 0.57 and 0.79 s, space step 0.39 and 0.38 s;
  - sign-out 0.27 and 0.30 s, rebalance after 0.15 s; image 2 extents instead of 75 (FIEMAP merges);
  - no rebalance in the three passes after the sign-in; machine level ok. The below-reserve reading did not appear on a fresh partition (its first metadata chunk held the 157 MiB);
  - E7 part C (metadata chunk nearly full) running to test the explanation: a new 1 GiB metadata chunk, DUP, is 2 GiB of the partition.
- 2026-12-18T10:38Z Round 1 committed (32dc1c09) and pushed to base/signin: base run 50277757010.
  - Also started accounts.yml by hand on this branch against main's images at 822bee3b (base run 50263194855), part O only: run 50277868814, so O29 measures the old code in the VM too.
  - E7 part C (the partition's metadata chunk 91 % full): growing by 993 GiB took a second 1 GiB metadata chunk (DUP: 2 GiB) and left the free space 2048 MiB under the reserve, with 1 MiB pieces and with 64 MiB alike;
  - that is the lab's below-reserve reading. Local suites (unit, space::root, folder::) running; the unit suite's crash-model tests are slow on this machine.
- 2026-12-18T10:45Z Local checks of 32dc1c09 on the build machine: unit 76 pass; space::root 21/21 (with the new 1 TB test and no_space_leaks_over_cycles);
  - folder:: 5/7, the two held-folder tests fail at their setup ('set no copy-on-write: Operation not supported') on main's code too, in this machine today, so not from this change.
  - The guest's partition growth (sfdisk, then BLKPG) was tried on a loop device: the partition grew from 12 GB to 1 TB.
- 2026-12-18T11:04Z Accounts run 50277868814 (main's images, O only): O29 grew the partition to 1.1 TB in the guest (sfdisk and BLKPG worked) but measured nothing, because u1's image was made on the 12 GB partition and an image's capacity is fixed at creation;
  - and a reply without rebalance_seconds broke the judgement. Fixed in cc77c899 ([skip ci], so base run 50277757010 goes on): O29 makes its own account (u29, whole partition) after the growth.
  - Re-run against main's images: 50282036329.
- 2026-12-18T11:23Z Base run 50277757010 (32dc1c09) passed: every job green, accounts O and short-1 to short-3 included (its O29 still had round 1's judgement).
  - Started accounts.yml on this branch against that run's images, part O, so O29 measures the fixed code with cc77c899's test: run 50285054001. The re-run against main's images is 50282036329.
- 2026-12-18T11:30Z Before, in the VM (accounts run 50282036329, main's images at 822bee3b, O29 on a 1.1 TB partition grown in the guest): sign-in 24.3 and 26.6 s, space step 22.7 and 24.8 s;
  - right after the first, below_reserve with 3.76 GB free against 4.29 GB (512 MiB short: one 256 MiB metadata chunk, DUP, as the VM's file system was mounted when 12 GB);
  - sign-out 9.0 and 7.3 s, nearly all the shrink and its punch.
  - Also seen, not from the piece size: the second sign-out's shrink to 264 MiB was refused for room (twice, the second after removing empty chunks), and the ladder's next target, an eighth of the way back, left the closed folder at 127 GiB (130 GB held on the partition until the next sign-in).
  - F5 (Flatpak) failed in that run too; to compare with the after run.
- 2026-12-18T11:49Z checked: Sign-in's space step takes well under a second on a 1 TB disk, with nothing leaked per sign-in
- 2026-12-18T11:49Z checked: A VM test on a large sparse disk bounds the time of sign-in and sign-out, so this cannot come back unseen
- 2026-12-18T11:49Z checked: The reserve reading after sign-in, the 2 GiB back-and-forth and the 3.4 s deactivate are explained, and fixed if they are faults
- 2026-12-18T11:49Z After, in the VM (accounts run 50285054001: base run 50277757010's images, this branch's O29): O29 pass. Sign-in 1.51 and 1.52 s, space step 0.39 s (before: 24.3 and 26.6, 22.7 and 24.8 s);
  - machine ok after each sign-in, no rebalance in the next 12 s; sign-out 0.21 and 0.45 s, rebalance after it 0.12 s (before 9.0 and 7.3 s);
  - held beyond the image +0.9 MB from one sign-out to the next. F5 (Flatpak) fails in both runs and on main (base run 50263194855): not from this change.
  - The second sign-out's shrink was refused at 264 MiB in both runs and the ladder left the folder at 127 GiB: a separate limit, written in spec 26 section 10, not changed.
  - Specs 26 and 31 updated (73e3d8d3). Finished on my side: for the coordinator to review, land and measure on the lab machine.
- 2026-12-18T11:50Z Merged into main by the coordinator (6ff68438) after reading the diff (calls that never cross a multiple of 64 MiB, the punch only from such a multiple, the fall back to 1 MiB calls when the partition is short)
  - and the runs (base 50277757010 green in every job; O29 passed in accounts run 50285054001).
  - In the VM on a 1 TB disk: sign-in 1.5 s against 24 to 27 s, sign-out 0.2 to 0.45 s against 7 to 9 s. D155's record corrected (the leak is about freeing part of an extent, not about the piece's size).
  - Open: the measurement on the lab machine;
  - and a fault the agent recorded and did not change: when the shrink to the smallest size is refused, the next size tried is an eighth of the way back, which on a 1 TB disk left a closed folder holding 127 GiB.
  - Second round asked for that
- 2026-12-18T11:50Z checked: Sign-in's space step takes well under a second on a 1 TB disk, with nothing leaked per sign-in
- 2026-12-18T11:50Z checked: A VM test on a large sparse disk bounds the time of sign-in and sign-out, so this cannot come back unseen
- 2026-12-18T11:50Z checked: The reserve reading after sign-in, the 2 GiB back-and-forth and the 3.4 s deactivate are explained, and fixed if they are faults
- 2026-12-18T11:50Z Round 2 started (worktree build/worktrees/shrink, branch base/shrink): the shrink ladder that left 127 GiB.
- 2026-12-18T11:54Z Round 2, E8 (a 1 TB btrfs grown from 1 GiB, 8 MiB then 24 MiB written): after the second growth btrfs made a 1 GiB data chunk at 139 MiB on the device;
  - every shrink below its end (1164 MiB) is refused with ENOSPC, even from a 1164 MiB fs, and 1164 MiB passes. The 264 MiB try in the CI runs was refused for that chunk.
  - A refused try costs 0.04-0.06 s. Fix: first try max(target, the device's chunk bytes from DEV_INFO), then +256 MiB, doubling.
- 2026-12-18T12:05Z Round 2: reading the device's chunk bytes (DEV_INFO) as a floor for the first try was wrong and is dropped: the 1 TB root test had 1152 MiB in chunks with 119 MiB used and shrank to 256 MiB (btrfs moves a nearly empty chunk), and two_folders_share_and_hand_back failed with it.
  - The root test now writes incompressible data (8 MiB, then 32 MiB) and reproduces the CI refusal: old code closed at 130,624 MiB;
  - the new ladder (target, +256 MiB, +512 MiB, +1 GiB, ...) closed at 1344 MiB for 159 MiB used, 0.36 s for the shrink with 4 refusals and the removal of empty chunks.
- 2026-12-18T12:11Z Round 2: pushed 677275ec to base/shrink (ladder, root test and O29 closed-folder bound of used + 2 GiB, spec 26).
  - Local: space::root 21/21; unit tests 38 fail here on main's code and this alike (the build machine now has uid 1000, which the record tests use); waiting on base run.
- 2026-12-18T12:39Z Measured again on the lab machine by the coordinator (1 TB NVMe; lab image from main's run 50289261379 on the merge, green in every job): sign-in 1.38 s and 1.33 s, of which setting space aside 0.22 s (was 12.7 s and 11.3 s);
  - right after sign-in the machine is at its reserve, not below it (4.296 GB free), and stays there through a 4 GiB write and delete, with no rebalance back and forth;
  - sign-out 0.98 s (was 4.5 s), its shrink from 942 GiB to 1.3 GiB 0.80 s, the rebalance after it 0.07 s; the closed image 1344 MiB on disk with 1 GiB of data;
  - the kept file identical after signing in again; trim still refused; account removed, 0 failed units.
  - Open: round two, the shrink's fallback
- 2026-12-18T12:39Z checked: Measured again on the lab machine by the coordinator
- 2026-12-18T12:53Z Round 2: base run 50292653696 (677275ec) green, all jobs.
  - O29 pass: second sign-out shrank to 1288 MiB (image 1344 MiB) for 135 MiB used, in 0.41 s (before: 127 GiB); first 256 MiB; sign-in 1.68/1.70 s; leak beyond the image +0.2 MiB.
  - Pushed 43238d9b [skip ci]: E8 script and output in specs/experiments/31-disk-full, row in spec 31. Round 2 ready for review.
- 2026-12-18T12:53Z Round two merged into main by the coordinator (eedc414e) after reading the diff and the run (50292653696, green in every job, O29 included): a refused shrink now climbs from the target by 256 MiB, doubling, instead of jumping an eighth of the way back;
  - in the run a closed 1 TB folder holds 1344 MiB for 135 MiB used, where main's code held 127 GiB; the tests bound a closed folder at what it uses plus 2 GiB.
  - Why the first size is refused (experiment E8): a 1 GiB data chunk that holds data is not moved into a size that cannot hold it whole.
  - Left open, for the hardening pass (T178): a folder whose data sits in many partly used chunks keeps them all when closed, since only a balance would pack them
- 2026-12-18T13:43Z Round two measured on the lab machine by the coordinator (1 TB NVMe; lab image from main's run 50299335904, green in every job): three sign-ins and sign-outs of one account with 37, 97 and 187 MiB used close at 1344, 1408 and 1472 MiB on disk (not 127 GiB);
  - sign-in 1.33 s each, sign-out 0.44 to 0.46 s; no kernel error, 0 failed units, account removed.
  - A closed folder keeps about 1.3 GiB beyond what it uses: the 1 GiB data chunk btrfs made while the folder was large
- 2026-12-18T13:43Z done
