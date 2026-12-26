---
id: T1694
title: Live queries — Report full storage without crashing the app
status: queued
owner: coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T14:51Z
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
