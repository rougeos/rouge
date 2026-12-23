---
id: T990
title: CI: our compositor is checked on x86_64 too
status: in-progress
owner: ci-hosted-jobs
area: kit
created: 2026-12-23
updated: 2026-12-23T19:23Z
---

## Goal

Our compositor's checks run on arm64 only. The lab machine, and most computers this system is for, are x86_64: there the compositor is compiled for the image and never checked by us.

Found on 2026-12-23 by the agent of T858: a part of the framework's checks that needs our compositor says UNJUDGED on x86_64, and the desktop workflow has no x86_64 job.

## Done when

- [ ] The desktop workflow's four parts run on x86_64 after each landing on main (not on every branch push), and by hand on a branch; their time and what they cost in runners measured
- [ ] The framework's parts that need our compositor are judged on x86_64 in the runs of main, or it is written why not
- [ ] A red x86_64 part is seen: it is in what `ci status` prints, and the coordinator's landing steps name it

## Log

- 2026-12-23T19:22Z started
- 2026-12-23T19:22Z Plan: the same four parts as a second job of desktop.yml on x86_64 runners, with the same steps (a YAML anchor, as kit.yml has). First on kit/t990-desktop-x86_64, started by hand with a tick box, to measure each part; the workflow goes to main only after the coordinators have heard of it.
- 2026-12-23T19:23Z Started: the desktop workflow by hand on kit/t990-desktop-x86_64 (9213829c7), its four parts on arm64 and on x86_64 in one run, 51417908541. And a hosted x86_64 job, gh-51418068816, that builds our compositor and runs the 25 parts of the framework's checks that need it; on x86_64 they are skipped as UNJUDGED today.
