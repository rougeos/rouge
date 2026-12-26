---
id: T833
title: CI: a build does not fail while asking whether its cache is empty
status: done
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T14:21Z
---

## Goal

A condition in our build workflow can end a long build at its last step, through a fault of GitHub's.

The steps that save a cache ask `hashFiles(...)` whether there is anything to save. GitHub's runner gives that 120 seconds and fails the job when it does not finish.

The desktop's workflow lost two runs to it within an hour on 2026-12-23, after everything was built. Ours asks it in eight places in base.yml.

## Done when

- [x] The eight conditions read an output of the step before them, which looks for one file and stops
- [x] A run that builds something still saves its cache, and one with nothing to save still skips it

## Log

- 2026-12-23T13:33Z started
- 2026-12-23T13:33Z Coordinator: built on base/apt-step beside T824, one run for both (51344872916).
  - os/tools/ci-has-artifacts looks for one artifact and stops, and notes the answer in the job's environment. The eight conditions read that note. Tried on a folder with artifacts, an empty one and a missing one.
- 2026-12-23T14:20Z Coordinator: landed on main with T824.
- 2026-12-23T14:21Z checked: The eight conditions read an output of the step before them, which looks for one file and stops
- 2026-12-23T14:21Z checked: A run that builds something still saves its cache, and one with nothing to save still skips it
- 2026-12-23T14:21Z done
