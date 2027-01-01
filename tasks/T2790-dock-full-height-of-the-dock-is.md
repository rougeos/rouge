---
id: T2790
title: Dock: full height of the dock is clickable for the item at that position
status: done
owner: apps-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T15:33Z
parent: T780
---

## Goal

Owner feedback (2026-12-30):

"Same feedback for the dock that I gave for the menu bar: the full height of the dock should be clickable for the item at that location, even more so since we display the tooltip for the full height."

Despite T2469 extending the strip under an item, clicking across the full vertical height of the dock at an item's horizontal position (above the icon inside the dock's top padding, over the icon, and below down to the bottom of the dock / screen edge) does not consistently activate the item even though hovering anywhere in that vertical span already shows the item's tooltip.

Make the entire vertical height of the dock clickable (primary click and right click) for the item at that horizontal position, matching the tooltip hit area and the menu bar fix.

## Done when

- [x] Primary click and right click anywhere along the full vertical height of the dock (top edge through icon to bottom edge / screen edge) activate the item at that horizontal position
- [x] The clickable hit area matches the vertical span that displays the item's tooltip
- [x] Checked on both architectures with regression tests covering top edge, bottom edge, and gaps between items

## Log

- 2026-12-30T12:24Z started: The lead coordinator delegated this temporarily to Apps. Checking what T2469 covered at the screen edge and where both buttons miss a dock item. Branch kit/t2790-dock-full-height. Kit reviews and lands.
- 2026-12-30T12:25Z T2469 starts the press at the tile, 12 pt below the dock’s top in regular size and 10 pt in small. The tooltip and context menu wrap the full height. Its tests checked clicks on the last screen row and required the shorter button in both size checks. Extending the live test to the top with both buttons, shown and auto-hidden.
- 2026-12-30T12:27Z 12:27 UTC pushed test-only b287fd244b to kit/t2790-dock-full-height. Hosted dock trials on unchanged product code started on arm64 gh-52749859408 and x86_64 gh-52749859212. Both found the built modules.
- 2026-12-30T12:29Z Implemented one height for each item’s button, name and menu. The press shade and keyboard ring stay on the tile. Local types and 24 component checks passed. The dock suite passed 95 with three filesystem and Linux skips. Vite+ lint is clean. Its formatter also flags both original files on the base commit, pending T2702.
- 2026-12-30T12:30Z 12:30 UTC pushed the fix 718885eb08 to kit/t2790-dock-full-height. Hosted trials arm64 gh-52750269733 and x86_64 gh-52750269648 cover the dock unit suite and its four behavior parts, including keyboard focus and folders.
- 2026-12-30T12:31Z The unchanged dock’s hosted checks have been underway four minutes. Their output becomes available when the job finishes. Preparing a separate pass that clicks every row in both sizes, away from the main suite’s time budget.
- 2026-12-30T12:32Z Testing every row of both dock sizes in an extra arm64 trial, gh-52750640414. It alternates between two running apps and checks the tooltip, focus and right-click menu each time.
- 2026-12-30T12:33Z Both original-product trials failed exactly four checks each (arm64 gh-52749859408, 156 s for the dock, x86_64 gh-52749859212, 145 s). At y=720 the name and right-click menu appeared, but primary click left the app behind, both always shown and after reveal. The regular button began at 48 in its surface, the small at 46, versus 36 for each dock. Gaps and lower edges passed.
- 2026-12-30T12:36Z 12:36 UTC pushed 82a3af3226, adding right-click pass-through in gaps and reporting setup and menu closure explicitly. Kit 52751277648 is underway on both architectures. On unchanged implementation 718885eb08, arm64 trial gh-52750640414 passed all 296 rows, every row across regular 80 and small 68, always shown and after reveal, both buttons and name. Preparation took 50 s, trial 128 s.
- 2026-12-30T12:36Z checked: Primary click and right click anywhere along the full vertical height of the dock (top edge through icon to bottom edge / screen edge) activate the item at that horizontal position
- 2026-12-30T12:36Z checked: The clickable hit area matches the vertical span that displays the item's tooltip
- 2026-12-30T12:36Z The same check of every row is running on x86_64, gh-52751372812, on the final test including right clicks between the items.
- 2026-12-30T12:38Z Green on 718885eb08. Each architecture passed 98 dock units and 140 behavior checks (dock 91, folders 20, kept folders 13, keys 16). The buttons start at 36 in both sizes and reach the last screen row. Arm64 gh-52750269733 took 38 s to prepare and 395 s to run. X86_64 gh-52750269648 took 57 s and 398 s. The final head adds stronger test assertions only.
- 2026-12-30T12:38Z checked: Checked on both architectures with regression tests covering top edge, bottom edge, and gaps between items
- 2026-12-30T12:38Z The dock’s before and after screenshots matched pixel for pixel throughout the bottom 116 rows on each architecture, including the room for the tooltip. In the hosted keyboard screenshots, the menu sits above the dock and the ring still follows the tile.
- 2026-12-30T12:40Z Reviewed the changed bounds, tile-only shade and focus ring and the edge results on both processors. The final branch diff at 82a3af3226 applies cleanly to desktop 81 at 61bede27ca. The remaining gate is Kit run 52751277648.
- 2026-12-30T12:40Z On head 82a3af3226, x86_64 gh-52751372812 passed all 296 rows with both buttons and matching names, plus gaps and ends, with 60 s to prepare and 87 s to run. Kit 52751277648 began both builds in parallel and is the remaining check.
- 2026-12-30T12:42Z Six minutes into Kit 52751277648, both builds passed (5m18s arm64 and 5m44s x86_64), both compositors passed and the first unit job passed. All 30 Linux test jobs have begun. Waiting for their results, with a limit of 13:07 UTC.
- 2026-12-30T12:59Z At 22m, both conformance suites, both JavaScript unit suites, arm64 Rust units and pictures, and both behavior shard 8 jobs passed. The dock’s shard 6 is running on both architectures. No failure so far.
- 2026-12-30T13:04Z Kit 52751277648 on 82a3af3226 passed all 38 scheduled jobs, verdict received after 27 minutes. Both behavior-6 logs checked. Each has 140 dock-related passes, zero failures or unjudged cases, including the final gap assertions. The dock took 152 s on arm64 and 140 s on x86_64. Branch kit/t2790-dock-full-height ready for Kit review and landing. No run remains.
- 2026-12-30T13:05Z I verified the published head, full Kit verdict and both behavior logs. The change applies cleanly to joint-81 at 61bede27ca. Sent the branch and evidence to Kit for review and landing in the desktop.
- 2026-12-30T13:05Z blocked: Kit to review and land kit/t2790-dock-full-height at 82a3af3226. Full Kit 52751277648 passed.
- 2026-12-30T13:54Z Read by the Kit coordinator and joined to Build 81 (kit/joint-81 at 2584f44128). It lands with that build's full runs.
- 2026-12-30T15:33Z done

## Result

On main with the desktop's 81st build (c0b80c9d85). It reaches a computer with image 33.
