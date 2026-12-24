---
id: T1190
title: Files — Check session shutdown with copies and file dialogs still open
status: queued
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T02:45Z
parent: T856
---

## Goal

OS T878 gives each program five seconds after a stop request. The Kit closing callback has a shorter 200 ms budget. Check the existing Files handler on main with T1103 connected. Include a large group of waiting jobs, a running copy, another browser visit and pending Open or Save requests.

Use only generated files and a controlled session end, in an isolated trial. No actual sign-out, restart or change to the host session. Keep the installed session check in T859.

## Done when

- [ ] Measure the time to stop new work, dispose the requests and preserve the saved window. Compare an idle session with realistic and larger waiting groups. Identify any repeated work or late dispatch.
- [ ] Verify what remains on disk following interruption. Distinguish the closing callback, returning from the copy and the full process exit. Document reproducible evidence and any limits for the real sign-out check.
