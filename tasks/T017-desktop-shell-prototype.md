---
id: T017
title: Desktop shell prototype
status: done
owner: components agent
area: kit
created: 2026-12-16
updated: 2026-12-17T21:28Z
---

## Goal

The third whole-screen prototype: a simulated desktop in the canvas holding Files and Messages as windows, with the open layout questions as compare entries.

## Done when

- [x] Checked by the orchestrator and on `main`.

## Log

- 2026-12-17T07:18Z started
- 2026-12-17T07:18Z Plan: apps/prototypes/desktop/, a simulated desktop holding Files and Messages as windows on one fake database, click to focus and raise (no moving or resizing: window management is another job).
  - Compare entries for Q149 (b) and (c): A, macOS-like (a global menu bar at the top with the focused app's menus, the clock and status, and a dock);
  - B, a taskbar (menus inside the window, a taskbar with the apps and the clock). Asked the coordinator whether WindowFrame may gain an opt-in controls-at-end prop for B.
- 2026-12-17T07:25Z Window frame controls at the end and the menu row under the title bar built; desktop prototype with the two layouts (global menu bar and dock; menus in the window and a taskbar) on one fixture.
  - Pictures of every existing window-frame and prototype entry are identical to main's (28 of 28, decoded pixels, scale 2, light and dark); only the two entries that use the new props differ.
- 2026-12-17T07:31Z Commit a0094d0 on branch t017 (local).
  - Checks: prototypes behaviour (files, messages, desktop) 63 passed, 0 failed,
  - including 15 new desktop checks for both layouts (focus by press, background focuses none, dock and taskbar focus, global and in-window menus act, first press on an inactive window only focuses it, controls at the end, no paint change on hover, which fails when a hover fill is added);
  - settled 0 failures; typecheck clean. Not run: the components suite, conformance, cargo tests.
- 2026-12-17T08:09Z CI pictures failure (Help in the global menu bar, light, 1.69 pt): the label is in place (cap top and baseline on the same rows as File, Edit, Window).
  - The measure was fooled: the bar's material over the wallpaper's gradient drifts from the sampled fill toward the bottom (about 2 of coverage per row in light), which with the p's stem carried the descender's rows over the band's 12% share.
  - The band now ignores pixels within 5% of the background; Help measures 0.02 pt, and its box moved 1 pt reads -0.98 / +1.02. checks.mjs also prints each failure as a FAIL line. Snapshots running.
- 2026-12-17T08:18Z coordinator: the workflow's pictures job fails on this change (run 50002325722): the Help title in layout A's menu bar measures 1.69 pt off center, light only.
  - The 15 desktop checks pass on both architectures. Back with the components agent to find whether the label or the measure is wrong (no exception for the button); not landed.
- 2026-12-17T08:19Z Help's measure fix is cfe497c on kit/t016-fix; snapshots at both scales pass, including both desktop entries.
- 2026-12-17T21:28Z checked: Checked by the orchestrator and on `main`.
- 2026-12-17T21:28Z done

## Result

On main since 2026-12-17 (landing head 44ec988).

Read by the coordinator before landing: run 50049242223 on the combined branch, all ten jobs green on arm64 and x86_64 (components behaviour 438, the Tasks app 90, conformance 187, pictures 86 at both scales).

After landing, on the Mac: the native module rebuilt, the canvas reopened from main with 122 entries from 26 files and no errors in its log; pictures rendered from main by our renderer and looked at.

Two layouts in the canvas to compare: a global menu bar with a dock, and menus in the window with a taskbar; 15 behaviour checks.

The choice between them, and the sizes and colors the agent chose, are the owner's (asked as T079).
