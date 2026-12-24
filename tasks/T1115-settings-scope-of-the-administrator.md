---
id: T1115
title: Settings — Scope of the administrator option for Show App Data
status: in-progress
owner: Apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T23:45Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T778
---

## Goal

D525 keeps Show App Data read-only by default and requires a warning. Decide who can write when an administrator enables the advanced setting and how long that lasts. Each account can still browse only its own data.

## Choice

When an administrator enables editing in Show App Data, who should it cover and for how long?

OS and Apps recommend saving the option for that administrator’s account only. Each person would still see only their own data. Files would check that the administrator still has that role and the app is closed before allowing edits.

A session-only option returns to read-only at sign-out. A computer-wide option would allow everyone on that computer to change their own app data. The warning appears in every case.

1. Remember it for that administrator’s own account.
2. Only for that administrator until sign-out.
3. Apply it to all accounts on the computer.

Lean: 1

## Done when

- [ ] Record the scope of the advanced option in the Files and Settings specifications. Tell OS and Kit which account and lifetime they need to check.
- [ ] Track the implementation with the platform policy and preserve the confirmation step in both modes.

## Log

- 2026-12-23T23:45Z started
- 2026-12-23T23:45Z asked: When an administrator enables editing in Show App Data, who should it cover and for how long? OS and Apps recommend saving the option for that administrator’s account only. Each person would still see only their own data. Files would check that the administrator still has that role and the app is closed before allowing edits. A session-only option returns to read-only at sign-out. A computer-wide option would allow everyone on that computer to change their own app data. The warning appears in every case. (1: Remember it for that administrator’s own account.; 2: Only for that administrator until sign-out.; 3: Apply it to all accounts on the computer.)
