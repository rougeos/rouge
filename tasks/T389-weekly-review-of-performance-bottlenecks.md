---
id: T389
title: Weekly review of performance bottlenecks, the desktop part: the build system and the product (first one)
status: in-progress
owner: performance review agent
area: kit
created: 2026-12-22
updated: 2026-12-22T03:30Z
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
- 2026-12-22T03:30Z Fault found while reading runs (not a speed matter, reported at once): since T375 landed (e182ebcf), kit runs on main skip conformance (arm64) and unit-pictures (arm64), the reference architecture's conformance, unit tests and pictures.
  - Seen on main's runs 50946963709, 50950629507 and 50960673664: 17 or 16 jobs, the arm64 matrix shown as one skipped job; main's 50938803430, before T375, had them.
  - Cause: test-arm64 in kit.yml has needs: build-arm64 and no if:, so its implicit success() sees the skipped plan job (plan is skipped on main) and skips. The x86_64 tests and the arm64 behaviour shards carry an explicit if: !cancelled() and run.
  - Branch runs are not affected (plan runs there). The desktop workflow is not affected.
