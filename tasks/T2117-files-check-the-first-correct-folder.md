---
id: T2117
title: Files — Check the first correct folder listing from the installed launcher
status: in-progress
owner: apps-structure-review
area: apps
created: 2026-12-27
updated: 2026-12-27T15:41Z
parent: T2111
---

## Goal

The installed timer stops at the first presentation callback. T2003 used a hosted compositor to check rows. Prepare a short installed comparison using the T1441 record on generated folders only.

Compare cold starts with reactivation and small folders with a 12,000-entry folder. Keep the timing benchmark separate and use an OS-coordinated test slot.

## Done when

- [ ] Verify that cold and retained launches can record the requested and old rows on a common clock with no personal names. Check the procedure with controlled data.
- [ ] Run on an installed image, record the actual renderer and report both first presentation and first correct listing, including misses. State what the observation cannot prove.

## Log

- 2026-12-27T15:39Z assigned: apps-structure-review
- 2026-12-27T15:40Z started
- 2026-12-27T15:40Z Tracing the installed Files launcher and T1441 timing path. Preparing an offline check with generated inputs and existing T2003 evidence. The installed slot stays with OS and Apps coordination.
- 2026-12-27T15:41Z OS can run one reviewed script inside the test account on an installed image. Use one disposable folder with no network or elevated permissions. Finish within eight minutes including cleanup. Separate verdicts from private measurements. OS will record the machine state before and after.
