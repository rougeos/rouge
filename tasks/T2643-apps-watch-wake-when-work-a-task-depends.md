---
id: T2643
title: Apps watch — Wake when work a task depends on is done
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-29T18:56Z
parent: T118
---

## Goal

T2640 tells a coordinator when a task it waits for has closed. The Apps wake bridge drops that event today, both for one waiting task and for the list a listener gets at its first start.

Forward the validated task numbers and event kind. Keep all task text on the board. Check consecutive deliveries in isolation before restarting the Apps bridge.

## Done when

- [ ] The initial list and later individual events reach the listener’s session as validated identifiers, including after a restart.
- [ ] Isolated delivery checks pass, and the attached Apps bridge listens to agentcom, its area and every design thread.

## Log

- 2026-12-29T18:56Z started: Checked both event shapes from tools/task. The bridge accepts neither waited event. Exercise both with separate board and mailbox state, then reload the session job.
