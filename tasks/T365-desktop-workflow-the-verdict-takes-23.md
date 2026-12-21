---
id: T365
title: Desktop workflow: the verdict takes 23 minutes (the two renderers one after the other)
status: in-progress
owner: desktop checks agent
area: kit
created: 2026-12-21
updated: 2026-12-21T23:46Z
---

## Goal

The desktop workflow's one job has grown from 16 minutes to 23 in a day (green runs on 2026-12-21: 16 at 13:07Z, 19 at 15:19Z, 23 at 22:37Z), and it is now slower than the framework's verdict (18 minutes).

Read from main's run on 7f96703e: 21 of its 23 minutes are one step, the headless check, which runs every step on pixman and then again on OpenGL ES, one after the other. The build, unit tests and lint are 2 minutes together.

Two agents work in the compositor and each waits those 23 minutes on every push.

The cut: the two renderers run as two jobs side by side, and the check's own steps are read for time that is waiting and not checking (fixed sleeps, timeouts met on every run).

## Done when

- [ ] The time of each step of the headless check on a workflow runner, for each renderer, as a table: the ten slowest, and for each whether its time is work or waiting
- [ ] The two renderers run as two jobs; no step is lost (the list of steps run on each renderer printed and compared with today's); a failure in one renderer still names its step
- [ ] The waits found are removed where a condition can be waited for instead; none by weakening a check
- [ ] The arm64 verdict of the desktop workflow in minutes, before and after, on three runs; AGENTS.md's and the compositor README's lines on the workflow corrected
- [ ] Run read by the coordinator; landed on main

## Log

- 2026-12-21T23:42Z started
- 2026-12-21T23:46Z Measured from main's run 50921910956 (job log timestamps): pixman 10m22s, gles 10m25s of the 21-minute check step; build 69 s, clippy 24 s, unit tests 3 s.
  - The two renderers take the same time almost step for step, so the time is not the renderers' drawing: the largest gaps are steps that take many pictures (12 s for each scale of scale_follow's moved-window check).
  - A synthetic 1200x900 picture takes 0.5 s to decode in the script's pure-Python PNG decoder on this Mac; likely 1 to 1.5 s on the runner.
  - Pushed a30baf45 to kit/t365-desktop-time: the check prints each step's time (fixed sleeps, polling pauses, pictures decoded and decoding time) with a sorted summary, and the workflow runs the two renderers as a matrix (unit tests and clippy in the pixman leg). Its run gives the table.
