---
id: D78
title: The task board routes work, by area to a coordinator, and to the owner's inbox when a task waits on them
status: decided
date: 2026-12-16
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/14-task-board.md
---

# D78: The task board routes work, by area to a coordinator, and to the owner's inbox when a task waits on them

Every task belongs to an area of work. A task the owner creates goes to that area's coordinator, an agent that picks it up and has another agent do it. A task that is blocked on the owner goes to the owner's inbox, where they choose or reply to unblock it.

**Status:** decided, 2026-12-16. **Decided by:** the owner. The mechanisms (the file of areas, the fields, the commands, how a coordinator is notified) were chosen by the orchestrator and are marked as such below.

## Context

The task board (D77) began as a place to watch: files that agents keep current and an app that shows them. On the day it first ran, with thirteen tasks waiting on the owner's decisions, the owner set out what it is for:

> "Vision for the task management app:
> 1. There are multiple areas of work. Each task gets one so that they're routed to the right agent. These can be OS, Kit, Apps, etc.
> 2. When I create a new task, a coordinator agent for that area of work is notified and picks it up to have an actual agent work on it.
> 3. When a task is blocked on me, it goes to my "inbox". I can make choices and reply to unblock there."

Until then the board had one direction: agents wrote, the owner read. Work was handed out in the owner's conversation with an orchestrator, and a question for the owner was asked in that conversation too. Two orchestrating sessions already existed (one for the base system, one for the desktop and the app framework), each with its own agents, so "the orchestrator" in the rules was already more than one.

## Options considered

No alternatives were weighed by the owner; the vision was stated as above. For the mechanisms, the orchestrator considered:

- **How a task waiting on the owner is marked.** Reusing `owner: the owner` (as the first version did) loses who was doing the work and where the answer should go back. A separate field, `waiting`, keeps `owner` as the agent doing the work (chosen).
- **How a coordinator learns of a task.** A background service that starts an agent for each new task would work with nobody present, but it decides how the owner's machine runs agents, and what that costs, on its own. A watch command that a coordinator's own session keeps running was chosen for now: it uses what exists and starts nothing by itself.
- **Where the areas are listed.** In the tool's code, in each task, or in a file in the folder. A file in `tasks/` was chosen: the app and the tool read the same list, and adding an area is one line.

## Why this option

The reasons are the owner's vision itself: tasks routed to the right agent by area, work started by creating a task rather than by a conversation, and one place where everything that waits on the owner is found and answered. The owner gave no further rationale, and none is added here.

For the mechanisms: one writer (`tools/task`) with one set of rules, used by agents and by the app alike, so a task created or answered in the app is the same file change as one made by an agent; and nothing of an answer or a new task is drawn before the file has it (D70).

## Costs and consequences accepted

- The app now writes: it creates tasks and records the owner's answers, through the tool.
- A coordinator is notified only while its session runs its watch. A task created while no coordinator is running waits, queued and unassigned, and is seen when one starts. Starting coordinators without a session is left open.
- "The orchestrator" in the working rules becomes "the area's coordinator" for tasks: each area's coordinator hands out its tasks, checks the work and marks it done.
- Existing tasks are migrated to the areas and to the new `waiting` field.

## Links

- [specs/14-task-board.md](../specs/14-task-board.md): areas, the inbox, creating a task, the watch.
- [D77](D077-a-task-board.md): the board this builds on.
