---
id: T2204
title: Compositor: the screen is locked before the computer sleeps
status: in-progress
owner: t2204-when-it-locks
area: kit
created: 2026-12-27
updated: 2026-12-27T21:37Z
parent: T1276
---

## Goal

Whoever opens a laptop that was asleep must meet the locked screen, whatever sent it to sleep: the lid, the menu, the power key or the time.

The rule is decided (spec 22, D135, D427) and the way is written: `desktop/compositor/docs/proposals/lock-and-sign-in.md`, section 7 and step 6 of section 12. It is the next step of T1276. The compositor does not listen for a sleep yet.

## Done when

- [ ] Asked to sleep in each state (open, locking, locked, unlocking), the computer wakes with the locked screen, also when a piece of the desktop hangs or the graphics card is slow
- [ ] After waking no frame shows anything of the desktop: a check over many cycles, seen failing first
- [ ] Keys and pointer reach no app from the word that sleep is coming; the sleep is held no longer than the login service allows, and a sleep that was called off leaves no still picture
- [ ] On a laptop: lid closed, and with a monitor and the charger connected, one of them pulled out (D427)

## Log

- 2026-12-27T21:30Z assigned: t2204-when-it-locks
- 2026-12-27T21:30Z started
- 2026-12-27T21:32Z Read the design, the lock, the login service's thread and the check. Missing for step 6: the word that sleep is coming, the line held on sleep, the stop of drawing, and the wait for that line before an unlock. The plan went to kit-coordinator.
- 2026-12-27T21:32Z Plan sent to kit-coordinator; waiting for the answer before any code. One open question: whether a session that was started open (test images) locks at a sleep.
- 2026-12-27T21:37Z Built on kit/t2204-lock-at-sleep (fa0e1af08), with a new check step lock_sleep. Accepted answer B: a session started open locks at a sleep where the password can be checked. Base image tests: none starts a session open and lets the machine sleep. First hosted run gh-52175184045 is going (build, the lock steps, unit tests, clippy).
