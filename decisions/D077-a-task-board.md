---
id: D77
title: A task board, one Markdown file per task that agents keep current, and an app built with our framework to watch them
status: decided
date: 2026-12-16
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/14-task-board.md
---

# D77: A task board, one Markdown file per task that agents keep current, and an app built with our framework to watch them

Work in this repository is tracked as one file per task in `tasks/`, with a status of queued, in progress or done, and every agent updates the file of the task it is working on. A small app built with our own app framework watches the folder and shows the tasks as a list with the selected task's details.

**Status:** decided on 2026-12-16 by the owner. The file format and the tool are the orchestrator's choices, made at the owner's request ("Pick what's best").

## Context

The project is built by agents working in parallel under an orchestrator. What each one is doing, what is waiting and what is finished was visible only in the orchestrator's conversation with the owner. The owner asked for a place to see it:

> "I want to build a mini software factory type dashboard. Essentially: let's have a tasks folder with .md files inside. Let's decide on a standard format for these md files. Let's build a little dashboard using our newly built UI framework that watches the files in that folder and displays the status of each task (queued, in progress, done). Then write in agents.md so that when subagents or tasks are being worked on, the agents always update the corresponding task file. For the app: let's have a simple list+details layout (a little like the messages app you had). Clicking on a task opens its details."

and, on the format: "If md is not the right format, we can use JSON or something else. Pick what's best."

## Options considered

- **Markdown with a short block of fields at the top** (chosen).
- **JSON, one file per task.** Trivial for a program to read, but most of a task is prose (a goal, a log of what happened) that agents write and people read; prose inside JSON strings is awkward to write, to read and to review in a diff.
- **One file for all tasks** (a table or a JSON list). Every update by every agent would touch the same file; two agents writing at once would overwrite each other.
- **An issue tracker outside the repository.** The project's rule is that what is worth knowing lives in the repository, and agents working locally would need network access and credentials to update it.

## Why this option

- A task is mostly text. Markdown keeps it readable in an editor, on the repository's site and in a diff, and agents already write it well.
- The part a program needs (status, owner, dates) is a handful of `key: value` lines, strict enough to read without a YAML library.
- One file per task means agents working in parallel never write to the same file.
- The app is a real, small use of the framework: a folder watched through the runtime's own file APIs, a list and a details pane. That is the reason given for building it with our own framework.

## Costs and consequences accepted

- Agents must keep the files current; it is a rule in `AGENTS.md`, and a task file that lies is worse than none. `tools/task` exists to make the update one short command.
- Agents work in their own git worktrees, so the tool writes to the main checkout's `tasks/` folder, outside the agent's own worktree, and the orchestrator commits the folder. Between commits the board on the owner's machine is ahead of the repository.
- The repository is public, so task files are too: no secrets, personal details or local paths, people named by role.

## Links

- [specs/14-task-board.md](../specs/14-task-board.md): the format, the tool and the app.
