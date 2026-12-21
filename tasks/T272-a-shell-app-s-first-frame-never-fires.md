---
id: T272
title: A shell app's first-frame never fires
status: in-progress
owner: pictures agent
area: kit
created: 2026-12-21
updated: 2026-12-21T02:04Z
---

## Goal

A shell app's first-frame event never fires: the reconciler waits for Presented of its first batch, which the node host asks of the window's transaction, and a shell app has no window (its tree moves into the overlay in that same batch). Found by the image agent in the VM and confirmed under sway. Fix it so a shell app's first-frame comes from the surface that shows its first batch; branch kit/first-frame-shell.

## Done when

- [ ] The shell part checks a shell piece's first-frame line, seen failing before the fix
- [ ] The fix: Presented of a shell app's batches from the surface that shows them
- [ ] What waits on that event is listed, and whether several surfaces report the first or all

## Log

- 2026-12-21T02:02Z started
- 2026-12-21T02:02Z Check first (shell.py, shell.first-frame: the background piece's first-frame line within 5 s of shown, sinceLaunchMs between 0 and 60 s), pushed alone on kit/first-frame-shell and seen failing on the remote (run 20261221-020104-24ad: no line, though the surface traced its first frame presented). Fix pushed: a batch asking for its presentation while a shell app's tree has no surface yet waits in shell.rs, and the first frame presented after the surface's show answers it. Remote run 20261221-020244-4de3.
- 2026-12-21T02:04Z With the fix: remote run 20261221-020244-4de3, the shell part passed whole; shell.first-frame: sinceLaunchMs 529, processCpuMs 604. A workflow run of kit/first-frame-shell started by hand (the pushes were [skip ci]).
