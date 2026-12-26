---
id: T1580
title: Image: the desktop's twenty-third build
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T06:30Z
parent: T1533
---

## Goal

The image's desktop is Kit's twenty-third build, 5b92600d6.

An app's window tells the desktop only what changed since its last picture, so the desktop draws less. A live blur needs about a fifth of the points it needed. Nothing new to the eye.

## Done when

- [x] The image is built from 5b92600d6 on both architectures, and the full run is green
- [ ] Seen on the test PC: the desktop starts and its apps come back in place
- [ ] The desktop's two trials have run against the real session with it, and their files are with the desktop's coordinator

## Log

- 2026-12-26T05:31Z On base/desktop-23, on top of the twenty-second build and without the new kernel (T1519), so that no branch compiles that again. Twelve pins and the digest of the crates moved; the thirty globals are as before. Its full run goes.
- 2026-12-26T05:31Z started
- 2026-12-26T06:30Z checked: The image is built from 5b92600d6 on both architectures, and the full run is green
- 2026-12-26T06:30Z On main. The branch's full run 51903305960 on 9e0b293ba is read: 261 pass, 6 recorded, none failed.
  - Left: the test PC with main's image that has it: a look at the desktop, and the readings of T274 and T1579.
