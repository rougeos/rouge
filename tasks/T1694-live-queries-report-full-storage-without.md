---
id: T1694
title: Live queries — Report full storage without crashing the app
status: done
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T16:56Z
parent: T1207
---

## Goal

Open a database with LiveDb.open, update one existing row, fill the test account and update it again. OS T1632 observed SIGBUS on the running write and an I/O error on startup. The trial ran on a different kernel. OS is checking the target system too.

Files records a transfer request before starting the work. The app must remain able to report a failed write without starting the operation. Dismissing a window or allowing another writer must never repeat earlier work.

Keep the second connection used by watchExternal. Exclusive locking allowed a clean error in the trial but shuts out another connection. This is independent of Q538, which covers storage for window state alone.

## Done when

- [x] Reproduce on a disposable full account with OS. A write failure reaches the caller and the app stays responsive. Check startup, reopening and a successful write after space returns.
- [x] Exercise two connections with a live query, a successful external commit and a refused write. Preserve prior rows, report errors and avoid publishing any change that failed.
- [x] Verify the Files transfer handoff still starts no work if its request or claim fails. Check the desktop and app targets where the database is used.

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
- 2026-12-26T15:00Z From OS: Kit's candidate (the unix-excl way of opening) was tried on our own kernel, eighteen cases, one run each.
  - On a full folder: a plain 'disk is full' at each write, reads go on, two connections of one process work, a new start opens, and writes work again once there is room. The small state database took every write.
  - One hazard: if the app's own process opens its database file with a plain file read and closes it, the lock is gone. A second ordinary program can then get in, and rows that were acknowledged are lost while the check says ok.
  - The results are in the last section of the trial's page.
- 2026-12-26T15:12Z Built with T1699 on kit/t1694-full-disk: LiveDb.open opens a database for one process, with the log's index in memory, so a full disk is an error of the write. Tried by the OS on our own kernel in eighteen cases, by Files on its transfer queue in eight.
  - The opening waits up to five seconds for the app's last start, which may still be ending: without it a quick restart was refused (seen).
  - A database that several processes open says so (isShared); only the demo does. Files' own check read the running app's database from outside and now reads a copy.
  - 58 tests of the package pass; five faults put back, each caught. Next: the real Files on Linux, then the twenty-ninth build.
- 2026-12-26T15:19Z The real Files on Linux with the new opening (gh-51966320001, arm64, a trial): 77 passed, 0 failed, 1 not judged (it needs our own compositor). It covers Files' windows that close, end and start again, and the demo, which another process writes to.
  - Ready for the twenty-ninth build, with its whole runs on both processor types.
- 2026-12-26T16:56Z checked: Reproduce on a disposable full account with OS. A write failure reaches the caller and the app stays responsive. Check startup, reopening and a successful write after space returns.
- 2026-12-26T16:56Z checked: Exercise two connections with a live query, a successful external commit and a refused write. Preserve prior rows, report errors and avoid publishing any change that failed.
- 2026-12-26T16:56Z checked: Verify the Files transfer handoff still starts no work if its request or claim fails. Check the desktop and app targets where the database is used.
- 2026-12-26T16:56Z done

## Result

On main in 896d324c2. On a full disk a write now fails with an error that the app can show, the app goes on, and a new start opens; before, the first write ended the whole app.
Tried by the OS on our own kernel in eighteen cases, by Files on its transfer queue in eight, and with the real Files on Linux. That a failed write is undone and told to nobody was held by the package's tests before and still is.
An app's database is now open for that app alone. One that several processes share says so (isShared), and nothing else in the app may read the file itself.
