---
id: T1096
title: Files — Check transfer speeds through handoff with several real copies
status: in-progress
owner: Apps delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:00Z
parent: T797
---

## Goal

The owner wants speeds in the combined, separate and collapsed transfer views. Verify the existing queue, meter and three consumers together with simultaneous generated copies. Move a job between views while it is active. Close the browser before the other job finishes.

Keep the real design under review in T797. No display or permanent changes in this trial.

## Done when

- [ ] Compare actual per-job progress with each view before and after handoff. Include an empty file, one same-volume move and one busy copy alongside another. Separate measured timing from controlled pauses.
- [ ] Check a slow finish, Stop and a pending conflict if supported. Track every byte and final result. Report any loss, double counting or stale speed with a reproducible case, or state which paths passed and which need the desktop.

## Log

- 2026-12-23T23:00Z started
