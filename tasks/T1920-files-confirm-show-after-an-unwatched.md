---
id: T1920
title: Files — Confirm Show after an unwatched folder finishes its read
status: queued
owner: Files request agent
area: apps
created: 2026-12-27
updated: 2026-12-27T02:36Z
parent: T1918
---

## Goal

Files can display a requested item and report no confirmation if a folder watch was refused. In T1918 the frame arrived during the automatic read at mount. Reuse only that read when validating a positive acknowledgment. Keep the original request deadline and cancel immediately if the request or window ends.

Check again that the intended window, exact listing, visit and selected item still match. Keep the working watch path unchanged. Account for the pending folder cache and visit changes in T1891 and T1913.

## Done when

- [ ] The stable row earns confirmation in either order of the read and frame. A working watch needs no extra wait and a negative frame never earns confirmation.
- [ ] The two replacement cases, a new visit, a different window, Close, cancellation and request expiry cannot produce a false confirmation. Reuse the recorded launcher cases and check both Linux targets.
