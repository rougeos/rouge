---
id: T044
title: Lists: no animation when items are added, removed or moved
status: done
owner: scrolling agent
area: kit
created: 2026-12-17
updated: 2026-12-17T05:52Z
---

## Goal

The owner (2026-12-16): "the list animations (new items/removed items/moved items) are buggy. Either we do no animations at all for now, or we need to properly fade in/out the new/old items, and properly move the items, even when scroll moves at the same time."

For now: none.

Every list (children of a view, List, Table, Sidebar, the template list) shows an added, removed or moved item at its final place in the first frame that shows the change, with nothing fading or sliding, also while the list is scrolling.

The proper animation is T045, later.

## Done when

- [x] A check on drawn frames: add, remove and move, in each kind of list, at rest and during a glide; every row at its final place in the first frame of the change, nothing between.
- [x] Whatever still moves is fixed at its cause (the removed-row slide is fixed in the renderer by 5ebad690c, landing with the sidebar batch).
- [x] No app, prototype or component asks for list motion; the canvas's Motion entry that shows it is retired until T045.
- [x] Checked by the coordinator, looked at on the owner's Mac, and on main.

## Log

- 2026-12-17T01:34Z the owner added: identity follows React keys, and a list that is remounted or has a different key never animates (recorded for T045; here it means the check also covers a remounted list and a list whose key changes)
- 2026-12-17T01:35Z started
- 2026-12-17T01:40Z Branch t044-lists from the coordinator's land6 (renderer pin 5ebad690c).
  - Writing one check for every kind of list: a test app with plain keyed children, the virtual list, the template list, List, Table and Sidebar, changed by buttons pressed through inspect (add top/middle/end, remove, keyed move, move between groups, remount, new key), at rest and during a glide;
  - the backend's drawn-frame record gains opacity, scale, leaving and name so the check sees fades and wrong rows.
- 2026-12-17T02:11Z Check written (packages/components/test/lists.py, app test/app/lists.tsx): 6 kinds x 8 changes (add top/middle/end, remove 3, keyed move, move between groups, remount, new key), at rest and during a flick's glide, plus a control list with layout and fade that must be caught.
  - On the land6 tree (renderer 5ebad690c): 96 of 96 pass, the control's 3 caught.
  - Nothing in the reconciler, core or backend matched rows by position: virtual rows are keyed by the row's node (React key), template rows by record key.
- 2026-12-17T05:06Z The first version of the check judged rows by their drawn place with a free offset, so rows sliding together looked like scrolling, and it passed on the renderer before the fix too.
  - Now rows are judged in the content (the renderer's own scroll offset per element added back) and the content's origin must not move:
  - against the renderer just before 5ebad690c it fails 15 cases (rows after a removed row hold the gap and slide in every growth-stack list: virtual, template, List, Table, Sidebar; plain children do not).
  - Waited about 2.5 h for that build in the shared lock (behind the one-at-a-time compile of the renderer's main crate).
- 2026-12-17T05:11Z On land6 (renderer 5ebad690c): lists.* 108 of 108 pass (6 kinds x 9 changes, at rest and gliding) and the control is caught 3 of 3; nothing further moves, so no fix beyond 5ebad690c was needed.
  - Commits 4351bfb and 0b4b72b on branch t044-lists.
  - Finding for T045: a list whose own React key changes but keeps its test id keeps the renderer's scroll position and momentum (the renderer's element identity is the test id within its parent), while a remounted parent starts fresh.
- 2026-12-17T05:11Z checked: A check on drawn frames: add, remove and move, in each kind of list, at rest and during a glide; every row at its final place in the first frame of the change, nothing between.
- 2026-12-17T05:11Z checked: No app, prototype or component asks for list motion; the canvas's Motion entry that shows it is retired until T045.
- 2026-12-17T05:11Z checked: Whatever still moves is fixed at its cause (the removed-row slide is fixed in the renderer by 5ebad690c, landing with the sidebar batch).
- 2026-12-17T05:12Z Correction: the 2.5 h build wait was mostly the Mac asleep on battery (offline about 18:40 to 21:04), not the compile queue.
- 2026-12-17T05:52Z checked: Checked by the coordinator, looked at on the owner's Mac, and on main.
- 2026-12-17T05:52Z done

## Result

On main since 2026-12-17 (a1c909e), in the canvas on the Mac after a rebuild (118 entries, every file loaded, no errors in its log).

Checked by the coordinator on Linux on the combined tree:
- components behaviour 409 PASS 0 FAIL, tasks behaviour 90 PASS, every picture, restart, switches;
- conformance 158 PASS, 1 FAIL (first-frame on two Menu entries, T067).

lists.py: every kind of list lands added, removed and moved rows in one frame, at rest and during a glide (Linux, drawn frames).

On the Mac the canvas was opened and its pictures looked at; a list change frame by frame was not measured there, the owner's eyes in the canvas are that check.
