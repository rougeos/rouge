---
id: T188
title: Sign-in takes 12 s on a 1 TB disk: space is set aside in 1 MiB pieces
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T10:13Z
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
