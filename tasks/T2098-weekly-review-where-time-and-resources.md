---
id: T2098
title: Weekly review: where time and resources go, week of 2026-12-27
status: in-progress
owner: t-weekly-perf
area: os
created: 2026-12-27
updated: 2026-12-27T15:10Z
---

## Goal

Where the time and the resources go, measured, in two places: how a change of the base gets to `main` and into a published image, and the product itself (start-up, sign-in, update, sleep, memory, disk).

The owner, 2026-12-17: "once a while (at least once a week), start subagents to review the performance bottlenecks. Both of the build system, and the product itself. We want continuous improvements of all our system."

The last one was T1342, on 2026-12-24.

It ends in a ranked list of cuts, each with its measurement and what would lift it. The ones worth doing become tasks.

## Done when

- [ ] The build system: where the hours of the last three landings went, from the runs' own step times, green runs included
- [ ] The product: start-up, sign-in, update, memory and disk compared with T1342's figures, from the reports of main's runs; anything that got slower is named with the landing that did it
- [ ] The coordinator's list of what was noticed in the week is judged point by point
- [ ] A ranked list of cuts with a measurement for each; the coordinator turns the best into tasks

## Log

- 2026-12-27T14:57Z started
- 2026-12-27T14:57Z Read the rules, the CI notes, last week's review and the coordinator's list. Measuring from the runs' step times and main's reports; read only.
- 2026-12-27T15:10Z Fetched the steps of 215 base runs and main's reports. No job waits for a runner (at most 0.2 min). Now reading the critical path of the last landings.
