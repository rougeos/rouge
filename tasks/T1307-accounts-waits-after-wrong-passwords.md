---
id: T1307
title: Accounts: waits after wrong passwords
status: done
owner: t1317-leader
area: os
created: 2026-12-24
updated: 2026-12-26T20:38Z
parent: T1276
---

## Goal

Somebody who guesses passwords has to wait longer and longer, and never for ever.

One count for each account, for signing in and for the lock screen together, kept in the machine's own area. So a restart gives no new tries. A count is written before the answer is given, so that cutting the power saves no try.

The waits are the owner's (2026-12-26, T1276): "Yes. We can be strict and follow a mac's timing. 8h max sounds reasonable." Three free tries, then 1, 5 and 15 minutes, 1, 3 and 8 hours, and 8 hours for each one after that.

The recovery key is looked at while a wait runs, too: whoever holds it does not wait. It cannot be guessed, so a wrong one is not counted. Such checks go one at a time, as every check.

## Done when

- [x] The owner has chosen the numbers
- [x] Too early is refused without a check, also after a restart and after a power cut right behind a wrong try
- [x] A right password or recovery key sets the count back; only the compositor and the sign-in screen can add to it, so nobody shuts a person out from elsewhere
- [x] Both outside harnesses have read it

## Log

- 2026-12-26T12:35Z The owner settled the waits on 2026-12-26 (T1276): "Yes. We can be strict and follow a mac's timing. 8h max sounds reasonable."
  - Three free tries, then 1 minute, 5 minutes, 15 minutes, 1 hour, 3 hours, and 8 hours for each one after that. It never gives up for good. A restart begins the running wait again.
  - This replaces 30 seconds, 1, 5 and 15 minutes.
- 2026-12-26T12:45Z reworded the goal; it was:
  - Somebody who guesses passwords has to wait longer and longer, and never for ever.
  - Two counts for each account, one for signing in and one for the lock screen, kept in the machine's own area. A count is written before the answer is given, so that cutting the power saves no try.
  - The numbers are the owner's: question 2 of desktop/compositor/docs/proposals/lock-and-sign-in.md, and question 4 of spec 26 section 15. It has to be there before a real person uses the sign-in screen.
- 2026-12-26T12:46Z reworded item 3 of 'Done when'; it was: A right password sets its count back; the lock screen's count never keeps somebody from signing in
- 2026-12-26T12:46Z checked: The owner has chosen the numbers
- 2026-12-26T12:46Z One count instead of two, on the desktop's proposal: the owner was told "Restarting gives no new tries", and with two counts a restart would give three.
  - The recovery key is tried also during a wait, on its proposal. Both outside readers look at that part.
- 2026-12-26T15:27Z OS coordinator: one measurement more for this piece: how long the lock screen waits for its connection while another program connects to the same socket again and again.
- 2026-12-26T15:36Z started
- 2026-12-26T15:36Z Started on a work branch: the count, its waits and unit tests first, then the image tests and the measurement.
- 2026-12-26T15:36Z assigned: t1317-leader
- 2026-12-26T15:47Z The count, its waits and their unit tests are written. Image tests for the lock screen and the sign-in screen are running in a local VM.
- 2026-12-26T16:06Z Committed on the work branch base/wrong-tries, not pushed.
  - Unit tests (count, check, sign-in, account modules) pass; the lock screen's image checks and the sign-in screen's phases pass in a local VM.
  - Waiting for the coordinator's readings.
- 2026-12-26T16:06Z blocked: Built and tested on the work branch; waiting for the OS coordinator's answers to the proposals and for the two outside readings.
- 2026-12-26T16:08Z unblocked
- 2026-12-26T16:08Z Read and accepted by the coordinator; a few follow-ups asked for, started.
- 2026-12-26T16:18Z Both outside readings are in; working through the coordinator's list.
- 2026-12-26T16:44Z The coordinator's list is in, in two further commits on the work branch, not pushed.
  - The whole cargo test passes (root-only tests stay ignored); the lock screen's checks, WT1 to WT3 and the sign-in screen's phases pass in a local VM, one flood check only when the Mac is less loaded.
- 2026-12-26T16:44Z blocked: The follow-ups are committed; waiting for the OS coordinator to read them.
- 2026-12-26T16:45Z Both commits (cd349bc5d, 962cad65b) are read and accepted by the OS coordinator. Next: the third joint branch, with its checks run in an image for the first time.
- 2026-12-26T18:14Z blocked: Finished and accepted. In the joint branch, whose full run is under way (51987783958); closes when that lands.
- 2026-12-26T19:21Z The joint branch's full run is read (51989069045): 316 results, 306 pass, 6 recorded, 4 red, all four in the desktop's test group and all for the checks' own expectations: the sign-in screen's password field, and windows that now come back after a sign-out. The checks are changed to look for exactly that; their group runs once more, then the branch lands.
- 2026-12-26T20:38Z checked: Too early is refused without a check, also after a restart and after a power cut right behind a wrong try
- 2026-12-26T20:38Z checked: A right password or recovery key sets the count back; only the compositor and the sign-in screen can add to it, so nobody shuts a person out from elsewhere
- 2026-12-26T20:38Z checked: Both outside harnesses have read it
- 2026-12-26T20:38Z done

## Result

On main with the second joint branch. Its full run: 316 results, and the four that were red (our own checks of the new desktop) are green since.

Three free tries, then 1, 5 and 15 minutes, 1, 3 and 8 hours. One count for each account, also after a restart and a power cut.
