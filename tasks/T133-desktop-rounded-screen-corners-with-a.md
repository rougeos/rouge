---
id: T133
title: Desktop: rounded screen corners with a top bar that follows them, as a switch to try
status: done
owner: desktop look agent
area: kit
created: 2026-12-18
updated: 2026-12-18T06:15Z
---

## Goal

The owner, 2026-12-18: "I'd think that I'd like to try the look of for the desktop: rounded corners for the entire desktop (with curvature continuity). And adapting the topbar in consequence to that. It might be an option, and maybe only on laptops."

A look to try, not a decision: in the canvas's desktop entries a switch rounds the four corners of the whole desktop with continuous-curvature corners (black outside them, as a display's bezel), at a few radii, and the top bar adapts (its items clear the curve, its ends follow it).

Shown also: a window filling the screen and the dock near the bottom corners. Default stays square.

What it would mean in the real compositor (drawn above everything, left out of screenshots and screen sharing, per display, off on external displays) is written down as notes for the shell work, not built.

## Done when

- [x] A switch on the desktop entries: square (default) and rounded at two or three radii, light and dark, with the top bar adapted; pictures looked at
- [x] Notes for the compositor: where the corners are drawn, screenshots, per-display and laptop-only, full-screen apps
- [x] The workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T02:25Z started
- 2026-12-18T02:28Z Branch kit/t133 from origin/main (5bd4d9a). Read both desktop entries.
  - The renderer's rounded clip already follows the continuous curve (a superellipse of 1.25 r, the windows' curve), so no Rust change.
  - Plan: the switch below the Materials desktop (its picture unchanged at the default), the mask as a wrapper, two small props on the desktop (the bar's frame, the windows' places for the cases).
  - Pictures from a headless canvas on a build machine, with the native module of main's workflow run (no local compile).
- 2026-12-18T02:40Z Pushed kit/t133 (56c64b1): the switch under the Materials desktop (Screen corners: Square default, 10, 16, 22; Top bar: items clear the curve / on the corner's centre / floating strip; Case: windows, in the corners, filling with own or screen's corners),
  - mask = clip with the continuous curve over black, no Rust change.
  - Check corners.* in apps/prototypes/test/behaviour.py (part prototypes, shard 3): 11 PASS on a build machine.
  - Pictures in build/t133 (light and dark, scale 1 and 2, every radius and bar fit, close-ups of both top corners, the cases). Notes for the compositor: kit/docs/screen-corners.md.
  - Waiting on the workflow run.
- 2026-12-18T02:40Z checked: A switch on the desktop entries: square (default) and rounded at two or three radii, light and dark, with the top bar adapted; pictures looked at
- 2026-12-18T02:40Z checked: Notes for the compositor: where the corners are drawn, screenshots, per-display and laptop-only, full-screen apps
- 2026-12-18T02:40Z Merged origin/main (T119's event merging, a materials check's bound; no conflict) and pushed 22cfac0; the first run was cancelled by that push.
- 2026-12-18T03:00Z Workflow run 50211297599 on 22cfac0 passed: all 16 jobs green (arm64 and x86_64). Shard behaviour-3 (arm64) ran the 11 corners.* checks, all PASS.
  - Ready for the coordinator to look at; nothing marked done.
- 2026-12-18T03:02Z Landed on main (c8b9028) on run 50211297599, read by the coordinator (16 of 16). No Rust change. The owner's canvas reloaded it (136 entries, healthy);
  - the entry rendered from main on the Mac's renderer at its default and looked at:
  - the desktop is as before with the three switches under it (Screen corners: Square, 10, 16, 22; Top bar: items clear the curve, on the corner's centre, floating strip; Case: windows, in the corners, filling with own corners, filling with the screen's).
  - The rounded states looked at in the agent's pictures from the Linux renderer (16 pt with the bar's items clearing the curve; the 22 pt corner magnified: a continuous curve, the first item clear of it).
  - Open questions for the compositor are in kit/docs/screen-corners.md. The global-menu-bar entry does not have the switch yet (T125 is in that bar).
  - Main's run is read before this is marked done.
