---
id: T1784
title: Compositor: the check of two X11 apps on two servers runs in the desktop's workflow
status: in-progress
owner: t656-app-package
area: kit
created: 2026-12-26
updated: 2026-12-26T20:55Z
parent: T346
---

## Goal

The check of T346 shows that two X11 apps on two servers cannot read each other, and that copy and paste between them works. It runs by hand today.

A change of the compositor's clipboard or keyboard could break it without anybody noticing. So it becomes a step of the workflow, in the touchpad job, which has time to spare.

## Done when

- [ ] The desktop's workflow runs the check on two servers and, to show that it can fail, on one; the bridge is the base's own pin with its patches, read from os/ and pinned nowhere else
- [ ] It adds no more than about 70 seconds to a job that is not the slowest, and a bridge that cannot be fetched is UNJUDGED, not red
- [ ] Seen on the workflow's own machine, whose X server is another version than the image's

## Log

- 2026-12-26T20:50Z started
- 2026-12-26T20:55Z The step is written and pushed (kit/t1784-x11-step): test/x11/run.sh reads the bridge's pin, patches and options from os/, builds it and runs the check on two servers and on one, in the touchpad job. Its run on the workflow's own machine is going.
  - Tried here on a Linux machine, with a bridge built before: good on two servers and one; UNJUDGED and green for a missing library, source or crates that cannot be fetched, and an X server without XTEST.
  - Red for a bridge that does not build, for two apps that share a server unannounced (18 lines), and for a one-server run in which nothing fails.
