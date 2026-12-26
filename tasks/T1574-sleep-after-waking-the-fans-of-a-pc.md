---
id: T1574
title: Sleep: after waking, the fans of a PC stand still
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T01:19Z
parent: T090
---

## Goal

On the test PC every fan stands still after a sleep, until the next restart. The processor then reaches its heat limit under any longer load, slows to about a tenth of its speed, and after a while the computer switches itself off to protect itself. Work that is not saved is lost.

Seen three times in three sleeps on 2026-12-26, with kernel 7.4.0 and the PC's firmware of January 2026: about 2,000 turns a minute before, 0 after. Setting the fans by hand is accepted and does nothing.

With the kernel's switch acpi_x86.sleep_no_lps0, which does not tell the firmware of the sleep, the fans run after waking, and the hardware still reached its deep sleep (8.4 of about 12 seconds).

What is not known: which of the firmware's calls around a sleep does it, what the switch costs in power while asleep, and which other computers are like this.

## Done when

- [ ] It is known which call to the firmware, or its missing counterpart, leaves the fans still, from the kernel's source and trials on the test PC
- [ ] The fans run after every wake on the test PC, and the power it takes while asleep is measured with and without the repair
- [ ] The repair applies to computers that need it, and is on the list of patches for upstream if it is one
- [ ] A check after each wake says it when a computer's fans stand still while it is hot, so that the next such computer is not found by chance

## Log

- 2026-12-26T01:18Z started
- 2026-12-26T01:18Z Started: reading the kernel's s2idle path, the sleep spec, and preparing a trial script for the test PC.
- 2026-12-26T01:19Z Read s2idle.c (7.4 base). The kernel sends Intel and Microsoft _DSM calls according to the PEPD masks; upstream has no later change that touches the calls or their order, and no report of this fault on a Dell desktop was found. Waiting for the ACPI tables.
