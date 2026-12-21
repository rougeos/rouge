---
id: T142
title: Shadows: every shadow token gets a dark-mode value
status: done
owner: look agent
area: kit
created: 2026-12-18
updated: 2026-12-18T06:43Z
parent: T127
---

## Goal

The owner, 2026-12-18: "For the request I had to strengthen the window shadow in dark mode, we might need to strengthen the base token we use, since that shadow is just pretty much invisible in dark mode. Actually: all the shadow tokens need adjusting in dark mode."

So the fix is at the tokens, for every elevation (controls, popovers and menus, tooltips, dialogs and sheets, windows), not in the window alone: on a dark ground a shadow of the light appearance's strength does not show, so each token gets a dark value of its own.

## Done when

- [x] Every shadow token has a dark value, chosen by looking and by measurement (the edge of the raised surface against a dark ground behind it, in numbers) and with macOS's dark appearance as the reference for how a raised surface is told from what is under it;
  - the light values unchanged
- [x] The window's shadow in dark mode comes from its token, not from a special case; whatever T127 added for the window alone is folded into the tokens
- [x] A canvas entry shows every elevation, before and after, light and dark, on a plain dark ground, a wallpaper and over another window; pictures viewed by the coordinator
- [x] kit/design/tokens.md updated; the workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T05:10Z started
- 2026-12-18T05:13Z Measured in the macOS test VM (macOS 27.0.1, 1x; build/t142/shadows.swift and menu.swift, numbers only).
  - Window, shadow alpha by distance below the bottom edge: light key 0.42@1px, 0.31@2, 0.28@8, 0.22@16, 0.10@32, 0.03@48, 0@64;
  - dark key 0.98@1px (a near-opaque 1 px outline), 0.56@2, 0.49@8, 0.39@16, 0.18@32, 0.05@48: the same extent, about 1.8 times as opaque.
  - Not key: light 0.16@2, 0.11@8, 0.03@16; dark outline 0.90, then 0.34@2, 0.22@8, 0.06@16.
  - Dark windows have a 1 px light rim inside the edge (edge pixel 70,69,72 against 43,42,45 inside; top 78 against 52).
  - Native menu over a #929292 ground, darkening in levels below: light 19@1pt, 11@6, 4@12, 0@24; dark: a near-black 1 px outline (127 levels), then 23@1, 14@6, 5@12;
  - light rim inside in dark (bottom edge 177 against 140).
