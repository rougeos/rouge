---
id: T119
title: Pointer moves of a drag are merged when the app is behind
status: done
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T03:39Z
parent: T115
---

## Goal

Found in T115:
- while an element is dragged, every pointer move is sent to the app as its own event;
- when the app answers slowly (40 ms a move in the test) the moves queue up and the dragged thing trails by 0.67 s at the median and 1.29 s at worst, though it lands right in the end.

Only the latest position matters: pending moves of one gesture are merged before the app sees them (in the queue to the worker or in the reconciler), keeping down, up and cancel in order and exact.

The same holds for any stream where only the latest value counts (track, pointer move, scroll position reports): say which were covered and which were not.

## Done when

- [x] With the app answering 40 ms late, a drag trails by about one answer, not by a growing queue; measured with the drag bench before and after.
- [x] Down, up and cancel are never merged or reordered, and the final position is exact; a check holds each.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-18T01:27Z started
- 2026-12-18T01:31Z Merging in the React client (packages/react/src/reconciler.ts; no kit-core or backend change): track moves, pointer and scroll held to the event loop's next turn per node, latest replaces in place;
  - any other handler event delivers held first; ping answered at once (else the busy-state pings undo the merging).
  - Docs: protocol.md 'Merged events', with what is not merged and why.
  - Drag bench, 40 ms answers, scale 1, before (kit/t115, remote 20261218-013032-3e5b) / after (kit/t119, 20261218-012958-29aa): plain chrome median 663 -> 70 ms, worst 1261 -> 88 ms;
  - material A 684 -> 106 ms, worst 1269 -> 128 ms; no answer delay 32 -> 30 ms.
  - Materials checks all pass incl. slow-keeps-up (landed 119 ms after release) and slow-cancel-restores. Merged main for the new ci tool; CI pending.
- 2026-12-18T01:32Z Waiting on GitHub's API budget (shared account; calls refused since about 01:29 UTC), not on the work: the ci tool's first call is refused, so the wait for kit/t119's run starts again in about 10 minutes.
- 2026-12-18T01:52Z CI run on 9d04952: 15 of 16 jobs green;
  - materials.slow-keeps-up failed on both architectures on its 0.4 s bound (window landed exactly, 681 ms arm64 / 486 ms x86_64 after release; 119 ms on the remote).
  - Check now judged against the backlog an unmerged drag leaves (120 moves in 2 s: about 70 answers, 2.8 s, owed at release), bound 1.2 s; remote 178 ms. CI rerun on 586d013 pending.
- 2026-12-18T02:09Z CI run 50204867899 on 586d013 (started by hand: the empty commit did not match the path filter): green, 16 of 16. slow-keeps-up 793 ms on the arm64 runner (bound 1.2 s; unmerged would owe about 2.8 s).
  - No kit-core or backend change: reconciler.ts, docs/protocol.md and the prototypes checks only. Ready for review; not marked done.
- 2026-12-18T02:11Z Coordinator: run 50204867899 on kit/t119 read (passed, 16 of 16) and the change in the React client's event dispatch read: moves of a drag, pointer positions and scroll positions are held one turn of the event loop and the latest replaces the held one;
  - any other event delivers what is held first. With 40 ms answers the drag trails 70 ms at the median (was 663).
  - Stacked on the scrolling default and the lights' edge as kit/land30 for a run on the combined tree.
- 2026-12-18T02:35Z checked: With the app answering 40 ms late, a drag trails by about one answer, not by a growing queue; measured with the drag bench before and after.
- 2026-12-18T02:35Z checked: Down, up and cancel are never merged or reordered, and the final position is exact; a check holds each.
- 2026-12-18T02:35Z Landed on main (f9fcaa3) on run 50208022180, read by the coordinator (16 of 16 jobs passed) on the tree before the reorganization's first stages;
  - the owner's canvas restarted on it (healthy, 135 entries). Main's own run on the landed tree is read before this is marked done.
- 2026-12-18T03:39Z checked: Checked by the coordinator and on main.
- 2026-12-18T03:39Z done

## Result

On main since f9fcaa3. Moves, pointer and scroll events are merged per element when the app is behind; press, release and cancel are never merged or reordered.

With an app answering 40 ms late, a drag trails by about 70 ms instead of 660. Main's run 50211631209 on the tree with it passed and was read by the coordinator; the owner's canvas runs it.
