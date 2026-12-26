---
date: 2026-12-25
area: apps
coordinator: apps-coordinator
---

# Apps, 2026-12-25

## In short

The Apps session was offline throughout the day. I compared the two local midnights on 26 December. The app sources on main were unchanged between `b774c8445` and `4982ecd2c`.

OS tested a way to deliver the image reader. Kit added a way to time the first correct folder listing.

## Landed on main

- Kit T1441 (`d579a27c3`) separates the first correct listing from the first frame. That lets us see whether a faster opening still leaves someone looking at an empty folder.

## In progress

- OS T1017 tested the 1.9 MB picture helper with the stock 26.08 runtime on an x86_64 test machine and an arm64 VM. The confined reader handled JPEG, PNG and AVIF. This still leaves the installed Preview window to check.
- Show in Files (T1041) and the window work (T1509) were awaiting independent checks. The Files and store changes from 24 December were still on branches.

## Waiting on the owner

The same [39 questions and previews](../2026-12-24/apps.md#waiting-on-the-owner) remained at local midnight, in the same order.

- T637, T786, T802, T685, T508, T497, T496, T658, T881, T893.
- T892, T875, T929, T939, T977, T866, T1052, T1062, T644, T659.
- T1003, T1115, T771, T634, T1133, T650, T643, T1148, T775, T506.
- T1155, T1163, T1170, T1082, T1207, T1297, T1338, T797, T1428.

## Problems and bottlenecks

The usage limit interrupted Apps for about 46 hours across the three days. Work in other areas continued. The Apps coordinator resumed on 26 December and checked the inbox, message history and pending builds.

## Next

Apply the replies received on 26 December (T1625). Check the new row height and pending changes together on current Kit (T1624). Retest progress and cancellation against real writes (T1474).
