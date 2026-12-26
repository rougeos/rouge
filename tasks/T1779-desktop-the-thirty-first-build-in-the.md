---
id: T1779
title: Desktop: the thirty-first build in the image
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T20:30Z
parent: T1566
---

## Goal

The desktop's thirty-first build is in the image.

With it the clock opens the Control Center: volume, brightness, the battery, Dark Mode and Accessibility (Kit's T1731, T1732). The desktop never waits for the service manager, and hands a picture to the graphics card once or twice instead of at every step.

The branch also adds Kit's check of the list of license notices to the first minute of every run.

## Done when

- [ ] Pinned at the commit of main that Kit named, with the launcher's sixth line in the same commit
- [ ] A full run on x86_64, read
- [ ] The Control Center seen on the test PC, opened from the clock

## Log

- 2026-12-26T20:30Z assigned: os-coordinator
