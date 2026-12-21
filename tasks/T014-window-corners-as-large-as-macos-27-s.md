---
id: T014
title: Window corners as large as macOS 27's
status: done
owner: motion agent
area: kit
created: 2026-12-16
updated: 2026-12-17T02:27Z
---

## Goal

The owner: "I'm going to want bigger rounded corners on the window itself to match macOS 27. With curvature continuity of course."

Measured in the test VM and set as one token that everything in a window's corner follows.

## Done when

- [x] The radius and shape measured on macOS 27.
- [x] One token; a compare entry beside today's 12 pt.
- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-17T01:16Z moved from the components agent to the motion agent, to run in parallel with T012 (owner, 2026-12-16: still seeing the old window style)
- 2026-12-17T01:16Z started
- 2026-12-17T01:24Z Measured in the test VM (macOS 27.0.1, scale 1): AppKit reports a corner radius of 16 pt for every window kind tried (title bar only, unified toolbar with items, toolbar with sidebar, full-size content, compact toolbar, inactive);
  - the captured masks are identical across kinds and between top and bottom corners.
  - Fitted to the mask (outermost pixel row left out: it is lighter, a hairline): our continuous corner fits best at a nominal 17.8 pt, largest gap 0.20 pt; at a nominal 16 it is 1.28 pt off;
  - a circle fits at 16.8 with 0.43 pt; the commonly published iOS-style continuous corner at 16.55 with 0.25 pt.
- 2026-12-17T01:28Z Where things sit against the corner on macOS 27 (same windows): title bar 32 pt with the close button's centre at 16,16;
  - with a toolbar 52 pt and the centre at 26,26 (compact toolbar: 40 pt, centre about 19,20); the last toolbar item 8 pt from the right edge and the top.
  - These follow the bar, not the radius. Token chosen: rounded-window = 18 (our continuous corner at 18 matches AppKit's 16 within 0.2 pt).
  - Building the frame change and a compare entry.
- 2026-12-17T01:31Z checked: The radius and shape measured on macOS 27.
- 2026-12-17T01:31Z checked: One token; a compare entry beside today's 12 pt.
- 2026-12-17T01:31Z Ready for review: commit 27b0c9f on branch t014-window-corners (based on main 8523a02). rounded-window = 18 in design/theme.css and tokens.md (with the measurement); the window frame uses it;
  - controls on the corner's diagonal (19 pt, 26 with a toolbar); toolbar's last item 8 pt from the right.
  - Entry 'Window frame / Window corners: compare' (today's 12 beside 18).
  - Check test/window-corner.mjs, wired into snapshots.sh: drawn corner within 0.29 pt of macOS's measured outline at scale 1 (0.30 at 2), controls at 19,19 and 26,26;
  - checks.mjs passes on the window entries; type check clean. Note: docs/scrolling.md's corner clearance treats AppKit's 16 as our 16; by this measurement it is our 18.
- 2026-12-17T02:27Z done

## Result

Window corners at macOS 27's radius (16 pt on macOS, matched by our continuous corner at 18), the window controls on the corner's diagonal, a compare entry beside today's 12.

Checked by the coordinator on Linux (build, type check, all pictures with the corner check at both scales, 248 behaviour checks) and on main;

the owner's open canvas hot-reloaded it and its own picture of Files was looked at.
