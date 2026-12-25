---
id: T090
title: Build the three sleep rules: a wake list, back to sleep after an idle wake, a mark before each sleep (D166)
status: in-progress
owner: t090-sleep
area: os
created: 2026-12-17
updated: 2026-12-25T12:25Z
---

## Goal

The owner adopted three sleep rules on 2026-12-17 (D166; spec 22 section 12.3):

(1) only a short list of devices may wake the machine (keyboard, power button, lid, and the network card only where the user asked for it), every other device loses the right;

(2) a wake that nobody follows up goes back to sleep after a short time, except while an agent that may keep the machine awake is running;

(3) the OS writes a mark to disk before each sleep and clears it after waking, so that a start-up that finds the mark counts a sleep that never came back. Build them.

Rule 3 and rule 1 need nothing from the desktop; rule 2 needs to know about input and about agents, so its first form may cover only the case with no session.

## Done when

- [x] Rule 3: the mark is written and cleared, and a start-up after a failed sleep records it; tested in a VM in every build
- [ ] Rule 1: after start-up only the listed devices hold the right to wake, per machine profile; checked on the lab desktop with the remote keyboard that woke it
- [ ] Rule 2: a wake with no input returns to sleep after the chosen time; the time and the exceptions written in spec 22
- [x] Spec 22 says what was built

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
- 2026-12-25T08:57Z assigned: t090-sleep
- 2026-12-25T08:57Z Rules 1 and 3 are started (OS coordinator, 2026-12-25): the list of what may wake a computer, and the mark before each sleep, which also says what the sleep used. A short design comes first. Rule 2 follows on its own.
- 2026-12-25T08:58Z started
- 2026-12-25T09:00Z Design of rules 1 and 3 written; waiting for the coordinator's answer. Found: a USB receiver that is keyboard and mouse keeps the right under rule 1.
- 2026-12-25T09:01Z The design is accepted (OS coordinator, 2026-12-25), and is being built. It is a short script around each sleep, a rules file for the devices, and no program that stays running.
  - The record says when a computer slept, how it ended (woke, refused, never came back), the battery's level before and after, and what woke it. It lies in the machine's encrypted area.
  - Network cards and touchpads lose the right to wake. A keyboard, the power button, the lid, the clock and the power supply keep it.
  - The right belongs to a whole USB device. A receiver that serves a keyboard and a mouse keeps it for both. The lab's remote keyboard is such a device, so the wake that led to these rules is covered by rule 2 and not by rule 1.
  - A Bluetooth keyboard does not wake a computer today, and does not with this. A task of its own, later.
- 2026-12-25T09:10Z Design accepted; building rules 1 and 3. Bluetooth keyboards do not wake the computer: not changed now, a later task.
- 2026-12-25T09:27Z Rules 1 and 3 built on base/sleep-rules (not pushed). Tried in an aarch64 VM: wake, refused sleep, killed during a sleep, start without the area.
  - The unit's time over 21 sleeps: before median 42 ms, worst 65 ms; after median 59 ms, worst 74 ms.
  - Not run: the build of the element, integrity test SR1 (x86_64, CI), real hardware.
- 2026-12-25T09:39Z Review's four points done and pushed: e062b714c, run 51764175284 ([lint] [integrity:tamper-1]).
  - The address lost in the aarch64 VM: reproduced with sleeps 0.3 to 2 s apart; 16 sleeps 7 s apart kept it.
- 2026-12-25T10:21Z First run red on SR1: its sleeps used rtcwake, which does not go through systemd; its no-TPM start spent 4 minutes in the firmware's network boot; no QEMU card can wake. Test fixed: 53a64fdf4, run 51769601175.
- 2026-12-25T10:49Z Run 51769601175 green (53a64fdf4): SR1 passes in 152 s; tamper-1 took 13.8 min. Ready for the coordinator.
- 2026-12-25T11:42Z The record of each sleep and the list of what may wake the computer are finished: their test SR1 is green (51769601175). They are on the combined branch (T1549), whose full run is going, and land with it. After that: read on the test PC, then the third rule, back to sleep after a wake that nobody follows.
- 2026-12-25T11:55Z checked: Rule 3: the mark is written and cleared, and a start-up after a failed sleep records it; tested in a VM in every build
- 2026-12-25T12:25Z checked: Spec 22 says what was built
- 2026-12-25T12:25Z Rules 1 and 3 are on main. Left: rule 1 seen on the test PC, and rule 2, back to sleep after a wake that nobody follows.
