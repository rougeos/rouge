---
id: T824
title: Test jobs: a slow package server is given up on
status: done
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T14:21Z
---

## Goal

A test job does not lose an hour to a slow package server.

On 2026-12-23 one test job of run 51321122960 took 61 minutes, where the same kind of job takes about 23. 39 of them were the download of the test tools (92 packages) from Ubuntu's server, which sent to that one runner at some 25 KB a second. The other jobs of the run were not touched.

The landing of three finished tasks waited about 40 minutes for it. Nothing in the job limits such a download today: apt only gives up when a server sends nothing at all.

## Done when

- [x] How often it happens is counted from the runs of the last two weeks, one call a list
- [x] A download that is too slow is started again within a few minutes, from another server if there is one; tried with a server slowed on purpose

## Log

- 2026-12-23T13:29Z started
- 2026-12-23T13:29Z Coordinator: built on base/apt-step (os/tools/ci-apt-install), its full run started.
  - Counted over 247 base runs of 2026-12-18 to 23, 3,047 test jobs: the step takes 25 s at the median. Over two minutes in 100 jobs of 35 runs, over ten in 6 jobs of 5 runs; 445 minutes in all beyond the median.
  - Two causes read in the logs: 48 MB at 57 KB/s from the first server of the runner's list (14 minutes), and one job still at the package lists after 72 minutes, when it was cancelled.
  - Now: 60 s, then 120 s, then without a limit, the next server first after each try that ran out, and what was downloaded is kept.
  - Tried in a container with the first server held at 25 KB/s: the second try had everything in 17 s. A package that does not exist still ends the step with an error.
- 2026-12-23T14:20Z done
- 2026-12-23T14:20Z Coordinator: landed on main; full run 51344872916 green on every job, 45 minutes.
- 2026-12-23T14:21Z checked: A download that is too slow is started again within a few minutes, from another server if there is one; tried with a server slowed on purpose
- 2026-12-23T14:21Z checked: How often it happens is counted from the runs of the last two weeks, one call a list
