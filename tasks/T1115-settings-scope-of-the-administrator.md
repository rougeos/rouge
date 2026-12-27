---
id: T1115
title: Settings — Scope of the administrator option for Show App Data
status: done
owner: Apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-26T12:24Z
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

## Answer

- 2026-12-26T10:46Z option 1: Remember it for that administrator’s own account.

## Done when

- [x] Record the scope of the advanced option in the Files and Settings specifications. Tell OS and Kit which account and lifetime they need to check.
- [x] Track the implementation with the platform policy and preserve the confirmation step in both modes.

## Log

- 2026-12-23T23:45Z started
- 2026-12-23T23:45Z asked: When an administrator enables editing in Show App Data, who should it cover and for how long? OS and Apps recommend saving the option for that administrator’s account only. Each person would still see only their own data. Files would check that the administrator still has that role and the app is closed before allowing edits. A session-only option returns to read-only at sign-out. A computer-wide option would allow everyone on that computer to change their own app data. The warning appears in every case. (1: Remember it for that administrator’s own account.; 2: Only for that administrator until sign-out.; 3: Apply it to all accounts on the computer.)
- 2026-12-26T10:46Z answered: option 1 (Remember it for that administrator’s own account.)
- 2026-12-26T10:47Z The owner, 2026-12-26, to the OS coordinator, just after choosing option 1: "We need a way for admins to enable it for other users, otherwise a user could get stuck."
  - So an administrator can switch it on for themselves, and for another account of the computer. Nobody can switch it on for themselves without being an administrator.
  - The administrator still sees nothing of the other person's files. The person makes the change, in their own Files.
  - The base's part is a task of its own in area os: a mark for each account that only an administrator can change, and that Files reads.
  - For the Apps coordinator: Q530, D525 and the specifications of Files and Settings follow this and not option 1 alone.
- 2026-12-26T10:49Z The owner, 2026-12-26, to the OS coordinator, on how it looks: "In terms of UI, what about: each user can do it for themselves, but a non admin user needs an admin user password confirmation to enable?"
  - The OS coordinator agrees, and it replaces the switch on another person's page. There is one switch, in each person's own Settings.
  - An administrator switches it on for themselves with no password. Anyone else sees the system's question for an administrator, who types their password there.
  - Switching it off needs nobody.
  - The question is the one already designed for a restart while someone else is signed in (D422, T878). The app never sees the password.
- 2026-12-26T10:49Z The owner, 2026-12-26, to the OS coordinator, adding to the entry before: "And admins can also change it from the account page for other users, since that's where they'll also change it for themselves."
  - So the switch is on the account page in Settings. Each person sees it on their own page, and an administrator on everybody's, to switch it on or off.
  - The rest stays: someone who is not an administrator needs an administrator's password to switch it on for themselves.
- 2026-12-26T12:23Z D534 follows the owner’s same-day clarification on this task. The setting persists for each account. Both OS and Kit were told. OS T1607 owns the system check. T771 and Settings T498 retain the warning and the account switch.
- 2026-12-26T12:23Z checked: Record the scope of the advanced option in the Files and Settings specifications. Tell OS and Kit which account and lifetime they need to check.
- 2026-12-26T12:23Z checked: Track the implementation with the platform policy and preserve the confirmation step in both modes.
- 2026-12-26T12:24Z done

## Result

D534 and both app specs are on main at fe11280ab. The remembered switch and all roles are with OS in T1607. Files still asks before showing the data. The switch is not yet implemented.
