---
id: T2415
title: Picture checks: one red line hides no other
status: done
owner: t822-split-view
area: kit
created: 2026-12-28
updated: 2026-12-28T17:17Z
---

## Goal

The picture checks (`kit/packages/components/test/snapshots.sh`) run all of their steps and fail at the end, so that one red line hides no other.

Today the script stops at its first red check. On 2026-12-28 the split view's entries were red in a joint run, and behind them, unseen, the drawn icons' entry was red too (T822, T2386).

## Done when

- [x] A red step does not stop the ones after it, and the script still fails
- [x] A step that ends with an error and says nothing gets a line of its own, and one that does not end in time still ends the script
- [x] A test of it runs in the unit job, each case seen red with its fault put back

## Log

- 2026-12-28T15:14Z Written on `kit/t2415-every-picture-check`, on kit/joint-63. Every step runs; the script lists the red ones and fails at its end. A step out of time still ends it at once.
  - The new test of the script's flow has 4 cases, and 5 faults put back each turn theirs red. A hosted job runs the real script now.
- 2026-12-28T15:27Z checked: A red step does not stop the ones after it, and the script still fails
- 2026-12-28T15:27Z checked: A step that ends with an error and says nothing gets a line of its own, and one that does not end in time still ends the script
- 2026-12-28T15:27Z checked: A test of it runs in the unit job, each case seen red with its fault put back
- 2026-12-28T15:27Z Commit 55375db58. The real script in a hosted job (gh-52323621781): it passed the red line at scale 1, ran every step, 1355 pass and 8 fail, named the two red steps and failed at its end. The 8 are the drawn icons' (T2386), which that head does not repair yet.
  - Not seen: the real script ending green, and the new test inside the workflow's own unit job. Ready for the coordinator.
- 2026-12-28T15:28Z Read and accepted by the coordinator: 55375db58 (kit/t2415-every-picture-check), for the 64th build.
- 2026-12-28T17:17Z done

## Result

On main with the 64th build (642944739). One red line of a picture check hides no other.
