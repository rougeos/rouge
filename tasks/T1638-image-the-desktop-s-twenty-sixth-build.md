---
id: T1638
title: Image: the desktop's twenty-sixth build, and the icon of Files
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T12:28Z
parent: T1597
---

## Goal

The image carries the desktop's twenty-sixth build (5d3396bb5), and Files shows its own icon.

New in it for the image: the app in front asks for the fast processor cores for its two threads (T1586), the blur keeps its working pictures for each size (T1587), and the framework's command writes an app's icon beside its other files (T869).

## Done when

- [ ] The full run is green on both architectures, with the tests G3, G7 and G8 read
- [ ] It is on main, and the desktop's and the apps' coordinators know
- [ ] Seen on the test PC: the desktop starts, and Files has its icon

## Log

- 2026-12-26T12:28Z On base/desktop-26 with the icon's files. The local checks pass; the full run goes.
