---
id: T412
title: Restoring work across reopening, updates and crashes
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-22T04:15Z
---

## Goal

Make restoration part of how our apps are designed. Review the existing decisions, the reference app and the split of responsibility with the desktop.

The owner, 2026-12-21, with the reference app name omitted

“Just like [the reference app], the current UI state of an app (window position, panel sizes) should be DB driven as much as possible so that re-opening the app restores the state almost identically, including a message draft entered in a composer, or a window on a separate screen.”

“There’s a limit of course (we don’t want a dropdown open/closed state to be in DB), but the idea is that we can update apps seamlessly and the user barely realizes because they never lose anything.”

## Done when

- [ ] Reconcile the direction with the existing specs and identify what is available now.
- [ ] Describe when to save and restore, how to handle updates and unavailable displays, and the checks for each app.

## Log

- 2026-12-22T04:15Z started
- 2026-12-22T04:15Z D170 already sets the goal of seamless app updates. T112 covers the wider design. This task is about what each app must preserve on its own, including ordinary reopening.
