---
id: T018
title: Scrollers can bounce when not overflowing
status: in-progress
owner: scrolling agent
area: kit
created: 2026-12-16
updated: 2026-12-17T00:31Z
---

## Goal

The owner: "scrollers should have an option to bounce scroll even when not overflowing." Per axis, off by default.

## Done when

- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-16T23:46Z started
- 2026-12-16T23:58Z the owner confirmed: the bounce prop on List, Table and Sidebar is off by default ("Default false is fine."); the option also covers the virtual lists, as a second commit
- 2026-12-17T00:17Z First commit (<scroll>): kit f928e3a, renderer b26e8165d on the same branch. bounce.always passes on drawn frames on Linux: the short list stretches 60.1/60.2 pt like the long list's 60.1 at its top, no bar, back to rest; without it, nothing moves. Renderer bounce tests type-check but were not run (the test binary's code generation passed 8 GB). Next: the lists (vlist, tlist, a bounce prop on List, Table, Sidebar).
- 2026-12-17T00:31Z Second commit (lists): kit 37cd6f0-or-head on f928e3a. bounce.always.lists passes on drawn frames: a short List with bounce and a short template list with bounce-always-y stretch 60.1/60.2 like the long list, no bar, back to rest; without, 0. Renderer commit rebased onto the fork's head as 97a83b246. AppKit (VM): automatic elasticity stretches a short list (12/15 pt for a 150 pt pull), same as allowed; none does not.
- 2026-12-17T00:31Z Correction: the lists commit is 06078aa (on f928e3a). Both T018 kit commits and renderer 97a83b246 are ready for review.
- 2026-12-17T00:31Z agent delivered both commits (scroll, then lists with a bounce prop on List, Table, Sidebar, off by default); renderer commit 97a83b246 reviewed and pushed to the fork (tag pin-2026-12-16h); queued for the orchestrator's check after the motion and switch landing. Measured in the macOS test VM: a native scroll view whose content fits does stretch by default