- 2026-12-18T04:38Z The owner, 2026-12-18, after trying it in the canvas: "That's not bad. I think we might do it by default on some laptops, especially on macs that already have their top corners rounded."
  - And two more options to add: "A more rounded floating strip (like our rounded variants of select: fully rounded but still with curvature continuity)." and "Black menu bar, the wallpaper under and windows are clipped in a rounded area."
  - Not a decision yet ("might"): recorded as the direction in kit/docs/screen-corners.md with the two options.
  - Also owed: the same switch on the Desktop prototype's global-menu-bar entry, which is where the owner first looked for it; it was left off because T125 was in that bar, and T125 is landing.
- 2026-12-18T04:38Z Follow-up from the owner: two more top-bar options (a fully rounded floating strip; a black bar with the desktop rounded under it) and the switch on the Desktop prototype's entry.
  - Branch kit/t133b from origin/kit/land39.
- 2026-12-18T04:52Z Waited about 8 minutes for land39's workflow build to have the native module for pictures (no local compile).
- 2026-12-18T04:57Z Pushed kit/t133b (2291cf44, on kit/land39):
  - Top bar gains Capsule (radius half the height, the pill controls' continuous curve; gap 6, or concentric at 22 with gap 8) and Black bar (band in the dark appearance's inks, the wallpaper, windows and dock in an area with the screen's radius at all four corners);
  - both strips' hairline line-2. The corners, mask and fits moved to desktop/screen-corners.tsx, shared by the Desktop prototype's entry (its switch under the note; default unchanged).
  - Case row gains 'Up at the bar'. corners.* checks: 17 PASS on a build machine. Pictures in build/t133b.
  - Docs: the owner's direction, the new options, a panel's own corners as an open question.
- 2026-12-18T05:20Z Workflow run 50228547403 on kit/t133b (2291cf44) passed, 16 of 16 jobs green (the two box-image jobs skipped); shard behaviour-3 arm64: 277 PASS, 0 FAIL, the 17 corners.* among them.
  - T127 is not on main yet: the merge of main (and the check that the new options keep the other rows' choices, corners.switches-kept) is still to do once it lands.
- 2026-12-18T05:25Z Merged origin/main (T127, and land39 as landed) into kit/t133b: 0b7382d0.
  - Black bar: the window-material control moves off the band into T127's switches panel at the top end (the control has no ink for a black band in light). corners.switches-kept extended through the capsule and the black bar.
  - Locally the 18 corners.* checks pass.
- 2026-12-18T05:39Z Run 50232124558 on kit/t133b (0b7382d0, main merged) passed: 16 of 16 jobs green, box-image jobs skipped.
  - The Desktop entry's picture at Square compared with main's (run 50228891487, 47735a7b): the screen (above the note and the new switches) is identical pixel for pixel, light and dark, scale 1 and 2. Ready for the coordinator.
- 2026-12-18T05:42Z The two further top-bar options (a capsule; a black bar with the wallpaper and windows clipped to a rounded area) and the switch on the Desktop prototype's entry landed on main as 070136a6;
  - run 50232124558 on the branch with main merged read by the coordinator, all 16 jobs passed; the landed files equal the tested ones.
  - The owner's canvas reloaded them without a restart (145 entries, none failed).
- 2026-12-18T05:43Z checked: A switch on the desktop entries: square (default) and rounded at two or three radii, light and dark, with the top bar adapted; pictures looked at
- 2026-12-18T06:15Z checked: The workflow run read by the coordinator; landed on main
- 2026-12-18T06:15Z done

## Result

Five top-bar fits for rounded screen corners are in the canvas, on the materials desktop and on the Desktop prototype (070136a6); main's run 50234058768, which covers it, passed in full.

Left with the owner: which fit, whether it is the default on some laptops, and which corners to round on a panel that is itself rounded only at the top.
