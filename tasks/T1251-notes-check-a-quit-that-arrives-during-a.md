---
id: T1251
title: Notes — Check a Quit that arrives during a blocked save
status: in-progress
owner: Files dialog agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:30Z
parent: T978
---

## Goal

Kit can return false when an app is already quitting. T978 registers an unsaved draft after SQLite rejects a write. Determine whether a Quit arriving while the write is blocked can leave a rejected edit unprotected.

Compare the current approach with a short registration before the write, using generated notes only. Leave the preview and recovery policy untouched.

## Done when

- [ ] Trace when Kit can accept a Quit relative to a synchronous edit, including a delayed write, an already accepted Quit, and an ordinary successful save. Distinguish a false reply from an exception.
- [ ] If a gap exists, compare a bounded remedy with the current controller. Measure the extra requests and effect on typing, verify retained edits and successful retries, and state what depends on native routing. No preview changes.

## Log

- 2026-12-24T05:29Z started
- 2026-12-24T05:30Z The default Kit model runs JS on a worker. Native Quit and last Close can take the work mutex on the drawing thread while that worker is in SQLite. A key routed through JS cannot itself run until the worker returns. T1055 proved that later work is refused on both Linux targets.
  - The T978 tracker ignores false and records the count as announced. An exception instead leaves the count eligible for another report. I will time a controlled cross-thread request during an actual locked write and compare a pre-write announcement. The real database wait setting will be recorded separately.
