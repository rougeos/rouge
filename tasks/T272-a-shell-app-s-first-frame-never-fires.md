---
id: T272
title: A shell app's first-frame never fires
status: done
owner: pictures agent
area: kit
created: 2026-12-21
updated: 2026-12-21T02:26Z
---

## Goal

A shell app's first-frame event never fires: the reconciler waits for Presented of its first batch, which the node host asks of the window's transaction, and a shell app has no window (its tree moves into the overlay in that same batch).

Found by the image agent in the VM and confirmed under sway.

Fix it so a shell app's first-frame comes from the surface that shows its first batch; branch kit/first-frame-shell.

## Done when

- [x] The shell part checks a shell piece's first-frame line, seen failing before the fix
- [x] The fix: Presented of a shell app's batches from the surface that shows them
- [x] What waits on that event is listed, and whether several surfaces report the first or all

## Log

- 2026-12-21T02:02Z started
- 2026-12-21T02:02Z Check first (shell.py, shell.first-frame: the background piece's first-frame line within 5 s of shown, sinceLaunchMs between 0 and 60 s), pushed alone on kit/first-frame-shell and seen failing on the remote (run 20261221-020104-24ad: no line, though the surface traced its first frame presented).
  - Fix pushed: a batch asking for its presentation while a shell app's tree has no surface yet waits in shell.rs, and the first frame presented after the surface's show answers it.
  - Remote run 20261221-020244-4de3.
- 2026-12-21T02:04Z With the fix: remote run 20261221-020244-4de3, the shell part passed whole; shell.first-frame: sinceLaunchMs 529, processCpuMs 604.
  - A workflow run of kit/first-frame-shell started by hand (the pushes were [skip ci]).
- 2026-12-21T02:24Z Workflow run 50711637274 (892f84a8, arm64) passed every job. shell.first-frame passed there. Waiting on: the coordinator's reading and landing.
- 2026-12-21T02:24Z checked: The shell part checks a shell piece's first-frame line, seen failing before the fix
- 2026-12-21T02:24Z checked: The fix: Presented of a shell app's batches from the surface that shows them
- 2026-12-21T02:24Z checked: What waits on that event is listed, and whether several surfaces report the first or all
- 2026-12-21T02:24Z What waits on Presented: in the product, only the first-frame log line and the public notifyOnNextCommit() (used by the dev server's reload timing, the demo's probe, the perf app and a prototype);
  - the reconciler's traced input timings (KIT_TRACE) for batches after the move already used the surface's transaction.
  - Nothing gates work on it: no splash, hand-over or idle waits on it, and inspect's present runs on the transaction where the tree lives (the surface's once it has moved).
  - The test harness's wait_first_frame reads the line; shell.py had used the inspect tree's shown instead. One surface per process for now, so the first surface presented is all of them;
  - batches applied while no surface exists yet are answered when the first surface's first frame after its show is presented.
- 2026-12-21T02:26Z done

## Result

A shell app's first-frame event is reported: a batch that asks to be told when presented before any surface exists waits for the first frame presented after the surface is shown.

Check shell.first-frame written first and seen failing; run 50711637274 green; on main as 5d1c5efc.
