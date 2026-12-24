---
id: T1495
title: Start: everything waits while the graphics driver wakes the card
status: done
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T23:40Z
parent: T1342
---

## Goal

On a computer with an Nvidia card there is a stretch in the middle of every start in which everything stands still: the bus, the login service, the network and the machine's area.

What is known (T1342, tried on the test PC on 2026-12-24):
- The graphics driver wakes the card in the background. Until that has ended, the kernel lets no other module finish loading: that is its rule for work in the background at the start.
- A small module that is loaded meanwhile waits until the driver is done. With the kernel's own switch for it (module.async_probe) it loads in 6 ms.
- Programs, files, mounts and the disk are not held up. So whatever waits, waits for a module.

Not known yet: which module the service manager itself waits for, since the bus waits as well and loads none.

## Done when

- [x] A record of a real start on the test PC says who waits for which module
- [x] The start on the test PC is shorter by that stretch, read in three starts before and three after
- [x] The change is the smallest that does it: the few modules named, or the kernel's switch for all, with the reason written where it is set

## Log

- 2026-12-24T19:54Z The recorder is written and tried on the test PC, on branch base/start-second (not pushed yet: it waits until main has saved the new kernel).
  - The journal of today's start already narrows it: the service manager itself stands still, between the end of one unit and its message to the audit system. So everything that needs it waits as well, the bus and the login service first.
  - A module's own load is not held by the service manager, so it must want something that a program waiting for a module holds. The record will name it.
- 2026-12-24T19:54Z reworded the title; it was: Start: a stretch in which everything waits for the graphics driver
- 2026-12-24T19:54Z reworded the goal; it was:
  - On a computer with an Nvidia card, everything stands still for a while in the middle of every start: the bus, the login service, the network and the machine's area.
  - What is known (T1342, tried on the test PC on 2026-12-24):
  - The graphics driver wakes the card in the background. Until that has ended, the kernel lets no other module finish loading: that is its rule for work in the background at the start.
  - A small module that is loaded meanwhile waits until the driver is done. With the kernel's own switch for it (module.async_probe) it loads in 6 ms.
  - Programs, files, mounts and the disk are not held up. So whatever waits, waits for a module.
  - Not known yet: which module the service manager itself waits for, since the bus waits as well and loads none.
- 2026-12-24T19:54Z reworded item 2 of 'Done when'; it was: The start on the test PC is shorter by that stretch, read in three starts before and three after
- 2026-12-24T20:38Z started
- 2026-12-24T20:38Z The recorder is on base/start-second, and run 51663091605 makes the test PC's image from it (started by hand, without the long tests). Then: three starts as they are and three with the kernel's switch, each recorded, and the smallest change that ends the wait.
- 2026-12-24T21:34Z Found on the test PC: what the system manager waits for is the console, not the card.
  - While the card's driver starts, it holds the kernel's console lock. Everything that opens the console or a text terminal stands still meanwhile.
  - The system manager opens the console for each status line it prints. The log service, the sign-in service and the boot splash program wait at the same place.
  - The boot splash program (Plymouth) is what turns the status lines on. We show no splash, so it does nothing for a person.
  - Being tried now, in small steps: no Plymouth; status lines only when something fails or takes long; none of our own units writing to the console.
- 2026-12-24T21:55Z The cause has three parts, one behind the other, and all three are taken away in the change now in its full run (branch base/start-second).
  - The console: the graphics driver holds the kernel's console lock while it starts the card. The service manager's status lines, five of our units and the spare text logins all opened the console. The boot splash program, which showed nothing, turned the status lines on; it leaves the image.
  - One module, dm_crypt, waited for every driver's work in the background. It is named to load without that; the switch for all modules gives the same.
  - A text prompt makes the service manager look up the active console, which takes the same lock. The prompts now come after the account service.
  - Tried on the test PC as settings laid over a test image, three starts of each step: the stretch is gone only when all three are away. The reading with the built image follows.
  - Test S1 checks all of it, and service-check refuses a unit of ours that writes to the console.
- 2026-12-24T21:55Z checked: A record of a real start on the test PC says who waits for which module
- 2026-12-24T22:40Z The account service's root tests were red on this branch (run 51673868644) in one test, and not because of it: the branch does not touch that code.
  - The test writes 3 GiB, cuts a sign-out short on purpose and allows 30 s. It took 33.0 s, 32.2 of them the runner's disk finishing the writes. The job runs once more; the limit is repaired with T1482, in the same file.
  - An image for the test PC is only built by a run started by hand. It is started when this branch's run has ended, since it would cancel it.
- 2026-12-24T22:51Z The full run (51673868728) is red in one check of the starts' times, and the start is not slower.
  - The first start after an install took 24.1 s in all; seven other runs had 19.0 to 24.4 s.
  - That start also makes the test account and has a limit of its own. The test knows it by a line on the console, which this branch had silenced with the others. The line now goes through the kernel's log, which never waits for the console's lock (read in the kernel's source).
  - Repaired on the branch, not pushed yet: two jobs of the run are still going. Then one run by hand does both: the tests again, and the image for the test PC.
- 2026-12-24T22:53Z Counted over the whole of run 51673868728: 244 pass, 6 recorded, 1 fail (the one above).
  - The repair is pushed (9e0f48352). One run by hand, 51681646874, runs the update and integrity tests again and makes the image for the test PC.
- 2026-12-24T23:40Z checked: The start on the test PC is shorter by that stretch, read in three starts before and three after
- 2026-12-24T23:40Z checked: The change is the smallest that does it: the few modules named, or the kernel's switch for all, with the reason written where it is set
- 2026-12-24T23:40Z The run by hand (51681646874) is green: 104 pass, 4 recorded, the check of the starts' times too. Its image is on the test PC: one start after the update and three more, all alike within 0.03 s, and the stretch is gone. Nothing failed in any of them.
- 2026-12-24T23:40Z done

## Result

Nothing in a start waits for the graphics card any more: the boot splash program is out of the image, our units write to the journal only, and the one module that waited for all drivers no longer does. Read on the test PC with the image as built. A check in every full run keeps it so.
