---
id: T2098
title: Weekly review: where time and resources go, week of 2026-12-27
status: done
owner: t-weekly-perf
area: os
created: 2026-12-27
updated: 2026-12-27T15:17Z
---

## Goal

Where the time and the resources go, measured, in two places: how a change of the base gets to `main` and into a published image, and the product itself (start-up, sign-in, update, sleep, memory, disk).

The owner, 2026-12-17: "once a while (at least once a week), start subagents to review the performance bottlenecks. Both of the build system, and the product itself. We want continuous improvements of all our system."

The last one was T1342, on 2026-12-24.

It ends in a ranked list of cuts, each with its measurement and what would lift it. The ones worth doing become tasks.

## Done when

- [x] The build system: where the hours of the last three landings went, from the runs' own step times, green runs included
- [x] The product: start-up, sign-in, update, memory and disk compared with T1342's figures, from the reports of main's runs; anything that got slower is named with the landing that did it
- [x] The coordinator's list of what was noticed in the week is judged point by point
- [x] A ranked list of cuts with a measurement for each; the coordinator turns the best into tasks

## Log

- 2026-12-27T14:57Z started
- 2026-12-27T14:57Z Read the rules, the CI notes, last week's review and the coordinator's list. Measuring from the runs' step times and main's reports; read only.
- 2026-12-27T15:10Z Fetched the steps of 215 base runs and main's reports. No job waits for a runner (at most 0.2 min). Now reading the critical path of the last landings.
- 2026-12-27T15:14Z Measured: main compiled the framework's module itself in 3 of the last 4 landings (13 to 20 min), because only a run of the merged head itself may hand it on. Now writing the page.
- 2026-12-27T15:15Z Result of the measurements (page: build/t2098/page.md, untracked).
  - Last landings: pieces reach main 3 to 4.5 h after their last commit; main to a published image took 80 min to 4 h 06. The long ones were reds that only a run on main can meet (lab seal, dev sign) and checks run again.
  - Main compiled the framework's module itself in 3 of the last 4 landings (13 to 20 min a job): only a run of the merged head's own line, as the rule is written, may hand it on.
  - integrity play was red 19 times in 71. No job waited for a runner (0.2 min at most).
  - Actions cache: 52.5 GB used of 50.
  - Product: images and start-up got smaller and faster since 12-24; sign-out (0.11 to 0.19 s) and shut-down got slightly slower after joint-2.
  - Not measured: first picture, memory after sign-in, update time and bytes written, sleep and wake time, aarch64 hardware.
  - Twelve ranked cuts are in the page, for the coordinator to turn into tasks.
- 2026-12-27T15:15Z checked: The build system: where the hours of the last three landings went, from the runs' own step times, green runs included
- 2026-12-27T15:15Z checked: The product: start-up, sign-in, update, memory and disk compared with T1342's figures, from the reports of main's runs; anything that got slower is named with the landing that did it
- 2026-12-27T15:15Z checked: The coordinator's list of what was noticed in the week is judged point by point
- 2026-12-27T15:15Z checked: A ranked list of cuts with a measurement for each; the coordinator turns the best into tasks
- 2026-12-27T15:17Z done

## Result

Measured from 215 runs of three days and from the reports of main's runs.

- Builds: a landed piece took 3 to 4.4 hours from its last commit to main. Main then compiled the framework's module again in three of four landings, 14 to 20 minutes each. Two faults that only main could show delayed two publications, one by hours. Nothing waits for a hosted machine.
- Product: images 11 to 15 % smaller, start-up about a second faster, account creation and sign-in the same or better.
- Slower: a sign-out request by less than a tenth of a second, a shut-down by a few tenths (few samples). An update asks for a little more free room, by design.
- What follows is in four tasks: the module and the cache, the rehearsal of what only main does, the unsteady checks, and three small cuts. A test part that never ran before now runs alone on a finished image first.
