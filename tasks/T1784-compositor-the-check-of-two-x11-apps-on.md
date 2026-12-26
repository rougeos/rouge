---
id: T1784
title: Compositor: the check of two X11 apps on two servers runs in the desktop's workflow
status: done
owner: t656-app-package
area: kit
created: 2026-12-26
updated: 2026-12-26T22:06Z
parent: T346
---

## Goal

The check of T346 shows that two X11 apps on two servers cannot read each other, and that copy and paste between them works. It runs by hand today.

A change of the compositor's clipboard or keyboard could break it without anybody noticing. So it becomes a step of the workflow, in the touchpad job, which has time to spare.

## Done when

- [x] The desktop's workflow runs the check on two servers and, to show that it can fail, on one; the bridge is the base's own pin with its patches, read from os/ and pinned nowhere else
- [x] It adds no more than about 70 seconds to a job that is not the slowest, and a bridge that cannot be fetched is UNJUDGED, not red
- [x] Seen on the workflow's own machine, whose X server is another version than the image's

## Log

- 2026-12-26T20:50Z started
- 2026-12-26T20:55Z The step is written and pushed (kit/t1784-x11-step): test/x11/run.sh reads the bridge's pin, patches and options from os/, builds it and runs the check on two servers and on one, in the touchpad job. Its run on the workflow's own machine is going.
  - Tried here on a Linux machine, with a bridge built before: good on two servers and one; UNJUDGED and green for a missing library, source or crates that cannot be fetched, and an X server without XTEST.
  - Red for a bridge that does not build, for two apps that share a server unannounced (18 lines), and for a one-server run in which nothing fails.
- 2026-12-26T21:08Z First run on the workflow's own machine (52007371818, touchpad job): green, 39 PASS on two servers and the 18 lines red on one, with that machine's Xwayland 23.2.6. The image has 24.1.15.
  - It added 96 s, above the 70 of the goal. So the two runs go side by side (13 s less), and the bridge is built without optimization (50 s to 24 s, gh-52008196927). No wait of the check is shorter.
  - Main is merged in (29a9b5617); the second run is going.
- 2026-12-26T21:29Z checked: The desktop's workflow runs the check on two servers and, to show that it can fail, on one; the bridge is the base's own pin with its patches, read from os/ and pinned nowhere else
- 2026-12-26T21:29Z checked: It adds no more than about 70 seconds to a job that is not the slowest, and a bridge that cannot be fetched is UNJUDGED, not red
- 2026-12-26T21:29Z checked: Seen on the workflow's own machine, whose X server is another version than the image's
- 2026-12-26T21:29Z Ready: kit/t1784-x11-step, 60c50b813 (main at 29a9b5617 merged in). The whole run 52008898703 is green on cfab8d745; after it only the README changed.
  - On the workflow's machine: 39 PASS, 0 FAIL on two servers, the 18 lines red on one, with Xwayland 23.2.6.
  - It adds 55 s to the touchpad job: 10 s packages, 25 s the bridge, 20 s the two runs side by side. The job took 234 s, the slowest part 1,144 s.
  - Not in it: x86_64 (the touchpad job is arm64 only), the image's own Xwayland, and copy and paste through the service on the image.
- 2026-12-26T21:29Z Read whole and joined to the next build (60c50b813). The lines of the check stay as they are in the public log: a red one stops the change before it is on main, as with the lock's lines.
- 2026-12-26T22:06Z done

## Result

On main since 2026-12-26 (eed399c41). The desktop's workflow runs the check of two X11 apps at each change of the desktop, on two servers and on one, where it has to fail. 93 checks passed in the touchpad job, about a minute more.
