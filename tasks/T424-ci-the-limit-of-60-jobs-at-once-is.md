---
id: T424
title: CI: the limit of 60 jobs at once is reached when several pieces finish together
status: queued
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T05:08Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

The organization's limit of 60 jobs at once on GitHub's standard runners is the build system's bottleneck when several pieces finish on the same night.

Measured on 2026-12-22, 23:30 to 04:20 UTC:
- 34 runs of the base system's workflow, up to 8 in flight at once (5 to 7 for two hours), each with up to two dozen jobs at a time;
- on the desktop's side in the same hours (its coordinator's figures): 8 of 30 framework runs and 13 of 38 desktop runs had a job wait more than a minute for a runner, the worst 17.4 and 14.3 minutes, both on main; a run with nothing to do waited 4 to 6 minutes to say so.

The plan is Team: 60 jobs at once on standard runners (GitHub's limits page: Free 20, Pro 40, Team 60, Enterprise 500; larger runners 1,000 on Team and Enterprise, but those are billed by the minute even for a public repository). The same page says GitHub Support can raise the limit on request.

What each coordinator does on its own side comes first and is free: the desktop's branch runs start x86_64 only after arm64 is green (its T417); the base's work branches name their jobs while iterating, and final full runs are spaced so that no more than three are in flight.

## Choice

On busy nights we reach the organization's limit of 60 CI jobs at once: jobs on main waited up to 17 minutes for a runner on 2026-12-22, with 5 to 8 base runs and the desktop's runs in flight together. Both coordinators are cutting what they start (free, in progress). Beyond that, lifting the limit is yours, because it means a request to GitHub or money.

(1) Ask GitHub Support to raise the limit. Their limits page says they can. Free; you would file the request (I do not contact vendors). My lean, tried first.
(2) Move the organization to the Enterprise plan: 500 jobs at once. Priced per seat per month; the organization has one seat. I have not checked the current price.
(3) Larger runners for the heaviest jobs: their own limit of 1,000, but billed by the minute even on a public repository.
(4) Leave it: the coordinators' own cuts and spacing are enough for now, and we measure again in a week.

1. 1: I ask GitHub Support to raise it
2. 2: Enterprise plan
3. 3: Larger runners for the heavy jobs
4. 4: Leave it, measure again in a week

## Done when

- [ ] The owner has chosen how the limit is lifted, or that it is not
- [x] The base's final full runs are spaced (no more than three in flight), and the rule is in agents/ci.md

## Log

- 2026-12-22T04:17Z asked: On busy nights we reach the organization's limit of 60 CI jobs at once: jobs on main waited up to 17 minutes for a runner on 2026-12-22, with 5 to 8 base runs and the desktop's runs in flight together. Both coordinators are cutting what they start (free, in progress). Beyond that, lifting the limit is yours, because it means a request to GitHub or money. (1) Ask GitHub Support to raise the limit. Their limits page says they can. Free; you would file the request (I do not contact vendors). My lean, tried first. (2) Move the organization to the Enterprise plan: 500 jobs at once. Priced per seat per month; the organization has one seat. I have not checked the current price. (3) Larger runners for the heaviest jobs: their own limit of 1,000, but billed by the minute even on a public repository. (4) Leave it: the coordinators' own cuts and spacing are enough for now, and we measure again in a week. (1: 1: I ask GitHub Support to raise it; 2: 2: Enterprise plan; 3: 3: Larger runners for the heavy jobs; 4: 4: Leave it, measure again in a week)
- 2026-12-22T04:18Z checked: The base's final full runs are spaced (no more than three in flight), and the rule is in agents/ci.md
- 2026-12-22T05:08Z Coordinator: the spacing rule cost an agent 35 minutes on 2026-12-22 (containers, six counts ten minutes apart, on five runs of which two were not full ones: a selective run and a variant alone). The rule now counts full runs only and gives the wait an end: ten minutes once, then a question to the coordinator (agents/ci.md)
