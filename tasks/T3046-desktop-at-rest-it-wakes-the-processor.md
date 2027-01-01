---
id: T3046
title: Desktop: at rest it wakes the processor only for a change
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T12:04Z
parent: T2274
---

## Goal

With nobody at the computer, our desktop wakes the processor several times a second. That costs battery on every laptop.

Measured by the Mac and OS coordinators on 2027-01-01 with image 39, on the M1 Air and the test PC alike, per minute at complete rest:
- kit-system session: about 250
- each of the desktop's own Node programs: about 294 on the PC (five of them), as if from a timer of 200 ms
- kit-system power: three at once; each asks the power service six things at every signal, and the service itself wakes 263 times
- the sign-in screen's program goes on behind a signed-in session: about 40

Found in the source so far: the system menu in the bar watches the list of unfinished work all the time, and while it is watched that list is read every second.

## Done when

- [ ] The cause of each of the four is known, with a measurement
- [ ] At rest the desktop's programs and helpers wake only for something that changed: each under 10 a minute, or the reason is written down
- [ ] A check counts the wakes of the desktop at rest and was red before
- [ ] Measured again on the M1 Air and the test PC
