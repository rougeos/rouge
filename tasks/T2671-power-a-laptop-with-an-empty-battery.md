---
id: T2671
title: Power: a laptop with an empty battery turns itself off cleanly, also asleep
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T04:58Z
parent: T086
---

## Goal

A laptop whose battery runs empty turns itself off cleanly, also when it is asleep (promise P6 of spec 22).

Today nothing of ours does that: the computer runs until the battery is empty and then stops at once. What was not saved is lost, and the disk is cut off in the middle of its work.

It is needed whether or not hibernation comes, and it is the first step of it.

## Done when

- [ ] Awake, a computer on battery is turned off cleanly before the battery is empty, after the person was told in time; seen with a virtual battery
- [ ] Asleep, it wakes before that point, and turns itself off cleanly without showing anything to whoever opens it
- [ ] Plugging in the charger at any point before stops it
- [ ] Agreed with the desktop: who warns, at which charge, in which words

## Log

- 2026-12-30T00:26Z started
- 2026-12-30T00:55Z Branch base/empty-battery: the idle sleep guard turns the computer off at an empty battery and wakes by the clock during sleep; unit tests green and seen red; trial in a virtual machine running
- 2026-12-30T01:44Z Done on the branch, awake and asleep: unit tests and the virtual-machine test EB1 pass on a hosted runner, and EB1 fails on the image without the change. Left: the screen stays lit at a wake (the desktop's), no snapshot before, not tried on a laptop
- 2026-12-30T01:45Z Coordinator: read whole. A computer whose battery is nearly empty turns itself off cleanly, awake or asleep; seen in a virtual machine with a made-up battery.
  - Being repaired: a laptop with two batteries, and the lid opened just as it wakes to look.
  - The limits (warn at 10 %, off at 3 %, at 5 % out of a sleep) are our first proposal.
  - Left: the screen may light up at such a wake, and it has not been tried on a real laptop. Then both outside readings; meant for image 32.
- 2026-12-30T02:20Z Review points repaired, and a wake by the clock is now said for the desktop (with T2683); cargo tests and EB1 pass on a hosted runner
- 2026-12-30T02:23Z The review points on the battery rule are repaired and the test passes in a virtual machine. Two outside readings are under way.
- 2026-12-30T03:03Z Review points repaired; cargo tests and EB1 pass on a hosted runner
- 2026-12-30T03:03Z Ready for image 32: the points of both outside readings are repaired, read and accepted, and the test in a virtual machine passes.
  - Before every sleep on battery the clock's alarm is set and the lid is read. No single wrong reading turns a computer off.
  - Left: the screen stays dark at a wake by the clock (T2683, the desktop's), and a real laptop.
- 2026-12-30T03:19Z Built and accepted; it waits for image 32, the one after next.
- 2026-12-30T04:58Z assigned: os-coordinator
- 2026-12-30T04:58Z Finished as far as it goes now. Nobody works on it; it waits for the image after the M1 laptop's needs (specs/os-plan.md).
