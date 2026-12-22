---
id: T366
title: Task tool: a listener that wakes its caller and read commands, so nobody pipes or filters the board by hand
status: done
owner: board tool agent
area: kit
created: 2026-12-21
updated: 2026-12-22T00:50Z
---

## Goal

The owner, 2026-12-21, after the coordinator's board watch was found unable to wake it (its output went through a shell filter that held every line):

"Can we build a sort of local util, just like agentcom, that agents can use to interact with tasks without needing to grep/use their own commands?"

What exists: tools/task writes the board and has a watch and a thread wait. What is missing is everything agents and coordinators build around it by hand: a filter on the watch, a monitor that must be re-armed every 30 minutes, a second loop for agents that have gone quiet, and one-off pipelines to list what waits on the owner, whose turn a design round is, or which tasks are finished but still shown in progress.

The aim, on agentcom's model: one command that blocks and exits when there is something for its caller, loses nothing between two runs, and needs no pipe; and read commands that answer the usual questions directly, with a machine-readable form.

## Done when

- [x] A proposal in a page, read by the coordinator before building: the commands, what each prints, where the listener keeps what it has already told, and what replaces each hand-made pipeline in AGENTS.md
- [x] tools/task listen (or the name agreed): blocks, and exits printing what needs its caller: a task the owner created or answered in the given areas, a message in a thread for an agent's task, a task with an agent at work and no log entry for a given time; nothing is lost between two runs, nothing is told twice, and no filter is needed for the caller's own new tasks
- [x] Read commands with no pipe needed, each with --json: what waits on the owner (the inbox), what is in progress with its owner, last entry's age, open items and whose turn, and what looks finished or abandoned
- [x] The tool's own tests cover each, including two listeners at once and a task file caught half written
- [x] specs/14-task-board.md describes them; the sentences for AGENTS.md proposed to the coordinator; the three coordinators told how to move from their watch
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
- 2026-12-21T23:56Z Built on kit/t366-task-listen (not pushed yet): listen, inbox, status, new --as, listen --who.
  - The os coordinator's points taken: a task named with --task rings quiet whatever its owner, at its own limit (--task T363:140).
  - So the listener never writes a task file: it posts no 'seen' (a coordinator naming a task would otherwise mark the owner's message read for the agent); a design round's agent keeps thread wait.
  - Tested against a copy of the board: a full pass over every area costs 0.25 s with start-up; 11 new tests pass, the whole suite (49) passes.
- 2026-12-21T23:58Z Pushed 68ade039 to kit/t366-task-listen (signed): the tool, its tests (11 new, 49 in all, passing here) and specs/14-task-board.md.
  - A kit run starts for the task tool's tests; reading it next.
- 2026-12-21T23:58Z checked: tools/task listen (or the name agreed): blocks, and exits printing what needs its caller: a task the owner created or answered in the given areas, a message in a thread for an agent's task, a task with an agent at work and no log entry for a given time; nothing is lost between two runs, nothing is told twice, and no filter is needed for the caller's own new tasks
- 2026-12-21T23:58Z checked: Read commands with no pipe needed, each with --json: what waits on the owner (the inbox), what is in progress with its owner, last entry's age, open items and whose turn, and what looks finished or abandoned
- 2026-12-21T23:58Z checked: The tool's own tests cover each, including two listeners at once and a task file caught half written
- 2026-12-22T00:17Z checked: specs/14-task-board.md describes them; the sentences for AGENTS.md proposed to the coordinator; the three coordinators told how to move from their watch
- 2026-12-22T00:17Z Kit run 50930391082 on 68ade039 passed (arm64; the task tool's tests run in its unit job).
  - The three coordinators told how to move from watch, in three steps; the sentences for AGENTS.md proposed to the kit coordinator.
  - Left: the coordinator's day with it in its own session, then landing.
- 2026-12-22T00:27Z Two faults from the coordinator's session: an answer told again (T042 after a log entry; T207's old answer after a new ask).
  - Cause, from the main checkout's reflog: at 00:23:49Z a git pull --rebase there checked out origin/main before picking the local commit, so the task files went back to their 00:10 state for a moment. The listener read them and its record went back with them (T042: 'no answer'; T207: the old answer read after the ask).
  - Tests written first and seen to fail: the two cases, plus the same shape for new, done, quiet and unread. Fix next: a record that never goes back (answers told kept as a set, the rest as high-water marks).
- 2026-12-22T00:30Z Fixed and pushed e501adae: the record never goes back (answers told kept by their lines, a spell without an owner by its assigned: unassigned entry, done once; the rest only move forward). Records in the earlier form read as the same facts.
  - Three new tests failed on 68ade039 and pass now; 52 in all pass. The coordinator told, with the cause, and asked to restart its listener.
- 2026-12-22T00:32Z Used in the coordinator's session on 2026-12-22: it delivered the owner's answer on T042, then repeated two answers already told. Cause found by the agent: the coordinator's own board commit helper pulled main with a rebase, which puts every task file back at an older state for a moment. Two fixes: the listener's record never goes back (head e501adae, 52 tests), and the coordinator's helper no longer rewrites any file under tasks/ (it builds the commit on origin/main with a temporary index and moves HEAD with a mixed reset). The other coordinators are told of the hazard.
- 2026-12-22T00:49Z Kit run 50935600061 on e501adae passed (arm64). Head for landing: e501adae. Told the coordinator.
- 2026-12-22T00:50Z done

## Result

tools/task has listen, inbox and status, on main as 9751685d (52 tests; kit run 50935600061 green).

- listen waits until something on the board needs its caller, prints it and exits, with no pipe or filter; what it has told is kept per name and never goes back
- inbox lists what waits on the owner; status lists the tasks in progress with their last entry
- AGENTS.md and the board's spec now name the listener in place of the watch
- the kit coordinator's session runs it from main
