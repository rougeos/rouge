---
id: T264
title: Reproducibility check: it no longer finishes within a job's time limit
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-23T16:18Z
---

## Goal

The reproducibility check finishes again.

Found on 2026-12-21: the run started by hand on 2026-12-19 (50492051212) was cancelled by its own limit: its second build was stopped at 330 minutes, the first had taken 312.

The last good run, on 2026-12-18 and before Node and the framework's module were elements, already took 315 and 198 minutes for the two builds (same work, two hours apart).

A hosted job may run 360 minutes at most, so the check as built (everything of ours twice, each in one job, no cache) cannot hold what the image has become.

AGENTS.md: bit-for-bit identical images are a goal, measured on every build.

## Done when

- [ ] Where the 312 minutes go is measured per element (kernel, Node, the module, the rest), and why two builds of the same thing differ by two hours
- [ ] The check is split so that no job is near the limit (for instance one pair of jobs per heavy element, compared separately), or made lighter in a way that still proves what it claims;
  - a run on main is green with Node and the module in it
- [ ] os/docs/ci.md says how long it takes and when it runs

## Log

- 2026-12-21T10:15Z Coordinator: the run of the reproducibility check that a push started on 2026-12-21 at 06:14Z (50741342081, the services merge touched one of its tools) cancelled by me after four hours: it could only end at its 330-minute limit, as the one of 2026-12-19 did, and held two runners meanwhile
- 2026-12-23T16:17Z OS coordinator: taken up now, after T877 by the same agent. Nobody has measured whether two builds are the same since 2026-12-19.
  - First where the time goes, from the logs that exist; then a proposal of one page before anything is built.
- 2026-12-23T16:18Z started
