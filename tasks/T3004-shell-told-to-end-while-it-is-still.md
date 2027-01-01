---
id: T3004
title: Shell: told to end while it is still starting, it crashes and holds up the sign-out by five seconds
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T06:40Z
---

## Goal

In main's run 53077814891 (integrity play, x86_64, image 37) the test signed somebody in and out again within three seconds. The shell was told to end (SIGTERM) 2.9 seconds after its start, just after it had said that its window is being drawn on. It ended itself with SIGABRT and wrote a large core, so the session was only gone five seconds later, when it was killed.

Seen once; the same test was green in the runs before and after. The stack could not be read, because the core was cut off as the process was killed. Artifact of the run: report-integrity-x86_64-play, record G7, process 22080.

## Done when

- [ ] The shell, and any app, ends quietly when it is told to end at any moment of its start, shown by a check that tries many moments
