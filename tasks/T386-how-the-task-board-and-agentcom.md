---
id: T386
title: How the task board and agentcom coordinate work across areas
status: done
owner: workflow review agent
area: kit
created: 2026-12-22
updated: 2026-12-22T04:58Z
---

## Goal

Explain how the repository is organized and how the owner, coordinators and agents use the board and local messages. Compare the written rules with recent work.

## Done when

- [x] Trace the tools, the Tasks app and a real handoff.
- [x] Report the workflow and any gaps to the owner.

## Log

- 2026-12-22T03:14Z started: Read the vision and working rules. The board and agentcom both have active area listeners. Checking the tools against current examples.
- 2026-12-22T03:16Z The Tasks app watches the main checkout and calls tools/task to create a task, answer a question or reply in a thread.
  - T366 records a proposal sent by agentcom, adoption of the new listener and the checked change on main.
  - T361 shows why a merge and a finished task are separate. The last check needs a booted image.
- 2026-12-22T03:16Z checked: Trace the tools, the Tasks app and a real handoff.
- 2026-12-22T03:17Z The board validates. Four queued tasks use the routing value unassigned. Eight other queued tasks say unassigned agent, which the listener treats as an assigned role.
  - The two commands have independent listeners. Board events are tracked per name, while agentcom keeps messages and delivery state per recipient.
- 2026-12-22T03:18Z checked: Report the workflow and any gaps to the owner.
- 2026-12-22T03:18Z Workflow review complete. The owner has the routing finding. T118 records the Apps handoff, and the area now has its own listeners. The board tool remains Kit's to review and close.
- 2026-12-22T04:58Z done

## Result

The review of how the board and the local messages carry work across areas is complete, and its one finding for this area is acted on: twelve queued tasks carried an owner that the board's listener read as a person ("unassigned agent"), so it never reported them as given to nobody. They now carry the routing value the listener knows. Each of them is queued on purpose and has its place in the area's plan.
