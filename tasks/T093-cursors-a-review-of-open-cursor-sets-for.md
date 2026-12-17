---
id: T093
title: Cursors: a review of open cursor sets for the owner to pick one
status: in-progress
owner: cursors agent
area: kit
created: 2026-12-17
updated: 2026-12-17T22:18Z
---

## Goal

The owner, 2026-12-17: "We're also going to need to do a choice of cursors at some point. Have an agent run a review of open cursor sets like we did for icons so that I can pick one." and "Let's also include the macOS cursor set so that I can compare." The desktop needs a pointer cursor set (arrow, hand, text, resize, wait and the rest). Open sets are reviewed (licence, upkeep, source format, sizes and high density, coverage, look), and the owner compares them in the canvas, beside the macOS set, and picks.

## Done when

- [ ] A written review of the open sets in kit/design, with licence, upkeep, formats, sizes, coverage of the cursor kinds we need, and what each lacks.
- [ ] A canvas entry that shows the shortlisted sets side by side at 1x and 2x on light and dark, with the macOS set to compare against (none of Apple's artwork in tracked files).
- [ ] Put to the owner as a choice in the inbox.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-17T22:12Z started
- 2026-12-17T22:14Z coordinator: delivery changed by the owner (2026-12-17): the review is a web page published as a private artifact, as the icon review was, not a canvas entry; the tracked note and the fetch script stay. The owner also allowed Apple's cursor images in that page ("a private throwaway doc"); they still never enter a tracked file, a commit, a branch or CI.
- 2026-12-17T22:14Z Delivery changed by the owner: the comparison is a self-contained page (published by the coordinator as a private artifact), not a canvas entry; note and fetch script stay. Found: the framework has no cursor style on views (the compiler refuses cursor-* but cursor-default; only surfaces set a cursor), while the renderer supports every CSS kind and image cursors.
- 2026-12-17T22:18Z macOS cursors read on the macOS test VM through public AppKit (NSCursor image and hotSpot, macOS 27.0.1): 26 kinds at 1x/1.5x/2x into the gitignored build/cursors/macos; no public cursor for help, progress, wait, cell, move, all-scroll, the four one-way diagonals. Script: kit/design/cursors/macos-cursors.swift.
