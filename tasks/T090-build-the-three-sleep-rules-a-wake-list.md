---
id: T090
title: Build the three sleep rules: a wake list, back to sleep after an idle wake, a mark before each sleep (D166)
status: queued
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-25T08:39Z
---

## Goal

The owner adopted three sleep rules on 2026-12-17 (D166; spec 22 section 12.3):

(1) only a short list of devices may wake the machine (keyboard, power button, lid, and the network card only where the user asked for it), every other device loses the right;

(2) a wake that nobody follows up goes back to sleep after a short time, except while an agent that may keep the machine awake is running;

(3) the OS writes a mark to disk before each sleep and clears it after waking, so that a start-up that finds the mark counts a sleep that never came back. Build them.

Rule 3 and rule 1 need nothing from the desktop; rule 2 needs to know about input and about agents, so its first form may cover only the case with no session.

## Done when

- [ ] Rule 3: the mark is written and cleared, and a start-up after a failed sleep records it; tested in a VM in every build
- [ ] Rule 1: after start-up only the listed devices hold the right to wake, per machine profile; checked on the lab desktop with the remote keyboard that woke it
- [ ] Rule 2: a wake with no input returns to sleep after the chosen time; the time and the exceptions written in spec 22
- [ ] Spec 22 says what was built

## Log

- 2026-12-23T11:38Z Coordinator: what rule 2 needs from the desktop was told to the compositor's agent (T764).
  - Idle times are asked for by the session's power part, not fixed in the compositor; the lengths are the owner's to choose.
  - The time starts again at a wake, and only a person's input counts, so that 'no input since the wake for N seconds' can be asked.
  - After a wake with nobody there the screen stays off until input, the lid or the power button
- 2026-12-23T13:56Z Coordinator: rule 2 (a wake that nobody follows goes back to sleep) gets its place: the program os/services/power, which T601 starts with the lights. The compositor's idle notice (T764, on main) gives it what it needs to know about input.
- 2026-12-25T08:39Z A proposal from T379 for rule 3: let the mark also answer 'what did the last sleep use'.
  - The mark holds the time and the battery level (/sys/class/power_supply) before the sleep.
  - After waking, one line 'from, to, level before, level after' is added and the mark cleared; a start that finds the mark records 'never woke'.
  - One oneshot unit around sleep.target, no daemon; kept on the machine's subvolume, so it works without a TPM, with a readable copy in /run for Settings.
  - UPower's history cannot give this: it writes nothing when the level has not changed, so sleep looks like an idle computer.
