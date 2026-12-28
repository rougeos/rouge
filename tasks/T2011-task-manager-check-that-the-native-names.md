---
id: T2011
title: Task Manager — Check that the native names helper exits after the last window closes
status: done
owner: Task Manager reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T08:52Z
parent: T1997
---

## Goal

T1997 showed that the last reader closes the input of a simulated helper. Check that the Linux helper itself leaves, including when two readers share it and a reader returns quickly. Use generated declarations and a disposable session. Keep the design round unchanged.

## Done when

- [x] Exercise the real helper and the Kit reader. Observe child starts, exits, and fresh names for both close orders and a quick return. Keep any blocked coverage explicit.
- [x] Review the raw results and report any remaining worker or stale name to Kit.

## Log

- 2026-12-27T08:47Z started: Trace the Linux names helper through two Task Manager readers, close in either order, then return with a changed generated declaration.
- 2026-12-27T08:48Z The names reader closes the helper input on the last unsubscribe. Its Rust input thread should then exit the process. The helper reads image declarations only on startup, so the trial will update a desktop entry for the survivor and change the declaration between mounts. Using signed main e16e050c0 on kit/t2011-names.
- 2026-12-27T08:50Z Hosted arm64 trial 52083845634 started with matching modules from run 52080022095. The same command exercises the Kit observer and the Task Manager controller over generated unit files. Each child must exit cleanly within three seconds of the last reader leaving.
- 2026-12-27T08:51Z Hosted trial 52083845634 passed both close orders. The two readers shared one helper and the survivor received an updated desktop name. All 12 children closed their streams and exited with status zero in 3.80 to 23.81 ms. All four activity workers exited.
  - In all four quick returns the new helper was requested before Node reported the earlier exit. Each return began unknown, then showed only fresh names. No helper restart was observed in the 1.15 s idle checks.
  - These are direct Kit subscribers and mounted Task Manager controllers over generated unit files, without an installed window. The order of callbacks cannot prove simultaneous execution in the kernel.
- 2026-12-27T08:51Z checked: Exercise the real helper and the Kit reader. Observe child starts, exits, and fresh names for both close orders and a quick return. Keep any blocked coverage explicit.
- 2026-12-27T08:51Z The hosted metadata confirms signed e16e050c0 and Kit 52080022095. The saved result matches the raw job output byte for byte. Read it with kit/tests/tools/remote log gh-52083845634. The script, timing table and raw output are in build/t2011.
- 2026-12-27T08:52Z I read the observer and helper code and checked all six cases in the arm64 job at e16e050c0. All 12 children exited with code zero. Node reported the exits 3.80 to 23.81 ms after the last reader started closing. All four activity workers ended.
  - Each return began without a reading. All four immediate returns showed only new names. The trial used generated data and did not open an installed window.
- 2026-12-27T08:52Z checked: Review the raw results and report any remaining worker or stale name to Kit.
- 2026-12-27T08:52Z done

## Result

Two readers shared one native helper and either could leave first. Closing the last ended the helper in all 12 observations. No old name returned on reopening. Checked on Linux arm64 with Kit subscribers and Task Manager controllers.
