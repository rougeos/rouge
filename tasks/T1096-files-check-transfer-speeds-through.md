---
id: T1096
title: Files — Check transfer speeds through handoff with several real copies
status: done
owner: Apps delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:06Z
parent: T797
---

## Goal

The owner wants speeds in the combined, separate and collapsed transfer views. Verify the existing queue, meter and three consumers together with simultaneous generated copies. Move a job between views while it is active. Close the browser before the other job finishes.

Keep the real design under review in T797. No display or permanent changes in this trial.

## Done when

- [x] Compare actual per-job progress with each view before and after handoff. Include an empty file, one same-volume move and one busy copy alongside another. Separate measured timing from controlled pauses.
- [x] Check a slow finish, Stop and a pending conflict if supported. Track every byte and final result. Report any loss, double counting or stale speed with a reproducible case, or state which paths passed and which need the desktop.

## Log

- 2026-12-23T23:00Z started
- 2026-12-23T23:02Z Pinned afbaae28a. The queue owns one meter. useTransfers projects a shared reading and useTransferWindow supplies the reason after the last browser closes. Checking the existing Linux module and the real copy progress poll before pacing generated work.
- 2026-12-23T23:03Z The unmodified Linux module handled concurrent 2 MiB and 1 MiB copies, an empty file, a confirmed same-volume rename and a pending collision in about 12 ms including polling the trial. Byte comparisons and moved inode passed. These copies were over too quickly for speed. Next I am pacing writes at the native host boundary while retaining the Kit poll and Files controllers.
- 2026-12-23T23:04Z Real Kit poll over paced file writes, first pass. 353304 B/s together split into 235531 B/s separate and 117773 B/s remaining. Closing the browser restored only that remaining group. Finalizing, stall, Stop and Keep Both through the held collision passed. Repeating without an extra all-queue reader to exclude accidental clock retention.
- 2026-12-23T23:04Z checked: Compare actual per-job progress with each view before and after handoff. Include an empty file, one same-volume move and one busy copy alongside another. Separate measured timing from controlled pauses.
- 2026-12-23T23:05Z Three replays passed with 55, 55 and 36 group comparisons. Without an all-job subscriber, the paced 403404 B/s split into 268932 separate and 134472 remaining. Browser closure preserved both. A finishing job had no rate. The other fell to zero after 2.2 seconds idle and resumed.
  - Stop discarded 196608 temporary bytes. The conflict kept work visible until native Keep Both preserved the existing file. All 3932481 copied bytes and the rename checked. No stale speed after reopening or dismissal.
  - Use the existing meter with only for the separate job and except for the remaining group in both presentations. Headless grouped readers model the UI. Real windows and slow media remain to check.
- 2026-12-23T23:05Z checked: Check a slow finish, Stop and a pending conflict if supported. Track every byte and final result. Report any loss, double counting or stale speed with a reproducible case, or state which paths passed and which need the desktop.
- 2026-12-23T23:05Z blocked: Awaiting Apps review of the headless replay. No product patch proposed.
- 2026-12-23T23:06Z done

## Result

The queue can supply one speed for all copies and separate speeds for each window. In the independent replay, 427,578 bytes per second split into 285,047 and 142,531. Closing the browser preserved both. A finishing copy stopped showing speed, a stalled copy reached zero and continued when writes resumed.

Verified the archive against afbaae28a and repeated 36 comparisons without a separate reader of all jobs. All 3,932,481 copied bytes, the move, Stop and Keep Both checked out. This used real native short operations and paced writes for longer readings. No app code changed. Keep actual windows and slow media checks in T797 and T856.
