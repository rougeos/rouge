---
id: T366
title: Task tool: a listener that wakes its caller and read commands, so nobody pipes or filters the board by hand
status: in-progress
owner: board tool agent
area: kit
created: 2026-12-21
updated: 2026-12-21T23:48Z
---

## Goal

The owner, 2026-12-21, after the coordinator's board watch was found unable to wake it (its output went through a shell filter that held every line):

"Can we build a sort of local util, just like agentcom, that agents can use to interact with tasks without needing to grep/use their own commands?"

What exists: tools/task writes the board and has a watch and a thread wait. What is missing is everything agents and coordinators build around it by hand: a filter on the watch, a monitor that must be re-armed every 30 minutes, a second loop for agents that have gone quiet, and one-off pipelines to list what waits on the owner, whose turn a design round is, or which tasks are finished but still shown in progress.

The aim, on agentcom's model: one command that blocks and exits when there is something for its caller, loses nothing between two runs, and needs no pipe; and read commands that answer the usual questions directly, with a machine-readable form.

## Done when

- [x] A proposal in a page, read by the coordinator before building: the commands, what each prints, where the listener keeps what it has already told, and what replaces each hand-made pipeline in AGENTS.md
- [ ] tools/task listen (or the name agreed): blocks, and exits printing what needs its caller: a task the owner created or answered in the given areas, a message in a thread for an agent's task, a task with an agent at work and no log entry for a given time; nothing is lost between two runs, nothing is told twice, and no filter is needed for the caller's own new tasks
- [ ] Read commands with no pipe needed, each with --json: what waits on the owner (the inbox), what is in progress with its owner, last entry's age, open items and whose turn, and what looks finished or abandoned
- [ ] The tool's own tests cover each, including two listeners at once and a task file caught half written
- [ ] specs/14-task-board.md describes them; the sentences for AGENTS.md proposed to the coordinator; the three coordinators told how to move from their watch
- [ ] Checked by the coordinator in its own session for a day; landed on main

## Log

- 2026-12-21T23:43Z started: reading the tool, its tests, the spec and the hand-made pipelines; a proposal first
- 2026-12-21T23:47Z Proposal sent to the coordinator by agentcom.
  - Three commands: listen (--area for a coordinator, --task for an agent; new, answered, quiet, unread, thread, done), inbox, status (--stale).
  - What a listener has told is kept per name under the main checkout's gitignored build/task-listen/; no change to the task files' format; watch unchanged.
  - The caller's own new tasks: new --as NAME records them as told for NAME.
  - Starting on the read commands and tests while the coordinator reads it.
- 2026-12-21T23:47Z checked: A proposal in a page, read by the coordinator before building: the commands, what each prints, where the listener keeps what it has already told, and what replaces each hand-made pipeline in AGENTS.md
- 2026-12-21T23:47Z The agent's proposal read and agreed by the coordinator: three commands, no change to the task files, watch kept. listen --as NAME (areas for a coordinator, tasks for an agent) blocks and exits with what needs its caller: new, answered, quiet (100 minutes by default), an owner's thread message nobody has seen, a thread message, done; what it has told is kept per name under the gitignored build/, so an event that came while nobody listened is told at the next run, once; new --as NAME marks the caller's own tasks as told, which removes the need for any filter. inbox and status (with --stale) answer the usual questions, each with --json. Added by the coordinator: a command that shows which listeners are alive; a several-line answer printed whole; the name from the environment; the count of tasks taken as already told on a first run.
- 2026-12-21T23:48Z checked: A proposal in a page, read by the coordinator before building: the commands, what each prints, where the listener keeps what it has already told, and what replaces each hand-made pipeline in AGENTS.md
- 2026-12-21T23:48Z The coordinator agreed to build it as proposed, with four additions:
  - listen --who (each listener, its scope, since when, alive or dead);
  - an answer printed whole;
  - new --as also from an environment variable (TASK_AS);
  - a first run says on stderr how many tasks it took as already told.
  - Proposal sent on to the os and mac coordinators, asking only what would stop them moving.
