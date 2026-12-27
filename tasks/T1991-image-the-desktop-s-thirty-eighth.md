---
id: T1991
title: Image: the desktop's thirty-eighth version, with our emoji font
status: in-progress
owner: t1894-desktop-35
area: os
created: 2026-12-27
updated: 2026-12-27T07:19Z
parent: T1966
---

## Goal

The image carries the desktop's thirty-eighth version (0a4ee3a16 or the desktop's commit under it on main) and, in the same image, the system's own emoji font (T131).

With it: emoji as large as a Mac's in our apps, the short blink of a menu's chosen row, menus that close when the screen changes, long names that fade at their end, and the model of virtual desktops, which has no key yet.

The two belong together: the new size rule without the new font draws emoji too large, the font without the rule too small.

## Done when

- [ ] All desktop elements name the new version, and the emoji font's element is in the test and development images
- [ ] On the image the emoji font is ours, by its version and checksum, and an app in a sandbox sees it too
- [ ] A line with an emoji is looked at in a picture: one of our apps, a GTK program
- [ ] A full run is green and read

## Log

- 2026-12-27T07:09Z started
- 2026-12-27T07:09Z assigned: t1894-desktop-35
- 2026-12-27T07:10Z base/desktop-38 from base/joint-10: the font commit picked (one clash in own-elements), main at c5eeac4b6 merged for the renderer's license lines, 12 refs moved. c5eeac4b6 is the newest commit up to 0a4ee3a16 that changes what goes into the image (the two after it are CI and a test); it holds the renderer's pin and the later Files and Software commits.
- 2026-12-27T07:16Z Pushed base/desktop-38 at 5c2f60243 (run 52073866289: image, lint, integrity F1 and G7). Font's notice line added, marked not decided: the owner's yes is in T131's question, with no numbered decision yet. Picture G7-emoji.png comes with this run.
- 2026-12-27T07:19Z The font's notice names D253 (main at f40697fe2 merged for it); committed, to go with the next push. The font element takes no version from the framework, so the pin stays c5eeac4b6.
