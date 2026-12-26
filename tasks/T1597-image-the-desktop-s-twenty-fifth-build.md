---
id: T1597
title: Image: the desktop's twenty-fifth build
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T12:19Z
parent: T1533
---

## Goal

The image's desktop is Kit's twenty-fifth build, 013dce3f2.

An app that starts just as the desktop goes away ends cleanly, where it crashed or turned for ever (T1583). The few long passes of a blur are repaired (T1582), and a long list in one of our apps scrolls with less work (T1581).

Two small additions to our own tests come with it: a crash of an app leaves its last lines in the report, and the list of what may wake a computer knows the Mac's keyboard, lid and USB controllers.

## Done when

- [x] The image is built from 013dce3f2 on both architectures, and the full run is green
- [x] Seen on the test PC: the desktop starts and its apps come back in place
- [x] The blur's trial with the long passes has run against the real session with it, and its files are with the desktop's coordinator

## Log

- 2026-12-26T08:49Z started
- 2026-12-26T08:49Z On base/desktop-25, d79f98b54. The renderer's pin moved, so the digest of the vendored crates moved too; the thirty globals are as before. Its full run 51923950704 goes.
- 2026-12-26T09:47Z checked: The image is built from 013dce3f2 on both architectures, and the full run is green
- 2026-12-26T09:47Z Merged into main. The full run 51923950704 at d79f98b54 is green: 261 pass, 6 recorded, none failed. The pictures of the session, the play test and the delivered apps are read.
  - Left: seen on the test PC with main's image, and the blur's trial with the long passes for the desktop's coordinator.
- 2026-12-26T12:19Z checked: Seen on the test PC: the desktop starts and its apps come back in place
- 2026-12-26T12:19Z checked: The blur's trial with the long passes has run against the real session with it, and its files are with the desktop's coordinator
- 2026-12-26T12:19Z done

## Result

The twenty-fifth desktop is on main and on the test PC: it starts and its apps come back in place. The blur's trial with the long passes ran in the real session, and its files are with the desktop's coordinator.
