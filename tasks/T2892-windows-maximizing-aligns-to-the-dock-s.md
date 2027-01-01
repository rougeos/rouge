---
id: T2892
title: Windows: maximizing aligns to the dock's actual edge, not its shadow
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T10:51Z
parent: T2751
---

## Goal

When maximizing a window, its bottom edge (or side edge when the dock is on a side) aligns to the dock's shadow instead of the dock's actual drawn edge.

Owner, 2026-12-30 (M1 Air on Image 34):

Also, and it's related to the bug I reported last time about windows not aligning to the actual dock edge, but the same thing is happening while maximizing (it aligns to the dock shadow instead).

T2751 fixed dragged-edge alignment in desktop/compositor/src/align.rs to use the dock's real drawn edge rather than its shadow/surface bounds. Apply the same real-dock-edge geometry to window maximization (and check tiling/snapping/usable work area so maximized and snapped windows meet the dock's real edge consistently).

## Done when

- [x] Maximizing a window aligns its edge cleanly to the dock's actual drawn edge (matching T2751's dragged-edge alignment) instead of stopping at the dock's shadow.
- [x] Check snapping/tiling and bottom/side dock positions for the same shadow-vs-edge gap.
- [x] Verified with a red-before-fix compositor check on both architectures and landed on main.

## Log

- 2026-12-31T07:40Z assigned: t2892-maximize-dock
- 2026-12-31T07:42Z started
- 2026-12-31T07:42Z Cause: the dock kept its own height plus 8 points on each side, so a maximized window ended 8 points over the drawn dock (chosen with the dock's drawings; no decision or owner's word asks for that gap). Repair in the dock's own numbers: it keeps up to one point over its drawn edge, where a dragged window lines up. Every user of the usable area follows; no compositor change. Pushed; checks running next.
- 2026-12-31T08:01Z First hosted run, arm64: maximized window 1 point over the drawn dock at scales 1 and 2, both sizes, pixman and graphics; folders and dock keyboard checks pass. The scale 1.75 lines failed only because the check measured with a rounded screen height; it now counts pixels. Rerunning on both processors.
- 2026-12-31T08:14Z Counted in pixels on arm64: with the repair a maximized window ends 1 point over the drawn dock (1, 2 and 2 rows at scales 1, 1.75, 2); without it 8 points (8, 14, 16 rows). Same on pixman and graphics, both dock sizes. Before and after pictures looked at, light and dark. Last runs on both processors now.
- 2026-12-31T08:26Z arm64 at ad4e4a0582 (run 52929414669): the dock part passes whole, and the check is red without the repair (8 points at every scale). x86_64 run 52929436736 is still going.
- 2026-12-31T08:27Z Ready for the coordinator: kit/t2892-maximize-dock at ad4e4a0582. Both processors pass the dock part (arm64 run 52929414669, x86_64 run 52929436736), and the new check is red without the repair on both (8 points at every scale, pixman and graphics). Not on main yet. There is no side dock and no window tiling in the desktop, so there was nothing to check there; no X11 app was run.
- 2026-12-31T08:27Z checked: Maximizing a window aligns its edge cleanly to the dock's actual drawn edge (matching T2751's dragged-edge alignment) instead of stopping at the dock's shadow.
- 2026-12-31T08:27Z Read by the coordinator, looked at in pictures, and joined to the 85th build. A maximized window ends 1 point over the dock's drawn edge, before 8; new windows and their largest size follow. The spec says it.
  - Side docks and tiling do not exist yet: when they come, they read the same usable area.
  - Open: the owner's laptop, with image 36.
- 2026-12-31T09:16Z assigned: kit-coordinator
- 2026-12-31T09:16Z In the 85th desktop build, whose last whole runs on both processors are going now. It reaches main when they are green.
- 2026-12-31T10:51Z checked: Check snapping/tiling and bottom/side dock positions for the same shadow-vs-edge gap.
- 2026-12-31T10:51Z checked: Verified with a red-before-fix compositor check on both architectures and landed on main.
- 2026-12-31T10:51Z done

## Result

On main with the 85th desktop build. A maximized window ends 1 point above the dock's drawn edge; before, 8. There are no side docks and no tiling yet, so there was nothing to repair there. To be seen on the laptop with image 36.
