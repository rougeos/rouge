---
id: T1468
title: Verify replay independence before retiring the latest disposable test disks
status: done
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T13:19Z
parent: T1429
---

## Goal

The viewer, session and image checks used separate disposable copies of one sealed disk. Keep all original results and the failed mixed-viewer trial intact. Retire only stopped copies from conclusive trials whose evidence stands alone.

## Done when

- [x] Check the exact task and clone, artifact record, current stopped status and lack of an open file. Skip any uncertain or still needed copy. Verify each saved replay before removing its disposable disk.
- [x] Repeat the offline checks after cleanup. Record the measured change in available space and keep the sealed input, failed trial and design sources untouched.

## Log

- 2026-12-24T13:19Z started
- 2026-12-24T13:19Z Five completed trials passed offline replay and hash checks. Each disposable disk is stopped, unopened, tied to the correct sealed input and distinct from the others. Keeping T1460, T1463 and T1464 because a timeout or comparison failure belongs to each record.
- 2026-12-24T13:19Z checked: Check the exact task and clone, artifact record, current stopped status and lack of an open file. Skip any uncertain or still needed copy. Verify each saved replay before removing its disposable disk.
- 2026-12-24T13:19Z I removed the five stopped disk copies. Free space increased by 651 MiB. Their nominal 27,546 MiB allocation included shared blocks. The sealed input still matched and all five recordings verified independently afterward.
- 2026-12-24T13:19Z checked: Repeat the offline checks after cleanup. Record the measured change in available space and keep the sealed input, failed trial and design sources untouched.
- 2026-12-24T13:19Z done

## Result

The five independent replays passed both times. Retiring those copies freed 651 MiB. The original sealed disk and all three trials with diagnostic failures remain.
