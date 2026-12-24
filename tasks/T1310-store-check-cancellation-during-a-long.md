---
id: T1310
title: Store — Check cancellation during a long search for a runtime
status: queued
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:25Z
parent: T851
---

## Goal

OS measured an installation that stayed in Preparing for a minute and another that failed after five minutes while looking up a runtime on a different source. Exercise these waits with generated replies and a controlled clock against the reviewed Store and Kit code.

Check whether someone who changes pages can still cancel while the job allows it, what happens when the service advances at the same time, and which source the Store can truthfully describe after a failure. Keep this comparison in the build folder. Do not connect to a real source or change the design.

## Done when

- [ ] Count requests during the long wait, on cancellation, on late completion and after a failed lookup. Verify what a second page sees and whether a retry needs fresh information.
- [ ] Distinguish a lost connection from a reported source failure. Record any incorrect action or attribution with the smallest reproduction, and identify what still needs an installed trial.
