---
id: T1843
title: Onboarding — Restart without suggestions and recover an interrupted first attempt
status: queued
owner: Setup choices agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:29Z
parent: T497
---

## Goal

OS clarified two startup cases for T1757. The suggestions file may not exist at all. If setup disconnects before confirmation, the prior attempt can still be unwinding when a person starts again.

Use the T1823 and T1836 private callers and Kit’s current T1817 fake with generated answers only. Keep the preview and real account and settings services untouched.

## Done when

- [ ] Compare a missing suggestions file with an empty version 1 reading at first start and after restart. Preserve reviewed false, a pending edit and the offline choice. No automatic writes or choice from an earlier incomplete visit.
- [ ] Trace a drop during creation or display of the recovery key, a busy reply on a deliberate retry and a drop after confirmation. Check that stale actions cannot repeat a write and that Kit owns state checks. Give the coordinator a replay and installed limits.
