---
id: T2728
title: The thirty-second joint branch: what goes in, and its landing
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T06:54Z
parent: T2574
---

## Goal

The thirty-second image, kept to what an M1 laptop needs to be worked on (specs/os-plan.md).

It holds:

- Software as an app of the image (T2397), with the right to install (T516);
- the installed Terminal at its sessions (T2722);
- editors linked to an environment (T2356);
- the web engine for aarch64 (T1662), if its rows are true by then;
- our services' libraries (T2706), and a shorter run of main (T2679);
- the desktop's version that goes with these.

A piece that is not ready goes into the next image; nothing waits for it.

## Done when

- [ ] The branch holds the pieces listed and its full run is green on both architectures
- [ ] It is on main, main's run is green, and the test PC runs it
- [ ] The desktop's, the apps' and the Mac work's coordinators are told what they can build on

## Log

- 2026-12-30T05:26Z started
- 2026-12-30T05:26Z Branch base/joint-32 begun on image 31's, with T2706 and T2679.
- 2026-12-30T05:29Z Preparing the move of the desktop's pin to its 79th version on base/desktop-79; it is not on main yet
- 2026-12-30T05:43Z base/desktop-79: elements and vendored crates moved, source checks pass; builds running on hosted runners
- 2026-12-30T06:01Z Linking apps to dev environments (T2356) moves to image 33.
- 2026-12-30T06:49Z base/desktop-79 is ready at the 79th's newer head: framework, desktop services, compositor and catalog reader build; the bundles and the web engine were not built. Final once the 79th is on main
- 2026-12-30T06:51Z The desktop's 79th is in the branch, at the commit that its full runs were made on. The compositor, the portal, the system parts and the fonts were built with it on x86_64; the web parts were not, the full run does that. The pin moves once more when the 79th is on main.
- 2026-12-30T06:54Z The desktop's 79th is on main; the pin is at that commit (1aee2b5fa9).
