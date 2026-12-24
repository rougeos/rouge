---
id: T1181
title: Sonnet 5.6 for the OS area's agents: similar results for less?
status: in-progress
owner: coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T02:55Z
---

## Goal

The owner, 2026-12-23: "Let's give Sonnet 5.6 more of a try for subagents. See if we can get similar results for less."

New agents of the OS area start on Sonnet 5.6. Agents already at work stay on Opus 5.6, because a change of model would lose what they know.

For each piece of work given to Sonnet, the log says what came back: how many readings it took until it was accepted, what the coordinator or the outside readings found, and the tokens it used where they are known.

## Done when

- [ ] At least five pieces of work of different kinds are done by Sonnet 5.6 (a measurement, a repair, a test, a small service, a page of design)
- [ ] Each is set beside a like piece done by Opus 5.6: readings until accepted, faults found, tokens
- [ ] The owner has the result in a few lines, with a recommendation per kind of work

## Log

- 2026-12-24T02:29Z started
- 2026-12-24T02:30Z First piece of work: T276, a measurement and a page of design (what can enforce D413, and what each way breaks). Given to Sonnet 5.6 with the same kind of brief an Opus agent gets.
  - The like piece to set it beside: T1138, done by Opus 5.6 (a measurement of 22 apps and a page, accepted at the first reading).
- 2026-12-24T02:36Z Second piece of work: T1186, a small change to an element, its unit and one image test, with a push and a full run. Given to Sonnet 5.6.
  - The like piece to set it beside: T899 (the same program's first landing), done by Opus 5.6.
- 2026-12-24T02:40Z Third piece of work: T1188 with T1176, two small patches to Flatpak with an image test. Given to Sonnet 5.6.
  - The like piece to set it beside: T783 or T756, Flatpak patches done by Opus 5.6.
- 2026-12-24T02:44Z T1186 came back from Sonnet 5.6 after 6 minutes and 142,000 tokens, with a stop instead of a change: the project's code does not take a computer with only two power modes.
  - Right at the first reading. The coordinator checked it in the project's source, and the agent had built three versions and tried each over fake computers.
  - It also saw that the newer version would have broken setting a mode on some PCs under our unit, which the brief had not asked about.
  - Set beside: T899 by Opus 5.6 went through two outside readings before it landed, but was the whole design, so the two are not equal pieces.
- 2026-12-24T02:49Z Fourth piece of work: T1136, time limits for the start, the sign-in, the sign-out, the restart and the shutdown in the image's tests; first the figures and a page, then code. Given to Sonnet 5.6.
  - The like piece to set it beside: T1117 by Opus 5.6, the same for the account service.
- 2026-12-24T02:55Z T1136's agent and three others are at work on Sonnet 5.6; nothing else has come back yet.
