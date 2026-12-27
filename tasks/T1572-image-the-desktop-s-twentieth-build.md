---
id: T1572
title: Image: the desktop's twentieth build
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T04:43Z
parent: T1566
---

## Goal

The desktop's twentieth build (05fb674bd) goes into the image. It changes nothing a person sees.

It can be asked what a frame costs, step by step, and which formats, layouts and planes the screen offers. That is read in a real session on a real screen, so it needs an image.

## Done when

- [x] The image is built from 05fb674bd on both architectures, and the full run is green
- [x] The desktop's two trials have run against the real session on the test PC, and their files are with the desktop's coordinator

## Log

- 2026-12-26T01:01Z started
- 2026-12-26T03:00Z checked: The image is built from 05fb674bd on both architectures, and the full run is green
- 2026-12-26T03:00Z In base/next-1226's full run (51883545018, green on every job: 261 checks pass, 6 only record, none fails). It lands on main now.
- 2026-12-26T04:43Z Both trials have run against the session on the test PC, with the scenes in which a window is dragged. Their files are with the desktop's coordinator.
- 2026-12-26T04:43Z checked: The desktop's two trials have run against the real session on the test PC, and their files are with the desktop's coordinator
- 2026-12-26T04:43Z done

## Result

On main since 2026-12-26 and seen on the test PC. The desktop's two trials ran against the real session; what they say is with the desktop's coordinator, and they run again with the twenty-second build.
