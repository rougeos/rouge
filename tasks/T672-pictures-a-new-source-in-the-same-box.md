---
id: T672
title: Pictures: a new source in the same box keeps showing the old picture
status: done
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T08:30Z
---

## Goal

In the Quick Look sample (T650) the owner moved from one picture to the next on 2026-12-23: "Up/down is still broken. The name changes but not the content."

The Files agent found the cause in the picture element. When its source changes and its box keeps its size, the element asks the renderer for a picture before it has stored the new source. So it asks for the old one again, and nothing asks later.

Any app that shows another picture in the same place has this fault, from a file or from bytes.

## Done when

- [x] A check swaps the source of a mounted picture in a box that keeps its size, from a file and from bytes, reads the pixels, and fails without the fix; The same check covers a picture replaced by a new element with the same test id and the same box; The fix is on main, and the apps side is told

## Log

- 2026-12-23T07:05Z The cause is confirmed by reading: the element asked for the picture before storing the new source, so a box that keeps its size asked for the old one again. On main since 2026-12-19 (T252); the image check never swaps a source.
  - The fix is on kit/t672-image-source (afbf852e1), not compiled yet. t642-table-pictures adds the check.
- 2026-12-23T07:06Z A second fault, reproduced by the Files agent off screen: a new picture element with the test id and the box of one that just left stays empty. The renderer reports a layout only when it changes, so the new element never learns its box and never asks for its picture.
  - Until the fix lands, an app that swaps pictures gives each one a test id of its own.
- 2026-12-23T07:10Z Taken by t642-table-pictures. Read in the renderer at our pin: a layout is reported by the element's name (its test id and its place), only when the rect or the scale differs from the last one reported under that name. So a new node under the name and in the box of one that left is never told its box.
  - Next: a new element starts from the box last told to its name and asks at once; the check covers both faults, from a file and from bytes.
- 2026-12-23T07:12Z The fix for the second fault and the check are pushed at a1fac978e on kit/t672-image-source; not run yet, my one remote job is taken for a few minutes.
  - A box is kept by the element's name; a new element starts from it and asks at once, and one whose box turns out another size is decoded for that size at once.
  - A third fault, by reading: a picture element that mounts with a picture another one already shows is told by nobody that it is ready, so it stays 'loading' and its onLoad never comes. Fixed and checked in the same commit.
  - Read for the same trap elsewhere in the backend:
  - Has it: a surface (the web view's element) whose source changes, or a new one under the same test id, in a box that keeps its size: the new source is never told its size.
  - May have it: the zero-size watch of an overlay drawn in its own popup (T535), which has no name of its own: an overlay that replaces another in one commit, against the same anchor on the same side, may never open.
  - Does not: scroll views and both lists (the renderer tells a new handler at once), a shell surface and anything that follows a drawn rect (written every frame).
- 2026-12-23T07:21Z Run 20261223-071527-9062 (Linux, remote), with the fix: images, pictures and gpu-pictures pass. Without it: the source swapped in place fails, from a file and from bytes; the new element does NOT fail, so the check did not show the second fault.
  - Why: the swap also moved every box on the test page (its wrapped rows share the height), and a box that moves is told again. The check now swaps in boxes that stay where they are, and says so if one moves; it runs again.
- 2026-12-23T07:28Z Proved on Linux (remote run 20261223-072133-1be1, at f7fa12f79c), the same check with the fix and with main's image.rs:
  - With it: every image check passes.
  - Without it, five fail: another source in place (a file, bytes) still shows the old picture; a new element under the same test id in the same box (a file, bytes) stays empty and 'loading'; an element that mounts with a picture another one already shows stays 'loading', its onLoad never sent.
  - Main is merged in and pushed; the head is ready for the coordinator's run. The entry is in kit/docs/changes.md.
- 2026-12-23T07:28Z checked: A check swaps the source of a mounted picture in a box that keeps its size, from a file and from bytes, reads the pixels, and fails without the fix; The same check covers a picture replaced by a new element with the same test id and the same box; The fix is on main, and the apps side is told
- 2026-12-23T07:28Z unchecked: A check swaps the source of a mounted picture in a box that keeps its size, from a file and from bytes, reads the pixels, and fails without the fix; The same check covers a picture replaced by a new element with the same test id and the same box; The fix is on main, and the apps side is told
- 2026-12-23T08:14Z The full run on 06b5d4413 (51276292241) passed: arm64, x86_64 and macOS. Ready to land.
- 2026-12-23T08:30Z checked: A check swaps the source of a mounted picture in a box that keeps its size, from a file and from bytes, reads the pixels, and fails without the fix; The same check covers a picture replaced by a new element with the same test id and the same box; The fix is on main, and the apps side is told
- 2026-12-23T08:30Z done

## Result

A picture whose source changes in a box that keeps its size now shows the new picture, from a file and from bytes. So does a new element that takes the old one's place.

The checks read the pixels. Without the fix, five of them fail; with it, all pass on both architectures (run 51276292241). On main at 44b75403; the apps side is told.
