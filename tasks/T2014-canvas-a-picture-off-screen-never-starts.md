---
id: T2014
title: Canvas: a picture off screen never starts a native build unasked, and desktop-look waits for the bar
status: in-progress
owner: t1943-canvas-paths
area: kit
created: 2026-12-27
updated: 2026-12-27T09:03Z
---

## Goal

Two small faults of the tools that draw pictures, both met while branches were looked at.

`snapshot-mac` draws a canvas entry without a window. On a branch that changes `kit/design/theme.css` no kept native module matches, and the tool then compiles one without asking. That takes minutes and gigabytes on a machine that others work on.

`desktop-look` takes its first light picture at scale 1 before the menu bar has drawn, now and then.

## Done when

- [ ] A picture drawn off screen on a Mac never starts a native build by itself: it says which file made the kept modules unusable and ends, and a build is asked for by an option
- [ ] A change of the theme's values alone is drawn with a kept module where that gives the same picture, or the message says why it cannot
- [ ] The check desktop-look takes its first picture once the menu bar has drawn, on both scales

## Log

- 2026-12-27T09:03Z started
