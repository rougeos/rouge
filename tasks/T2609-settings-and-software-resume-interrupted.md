---
id: T2609
title: Settings and Software — Resume interrupted reads when the apps service restarts
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-29T12:07Z
parent: T2574
---

## Goal

Image 27 can close a waiting call when a service restarts. Settings should recover the saved automatic updates choice. Software should recover a catalog read without asking the person to reopen it.

Check the actual delivery paths with Kit T2608. Repeat only reads. A change the person requested must never be sent twice. Keep the service’s last confirmed answer separate from an unknown result.

## Done when

- [ ] Reproduce an interrupted automatic updates Watch and catalog read. Verify recovery after a pause, including a five-second interruption, without user input.
- [ ] Cover cancellation, stale answers, explicit failures and no replay of writes. Check both architectures with Kit and report installed coverage separately.

## Log

- 2026-12-29T12:07Z started: Kit flagged two readers in T2608. Inspecting their actual call paths and failure reasons before changing them. Image 27 remains independent.
