---
id: T1423
title: Files — Review mixed folder opens and startup on the latest installed build
status: in-progress
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T11:45Z
parent: T632
---

## Goal

T1326 checked which folders the browser accepts before delivery. The next OS build added a mixed request to the installed launcher test. Check which folders appeared, what a caller heard and whether Files could accept the next request. Review its first frame against the previous build on the same machine.

## Done when

- [ ] Read the actual guest checks and output on 0f501fc3e. Separate the launcher’s behavior from the browser’s, and state which architecture ran them.
- [ ] Compare the start times and any additional failures with the reference. Record missing evidence or a regression and route it to the team that owns it.

## Log

- 2026-12-24T11:45Z started
