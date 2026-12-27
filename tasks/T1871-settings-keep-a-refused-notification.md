---
id: T1871
title: Settings — Keep a refused notification change distinct from a lost reply
status: in-progress
owner: Settings answers agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:31Z
parent: T1743
---

## Goal

Kit T1859 changes the result when the notification service refuses a request before it reads it. Check the private T1743 Settings controller with the reviewed Kit client at c978fc325 and its parent. An early refusal, a request that was never sent and a lost answer after a save have different consequences.

Use the existing isolated fixtures and generated answers. Keep the comparison private. No live accounts, design changes or service changes.

## Done when

- [ ] Show which results the public Kit reader exposes to the controller in each case. Follow a stale displayed revision and an overlapping read. Check that the controller never shows an unconfirmed change or sends the same write twice.
- [ ] Compare with the earlier behavior and preserve the successful path. Record a short replay, any remaining gap and the difference from the installed check in T1859.

## Log

- 2026-12-27T00:31Z started
