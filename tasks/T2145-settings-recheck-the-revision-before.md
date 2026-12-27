---
id: T2145
title: Settings — Recheck the revision before enabling app data changes
status: in-progress
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T17:14Z
parent: T498
---

## Goal

Try the T1607 account switch with two generated Settings windows using the T2144 proposal. Reproduce a delayed request that would turn editing on after another window turned it off. Keep the displayed value distinct from permission to press.

Use the account work in T2008 where useful. No real accounts, password input, service calls, UI changes or new policy.

## Done when

- [ ] Show that a stale request cannot reenable editing and a new revision alone cannot prevent turning it off. Cover a lost reply, a changed target, a refusal and the absence of the field.
- [ ] Leave a reproducible controller example and identify the remaining checks with the actual reader, service and desktop prompt.

## Log

- 2026-12-27T17:14Z started
