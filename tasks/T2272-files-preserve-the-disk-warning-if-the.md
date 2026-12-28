---
id: T2272
title: Files — Preserve the disk warning if the drive disappears after a failed eject
status: queued
owner: apps-removal-state
area: apps
created: 2026-12-28
updated: 2026-12-28T01:31Z
parent: T2031
---

## Goal

The OS disk service is changing its report when a stick disappears during or after a failed eject (T2034). Files can receive the older fields too. A later reading can say nothing was being written after an unsuccessful eject.

Use the existing T2192 observer and T2269 records to prepare a private adaptation for the two event orders. Preserve the warning on the correct device and keep individual copy results separate. Do not settle the wording or change a preview.

## Done when

- [ ] Exercise both possible orders from the OS trial, including a failed eject followed by a disappearance with was_writing set to no. Compare with an ordinary successful eject, a new opening and another disk of the same name.
- [ ] Show which warning applies with two readers and after a missed event. Keep the evidence for a failed eject through a later disappearance. State what remains unknown and leave a reusable case for integration.
