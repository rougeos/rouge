---
id: T1885
title: Onboarding — Reopen incomplete keyboard changes from the progress database
status: queued
owner: Setup persistence agent
area: apps
created: 2026-12-27
updated: 2026-12-27T01:09Z
parent: T497
---

## Goal

T1883 passed the unfinished change directly to a second process. Replace that handoff with the progress database used in the T1845 and T1849 trials. Move Home between processes and check the shared computer helper against the last committed review.

Use only generated settings. Do not create an account. A lost reply must never cause another save on startup.

## Done when

- [ ] Interrupt before and after a progress commit. Distinguish the active keyboard, its saved value, the reviewed choice and the current draft. Count received requests on restart and after deliberate acceptance.
- [ ] Report a bounded replay, storage used and the limits of the result. Preserve unrelated choices and require another review if an earlier write appears late.
