---
id: T2138
title: Files — Copy the chosen item between two open folders
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T17:07Z
parent: T2031
---

## Goal

Connect the private T2135 queue to a copy producer using Kit’s T2045 candidate. Start from two already verified openings with simulated access and a generated host. Keep the current Home path intact.

Test at the last call before a write. No media, real file operations, moves or interface changes.

## Done when

- [x] Show the original item and both held parents reach the copy call. Retire or replace either opening while it waits, change destination access and repeat Keep Both.
- [x] Leave a repeatable private example. Account for folder closure on every outcome and distinguish what needs the real volume list and Linux.

## Log

- 2026-12-27T16:59Z started
- 2026-12-27T17:01Z Checked the Kit candidate against the earlier test changes. Its folder-opening code is back to the intended version. I’ll use the actual JavaScript calls with generated directory handles.
- 2026-12-27T17:02Z Connected the copy attempt to Kit’s openFolder, the two parent checks and the held file. It checks access again before the write. Only Stop cancels a running copy. A later check of the destination decides whether to refresh that opening.
- 2026-12-27T17:04Z The first run passed 41 unchanged queue checks. Two folders with the same relative path supplied separate handles to the simulated native copy. Both handles matched the chosen parents and Kit passed the original item hold and index. All five folders closed.
- 2026-12-27T17:04Z The extended run deferred at the memory guard before starting Node. Adding checks of both endpoints while another transfer has the queue slot.
- 2026-12-27T17:05Z Once pressure returned to normal the extended replay passed. Neither a retired nor a replaced opening on either side started a copy while queued or waiting for the last item check. A read-only destination also refused the write. All eleven Home copies completed.
  - Two conflicts kept the original choice through Keep Both. Losing write access stopped the third attempt. Explicit Retry after access returned used the same held file and fresh folder handles.
- 2026-12-27T17:05Z checked: Show the original item and both held parents reach the copy call. Retire or replace either opening while it waits, change destination access and repeat Keep Both.
- 2026-12-27T17:06Z The final replay passed 41 queue checks and 40 generated schedules. All 163 temporary folders received one close and all 80 holds released. A late success remained final after loss of the destination, with no refresh of its replacement.
  - Removing only the last access check in memory allowed one copy request after the target became read only. Restoring the check gave zero requests.
  - Run python3 -IB build/t2138/replay or add --control for the comparison. The private notes and patch describe the simulated native calls. Real opening state and permissions need T2034 and T2035. Actual copying, removal and eject require Linux checks.
- 2026-12-27T17:06Z checked: Leave a repeatable private example. Account for folder closure on every outcome and distinguish what needs the real volume list and Linux.
- 2026-12-27T17:07Z I checked the combined patch and ran the 41 ordinary tests, the 40 generated cases and the control. Every temporary folder got one close. Without the last access check the producer dispatched one copy to a destination that had become read-only. The guarded attempt refused it.
- 2026-12-27T17:07Z done

## Result

The private producer passed the original held file and the two checked folders to Kit. A replaced opening or a loss of write access stopped the waiting copy. A successful copy stayed final if the destination disappeared afterwards.

Kit’s JavaScript ran over a generated host. T2031 retains actual volume access, permissions, Linux and installed media checks.
