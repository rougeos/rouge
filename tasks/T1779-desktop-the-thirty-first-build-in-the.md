---
id: T1779
title: Desktop: the thirty-second build in the image
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-27T06:25Z
parent: T1566
---

## Goal

The desktop's thirty-first build is in the image.

With it the clock opens the Control Center: volume, brightness, the battery, Dark Mode and Accessibility (Kit's T1731, T1732). The desktop never waits for the service manager, and hands a picture to the graphics card once or twice instead of at every step.

The branch also adds Kit's check of the list of license notices to the first minute of every run.

## Done when

- [x] Pinned at the commit of main that Kit named, with the launcher's sixth line in the same commit
- [x] A full run on x86_64, read
- [x] The Control Center seen on the test PC, opened from the clock

## Log

- 2026-12-26T20:30Z assigned: os-coordinator
- 2026-12-26T21:08Z The thirty-second build came before the branch was pushed, so the pin goes straight to it (29a9b5617). Its lock file moves the renderer alone. All checks without an image pass.
- 2026-12-26T21:08Z reworded the title; it was: Desktop: the thirty-first build in the image
- 2026-12-26T21:09Z started
- 2026-12-26T21:09Z In its full run with the installer and the signature rule: 52009046582.
- 2026-12-27T00:21Z checked: Pinned at the commit of main that Kit named, with the launcher's sixth line in the same commit
- 2026-12-27T00:21Z checked: A full run on x86_64, read
- 2026-12-27T00:21Z The thirty-third build (eed399c41) is on `main` with the seventh joint branch; its full run, 52017867956, is read and green. Left: the look at the Control Center on the test PC.
- 2026-12-27T06:25Z checked: The Control Center seen on the test PC, opened from the clock
- 2026-12-27T06:25Z done

## Result

The thirty-second and thirty-third desktops are on main. On the test PC (image 1.20261227.6353) the Control Center opens from the clock and closes with Escape.
