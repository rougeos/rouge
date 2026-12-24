---
id: T1245
title: Onboarding — Check the picture viewer choice against Settings
status: queued
owner: Files dialog agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:17Z
parent: T497
---

## Goal

The first-run example offers one choice for all pictures, including Ask each time. Settings writes an installed app for one file type at a time. Test which parts of the example the current app interfaces can deliver.

Check how an interrupted setup resumes without replacing an independent choice in Settings. Keep real preferences and the design preview unchanged.

## Done when

- [ ] Compare at least two picture types with different available apps and defaults. Distinguish skipping, system defaults and asking on every open using the actual Kit contract.
- [ ] With generated choices, stop between writes and change a default in Settings. Check what Onboarding can safely report on reopening, with no automatic replay. Record any missing behavior or choice.
