---
id: T289
title: Display scale: examples to look at, exact beside shrunk, and the 1 pt line
status: done
owner: display scale agent
area: kit
created: 2026-12-21
updated: 2026-12-22T00:16Z
---

## Goal

The owner chose, as trials, that apps able to draw at any scale draw at the exact one (T268, 1a) and that a 1 pt line is the nearest whole number of device pixels between 1x and 2x (4b), and asked for examples to look at: 'you can also show me examples.

The Macbook native screen is scaled, so that can be one way to test.'

Show, in the canvas,
- our own interface at 1.25, 1.5 and 1.75 drawn at the exact scale beside the same drawn at 2 and shrunk (the macOS way), one picture pixel on one screen pixel when the canvas is on a screen running at exactly 2,
- and the three ways to draw a 1 pt line;

and draft the decision record for the two trial choices.

## Done when

- [x] A canvas entry shows exact beside shrunk at 1.25, 1.5 and 1.75, light and dark, with small text, a hairline, an icon and a rounded corner in view, and a check proves that a picture's pixels reach the window unchanged at scale 2
- [x] The entry shows a 1 pt line drawn the three ways (one device pixel, nearest whole pixels, exact width) at each scale
- [x] The decision record for 1a and 4b is drafted, with what stays open (the scales offered, X11 apps)
- [ ] The owner has looked

## Log

- 2026-12-21T03:41Z Started. Read the proposal, the research scripts under build/t268, the image element (decoded at its box x scale; fit fill in a box of half the picture's pixels at scale 2 asks for the picture's own size)
  - and the renderer's line rule (border widths floored to whole device pixels, line_width in the fork's pixel_snap/edges.rs).
  - D205 is free on origin/main. Building the Mac native module for this worktree (nice 15) to render the scene off screen.
- 2026-12-21T03:47Z Entries and pictures made (Mac, off screen, our renderer's GPU path): group Lab/Display scale, 'Exact and shrunk at 1.25/1.5/1.75' and 'The 1 pt line', hidden fixtures 'Scene' and 'Lines at ...'.
  - Shrunk = one bilinear sample per pixel, sRGB-encoded values, no mipmaps (a compositor's GL_LINEAR).
  - Line (c) is drawn by the renderer itself as an inset ring at 1 pt, which it does not snap: measured 25/50/75% partial row at 1.25/1.5/1.75.
  - 30 PNGs, 473 KB. Check apps/canvas/test/display-scale.mjs on a scale 2 snapshot on the Mac: 36 of 36 pictures byte for byte (0 pixels differ), light and dark.
  - A probe at 0.1 to 0.6 px off the grid also lands exact: the paint-time pixel snap rounds the box's edges, so the framework guarantees 1:1 for a box of whole device pixels at zoom 100%.
- 2026-12-21T03:48Z Pushed kit/t289-display-scale: 2b19d786 (entries, pictures, check wired into the picture suite, generator under tests/tools), 10d5254d (D205 draft, its rows in decisions/README.md and specs/open-questions.md, a Decided note in spec 02 section 10.8, the kit plan's display scale line).
  - Run 50723613801 started on 2b19d786; the check there runs on the Linux CPU painter (on the Mac it ran on the GPU path).
- 2026-12-21T03:48Z checked: The decision record for 1a and 4b is drafted, with what stays open (the scales offered, X11 apps)
- 2026-12-21T03:48Z checked: The entry shows a 1 pt line drawn the three ways (one device pixel, nearest whole pixels, exact width) at each scale
- 2026-12-21T03:49Z Waiting on run 50723613801 (arm64 build then pictures; usual 15 min, bounded at 25).
- 2026-12-21T04:05Z Run 50723613801 (arm64): build, unit-pictures, behaviour-1 and conformance green; behaviour-2 still running.
  - In unit-pictures, display-scale.mjs on the Linux CPU painter: 36 PASS of 36, every picture byte for byte (0 pixels differ), light and dark. The same 36 passed on the Mac's GPU path.
  - Conformance's canvas snapshot of every canvas entry passed with the new entries.
- 2026-12-21T04:05Z checked: A canvas entry shows exact beside shrunk at 1.25, 1.5 and 1.75, light and dark, with small text, a hairline, an icon and a rounded corner in view, and a check proves that a picture's pixels reach the window unchanged at scale 2
- 2026-12-21T04:08Z Run 50723613801 passed, every arm64 job green (behaviour-2 14m23s).
  - Done on my side: branch kit/t289-display-scale (2b19d786, 10d5254d) ready for the coordinator to read and land; the owner's look is still to come.
- 2026-12-21T04:09Z Landed on main (signed) from 10d5254d; run 50723613801 on 2b19d786 read by the coordinator: 7 of 7 green.
  - D205 read: the owner's two answers quoted, the reasons labeled as the proposal's. The canvas entries reach the owner's canvas at the next pull; the coordinator looks at them there before telling the owner.
- 2026-12-21T04:13Z Coordinator looked at 'Exact and shrunk at 1.5' rendered from main at scale 2: both pictures, the flip control and the notes are there.
  - The owner's canvas was reopened on main (255 entries, no errors) and lists the Lab/Display scale group.
- 2026-12-21T04:13Z Merged main (598e5979) and drafted D208 on the owner's T268 answers to questions 2 and 3:
  - scales offered, the default from density, a per-app X11 switch;
  - exact against drawn-at-2-and-shrunk left open, both offered by the compositor (T292). D205 marked refined_by D208 with a pointer under its status and in What stays open;
  - rows in decisions/README.md and specs/open-questions.md;
  - Decided note in spec 02 10.8; kit plan line. Pushed 3e19cd7a [skip ci]. D208 was free on origin/main and on every remote branch, kit/t203-notifications included.
- 2026-12-22T00:16Z done

## Result

Closed after the board review of 2026-12-22.
The examples are on main (123f5fe3): Lab / Display scale, 'Exact and shrunk' at 1.25, 1.5 and 1.75, and 'The 1 pt line', with the pixel check and D205.
The comparison the owner asked for has moved to the real thing: both ways run on the image and were tried on a laptop's own panel on 2026-12-21 (T292).
