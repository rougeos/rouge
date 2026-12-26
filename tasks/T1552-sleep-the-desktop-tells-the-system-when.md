---
id: T1552
title: Sleep: the desktop tells the system when nobody is there
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-25T13:55Z
parent: T090
---

## Goal

The desktop tells the login service when nobody is there, so that an unused computer can go to sleep by itself, and go back to sleep after a wake that nobody follows (T090, rule 2).

The compositor is the one that can say it. It sees the input, it runs at the sign-in screen and behind the lock, and it says "in use" when it starts. A helper program that died after saying "idle" would put a computer to sleep that someone uses.

The OS does the rest: the login service's settings, the two times in a file the compositor reads, a guard for text consoles and remote sign-ins, and the word in the sleep record.

The times wait for the owner's answer in T090. The mechanism does not depend on them.

## Done when

- [ ] The compositor sets logind's idle hint on its own session: idle after the time it is given without input, in use at the first input, and in use when it starts
- [ ] What keeps the screen on, as a film does, also keeps the session in use
- [ ] After a wake it says in use and at once idle again, so that the wait begins at the wake
- [ ] A compositor that stops or hangs never leaves the session marked idle while someone uses it; the way is agreed with the OS

## Log

- 2026-12-25T13:55Z Agreed with the desktop's coordinator:
  - It comes after step 3 of T426, on the same connection to the login service.
  - What counts is: nobody is there, and nothing keeps the screen on. So a film never lets the computer sleep.
  - A compositor that hangs cannot take its word back. The proposal is the watchdog of its unit: it is ended and started again, and says in use. No second program. Settled when step 3 is on main.
