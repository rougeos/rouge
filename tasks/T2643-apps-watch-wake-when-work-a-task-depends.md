---
id: T2643
title: Apps watch — Wake when work a task depends on is done
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-29T18:58Z
parent: T118
---

## Goal

T2640 tells a coordinator when a task it waits for has closed. The Apps wake bridge drops that event today, both for one waiting task and for the list a listener gets at its first start.

Forward the validated task numbers and event kind. Keep all task text on the board. Check consecutive deliveries in isolation before restarting the Apps bridge.

## Done when

- [x] The initial list and later individual events reach the listener’s session as validated identifiers, including after a restart.
- [ ] Isolated delivery checks pass, and the attached Apps bridge listens to agentcom, its area and every design thread.

## Log

- 2026-12-29T18:56Z started: Checked both event shapes from tools/task. The bridge accepts neither waited event. Exercise both with separate board and mailbox state, then reload the session job.
- 2026-12-29T18:57Z Reproduced the dropped wake. A sample with three waiting tasks and one thread reply returned only the thread. The parser now checks each identifier from the initial list and accepts individual waited events. It still leaves titles, messages and other fields out of the wake.
- 2026-12-29T18:58Z All nine bridge tests passed, including the new parser and pending-state check. An isolated run used the real board and mailbox tools with separate storage and a recording receiver. It got two task numbers on the initial scan, a partial dependency closure, a mailbox wake and the last closure after a restart. No duplicate, task text or pending event remained.
- 2026-12-29T18:58Z checked: The initial list and later individual events reach the listener’s session as validated identifiers, including after a restart.
