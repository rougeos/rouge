---
id: T2892
title: Windows: maximizing aligns to the dock's actual edge, not its shadow
status: in-progress
owner: t2892-maximize-dock
area: kit
created: 2026-12-31
updated: 2026-12-31T07:42Z
parent: T2751
---

## Goal

When maximizing a window, its bottom edge (or side edge when the dock is on a side) aligns to the dock's shadow instead of the dock's actual drawn edge.

Owner, 2026-12-30 (M1 Air on Image 34):

Also, and it's related to the bug I reported last time about windows not aligning to the actual dock edge, but the same thing is happening while maximizing (it aligns to the dock shadow instead).

T2751 fixed dragged-edge alignment in desktop/compositor/src/align.rs to use the dock's real drawn edge rather than its shadow/surface bounds. Apply the same real-dock-edge geometry to window maximization (and check tiling/snapping/usable work area so maximized and snapped windows meet the dock's real edge consistently).

## Done when

- [ ] Maximizing a window aligns its edge cleanly to the dock's actual drawn edge (matching T2751's dragged-edge alignment) instead of stopping at the dock's shadow.
- [ ] Check snapping/tiling and bottom/side dock positions for the same shadow-vs-edge gap.
- [ ] Verified with a red-before-fix compositor check on both architectures and landed on main.

## Log

- 2026-12-31T07:40Z assigned: t2892-maximize-dock
- 2026-12-31T07:42Z started
- 2026-12-31T07:42Z Cause: the dock kept its own height plus 8 points on each side, so a maximized window ended 8 points over the drawn dock (chosen with the dock's drawings; no decision or owner's word asks for that gap). Repair in the dock's own numbers: it keeps up to one point over its drawn edge, where a dragged window lines up. Every user of the usable area follows; no compositor change. Pushed; checks running next.
