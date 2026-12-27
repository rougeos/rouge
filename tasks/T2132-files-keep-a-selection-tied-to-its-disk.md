---
id: T2132
title: Files — Keep a selection tied to its disk while a copy waits
status: in-progress
owner: apps-disk-items
area: apps
created: 2026-12-27
updated: 2026-12-27T16:42Z
parent: T2031
---

## Goal

Kit T2037 is on main. Trace how Files should keep an item on a FAT or exFAT disk through selection, a queued copy and a decision about replacing a file.

Use generated items and inactive transfers. Try shutdown while the request waits. Include a name the disk refuses. Keep mount policy and design choices open.

## Done when

- [ ] Compare the Files calls with the Kit interface. Identify where to acquire, recheck and release the held items, including during eject and replacement.
- [ ] Give a small replay or exact traces for a delayed answer, disk replacement and a refused name. Distinguish actual behavior from the model and name remaining installed checks.

## Log

- 2026-12-27T16:42Z started
- 2026-12-27T16:42Z The copy queue offers Keep Both and Retry. Replace belongs to the Save dialog, whose handoff checks a separate choice. Both paths need to retire the old opening before accepting a delayed answer.
  - The Files plan leaves active writes alone during closing. Kit’s example stops copies. I will keep those paths distinct in the trace.
