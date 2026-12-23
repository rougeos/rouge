---
id: T857
title: Fonts: the first Korean line reads a 38 MB font it does not draw
status: in-progress
owner: t389-perf
area: kit
created: 2026-12-23
updated: 2026-12-23T15:05Z
---

## Goal

Showing the first line of Korean text makes the renderer read 38.6 MB: the system's font of Han characters is opened, though our own Korean file is the one that is drawn.

Measured by the font work (T251), with our file and without it: the read is not new. On the image it should cost less, because system fonts are mapped there and not read; that is not measured.

Find which step opens the font, and open it only when a character needs it.

## Done when

- [ ] The step that opens the font is named, with a measurement
- [ ] The first Korean line reads our file alone, or the reason why it cannot is written down
- [ ] Memory of an app with Korean on screen, measured on Linux before and after

## Log

- 2026-12-23T14:59Z started
- 2026-12-23T15:05Z The step is found by reading, and a fix with its check is pushed: kit/t857-korean-first-line, 8497f89e3, one commit on T251's branch. Not run yet.
  - Why: the first text of a script tells the renderer two things, the script's font by name and its file. The layout of the same frame takes up the name at once, but the file only at the next frame. So it does not know our font yet, asks the system for one, and opens its Han fonts.
  - The fix: one question to the text system while the view is built makes it take up both. No change of the renderer is needed.
  - The check: fallback-fonts.own-file reads which font files the app opens with its first Korean line. It must be ours alone.
  - Written and waiting for the build machine: the stack at the moment the font is opened, and the memory and processor time of the line, before and after.
