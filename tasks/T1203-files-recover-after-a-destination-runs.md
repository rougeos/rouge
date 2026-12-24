---
id: T1203
title: Files — Recover after a destination runs out of space
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:32Z
parent: T797
---

## Goal

T617 can restore room in a full account after Files has already reported an error. Check what happens to a copy, a move and Trash if the destination runs out of room before commit.

Use an isolated generated volume with a small explicit limit. Protect real storage and avoid changes to the design.

## Done when

- [ ] Drive the real Files and Kit operations on a bounded Linux fixture. Record what remains of the source, the requested destination, any partial data and any Trash record. Distinguish a same-volume rename from an unsupported move.
- [ ] Restore space. Check for unsolicited writes and try a fresh explicit request. Keep unrelated jobs, saved content and the names a person selected intact. Report the result and provide a replay.

## Log

- 2026-12-24T03:31Z started
- 2026-12-24T03:32Z At 01c95b262 Files removes a failed copy’s progress from completed bytes. Kit polls every 100 ms and gives no final progress callback on failure, so a short refusal may show no progress. I will record the public queue and compare with the native counter on a second pass. All pressure stays inside explicit tmpfs limits in a private mount namespace.
