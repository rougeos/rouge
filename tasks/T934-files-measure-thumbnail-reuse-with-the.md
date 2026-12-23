---
id: T934
title: Files — Measure thumbnail reuse with the real picture helper
status: queued
owner: Files thumbnail agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:17Z
parent: T524
---

## Goal

The T758 trial used simulated image costs. Run the production reader on generated images with the real decoder. Compare how long the first visible rows take and how much a second opening can save.

Use only isolated fixtures. Keep real thumbnail writes off in Files. T756 establishes the excluded storage and T768 covers reusing checked pixels after a restart. Report any simulated part separately.

## Done when

- [ ] Measure the real helper on generated files and the existing Files queue with two background slots. Compare visible list sizes and the larger grid target. Record when Quick Look can start under load.
- [ ] Separate initial read, repeat and reuse costs. Report cache space for the measured dimensions, the effect of a missing or changed original, and any work that still requires T768 or the installed app.
- [ ] Compare the choices for size and retention with T758 and bring consequential choices back to the owner before changing persistence.
