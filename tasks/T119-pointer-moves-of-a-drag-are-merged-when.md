---
id: T119
title: Pointer moves of a drag are merged when the app is behind
status: in-progress
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T01:32Z
parent: T115
---

## Goal

Found in T115: while an element is dragged, every pointer move is sent to the app as its own event; when the app answers slowly (40 ms a move in the test) the moves queue up and the dragged thing trails by 0.67 s at the median and 1.29 s at worst, though it lands right in the end. Only the latest position matters: pending moves of one gesture are merged before the app sees them (in the queue to the worker or in the reconciler), keeping down, up and cancel in order and exact. The same holds for any stream where only the latest value counts (track, pointer move, scroll position reports): say which were covered and which were not.

## Done when

- [ ] With the app answering 40 ms late, a drag trails by about one answer, not by a growing queue; measured with the drag bench before and after.
- [ ] Down, up and cancel are never merged or reordered, and the final position is exact; a check holds each.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-18T01:27Z started
- 2026-12-18T01:31Z Merging in the React client (packages/react/src/reconciler.ts; no kit-core or backend change): track moves, pointer and scroll held to the event loop's next turn per node, latest replaces in place; any other handler event delivers held first; ping answered at once (else the busy-state pings undo the merging). Docs: protocol.md 'Merged events', with what is not merged and why. Drag bench, 40 ms answers, scale 1, before (kit/t115, remote 20261218-013032-3e5b) / after (kit/t119, 20261218-012958-29aa): plain chrome median 663 -> 70 ms, worst 1261 -> 88 ms; material A 684 -> 106 ms, worst 1269 -> 128 ms; no answer delay 32 -> 30 ms. Materials checks all pass incl. slow-keeps-up (landed 119 ms after release) and slow-cancel-restores. Merged main for the new ci tool; CI pending.
- 2026-12-18T01:32Z Waiting on GitHub's API budget (shared account; calls refused since about 01:29 UTC), not on the work: the ci tool's first call is refused, so the wait for kit/t119's run starts again in about 10 minutes.
