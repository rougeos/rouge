---
id: T307
title: Lists: a list at its end loses its end when width and height change in one step
status: done
owner: t674-canvas-zoom
area: kit
created: 2026-12-21
updated: 2026-12-23T22:44Z
---

## Goal

Found by the prototype-windows agent (T304, 2026-12-21): in the Messages prototype's thread, a list kept at its end, the last message ends up out of view when the window narrows and shortens in one step (980x640 to 640x420).

A change of the height alone, or of the width alone, keeps it in view. The existing check covers only a change of height.

A list that is at its end stays at its end through any change of its size, in one step or several.

## Done when

- [x] A check that resizes both ways in one step, seen failing first
- [x] Landed on main on a run the coordinator has read

## Log

- 2026-12-23T19:12Z assigned: t674-canvas-zoom
- 2026-12-23T19:13Z started
- 2026-12-23T19:14Z First answer under way: is it still there on kit/base-d3 (3818613bc)? A hosted job (gh-51416240199) at scale 1 and 2: the Messages thread at its end through nine changes of the window's size, and the Tasks app started under sway and our compositor, resized as it opens and changed in scale.
- 2026-12-23T19:35Z The coordinator's word (#7897): make the renderer patch, with a check that fails without it (both painters, scale 1 and 2), and the neighbor case: a list not at its end must not jump to it.
- 2026-12-23T19:37Z On kit/t307-list-ends at 043eb8e77: the check (part list-ends, both painters, scale 1 and 2) and the proposed renderer patch, kept-end-before-layout-shift.patch, against ebdc7cf0.
  - The rule reads where the list was before the layout moved its offset with the rows.
  - The neighbor case is a fault of the same rule: a list short of its end by exactly what the layout moves it by was taken to the end. Read in the code; the trial says whether it shows.
  - frame_keep_y, which I first thought would do, is reset only by the developer tools.
  - A hosted trial runs (gh-51420880155): without the patch first, then with it.
- 2026-12-23T20:03Z First trial (gh-51420880155): with the patch, prototypes, lists, list-top, scroll-place, table-in-view and template pass, 0 failures.
  - The new check proved nothing: its rows did not wrap in the narrow window, so it passed without the patch too. Mended; it now fails by itself when no row changes height. Second trial, with the Messages prototype beside it: gh-51425912507.
- 2026-12-23T20:39Z The check proves the fault now (hosted, gh-51428484673, both painters, scale 1 and 2).
  - Without the patch 16 of its cases fail: both ways smaller, narrower and taller, a height made smaller, many steps.
  - With the patch 12 of those pass, and the case of a list short of its end passes. Left: both ways smaller ends at its end, but its first frame does not draw the last row. Looking for the reason in the order of the layout and the rule.
  - lists, list-top, scroll-place, table-in-view and template pass with the patch.
- 2026-12-23T20:41Z Second form of the patch, on kit/t307-on-main a22a38164 (from today's main): the rows at the end are built in the frame that takes the list there. Not compiled before its trial, gh-51433394590.
  - The case of a list short of its end proved nothing so far: it passes without the patch too. The check now tries 30 distances.
- 2026-12-23T21:04Z Trial of the second form of the patch (gh-51433394590, hosted arm64, both painters, scale 1 and 2).
  - Without the patch 20 of the check's 40 cases fail. With it 40 of 40 pass, and lists, list-top, scroll-place, table-in-view and template pass.
  - The case of a list short of its end is shown now: 360 points short, which is what the layout moves it by, it jumped to its end without the patch and stays with it.
  - The check now stands at that distance on purpose instead of trying 30; a last trial with five repeats follows.
- 2026-12-23T21:04Z A correction: bec5842e8 changed only the part's time limit, not the check, whatever its message says; its run was stopped. The check that stands at the exact distance, and the patch's notes, are 0eb736097. Its trial: gh-51437808164 (without the patch, with it, five repeats, prototypes, tables, tasks).
- 2026-12-23T21:28Z Ready for the coordinator: kit/t307-on-main 2acae041153f92a22179138a0a90eab8347c9a74, with the patch against ebdc7cf0.
  - gh-51437808164 (hosted arm64): 20 of 40 cases fail on the pin as it is; with the patch 40 of 40, six times in a row; prototypes and tables pass.
  - That job is marked failed only because it asked for a part 'tasks' that the suite does not have.
  - Not run: x86_64, macOS, the Tasks app's own tests. The check lands with the pin that has the patch; it fails on today's.
- 2026-12-23T21:28Z checked: A check that resizes both ways in one step, seen failing first
- 2026-12-23T22:16Z Judged in the fifth tree's run 51443097444: every line of the part list-ends passes (26 s).
- 2026-12-23T22:42Z The fifth tree's run (51443097444 on 0658efee2, with the renderer's new pin): list-ends passes 40 of 40 on arm64 and on x86_64. It is a Linux check, so macOS does not judge it.
- 2026-12-23T22:44Z checked: Landed on main on a run the coordinator has read
- 2026-12-23T22:44Z done

## Result

On main in 1cdb7ed05: a list at its end stays there when its width and height change in one step; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).
