---
id: T2063
title: Live queries: window state is saved even when the disk is full
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T13:12Z
blocked: The base's folder for it (T2062), agreed on 2026-12-27 and being built.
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
