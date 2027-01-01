---
id: D486
title: App databases keep room for a small write on a full disk
status: decided
date: 2026-12-30
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D554]
specs:
  - specs/10-reactive-data.md
---

# D486: App databases keep room for a small write on a full disk

An app's ordinary database keeps room for small writes when the disk fills. The room is 1 MiB for each app, in a file outside history, given up once when a write is told that the disk is full.

**Status:** decided on 2026-12-30.

## Who decided

The owner decided that app databases keep room for small writes, on T496 on 2026-12-30: "In general, I think all app local DBs should reserve space to allow small writes, like we did for windows, that way we don't have to overdesign for the case where a write truly fails."

The Kit coordinator chose the way (T2781): the size, the place and that the file is given up once.

## Problem

On a full disk a write to an app's database fails. A person who has typed a last sentence then cannot save it. D554 sets room aside for window state, in a small database that is in no history and no backup. Notes and other work must stay in backed-up storage.

The disk does not write over old data in place: every change goes to new room. Room taken in advance inside a backed-up database is therefore not room for its next change.

## Options

Each tried by rewriting a note on a full volume (the [measurements](../kit/docs/proposals/space-for-small-writes.md)).

- **The windows' way (room prepared in the database and its log) in `data/`:** no edit was saved.
- **The same, not copied on write:** edits were saved until a snapshot was taken, then none. `data/` would also lose its checksums.
- **A spare file in `data/`:** a snapshot holds on to the removed file, so removing it frees nothing.
- **A spare file outside history, 4 MiB:** lasts longer, for four times the space, and still loses to a program that goes on writing.
- **A spare file outside history, 1 MiB:** chosen.
- **A small database outside history for drafts (`openState`):** the only way that keeps writing while another program fills the disk (T2063). It needs logic in each app, and a draft there is not backed up.

## Why

It keeps the database where it is, backed up as now. An app has nothing to call. 1 MiB is near the size the owner accepted for window state in D554.

## What was chosen

- `LiveDb.open`, for a database in the app's `data`, keeps a file of 1 MiB named `spare` in the app's `reserved` folder. One for the app, whatever its number of databases.
- A write that is told the disk is full removes the file and is made once more.
- The database's log is written into it every 64 pages, so that it stays short.
- The file is made again at a later open, or a minute or more later after a write that worked, when 16 MiB are free.

## What it costs, and the limits accepted

- **No promise against a program that goes on writing.** What is freed goes to whoever writes first: 4 of 300 edits were saved.
- **A few snapshots at most.** With a snapshot every 30 edits, 127, 118 and 80 of 300 edits were saved for notes of 2, 20 and 200 KB: three to five snapshots. With the disk full and no further snapshot, or one, all 300 were saved.
- **Not a backup of the draft.** A write that still fails leaves the text in the app's memory only (D543).
- A write larger than the room fails.
- On a full disk, the function given to `transaction` may run twice. The first time is undone whole. It should change nothing but the database.
- 1 MiB of disk for each app with a database in `data/`; nothing in a backup or a snapshot.
- About 6 ms more at the first open. With room to spare, a write takes 0.10 ms on average against 0.06 ms (2 KB note), and one in a hundred takes 2 to 2.5 ms.
- Where the system gives no `reserved` folder (a Mac, a disk that is not btrfs), there is no room.

Not tried when this was written: our own kernel and image, x86_64, an account's encrypted folder.

## Supersedes

Nothing. It extends to ordinary databases what [D554](D554-window-state-reserve.md) began for window state; D554 stands.

## Specifications

[Reopening with work intact](../specs/10-reactive-data.md#reopening-with-work-intact), [the measurements](../kit/docs/proposals/space-for-small-writes.md).