- 2026-12-18T05:20Z Found on the way (not T142's to fix): the software renderer draws CSS linear gradients about 45 degrees off. bg-linear-to-b draws from the top end corner to the bottom start corner, bg-linear-to-br draws straight down, bg-linear-to-r leans down.
  - The compiler hands over the right angle (to-b = 180). The probe pictures are in build/t142/grad.
  - No conformance case covers gradients. The comparison entry uses a solid mid-blue wallpaper instead.
- 2026-12-18T05:21Z Tokens: every shadow has light and dark layers (dark-only layers transparent in light and the reverse; the backend now skips a layer transparent in the drawn appearance, so each appearance draws only its own).
  - Light unchanged; dark adds a dark outline (0.5 pt for 2xs/xs/sm, 1 pt above) and a darker, tighter lift;
  - new shadow-menu (menus, popovers) and shadow-window / shadow-window-inactive (T127's dark values folded in, Window.tsx has no dark: special case).
  - Entry 'Shadows: every elevation, before and after' (replaces T127's window entry) and test/shadows-elevation.mjs: 69/69 at scale 1 and 2. Dark, menu, levels darker right outside the edge before -> after: dark ground 3 -> 10, wallpaper 12.5 -> 40.5, over a window 4 -> 12;
  - dialog 6 -> 13.8, 25.6 -> 55, 7.9 -> 16.8; light identical on all three grounds.
- 2026-12-18T05:36Z Rebased on main (T127 landed as 8645bf2f): kit/t142 = origin/main + one commit e87e49ee, pushed.
  - Local checks on the build machine: behaviour all parts 0 failures (516 PASS), snapshots.sh all checks pass, shadows.elevation 69/69 at both scales, components unit 18/18;
  - style unit test for shadow-floating's layer count updated (3 -> 6 layers).
- 2026-12-18T05:40Z Found while measuring: on main, tests/bench/window_drag.py no longer drags.
  - It presses the middle of the Files window's top 12 pt, and since the unified toolbar (land38) that is the view control, so it records 0 frames: before and after, light and dark.
  - For T142 a scratch copy grabs the bar 40 pt past the title instead. The tracked bench is left alone because T135 is changing it; the coordinator is told.
- 2026-12-18T05:43Z Frame cost on the CPU painter, measured as the Materials desktop's median encode per frame while a window is dragged (scratch copy of window_drag.py), before/after pairs, interleaved.
  - Dark, scale 1: 82.8/83.1, 94.5/92.2, 136.4/135.8 ms. Dark, scale 2: 379/350, 387/365, 400/405 ms.
  - Light, one run each: 169/139 ms at scale 1 and 631/570 ms at scale 2. No difference beyond noise, as expected: the window's dark values are T127's and a transparent layer is skipped.
  - The build machine was loaded (load 3 to 7).
- 2026-12-18T05:47Z Run 50233539576 (e87e49ee): every job green except unit, on both architectures, and conformance, still running when read.
  - The unit failure was the kit-macros tiwi test, which counts shadow-md's layers: 2, now 5. Fixed in the next commit and checked locally with cargo test -p kit-core -p kit-style-resolve -p kit-macros.
  - Pushed, and waiting on the new run.
- 2026-12-18T06:02Z Run 50234921525 on 5ad6559d passed. Every arm64 job and macOS are green, and every x86_64 job had passed too except conformance (x86_64), which was still running and does not decide the run.
  - Branch kit/t142 is main plus three commits: e87e49ee, a85326d2 and 5ad6559d.
  - Pictures are in build/t142: after/ has the new entry and its measurements at both scales, menus/ has the real menus, popover and tooltip, grad/ has the gradient probe, and bench.txt has the frame cost.
  - Finished on my side and ready for the coordinator; nothing is marked done.
- 2026-12-18T06:11Z Landed on main as 77fef2d4 (signed); run 50234921525 on the branch read by the coordinator, 16 of 16; the landed files equal the tested ones apart from two comments the cleanup had changed on main.
  - The Mac's module rebuilt (the backend skips a transparent shadow layer) and the canvas reopened;
  - the shadow entries and the materials entries rendered from main with the Mac's renderer, 16 entries, none failed;
  - the dark popup menu over an image looked at: the dark outline parts it from the picture.
  - Found by the agent and not part of this task: the renderer draws linear gradients about 45 degrees off (a task follows), and the drag benchmark recorded no frames on main (fixed on kit/t135-4).
- 2026-12-18T06:43Z checked: Every shadow token has a dark value, chosen by looking and by measurement (the edge of the raised surface against a dark ground behind it, in numbers) and with macOS's dark appearance as the reference for how a raised surface is told from what is under it;
  - the light values unchanged
- 2026-12-18T06:43Z checked: The window's shadow in dark mode comes from its token, not from a special case; whatever T127 added for the window alone is folded into the tokens
- 2026-12-18T06:43Z checked: A canvas entry shows every elevation, before and after, light and dark, on a plain dark ground, a wallpaper and over another window; pictures viewed by the coordinator
- 2026-12-18T06:43Z checked: kit/design/tokens.md updated; the workflow run read by the coordinator; landed on main
- 2026-12-18T06:43Z done

## Result

On main as 77fef2d4; main's run 50237207287 on that commit passed.

Every shadow token has light and dark layers;

the window's dark shadow comes from its token;

the entry 'Shadows: every elevation, before and after' rendered with the Mac's renderer and looked at by the coordinator (a dark popup menu over an image keeps its outline).

Gradients found drawn about 45 degrees off on the way: T151.
