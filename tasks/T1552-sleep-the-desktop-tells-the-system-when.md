---
id: T1552
title: Sleep: the desktop tells the system when nobody is there
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-26T13:44Z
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
- 2026-12-26T13:44Z The form of the file, from the OS (T090, D430). It is one number and not two times, so the desktop never has to ask about the charger.
  - /run/rouge/sleep/idle-after, one line: a whole number of seconds, or the word never. Everyone may read it. It is replaced as a whole.
  - The number is how long without input until the session says idle. The login service's own two minutes are taken off already: 480 on battery, 1680 plugged in, as long as nothing else is set.
  - When the charger is plugged in or pulled out, or the setting changes, the OS writes the new number. A change starts the wait again.
  - never: the session does not say idle for want of input. After a wake it still says in use, and at once idle, so that the two minutes count (D430).
  - No file, or something else in it: as never, with one line in the log.
  - Test images say never.
- 2026-12-26T13:44Z The base system's half is settled: a file says after how many seconds without input the desktop reports that nobody is there, or never. The desktop counts from the last input, or from the end of what kept the screen on. Built after the lock with the password is on main.
