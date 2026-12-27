---
id: T1015
title: Files — Reopen each browser at its saved size
status: done
owner: t1015-files-size
area: apps
created: 2026-12-23
updated: 2026-12-23T23:18Z
parent: T118
---

## Goal

Kit T565 on main now reports the end of a resize and accepts a saved size at the first frame. Use the existing Files SQLite database and window keys under D501. An ordinary new window keeps the current default. Keep the visible size on a small screen separate from the preferred size.

## Done when

- [x] Preserve existing windows through migration, two independent sizes through restart and the selection and sidebar state through resizing. Ignore invalid saved dimensions. Closing one window retires only its key. A stale callback must leave a replacement window alone.
- [x] Use the public Kit window contract. Check restore with an explicit key and show that a normal launch stays fresh. Run the relevant checks on both Linux targets before landing. Desktop relaunch itself stays with T423 and T426.

## Log

- 2026-12-23T20:11Z started: Checking T565’s public restore and resize contract against the existing Files window keys and SQLite migrations.
- 2026-12-23T20:13Z Kit reports the whole window in points once on release. The Files startup path claims an initial window before asynchronous folder preparation, so an explicit key needs a size lookup before that render. I will keep width and height outside both navigation and sidebar queries.
- 2026-12-23T20:14Z The worktree now has migration v4 with two nullable REAL dimensions. Early Linux arm64 checks passed the Files typecheck and 72 state and launch tests, including migration rollback, two sizes across restart and independent navigation and sidebar notifications. Adding release and failure checks at the Window interface.
- 2026-12-23T20:17Z Local Linux arm64 passed all 77 Files launch and state checks, all three Kit kept-size checks and the scoped typecheck. The real Kit JS reconciler with a controlled native host sent 1540.25 × 815.75 before folder loading on visible restore. A release during pending activation saved 821.5 × 442.25 exactly. Windowless activation sent the saved size on the first visible batch.
  - An external Open instead of activation created a fresh row in both modes. In a visible session with an explicit restore key, the original preference can already be sent before Open arrives. A windowless external Open sent no size. No change to launch policy.
  - The four-file diff and checks are in build/t1015. Awaiting review and the two-target workflow. No real windows or desktop relaunch.
- 2026-12-23T20:17Z checked: Preserve existing windows through migration, two independent sizes through restart and the selection and sidebar state through resizing. Ignore invalid saved dimensions. Closing one window retires only its key. A stale callback must leave a replacement window alone.
- 2026-12-23T20:18Z Signed local commit 8d1c7fdfa on kit/t1015-files-size with parent 8297f3d5e. The four-file diff matched the approved SHA-256 before and after signing. No push.
  - Waiting for the Apps coordinator’s joint workflow on both Linux targets before landing.
- 2026-12-23T20:19Z Verified the signing key and full four-file patch against the reviewed changes. Sent 8d1c7fdfa to Kit for the next joint workflow. The real launcher still supplies no restore key. A visible start that receives Open instead of activation can show the initial size already sent, but the new folder keeps its own record.
- 2026-12-23T20:19Z blocked: Waiting for Kit’s joint workflow on both Linux architectures and review of the landed source. Session restoration is separate in T423 and T426.
- 2026-12-23T20:22Z Reviewed Kit’s joint branch at c2c449a1d. The patch in 17af5fd48 matches the signed Apps change byte for byte. The combined Linux checks and landing are still ahead.
- 2026-12-23T22:42Z Kit T1076 moves the timer used by apps/files/test/reopen.py into kit/tests/lib/compositor.py. On the next edit after that lands, take wait_for from compositor. The calls here use seconds and an interval. The driving helper counts attempts. The current import remains supported.
- 2026-12-23T23:18Z On main in d12118416. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 442 Files tests passed on each Linux target in jobs 158994356154 and 159013598321.
  - The same 65 Home and lifetime checks passed on each architecture. One macOS-only helper test skipped on each Linux target.
- 2026-12-23T23:18Z checked: Use the public Kit window contract. Check restore with an explicit key and show that a normal launch stays fresh. Run the relevant checks on both Linux targets before landing. Desktop relaunch itself stays with T423 and T426.
- 2026-12-23T23:18Z done

## Result

Each browser remembers its size under its own window key. A fresh launch stays independent. Supplying the restore key on a real desktop relaunch remains in T423 and T426.
