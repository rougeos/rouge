---
id: T799
title: Files — What happens to transfers when Files quits?
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T12:37Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T797
---

## Goal

Decide whether copy and move work follows the Files process or requires a service independent of the app. Closing a window is distinct from quitting Files (D225).

## Choice

Closing a transfer window should let the copy continue. What should happen when you explicitly quit Files during a transfer?

I recommend keeping the work in Files for now. Offer to finish in the background and quit afterward, or stop safely. This also lets the last browsing window close while copying. If Files crashes, report unfinished work on reopening without silently replacing or deleting anything.

A separate service could keep copying through a Files restart. It would need its own rules for file access, cancellation and recovery.

1. Keep transfers in Files. Offer to finish before quitting or stop safely.
2. Use a separate service so transfers can continue through a Files restart.

Lean: 1

## Done when

- [ ] Record the ownership and interruption policy before committing to a production queue. Keep UI and rate calculations independent.

## Log

- 2026-12-23T12:18Z started
- 2026-12-23T12:18Z asked: Closing a transfer window should let the copy continue. What should happen when you explicitly quit Files during a transfer? I recommend keeping the work in Files for now. Offer to finish in the background and quit afterward, or stop safely. This also lets the last browsing window close while copying. If Files crashes, report unfinished work on reopening without silently replacing or deleting anything. A separate service could keep copying through a Files restart. It would need its own rules for file access, cancellation and recovery. (1: Keep transfers in Files. Offer to finish before quitting or stop safely.; 2: Use a separate service so transfers can continue through a Files restart.)
- 2026-12-23T12:37Z T323 settles the location of the dialogs. D236 places them in Files alongside Quick Look and the file chooser. This question concerns only unfinished operations on an explicit quit.
