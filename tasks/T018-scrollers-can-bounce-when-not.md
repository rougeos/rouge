---
id: T018
title: Scrollers can bounce when not overflowing
status: in-progress
owner: scrolling agent
area: kit
created: 2026-12-16
updated: 2026-12-17T00:17Z
---

## Goal

The owner: "scrollers should have an option to bounce scroll even when not overflowing." Per axis, off by default.

## Done when

- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-16T23:46Z started
- 2026-12-16T23:58Z the owner confirmed: the bounce prop on List, Table and Sidebar is off by default ("Default false is fine."); the option also covers the virtual lists, as a second commit
- 2026-12-17T00:17Z First commit (<scroll>): kit f928e3a, renderer b26e8165d on the same branch. bounce.always passes on drawn frames on Linux: the short list stretches 60.1/60.2 pt like the long list's 60.1 at its top, no bar, back to rest; without it, nothing moves. Renderer bounce tests type-check but were not run (the test binary's code generation passed 8 GB). Next: the lists (vlist, tlist, a bounce prop on List, Table, Sidebar).
