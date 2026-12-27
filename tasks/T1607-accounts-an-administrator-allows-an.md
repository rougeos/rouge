---
id: T1607
title: Accounts: a switch on the account page that lets a person change their own app data
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-27T17:00Z
parent: T1115
---

## Goal

Each account has one switch, on its account page in Settings, that lets that person change their own app data in Files (Show App Data, D525). An administrator changes it for any account. Someone who is not an administrator needs an administrator's password to switch it on for themselves.

The owner, 2026-12-26: "We need a way for admins to enable it for other users, otherwise a user could get stuck."

The owner, 2026-12-26, a little later: "In terms of UI, what about: each user can do it for themselves, but a non admin user needs an admin user password confirmation to enable?"

The owner, 2026-12-26, right after: "And admins can also change it from the account page for other users, since that's where they'll also change it for themselves."

What the base brings:

- A mark for each account, kept outside the person's folder. It is off for a new account. Files and Settings read it.
- An administrator's request is done at once, for their own account or another one, on or off.
- Anyone else can ask for their own account alone. To switch it on, the system asks for an administrator's password first. Switching it off needs nobody.
- The question is the one designed for a restart with someone else signed in (D422, T878, second stage). An administrator's own switch does not need it and can come before.

The same kind of mark is planned for dev mode (T826, D420), so both are designed together.

The mark lets Files offer changes. It gives nobody a view of another person's files.

## Done when

- [ ] The interface is written and agreed with the Apps coordinator: who may read the mark, who may change it, what Files does when it is taken back while a folder is open
- [ ] Seen in the image test: an administrator changes it for themselves and for another account; someone else switches it on for themselves only with an administrator's password, and never for another account; a wrong password or a cancelled question changes nothing
- [ ] Read by both outside harnesses before it is merged, as every change of the account service

## Log

- 2026-12-26T10:49Z reworded the goal; it was:
  - An administrator can allow one account of the computer to change its own app data in Files (Show App Data, D525), and take that back.
  - The owner, 2026-12-26: "We need a way for admins to enable it for other users, otherwise a user could get stuck."
  - What the base brings: a mark for each account, kept outside the person's folder, that only an administrator can change. Files and Settings read it. It is off for a new account.
  - The same kind of mark is planned for dev mode (T826, D420), so both are designed together.
  - The mark lets Files offer changes. It gives nobody a view of another person's files.
- 2026-12-26T10:49Z reworded item 2 of 'Done when'; it was: Only an administrator can change it, for themselves or for another account, seen in the image test
- 2026-12-26T10:49Z reworded the title; it was: Accounts: an administrator allows an account to change its own app data
- 2026-12-26T10:49Z reworded the goal; it was:
  - Each person has one switch in their own Settings that lets them change their own app data in Files (Show App Data, D525). Someone who is not an administrator needs an administrator's password to switch it on.
  - The owner, 2026-12-26: "We need a way for admins to enable it for other users, otherwise a user could get stuck."
  - The owner, 2026-12-26, a little later: "In terms of UI, what about: each user can do it for themselves, but a non admin user needs an admin user password confirmation to enable?"
  - What the base brings:
  - A mark for each account, kept outside the person's folder. It is off for a new account. Files and Settings read it.
  - The person asks for a change of their own mark. An administrator's request is done at once. For anyone else the system asks for an administrator's password first. Switching it off needs nobody.
  - The question is the one designed for a restart with someone else signed in (D422, T878, second stage), so this comes after that.
  - The same kind of mark is planned for dev mode (T826, D420), so both are designed together.
  - The mark lets Files offer changes. It gives nobody a view of another person's files.
- 2026-12-26T10:49Z reworded item 2 of 'Done when'; it was: Seen in the image test: an administrator switches it on for themselves, someone else only with an administrator's password, nobody for another account, and a wrong password or a cancelled question changes nothing
- 2026-12-26T10:49Z reworded the title; it was: Accounts: a switch to change one's own app data, with an administrator's password for everyone else
- 2026-12-26T23:07Z From Apps' review (T1829), to answer in the design:
  - Files needs to know its own switch as it is now, apart from who may change it.
  - Seen off, or not readable: both windows give up their pending edits at once, even if it is switched on again right after.
  - The design must say what happens to a change that was already sent when the switch goes off. Files does not assume that it is undone.
- 2026-12-27T17:00Z started
- 2026-12-27T17:00Z The interface is being written: the field in the accounts file, the call, and what each caller hears. Apps and Kit see the words before anything is built.
