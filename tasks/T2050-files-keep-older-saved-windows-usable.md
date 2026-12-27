---
id: T2050
title: Files — Keep older saved windows usable when adding disk locations
status: in-progress
owner: apps-disk-storage
area: apps
created: 2026-12-27
updated: 2026-12-27T12:33Z
parent: T2031
---

## Goal

T2048 compared a Home visit and a disk visit to the same relative path. Its private row format was unreadable by an older version of Files.

Try a compatible upgrade using the current Files database. Protect saved Home windows and the transfer queue when an older process stays open during the change.

## Done when

- [ ] Open a generated current database with an older connection still active. Try normal use, rollback and restart with the new layout and record which writes each version accepts.
- [ ] Preserve Home names including byte keys, selection evidence, layout and transfer history. Show that missing or unrecognized external locations cannot become Home visits. Identify any mixed-version limits.

## Log

- 2026-12-27T12:33Z started: Checking version 7 reads and writes with a second connection during a trial database upgrade.
