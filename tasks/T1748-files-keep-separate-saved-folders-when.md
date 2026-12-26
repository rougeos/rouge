---
id: T1748
title: Files — Keep separate saved folders when the desktop offers two windows
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-26
updated: 2026-12-26T18:03Z
parent: T1709
---

## Goal

T1684 restores the first known placement. Prepare the private session logic for two saved windows using Kit T1509. Keep each placement with its own state from the start. Preserve the shared directory cache, database and transfers.

The New Window design and starting folder stay with T1709. Work on the existing saved rows independently of that choice.

## Done when

- [ ] Demonstrate independent state for two known placements in either order. Skip unknown and repeated IDs. An empty offer must not remove saved work or create a visible window.
- [ ] Check closing one placement during a read, then using the same placement again. The retired reader cannot replace the new folder. Keep the other window and transfers available. Describe what still requires the desktop.

## Log

- 2026-12-26T18:03Z started
