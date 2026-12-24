---
id: T1037
title: Checks: the helpers of behaviour.py move to tests/lib
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-24T05:25Z
blocked: Finished in kit. Waits for the landing of kit/t1037-last-imports (886d88a0a) and for the apps to change the import lines of two checks.
---

## Goal

Stage 1 of the organization review (kit/docs/organization-review/2026-12-23.md, finding 2; T1022).

packages/components/test/behaviour.py is a check, and 89 other files import it for its helpers: the verdicts, waiting, clicking, reading the tree. A check that needs only one of them loads all the others, which is how a macOS step came to need files made for Linux.

The helpers move to tests/lib, in moves only, with no change of behavior, one commit a group. The checks then import them from there.

The coordinator, 2026-12-23: "the shared helpers out of behaviour.py into tests/lib, on a branch from kit/joint-e0 as it is after my next push, in moves only, no change of behaviour, one commit a group."

## Done when

- [x] The helpers other checks take from behaviour.py live in tests/lib, and nobody imports behaviour.py for them
- [x] Every commit only moves code: no line inside a helper is edited, and the names stay
- [x] The same checks run with the same names and the same counts, before and after

## Log

- 2026-12-23T20:52Z started
- 2026-12-23T20:54Z The moves are made on kit/t1037-check-helpers, from kit/joint-e0 561377b63, one commit a group: tests/lib/checks.py (the verdicts), driving.py (keys, clicks, waiting), reading.py (the app's tree).
  - A script compared them: 18 helpers are the same text, 26 that only behaviour.py uses stayed, and the 92 checks that changed bind the same names. Four files had the path to tests/lib only through behaviour.py and now set it themselves.
  - behaviour.py takes the names back, so branches in flight and the apps' two checks go on working.
- 2026-12-23T20:55Z Pushed: kit/t1037-check-helpers 0013b70da, four commits. One hosted job, gh-51435942970, runs 18 parts with the move and again without it, and loads every check's file both ways; the verdicts' names are compared.
- 2026-12-23T21:04Z Merged the joint tree at 2307dd7cf, as the coordinator offered: no conflict. The new pinch check now takes its verdicts from tests/lib as well. Head b06a6d549.
- 2026-12-23T21:41Z Job gh-51435942970: with the move 18 parts give 993 passes, 1 failure, 1 not judged. Without it the job reached 834 of those verdicts before its limit of 45 minutes, and all 834 are the same, in the same order.
  - The one failure, lifetime.sway.line.sandboxed, is there without the move too: the job built the module without the checks' hooks, as T306 says.
  - Every one of the 222 check files loads, or refuses to, as it did before.
  - The eight parts not reached are run both ways in a second job on the merged head, with the hooks: gh-51444761350.
- 2026-12-23T22:01Z The second job, gh-51444761350, on the merged head with the checks' hooks built in: the nine parts left give 211 passes and 1 not judged with the move, and the same without it, in the same order. No failure.
  - The joint tree was merged again, at 64db3c63f, and its new check of soft hyphens takes its helpers from tests/lib too; that one line has not been run. Head d6e6bf302.
  - The first item stays open: two checks of the apps (apps/files, apps/settings) still take their helpers from behaviour.py. They are the apps coordinator's, who is told; they go on working as they are.
- 2026-12-23T22:01Z checked: Every commit only moves code: no line inside a helper is edited, and the names stay
- 2026-12-23T22:01Z checked: The same checks run with the same names and the same counts, before and after
- 2026-12-23T22:02Z In the fifth tree, with the check of soft hyphens moved over too (it was written meanwhile). Two of the apps' own checks still take the helpers from behaviour.py, which hands them on: they work as before.
- 2026-12-23T22:02Z blocked: Finished and reported; d6e6bf302 is in the fifth tree. Waits for the tree's full run and its landing, which are the coordinator's, and for the apps to change two import lines.
- 2026-12-23T22:44Z On main in 42340973e. The first item is ticked once two apps' checks take the names from their new place; the painter's helpers are T1076.
- 2026-12-24T05:06Z started
- 2026-12-24T05:06Z Read again on main: beside the two files of Apps, four newer checks of kit take check and failures by way of behaviour.py. Moved in 886d88a0a on kit/t1037-last-imports: import lines only. The four parts before and after: gh-51514720373.
- 2026-12-24T05:15Z Job gh-51514720373 (arm64): launcher, launcher-pools, window-parent and surface-material give 85 passes before the change and the same 85, by name, after it. No failure, nothing left unjudged.
  - Ready to land: kit/t1037-last-imports, 886d88a0a, 4 files, 4 lines in and 5 out. Not run on x86_64 or macOS.
  - Two files still import the old way, both of the apps: apps/files/test/check.py and apps/settings/test/provider/check.py. The first item stays open until they change.
- 2026-12-24T05:15Z blocked: Finished in kit. Waits for the landing of kit/t1037-last-imports (886d88a0a) and for the apps to change the import lines of two checks.
- 2026-12-24T05:20Z The last four of kit's own imports are in the next tree (886d88a0a). Two files of the apps are left; their lines are with the apps coordinator.
- 2026-12-24T05:23Z checked: The helpers other checks take from behaviour.py live in tests/lib, and nobody imports behaviour.py for them
- 2026-12-24T05:25Z The two files of the apps are done too (T1246) and in the next tree. The task closes as the tree lands.
