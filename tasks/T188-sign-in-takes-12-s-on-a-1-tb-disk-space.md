---
id: T188
title: Sign-in takes 12 s on a 1 TB disk: space is set aside in 1 MiB pieces
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T11:23Z
---

## Goal

Found on the lab machine on 2026-12-18 (1 TB NVMe), not visible on the small disks of the VM tests: signing in takes 12.7 s, of which 11.3 s is the account service setting the folder's space aside, because it allocates the image in 1 MiB pieces (about 965,000 calls; a single call for 900 GiB takes 0.15 s on that disk). The pieces were chosen because one large allocation left about 256 MiB unusable per sign-in on btrfs (spec 31, experiment E6). Also seen there: right after sign-in the service reports the machine below its reserve (2.1 GiB free against 4 GiB) until the next rebalance; a rebalance that shrinks the folder by 2 GiB and grows it back 10 s later; a sign-out whose deactivate step takes 3.4 s.

## Done when

- [ ] Sign-in's space step takes well under a second on a 1 TB disk, with nothing leaked per sign-in
- [ ] A VM test on a large sparse disk bounds the time of sign-in and sign-out, so this cannot come back unseen
- [ ] The reserve reading after sign-in, the 2 GiB back-and-forth and the 3.4 s deactivate are explained, and fixed if they are faults
- [ ] Measured again on the lab machine by the coordinator

## Log

- 2026-12-18T10:03Z started
- 2026-12-18T10:07Z Started in worktree build/worktrees/signin (branch base/signin). Read the code: the sign-in's 11.25 s is space::before_mount's allocate_upto in 1 MiB pieces; the sign-out's 'deactivate_seconds' (3.44 s) is not the deactivation but the rebalance after the close (own.rs signout_locked: t1 is taken after space::sign_out), whose partition commit runs the frees of the ~965,000 punched extents. E6's leak was the trim punching holes inside large preallocated extents (a disk extent stays whole while any part is referenced). Without the trim, the same leak comes back only where a punch cuts through an extent: first measurement (new experiment E7, 64 GiB partition, 30 cycles) with 64 MiB pieces: 29.6 MiB a cycle when the punch starts at the exact end, 0 when it starts at the next 64 MiB boundary.
- 2026-12-18T10:13Z Waiting for a heavy-lock slot since 02:07 machine time (about 10 minutes): all three held by kit jobs in rouge-de-ts. Queued: the experiment E7 (piece size against time and leak) and the crate's test build.
- 2026-12-18T10:22Z E7 (build machine, kernel 7.2, outer btrfs on a sparse 1 TB file): setting aside 1017 GiB takes 12.7 s in 1 MiB pieces (1,041,375 calls; the lab's 11.3 s reproduced), 0.83 s in 16 MiB, 0.22 s in 64 MiB, 0.19 s in 128 MiB, 0.065 s in 256 MiB, 0.04 s in one call. Metadata for it: 157 MiB in 1 MiB pieces, 2 MiB in 64 MiB. The commit after punching it back: 5.8 s in 1 MiB pieces (the lab's 3.4 s after sign-out), 0.08 s in 64 MiB. Leak over 30 cycles on 64 GiB, punch at the exact end: 0 (1 MiB), 8.0 MiB a cycle (16), 29.6 (64), 60.4 (128), 131 (256), 248 (one call); with the punch started at the next multiple of the piece: 0 for every size. Chosen: calls that never cross a multiple of 64 MiB, punch from the next multiple of 64 MiB (a closed folder keeps at most 63 MiB beyond its file system). Code written; root measurement on 1 TB running.
- 2026-12-18T10:27Z Reproduced without the lab machine (root test a_large_partition_signs_in_and_out_quickly, build machine, real dm-crypt and btrfs, 1 TB sparse partition): main's code signs in in 14.0 s, its space step 13.5 s (lab: 12.7 and 11.25 s); sign-out 0.41 s, then the rebalance after it 5.1 s (lab: 3.44 s reported as deactivate_seconds). With 64 MiB pieces: sign-in 0.57 and 0.79 s, space step 0.39 and 0.38 s; sign-out 0.27 and 0.30 s, rebalance after 0.15 s; image 2 extents instead of 75 (FIEMAP merges); no rebalance in the three passes after the sign-in; machine level ok. The below-reserve reading did not appear on a fresh partition (its first metadata chunk held the 157 MiB); E7 part C (metadata chunk nearly full) running to test the explanation: a new 1 GiB metadata chunk, DUP, is 2 GiB of the partition.
- 2026-12-18T10:38Z Round 1 committed (32dc1c09) and pushed to base/signin: base run 50277757010. Also started accounts.yml by hand on this branch against main's images at 822bee3b (base run 50263194855), part O only: run 50277868814, so O29 measures the old code in the VM too. E7 part C (the partition's metadata chunk 91 % full): growing by 993 GiB took a second 1 GiB metadata chunk (DUP: 2 GiB) and left the free space 2048 MiB under the reserve, with 1 MiB pieces and with 64 MiB alike; that is the lab's below-reserve reading. Local suites (unit, space::root, folder::) running; the unit suite's crash-model tests are slow on this machine.
- 2026-12-18T10:45Z Local checks of 32dc1c09 on the build machine: unit 76 pass; space::root 21/21 (with the new 1 TB test and no_space_leaks_over_cycles); folder:: 5/7, the two held-folder tests fail at their setup ('set no copy-on-write: Operation not supported') on main's code too, in this machine today, so not from this change. The guest's partition growth (sfdisk, then BLKPG) was tried on a loop device: the partition grew from 12 GB to 1 TB.
- 2026-12-18T11:04Z Accounts run 50277868814 (main's images, O only): O29 grew the partition to 1.1 TB in the guest (sfdisk and BLKPG worked) but measured nothing, because u1's image was made on the 12 GB partition and an image's capacity is fixed at creation; and a reply without rebalance_seconds broke the judgement. Fixed in cc77c899 ([skip ci], so base run 50277757010 goes on): O29 makes its own account (u29, whole partition) after the growth. Re-run against main's images: 50282036329.
- 2026-12-18T11:23Z Base run 50277757010 (32dc1c09) passed: every job green, accounts O and short-1 to short-3 included (its O29 still had round 1's judgement). Started accounts.yml on this branch against that run's images, part O, so O29 measures the fixed code with cc77c899's test: run 50285054001. The re-run against main's images is 50282036329.
