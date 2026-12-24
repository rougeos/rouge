---
id: T1394
title: Checks: the desktop's workflow gives its verdict in about 14 minutes, twice what our notes say
status: queued
owner: queued: the performance review of the week of 2026-12-28
area: kit
created: 2026-12-24
updated: 2026-12-24T10:30Z
---

## Goal

The workflow that checks the compositor runs in four parts side by side. Our notes promise a verdict in about 7 minutes.

The apps side read the last eight complete runs: the slowest part took 830 s from start to end in the middle case. The checks and the clean-up alone take 605 to 683 s; on one x86_64 machine the packages took another 138 s.

The compositor's checks have grown with what it does: about 5,400 on each processor type. Either there are more parts, or the steps that cost most are made shorter, or the packages come with the machine's image.

More parts mean more machines at once, and each pays for its own start. So measure first.

## Done when

- [ ] Where the time of a part goes is measured on both processor types: the machine's packages, the build, each step, the clean-up
- [ ] The verdict comes in about 8 minutes from the start, or the page says what stands in the way and what lifting it would cost
- [ ] AGENTS.md, agents/ci.md and the workflow's page give the time that is measured then
