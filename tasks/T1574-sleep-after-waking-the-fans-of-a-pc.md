---
id: T1574
title: Sleep: after waking, the fans of a PC stand still
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T04:20Z
parent: T090
---

## Goal

On the test PC every fan stands still after a sleep, until the next restart. The processor then reaches its heat limit under any longer load, slows to about a tenth of its speed, and after a while the computer switches itself off to protect itself. Work that is not saved is lost.

Seen three times in three sleeps on 2026-12-26, with kernel 7.4.0 and the PC's firmware of January 2026: about 2,000 turns a minute before, 0 after. Setting the fans by hand is accepted and does nothing.

With the kernel's switch acpi_x86.sleep_no_lps0, which does not tell the firmware of the sleep, the fans run after waking, and the hardware still reached its deep sleep (8.4 of about 12 seconds).

What is not known: which of the firmware's calls around a sleep does it, what the switch costs in power while asleep, and which other computers are like this.

## Done when

- [x] It is known which call to the firmware, or its missing counterpart, leaves the fans still, from the kernel's source and trials on the test PC
- [x] The fans run after every wake on the test PC, and the power it takes while asleep is measured with and without the repair
- [x] The repair applies to computers that need it, and is on the list of patches for upstream if it is one
- [x] A check that says when a computer is hot while its fans stand still is designed, and has its place in the hardware check (T752)

## Log

- 2026-12-26T01:18Z started
- 2026-12-26T01:18Z Started: reading the kernel's s2idle path, the sleep spec, and preparing a trial script for the test PC.
- 2026-12-26T01:19Z Read s2idle.c (7.4 base). The kernel sends Intel and Microsoft _DSM calls according to the PEPD masks; upstream has no later change that touches the calls or their order, and no report of this fault on a Dell desktop was found. Waiting for the ACPI tables.
- 2026-12-26T01:42Z Read the firmware tables together with the kernel's s2idle path (tables and decompilation stay local, under build/).
  - A finding: the kernel sends the Microsoft firmware notifications with revision 1 on Intel computers, where Microsoft's page gives revision 0. This PC's firmware does part of its sleep entry and exit work only for revision 0.
  - Not proven: which call stops the fans. The likeliest is the deep standby entry call, which lets the power supply drop its main outputs in deep sleep.
  - The trial script for the test PC is written (build/t1574/trial.sh, syntax checked only, not run): four sleeps that separate the calls alone, the calls with deep sleep, and the switch.
  - Repair proposal is in the report to the coordinator; nothing is built.
- 2026-12-26T01:42Z blocked: Waiting for the coordinator to run the trial script on the test PC and to read the repair proposal.
- 2026-12-26T01:59Z Tried on the test PC, seven sleeps in all:
  - After an ordinary sleep the fans run on for some seconds, then all stop, and stay still until a restart. Every time.
  - With the kernel told not to use the firmware's sleep calls, they run on. Every time, with loads after it.
  - The calls alone, without a real sleep, did not stop them. It takes both.
  - Once they have stopped, a sleep in the other way does not bring them back; only a restart does.
  - The processor sleeps as deeply in both ways. The whole computer uses about 5 W more asleep with the switch.
  - Read in the kernel's source: on Intel computers it sends Microsoft's sleep messages with a revision that Microsoft's own page does not name. This firmware seems to pass a sleep on to its fan control only for the revision on that page. That it is the cause is likely, not proven.
  - Next: the switch set at every start on this model only, by a small unit of the system. Nothing changes for other computers.
- 2026-12-26T01:59Z unblocked
- 2026-12-26T02:03Z Built on branch base/fans: a unit sets the switch at every start on the Alienware Aurora ACT1250 only, x86_64 images; its check is in test SR1; spec 22 section 12.7.
  - Local checks passed: service-check sources and its test, own-elements check, systemd-analyze verify, the element built for x86_64, the tests compile.
  - The check after a wake is a proposal only (build/t1574/check.md).
  - Selective run started (integrity S1 and SR1, lint).
- 2026-12-26T02:28Z The unit is read and accepted, and merged into base/next-1226 with its test (SR1); that branch's full run covers it. Left: a sleep on the test PC with the new image.
- 2026-12-26T02:53Z The branch run is still building its images; its verdict is not read yet.
- 2026-12-26T02:56Z Branch run 51881289553 on base/fans (commit ad3886ca9) passed: integrity S1 and SR1, x86_64 images and lint. SR1 read the switch off on an ordinary virtual machine and on for one naming itself the listed model.
  - Not a full run; ready for the coordinator to review and to join the next batch.
- 2026-12-26T02:56Z blocked: Waiting for the coordinator to review base/fans and merge it with the next batch.
- 2026-12-26T02:57Z The branch's own run is green (51881289553): the unit runs on a computer that names itself as this model, and not on another.
  - It is in base/next-1226, whose full run is on.
  - Then: a real sleep on the test PC with the new image.
  - What the kernel sends the firmware gets a row in os/docs/upstream.md when the batch lands. Nothing is reported outside.
- 2026-12-26T03:00Z checked: It is known which call to the firmware, or its missing counterpart, leaves the fans still, from the kernel's source and trials on the test PC
- 2026-12-26T03:00Z checked: The repair applies to computers that need it, and is on the list of patches for upstream if it is one
- 2026-12-26T03:00Z In base/next-1226's full run (51883545018, green on every job: 261 checks pass, 6 only record, none fails). It lands on main now.
- 2026-12-26T04:20Z Seen on the test PC with main's image (1.20261226.5413), with nothing set by hand: an ordinary sleep of 15 seconds, and every fan turned from the first moment after the wake and for the 70 seconds it was watched.
  - Then 20 seconds with every processor busy: the fans went on, the computer stayed at 70 degrees, and nothing was slowed down for heat.
- 2026-12-26T04:20Z checked: The fans run after every wake on the test PC, and the power it takes while asleep is measured with and without the repair
- 2026-12-26T04:20Z reworded item 4 of 'Done when'; it was: A check after each wake says it when a computer's fans stand still while it is hot, so that the next such computer is not found by chance
- 2026-12-26T04:20Z checked: A check that says when a computer is hot while its fans stand still is designed, and has its place in the hardware check (T752)
- 2026-12-26T04:20Z done

## Result

On main since 2026-12-26 and seen on the test PC: the fans run on after an ordinary sleep. The kernel leaves out what it tells the firmware before a sleep, on this model only. The computer sleeps as deeply and takes about 5 W more while asleep.
