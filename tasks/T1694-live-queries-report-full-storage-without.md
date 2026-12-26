---
id: T1694
title: Live queries — Report full storage without crashing the app
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T14:54Z
parent: T1207
---

## Goal

Open a database with LiveDb.open, update one existing row, fill the test account and update it again. OS T1632 observed SIGBUS on the running write and an I/O error on startup. The trial ran on a different kernel. OS is checking the target system too.

Files records a transfer request before starting the work. The app must remain able to report a failed write without starting the operation. Dismissing a window or allowing another writer must never repeat earlier work.

Keep the second connection used by watchExternal. Exclusive locking allowed a clean error in the trial but shuts out another connection. This is independent of Q538, which covers storage for window state alone.

## Done when

- [ ] Reproduce on a disposable full account with OS. A write failure reaches the caller and the app stays responsive. Check startup, reopening and a successful write after space returns.
- [ ] Exercise two connections with a live query, a successful external commit and a refused write. Preserve prior rows, report errors and avoid publishing any change that failed.
- [ ] Verify the Files transfer handoff still starts no work if its request or claim fails. Check the desktop and app targets where the database is used.

## Log

- 2026-12-26T14:53Z assigned: kit-coordinator
- 2026-12-26T14:53Z A candidate that keeps a second connection: SQLite's own way of opening named unix-excl (file:PATH?vfs=unix-excl). WAL's index is then in the process's memory, and no index file is mapped.
  - Tried with Node 26.15.1 and SQLite 3.54.1 on macOS, on a disk with room:
  - two connections in one process read and write, and the first one's data_version moves, so live queries follow;
  - a connection on another thread of the process works too;
  - there is no -shm file;
  - another process is refused with "database is locked".
  - So a database that one process uses can be opened this way without losing anything. One that two processes share needs another answer. Not tried yet: a full folder. The base system's rig does that next.
- 2026-12-26T14:54Z From OS (T1632): tried on our own kernel (7.4.0) with the image's own Node, on a folder filled to the last byte.
  - As databases are opened today, a running app is ended at its first write (SIGBUS), and a new start gets a disk error.
  - With the shared index in memory both give a plain 'disk is full'.
- 2026-12-26T14:54Z Confirmed by the apps coordinator: the installed Files is one process for each session, it opens windows.sqlite once, and its transfers' engine is in that process. A second process on the same database (another session, or a forced second copy of the app) is to get a clean "locked" answer, not a crash.
