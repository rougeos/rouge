---
id: T389
title: Weekly review of performance bottlenecks, the desktop part: the build system and the product (first one)
status: in-progress
owner: performance review agent
area: kit
created: 2026-12-22
updated: 2026-12-22T03:26Z
---

## Goal

The desktop part's first weekly review of performance bottlenecks (a standing duty of a coordinator; the owner, 2026-12-17:

"once a while (at least once a week), start subagents to review the performance bottlenecks. Both of the build system, and the product itself. We want continuous improvements of all our system."

Two places are measured, not guessed.

The build system:
- how long a change of the framework or the compositor waits for its verdict (queue, build, each check), from the step times of recent runs, green ones included;
- what is built or checked that need not be, what the caches hold and miss, what queues behind the organization's job limit.

The product itself:
- the start of an app (process to first frame), frames while scrolling a long list and during a window animation, input delay, memory of an app and of a shell piece;
- on Linux through the framework's own benches and inspect interface; nothing is measured on the owner's own Mac but off-screen renders.

The review changes nothing. It ends in a ranked list of cuts, each with its measurement and an estimate of the gain; the coordinator decides which become tasks.

## Done when

- [ ] What was measured is written down, with the figures and how each was taken (a review that finds nothing says what it measured).
- [ ] A ranked list of cuts for the build system and for the product, each with its measurement, its cost and its expected gain.
- [ ] The cuts worth doing are tasks on the board, placed in the plan by the coordinator.

## Log

- 2026-12-22T03:26Z started
