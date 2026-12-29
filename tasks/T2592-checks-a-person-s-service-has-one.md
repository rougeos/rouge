---
id: T2592
title: Checks: a person's service has one command where its network is private, and names its slice
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T18:12Z
---

## Goal

Two rules for services of a signed-in person that only a full image run could see are checked in the first minutes, when the sources are read.

- A unit with `PrivateNetwork=` or `PrivateIPC=` has one command: with an `ExecStartPre=` line systemd starts it without that protection, and only writes a warning.
- A unit of ours says `Slice=session.slice`. In the default slice it is taken for an app, so it is paused when memory runs out, and the person is offered to end it.

Both were seen in image 25's full run (G22 and MG2).

## Log

- 2026-12-29T11:05Z started
- 2026-12-29T11:05Z Writing both checks and their planted faults, after listing the services a person's manager runs.
- 2026-12-29T11:33Z Both checks written and committed locally, not pushed; planted faults pass on macOS and Linux. Every extra Exec line was tried on systemd 259 and each costs a command its namespace.
- 2026-12-29T11:33Z The listed services that were in the apps' slice now say session.slice. Waiting for the coordinator to read the diff.
- 2026-12-29T11:41Z Both rules are written and read: a person's service with a private network has one command, and none of our services counts as an app. They hold for the sources and for the image. It goes with image 27.
- 2026-12-29T14:36Z The desktop's unit has one command now, so our drop-in for it is removed; the rule stays, with a test. On base/portal-one-command; source checks pass, no image checked.
- 2026-12-29T14:46Z The desktop's unit has one command now, so our addition to it is gone, in image 29.
- 2026-12-29T15:39Z Built and in image 28, whose full run is going. It closes when that image is on main.
- 2026-12-29T16:35Z Image 28's full run: one row red so far, about a router that is away for three minutes. The network did what it should; the test counted a step from before the router went away. The test is repaired in image 29, and that one job runs again when the run has ended.
- 2026-12-29T17:25Z Image 28's second full run is in its tests, none red at 17:25Z; the task goes on when that image is on main.
- 2026-12-29T18:12Z On main with images 27 and 28 (5388602ded), after a green full run on both architectures.
- 2026-12-29T18:12Z done
