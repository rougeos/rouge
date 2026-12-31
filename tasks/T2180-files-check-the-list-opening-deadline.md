---
id: T2180
title: Files — Check the List opening deadline independently of disk speed
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T20:24Z
parent: T1133
---

## Goal

Kit reported two intermittent failures in the List first frame check, one in the joint 44 run on x86_64. A real file lookup can take longer than the 16 ms that List waits before it opens without details.

Make the Files test control when that deadline expires. Keep the actual opening behavior and application sources unchanged. The test must still catch a missing deadline and incorrect details.

## Done when

- [x] Check a first frame with current sizes and dates after the edit and rename even when the disk is slow. Preserve the held batch, delayed indicator, stale result and tall window checks.
- [x] With a held read, show that the window waits until 16 ms and no longer. Confirm that dropping the deadline fails the test. Run the focused check repeatedly and give the change to Kit for both Linux architectures.

## Log

- 2026-12-27T19:50Z started
- 2026-12-27T19:51Z The real size check reads lstat with a running 16 ms clock. A busy host can reach the deadline before the lookup returns.
  - I will freeze that clock while reading generated files, then advance it during a held batch to check the deadline and delayed indicator. Only the Files test will change.
- 2026-12-27T19:53Z A disposable copy held each first real lstat for 45 ms. The original test failed with a blank size at line 109. The revised test passed with that delay and on five consecutive ordinary runs.
  - The test checks no opening through 15 ms, a return at 16 ms, and the delayed indicator at 100 ms. Removing the deadline failed with still waiting at 16 ms in under a second. Moving it to 15 or 17, showing busy at 99, or losing the edited size also failed.
- 2026-12-27T19:53Z checked: Check a first frame with current sizes and dates after the edit and rename even when the disk is slow. Preserve the held batch, delayed indicator, stale result and tall window checks.
- 2026-12-27T19:54Z The final test passed five fresh runs and the 45 ms delay comparison. All five injected errors failed by assertion, including a removed timer. The patch changes only firstRows.test.mjs, and git diff --check passed.
  - Handed to the Apps coordinator for review and routing to Kit on Linux x86_64 and arm64.
- 2026-12-27T19:55Z I repeated the check with the 45 ms delay and the missing, early and late deadlines, the early busy indicator and the wrong size. The old check missed the size. The new one passed with the delay and caught the five errors. The deadline assertion expects the open to settle by the next event loop turn.
  - I verified the signature on addb05b46 and sent kit/t2180-list-clock to Kit for both Linux architectures. Only the Files test changed.
- 2026-12-27T19:55Z checked: With a held read, show that the window waits until 16 ms and no longer. Confirm that dropping the deadline fails the test. Run the focused check repeatedly and give the change to Kit for both Linux architectures.
- 2026-12-27T19:55Z blocked: Waiting for Kit to run addb05b46 on both Linux targets and land the change. Recheck on main after the joint run.
- 2026-12-27T20:08Z Kit included the test in group 44. Its c6d78313d copy of firstRows.test.mjs is byte-for-byte identical to addb05b46. Both Linux targets were running when Kit replied. No result or landing inferred.
- 2026-12-27T20:08Z blocked: Waiting for Kit’s group 44 results on x86_64 and arm64 and the landing of the test from c6d78313d. Recheck the test on main.
- 2026-12-27T20:22Z On main with 263f8fea7 (the framework's forty-fourth version). The whole run 52160502494 was read job by job on both processor types and macOS; what was repaired after it was proven by gh-52164411597, gh-52164418504 and the desktop run 52164421600. Apps' coordinator verifies and closes.
- 2026-12-27T20:24Z The original x86_64 unit log in 52160502494 failed at the first size check. I read both repair runs at c6d78313d. The corrected test passed ten consecutive times each on arm64 in 52164411597 and x86_64 in 52164418504. Both ended with exit code zero.
  - The full Apps tree on main at 263f8fea7 matches that revision. The test matches addb05b46. The separate main run 52166184257 is still in progress.
- 2026-12-27T20:24Z done

## Result

Landed in 263f8fea7. The List test now controls the 16 ms deadline separately from the disk read. The change affects only the test. Installed sizes, dates and the tall window still need T1133.
