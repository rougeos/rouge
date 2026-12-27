---
id: T420
title: Memory: no software GPU device on a machine without a GPU
status: done
owner: t451-window-align
area: kit
created: 2026-12-22
updated: 2026-12-24T06:24Z
---

## Goal

On a machine with no GPU, an app of ours does not load a software GPU device it never uses.

From the weekly performance review (T389): the shipped painter costs 30 MB more memory an app than the CPU painter there (186 against 156 MB) and 14 ms more to the first frame, because a software GPU device is loaded and never used. The spec found this on 2026-12-15 and said our platform would choose the CPU painter there; nothing does today.

It matters where there is no GPU by design: the agents' own desktops, and every virtual machine.

## Done when

- [x] With no GPU device, an app starts on the CPU painter without loading the software GPU: memory and first frame measured before and after; with a GPU, nothing changes (drawnOn says gpu).
- [x] A machine whose GPU appears late is thought through and written down: what the app does, and how one sees which painter is in use.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:37Z From the image's gate: a shell piece on a machine with no GPU draws on the software GPU, and writes about 40 lines of GPU probing into the session's journal at each start. Part of this task's ground: what a piece needs the GPU path for, and whether it can do without.
- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-23T20:21Z assigned: t451-window-align
- 2026-12-23T20:22Z started
- 2026-12-23T20:29Z What is there today, read in the renderer: a window on Linux opens on the CPU painter and, once idle, asks Vulkan in the background for a hardware GPU. With no card the answer is Mesa's software GPU, which the window then leaves alone, but the loader, the driver and LLVM stay loaded.
  - The change, as a proposed patch of the renderer (kit/patches/rune/proposed/no-driver-without-a-graphics-card.patch, on kit/t420-no-card at 2a4e41259): before asking, the device files are read. No render node, or only a virtual machine's without 3D: nothing is loaded, and the window says why it is drawn on the CPU. Any doubt counts as a card, and Vulkan is asked as today.
  - A frame that needs what only a GPU draws still takes the software GPU, as today. The forced CPU setting would not do: such a frame would never be shown.
  - A new check, drawn-on.no-card. Nothing is compiled or measured yet: the job waits for T421's to end.
- 2026-12-23T20:38Z The patch compiles, and its own test passes: nine machines made of files, with and without a card, a virtual machine with and without 3D, and one that cannot be read (gh-51431643297).
  - That job stopped there by a mistake in its script, before the drawing check and the memory figures. It runs again after T421's job.
- 2026-12-23T21:03Z The first trial was right to fail (gh-51435736483): with the patch a window says "this machine has no graphics card", but the drivers were loaded all the same, and the memory was the same as before (demo 41.5 MB, Tasks 117).
  - The new check found it. The renderer also looks for a GPU as the app starts, before any window. The patch now covers both places (67c0115ca on kit/t420-no-card), and is tried again.
  - The check fails on today's module too, as it should.
- 2026-12-23T21:19Z Measured (gh-51438290538, arm64, five starts each, two pools), on a machine with no card, before and after:
  - The demo, with its share of what is shared: 148 to 117 MB. Tasks: 231 to 199.
  - Their own memory only: 41.3 to 37.9 MB, and 116.7 to 113.4. The rest is the drivers' files, which all apps share: so about 30 MB once for a machine, and 3 to 4 MB for each further app.
  - First frame: 116 to 113 ms in the demo, 320 to 316 in Tasks.
  - drawn-on.no-card passes with the patch and fails on today's module.
  - Written down in kit/docs/backend.md, "What draws a window" (kit/t420-no-card, 38d3b9f70): how to see which painter is in use, and a card that comes late. What it says of a late card is read from the code, not tried.
  - The desktop's own surfaces are not helped: on Linux the renderer draws them through Vulkan only, so with no card they still take the software GPU, with its lines in the journal. They need nothing only a GPU can draw. Their drawing on the processor would be a change of its own in the renderer, about 500 to 700 lines by its Windows twin.
  - Not seen yet: a machine with a real card, where drawnOn must still say gpu.
- 2026-12-23T21:28Z The way back to a card, tried with a stand-in: an empty file where a graphics card's device would be (gh-51441174519, arm64, the module with the patch).
  - With the file there, a window asks for the drivers as it did before the patch, finds only the software GPU and stays on the processor. Without it, no driver is loaded (drawn-on.no-card passes).
  - The desktop's own surfaces still open and work with the patch: every shell-menus check passes.
  - This shows the question is asked again where a card's device exists. It is not a real card: that drawnOn says gpu on one is still to be seen.
- 2026-12-23T21:28Z checked: A machine whose GPU appears late is thought through and written down: what the app does, and how one sees which painter is in use.
- 2026-12-23T22:06Z The coordinator asked whether the patch can leave a window undrawn. Read in the code: no path does. Then tried on a machine with no card (gh-51448412624, arm64).
  - Four windows whose first frame holds a plain box, a blurred one, one turned in depth, and a scene: each opened before the patch, after it, and after it with no software GPU installed.
  - All twelve are drawn, the first frame in 0.06 to 0.08 s, and the display's pictures are the same byte for byte before and after.
  - With the patch no graphics driver is loaded in any of them.
  - Not tried: a window that cannot be drawn without a GPU at all, such as a web view. The shipped module has none.
- 2026-12-23T22:44Z checked: With no GPU device, an app starts on the CPU painter without loading the software GPU: memory and first frame measured before and after; with a GPU, nothing changes (drawnOn says gpu).
- 2026-12-23T22:44Z checked: Checked by the coordinator and on main.
- 2026-12-23T22:44Z done
- 2026-12-24T06:24Z Read on the laptop by the Mac coordinator (image with the desktop b6fe0bf4): the desktop's program and the dev strip both say that the window is drawn on the graphics card. A machine with a card is not taken for one without.

## Result

On main in 4d3f412be: an app on a machine without a graphics card loads no driver, 148 to 117 MB; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS). A machine with a real card is on the list for the test PC.
