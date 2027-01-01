---
id: T3114
title: Task Manager: its check with a real window runs nowhere
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T23:23Z
---

## Goal

Task Manager has a check that opens its window and goes through it (check.py in its test folder). No workflow and no suite runs it, so a fault in it goes unseen.

Run once by hand for desktop 94 (hosted run 53198011179, arm64): 42 passed, 1 failed. The window was expected to say that app activity is unavailable, and still said that it was reading when the wait ended.

How a part is added: kit/docs/ci.md. Kit helps where the framework is in the way.

## Done when

- [x] The red line about unavailable app activity is explained, and repaired where it is wrong
- [x] The check is a part of the behaviour checks that a change to Task Manager runs

## Log

- 2027-01-01T20:57Z started
- 2027-01-01T21:03Z Cause, by reading the code: since T2649 (29 December) the running apps are read once the helper has said the starts, or after 2 s without a word. The check's stand-in helper said no starts, so the window said it was reading for just over the check's 2 s wait. The app is right; the stand-in is not. Being reproduced in hosted job gh-53198854172. Repair and the new part task-manager (shard 8, also on the short path) are on kit/t3114-task-manager-check.
- 2027-01-01T21:12Z Head d09c24bf75 on kit/t3114-task-manager-check. The red line was the check's fault, reproduced in gh-53198854172: with a stand-in that says no starts the window says unavailable after 2.16 s, with one that says them after 0.17 s. The desktop's helper says them at once.
  - Green: arm64 gh-53199326937 and x86_64 gh-53199333112, 43 PASS, 0 FAIL, 0 UNJUDGED, node tests 41/41, types.
  - Proof it fails (gh-53199320525): Force Quit made to end one start only gives 3 FAIL; a missing piece gives UNJUDGED.
  - Adds about 12 s (build 3 s, part 9 s) to shard 8, and the same to the short path's apps-screens. No whole kit run was started.
- 2027-01-01T21:12Z checked: The red line about unavailable app activity is explained, and repaired where it is wrong
- 2027-01-01T21:12Z checked: The check is a part of the behaviour checks that a change to Task Manager runs
- 2027-01-01T21:13Z started
- 2027-01-01T21:13Z Read and accepted by the coordinator at d09c24bf75, and given to Kit for desktop 95. The red line was the check's own fault; Task Manager is unchanged. Six other checks that nothing runs are in T3117.
- 2027-01-01T23:23Z On main with desktop 95 (238692235e; kit 53209731947 and desktop 53209782582, both processors, no failure).
- 2027-01-01T23:23Z done
