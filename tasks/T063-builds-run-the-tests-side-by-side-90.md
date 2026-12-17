---
id: T063
title: Builds: run the tests side by side, 90 minutes down to about 50
status: in-progress
owner: ci agent
area: os
created: 2026-12-17
updated: 2026-12-17T05:12Z
---

## Goal

Every OS change waits about 90 minutes for its build to pass: about 25 minutes to build the images, then 65 minutes for one job that runs the integrity tests one after another (measured on eight recent builds, 2026-12-17). The short account tests take about 50 minutes, also in one job. Run these tests as several jobs side by side, so that a build finishes in about 50 minutes or less, without dropping or weakening any test.

## Done when

- [ ] Time per test measured from recent runs, and the grouping chosen from it
- [ ] Integrity tests run as parallel jobs with one combined verdict; the same tests, the same results files
- [ ] Short account tests likewise, if they are then the longest job
- [ ] A build on the branch passes; total time recorded before and after
- [ ] Reviewed and merged to main by the coordinator

## Log

- 2026-12-17T05:12Z started
