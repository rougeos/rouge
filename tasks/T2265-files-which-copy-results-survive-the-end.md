---
id: T2265
title: Files — Which copy results survive the end of the desktop session?
status: queued
owner: apps-files-closing
area: apps
created: 2026-12-28
updated: 2026-12-28T01:09Z
parent: T856
---

## Goal

Kit now gives a database write in progress time to finish when the session ends (T2231). Determine exactly which Files results this protects. A write already waiting on a lock and a timer that has yet to request a write are two different cases.

Use a private fixture with disposable data. Keep immediate shutdown distinct from Finish. Never restart a copy from saved evidence.

## Done when

- [ ] Trace the actual Files and Kit end handlers on main. Compare the claimed copy, a blocked result write and the pending timer at exit.
- [ ] Use a focused controlled comparison for the unresolved boundary. Check the result after reopening, or isolate the smallest real-host check needed. Report what remains for the installed test.
