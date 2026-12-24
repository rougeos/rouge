---
id: T1375
title: Store — Recheck a staged update when returning to its page
status: in-progress
owner: Store agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:53Z
parent: T851
---

## Goal

T1372 found that returning after the last old copy exits can keep showing a request to restart. The job describes completion. Only the current local inventory says which builds are open.

Recheck the local inventory on a new visit to an app last known to need a restart. Avoid background polling, unnecessary requests and acting on the old reading while the local check is pending. Keep the existing rules for offers and explicit reload.

## Done when

- [ ] Reproduce the stale page and cover return with an old copy remaining, last copy gone, unavailable or delayed replies and a changed selection. Measure List, Access and Look calls and preserve ordinary visits and completed job history.
- [ ] Check both Linux targets and compare the reviewed change with main. Record what a page left open still cannot know.

## Log

- 2026-12-24T09:53Z started
