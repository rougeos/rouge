---
id: T1307
title: Accounts: waits after wrong passwords
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-26T12:35Z
parent: T1276
---

## Goal

Somebody who guesses passwords has to wait longer and longer, and never for ever.

Two counts for each account, one for signing in and one for the lock screen, kept in the machine's own area. A count is written before the answer is given, so that cutting the power saves no try.

The numbers are the owner's: question 2 of desktop/compositor/docs/proposals/lock-and-sign-in.md, and question 4 of spec 26 section 15. It has to be there before a real person uses the sign-in screen.

## Done when

- [ ] The owner has chosen the numbers
- [ ] Too early is refused without a check, also after a restart and after a power cut right behind a wrong try
- [ ] A right password sets its count back; the lock screen's count never keeps somebody from signing in
- [ ] Both outside harnesses have read it

## Log

- 2026-12-26T12:35Z The owner settled the waits on 2026-12-26 (T1276): "Yes. We can be strict and follow a mac's timing. 8h max sounds reasonable."
  - Three free tries, then 1 minute, 5 minutes, 15 minutes, 1 hour, 3 hours, and 8 hours for each one after that. It never gives up for good. A restart begins the running wait again.
  - This replaces 30 seconds, 1, 5 and 15 minutes.
