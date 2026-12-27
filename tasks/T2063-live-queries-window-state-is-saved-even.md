---
id: T2063
title: Live queries: window state is saved even when the disk is full
status: in-progress
owner: t2063-state-room
area: kit
created: 2026-12-27
updated: 2026-12-27T14:05Z
---

## Goal

An app keeps its windows, open folders and panel sizes in a small database whose room is set aside in advance, so that saving them works when the disk is full.

The owner, 2026-12-27, on T1207, choosing "Reserve space for window state and leave it out of history and backups": "I'm fine to reserve space, and I really don't think we should optimize anything related to backups/history. It's 1MB, who cares."

Two calls in the framework: one that opens this database (`LiveDb.openState(name)` in the trial's page), and one that says whether an error means "the disk is full" (`isDiskFull(error)`). Live queries work on it as on any other.

What the trial of T1632 found, to build on:

- About 1 MB for each app: a log of 0.5 MB that is kept when the app ends, the index in memory, and short reads.
- It has to lie in a folder that is not copied on write and has no history, since a snapshot breaks the reserve. The base makes that folder, and names it on a page of its own first.
- Settings, drafts and transfer records stay where they are, with their history.

Nothing special is built for backups.

## Done when

- [ ] With the folder full, and with another program filling it, a running app and one that starts again keep 200 of 200 small writes, on our own kernel, with two connections in the app
- [ ] New rows are tried as well as changed ones, up to the size that is set aside, and what an app is told when it is used up
- [ ] The log is still there after every way an app ends: closed, killed, ended by the system, a clean end of its last window
- [ ] A power cut while the folder is full leaves a database that opens, and it is said how many of the last writes can be missing
- [ ] An app asks one question to know that the disk is full, and the change page says when to use it
- [ ] An app's very first start with the folder already full gets an answer that it can act on, not a crash or a wait

## Log

- 2026-12-27T12:56Z blocked: The base's page on the folder for this database: its name and who makes it.
- 2026-12-27T13:12Z unblocked
- 2026-12-27T13:12Z blocked: The base's folder for it (T2062), agreed on 2026-12-27 and being built.
- 2026-12-27T13:12Z The folder is agreed with the base (T2062): one for each app, named reserved, with no history and no copying on write, found by the variable ROUGE_RESERVED_DIR in the sandbox and out of it. It is there before the app's first line runs; where it cannot be made, the variable is unset and openState says that no room is set aside.
  - Without checksums a damaged block goes unnoticed there, so the framework checks the database when it opens it, and starts a new one if it is damaged.
- 2026-12-27T13:16Z The base has built the folder (T2062, in its twelfth joint version); os/docs/apps.md there says what it is, under "Room set aside". Two points of the base's for this task:
  - A program that an app opens gets the session's own values back; the framework's list of what to drop there needs ROUGE_RESERVED_DIR too.
  - A folder that came back without its mark, from a restored or copied account, is made anew at the app's start: openState then makes a new database, as for a damaged one.
- 2026-12-27T13:23Z assigned: t2063-state-room
- 2026-12-27T13:23Z unblocked
- 2026-12-27T13:23Z The base has built the folder, so this is not blocked any more: it is written and tried against a folder made the same way, and against the image once the base's twelfth version is out.
- 2026-12-27T13:23Z started
- 2026-12-27T13:24Z Branch kit/t2063-state-room from 494412137.
  - node:sqlite of 26.15 has no way to ask SQLite to keep the log (no file control, no option); it does load extensions.
  - Tried on macOS: with the database's folder read-only, close keeps the log. Plan sent to the coordinator.
- 2026-12-27T13:24Z Plan sent to kit-coordinator through agentcom; waiting for the answer before writing code.
- 2026-12-27T13:39Z openState, isDiskFull, appFolders().reserved and the opener's list are written and pushed (f8399e9ba).
  - The log is kept by SQLite's own switch, set by our native module loaded as an extension into that connection.
  - Hosted job gh-52116905629 builds and tests it; the full-volume trial runs next, in a kit run.
- 2026-12-27T13:44Z gh-52116905629: live-query 68/68, system 288 passed and 1 skipped, dev-folders 7/7, typecheck clean. Clippy is not installed there.
  - kit run 52117580238 started: the whole kit checks, and the full-volume trial clean, then with each of the four faults put back (a temporary commit, taken out before landing).
  - Expected red: no-keep turns close/end/filled-by-another new-start; no-room the running writes and new rows; shared-index and cow the running writes.
- 2026-12-27T14:05Z kit run 52117580238, unit job: npm test passed with state.test running (68/68, none skipped), cargo test and typecheck passed. The trial did not run: node is not on the PATH of the privileged container's plain shell. Fixed locally; reading the behaviour shards before the next push.
