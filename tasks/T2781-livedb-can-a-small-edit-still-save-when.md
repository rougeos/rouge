---
id: T2781
title: LiveDb — Can a small edit still save when the disk fills?
status: done
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T23:24Z
parent: T496
---

## Goal

A person can still move a window when the disk fills. Could they also save the last sentence of a note? Check whether Kit can make room for small writes to an ordinary app database. Keep notes in backed-up storage. Coordinate filesystem needs with OS.

The owner on T496, December 30, 2026 UTC

“In general, I think all app local DBs should reserve space to allow small writes, like we did for windows, that way we don't have to overdesign for the case where a write truly fails.”

T1632 and T2063 measured small writes to a separate database outside history (D554). Notes uses LiveDb.open and rewrites the note body with each edit. T1804 reproduced a failed edit with a database size limit. Spare space cannot settle two competing edits.

## Done when

- [x] Compare the existing window reserve with about 1 MB extra per local database for ordinary backed-up app data. State what space a small edit needs after a snapshot, what happens when more data must fit and what storage or backup costs it adds.
- [x] Use a small Notes edit and a database with history on a full volume to check the result, or point to a trial that already answers it. Report the limits and the simplest shared approach to Apps before changing any storage policy.

## Log

- 2026-12-30T11:16Z assigned: Kit agent (space for small writes)
- 2026-12-30T11:19Z started
- 2026-12-30T11:19Z Read T1632, T2063, T1804, D554. Measuring on a hosted runner (os/tools/hosted, which has sudo): an ordinary database under eight ways of keeping room, with and without a snapshot, on a full volume (kit/t2781-reserve, trial/small-writes.mjs).
- 2026-12-30T11:34Z Measured (hosted, btrfs, edits put on disk one by one):
  - room prepared inside the database, as for windows, is worth nothing in data/: 0 of 300 edits saved.
  - 1 MiB file outside history, removed when a write says full: 300 of 300, also after a snapshot; about 90 to 130 with a snapshot every 30 edits; about 0 to 5 while another program keeps writing.
  - A trial change of LiveDb (about 90 lines) with checks is on kit/t2781-reserve, not to land before it is read.
- 2026-12-30T11:47Z Proposal written: kit/docs/proposals/space-for-small-writes.md on kit/t2781-reserve, with the trial change of LiveDb and its checks (122 of 122 live-query tests and typecheck on a hosted arm64 runner).
  - 1 MiB per app outside history: 300 of 300 edits on a full disk, also after a snapshot; no promise while another program writes (4 edits).
  - No need from OS. Left: the coordinator reads it, then Apps gets the answer before anything lands.
- 2026-12-30T11:47Z checked: Compare the existing window reserve with about 1 MB extra per local database for ordinary backed-up app data. State what space a small edit needs after a snapshot, what happens when more data must fit and what storage or backup costs it adds.
- 2026-12-30T11:48Z Read by the coordinator and accepted for Build 82: 1 MiB for each app, kept outside history, given up once when a write is told the disk is full.
  - It saved 300 of 300 edits on a full disk, also right after a snapshot; today it is none.
  - It is no promise: where another program goes on filling the disk, about 4 edits got through.
  - Before it joins: a retry also where another process of the app gave the room up, the full-disk trial of the windows' database with this change in, and the decision record.
- 2026-12-30T13:57Z The coordinator has read the decision record D486: accepted as written, it lands with the change in desktop 82.
- 2026-12-30T14:01Z The four points are done on kit/t2781-reserve (head 870c8bf9d).
  - openState full-disk trial with the change in, run 52743807340 (arm64), unit job: 34 cases, 0 failed, the same counts as on main. One longest-write time read 66 ms; a second run of the job read 9 ms (main: 6 to 11).
  - The record is a draft for the coordinator: decisions/D486-room-for-a-small-write.md.
- 2026-12-30T14:01Z checked: Use a small Notes edit and a database with history on a full volume to check the result, or point to a trial that already answers it. Report the limits and the simplest shared approach to Apps before changing any storage policy.
- 2026-12-30T15:41Z assigned: kit-coordinator
- 2026-12-30T15:41Z Finished and accepted; joined into the branch of the desktop's 82nd build (771f99a111). Nobody works on it now: it waits for that build's full run.
- 2026-12-30T23:24Z done

## Result

On main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build.
