---
id: T2050
title: Files — Keep older saved windows usable when adding disk locations
status: done
owner: apps-disk-storage
area: apps
created: 2026-12-27
updated: 2026-12-27T12:38Z
parent: T2031
---

## Goal

T2048 compared a Home visit and a disk visit to the same relative path. Its private row format was unreadable by an older version of Files.

Try a compatible upgrade using the current Files database. Protect saved Home windows and the transfer queue when an older process stays open during the change.

## Done when

- [x] Open a generated current database with an older connection still active. Try normal use, rollback and restart with the new layout and record which writes each version accepts.
- [x] Preserve Home names including byte keys, selection evidence, layout and transfer history. Show that missing or unrecognized external locations cannot become Home visits. Identify any mixed-version limits.

## Log

- 2026-12-27T12:33Z started: Checking version 7 reads and writes with a second connection during a trial database upgrade.
- 2026-12-27T12:34Z The existing write guard checks version 7 inside a write transaction. After an upgrade it would also reject the old transfer queue’s completion write. I will test that failure separately from an upgrade that waits for live work.
  - Files normally opens SQLite for one process. The replay will use independent connections in one process and a fresh process for restart.
- 2026-12-27T12:36Z A forced version change left a version 7 completion rejected and its row claimed. The guarded trial deferred on pending and claimed work. Both progress and the final answer committed before retry.
  - I forced an SQL failure after the new table, view and version were written. The older connection could read its earlier snapshot, its overlapping write was locked, and rollback restored the exact schema and rows. Its next resize succeeded.
- 2026-12-27T12:36Z checked: Open a generated current database with an older connection still active. Try normal use, rollback and restart with the new layout and record which writes each version accepts.
- 2026-12-27T12:37Z After commit the older reader saw only Home visits. It retained a previous Home snapshot until refresh, then the switched row was unavailable. Version 7 writes and new opens refused version 8.
  - A fresh process restored both Home selections and layouts, including raw byte keys. It kept two offline visits without calling a Home observer and retained three answered transfers. An abandoned claim survived separately with its progress and could not be reclaimed.
  - Prefer the existing single-process handover. A claimed row alone cannot establish liveness. Replay with python3 -B build/t2050/run.py. The README records the two-connection stress test and the installed Linux checks still needed.
- 2026-12-27T12:37Z checked: Preserve Home names including byte keys, selection evidence, layout and transfer history. Show that missing or unrecognized external locations cannot become Home visits. Identify any mixed-version limits.
- 2026-12-27T12:38Z Reviewed Files startup and ran the trial independently. The installed entry uses the default database mode for a single process. The two versions here share a process for the overlap test.
  - A fresh process restored two Home windows, retained two unavailable locations without reading them, and kept a previous session’s interrupted transfer as history.
- 2026-12-27T12:38Z done

## Result

The trial preserved both Home windows, exact filenames, layout and transfer history. An interrupted upgrade rolled back. A fresh process left both unavailable disk locations alone.

Let the process doing a transfer record the result before upgrading. Check the handover on installed Linux. The trial used two connections in one process and a separate restart.
