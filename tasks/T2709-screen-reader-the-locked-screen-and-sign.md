---
id: T2709
title: Screen reader: the locked screen and sign-in say what is on them, and sign-in remembers
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T05:56Z
parent: T2603
---

## Goal

With the reader on, the locked screen and sign-in say what is on them: whose password is asked, messages, a wait, Caps Lock. Typing a password is heard only as the plan allows, never a letter.

These are pieces 3 and 4 of kit/docs/proposals/speech-before-sign-in.md. The voice and its line are on main; nothing sends it the screen's words yet.

Sign-in also remembers that the reader was on, so that it speaks by itself after a restart (the owner on T2603, 2026-12-30).

## Done when

- [ ] Each moment in the table of the plan is said at the lock and at sign-in, in the language of the screen, and a new sentence cuts off the old one
- [ ] The plan's list of secrets holds: a marker typed or shown is in nothing that the voice was told and in no log line, at the lock the length of a password neither
- [ ] After a restart sign-in has the reader as it was last left, and a computer on which it was never on stays silent
- [ ] Read by both outside harnesses

## Log

- 2026-12-30T03:36Z started
- 2026-12-30T03:38Z Agreed with the base: the bit that sign-in remembers is kept by the account service, one yes or no of the computer's with nobody's name. The last press of the keys counts, wherever it was made, told at that moment.
  - It is read from a file under /run that is there before the first picture; no file means off. Told by a method that takes on or off. Path and method come from the base (T2712).
- 2026-12-30T03:46Z Built on kit/t2709-screen-speaks: say on the lock's line, typing marks, the cover's name under a hung program, the reader kept for sign-in (read from a file named by the environment; told by a stand-in until the account service has its method). Hosted checks next.
- 2026-12-30T04:23Z Handing over to a fresh agent: head abe55a74f4, hosted gh-52675658727 still running (unit, clippy, the new step and the lock and voice steps). The secret checks are written and not yet seen red; workflows and outside review still to do.
- 2026-12-30T04:58Z Built the remembered choice against the base's interface (sign-in and first setup on their own connection, a person's session on the lock's line); repaired the clippy error and step expectations; merged kit/joint-79; head c01b86d944. Hosted checks running.
- 2026-12-30T05:56Z Desktop run 52689106896 green on arm64 and x86_64 (head 6dde90a7cb). All 16 put-back faults seen red. Kit run 52685513222: arm64 green, x86_64 still running.
