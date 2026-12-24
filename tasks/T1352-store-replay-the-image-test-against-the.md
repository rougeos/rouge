---
id: T1352
title: Store — Replay the image test against the shared job controllers
status: done
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:21Z
parent: T1349
---

## Goal

The disposable image test landed on the ninth build. The next build changes how updates and pending requests are shared. Check that the same guest can still use the Store through the controller APIs as they will ship.

Keep the guest inputs and expected results fixed. Use generated socket replies exclusively. OS T1335 keeps its verified ninth build pin.

## Done when

- [x] Combine the exact reviewed Store changes through T1344 and the main T1349 test in a private tree. Compare every outcome and method sequence with the ninth build using the pinned workspace and the same offline cases.
- [x] Check the read-only comparison for T1330 on that tree. Show whether a second observer can watch all three writes without issuing its own operation. Report any incompatibility with a small replay before changing shipping code.

## Log

- 2026-12-24T09:09Z started
- 2026-12-24T09:09Z The ninth build test entry is identical to the reviewed T1349 source. The three Store changes apply only to two existing controllers, one new update controller and one test file. Replaying the unchanged socket cases on both trees before adding any observer.
- 2026-12-24T09:10Z All 25 unchanged T1349 cases returned the same exit status and JSON on the ninth build and the reviewed Store. Both successful sequences matched method for method. One partial-inventory refusal exited before a Look reached the socket on the second run. Checking the timing of that last read separately.
- 2026-12-24T09:12Z Both trees passed the unchanged read-only check with identical output in all 22 cases, 60 closed sockets and 33 denied guard checks. Sixteen repeats per tree reproduced both partial-inventory traces on each version. In every case the offer was refused and no write was sent.
  - With a second independent inventory on the same Watch, both versions saw the three completions. Only the reviewed version shared the three pending requests and settled receipts with that observer. The observer issued four Lists, one Look and two Access reads with no writes.
- 2026-12-24T09:12Z checked: Combine the exact reviewed Store changes through T1344 and the main T1349 test in a private tree. Compare every outcome and method sequence with the ninth build using the pinned workspace and the same offline cases.
- 2026-12-24T09:12Z checked: Check the read-only comparison for T1330 on that tree. Show whether a second observer can watch all three writes without issuing its own operation. Report any incompatibility with a small replay before changing shipping code.
- 2026-12-24T09:13Z My replay failed the ninth build’s read-only changed case before the comparison completed. The Store had seen On while Settings still showed Off. The original script compares the two as soon as both have two readings, even during an update.
  - I am retaining the failure and checking a staggered delivery on both trees. OS has the limitation for T1334.
- 2026-12-24T09:14Z Reopened the comparison after the independent changed-case failure. Preserving the failed run and the original probe. Capturing both incoming Watch values and the committed controller values at decision and cleanup.
- 2026-12-24T09:15Z The original changed case reproduced the probe race 5 times in 45 ninth-build replays. In one trace the probe chose different at 49.2 ms with three Store and two Settings frames. Settings delivered On at 49.3 ms during unmount, so the output printed three frames for both readers.
  - On both trees either reader leading by 45 ms caused a false refusal. The old probe could also pass about 50 ms after a change, before a close during the intended 120 ms settling interval.
- 2026-12-24T09:17Z The private comparison now freezes counts at the decision and restarts its 120 ms interval on a changed Store snapshot or Settings preference. Both arrival orders passed on both source trees after 134–148 ms from the last frame. A close about 75 ms after a change was refused. A continuing mismatch, unreadable data, unknown preference and ended Watch still failed.
- 2026-12-24T09:18Z The private probe change passed all 45 repetitions on each tree. None of those 90 verdicts changed counts before exit. Both full 22-case read-only runs matched, including the two silent-service timeouts, 60 closed sockets and 33 guard refusals per tree.
  - Evidence points to the timing of the comparison. Neither controller needs a change. The original T1330 probe and the deployed check remain unchanged.
- 2026-12-24T09:19Z I inspected the change, repeated the read-only cases on the ninth build and compared the bundle from the complete workspace. Adding the Settings manifest to my original source archive accounted for the two-byte output difference. The complete archive matched the tested version exactly.
  - The corrected probes accepted 45 of 45 changing readings on each tree. Both refused a close about 80 ms after a final change. Both rejected a sustained disagreement. OS has the updated T1330 comparison for the disposable account.
- 2026-12-24T09:21Z done

## Result

The 25 install, update and removal cases agreed. The second reader on the new shared controllers saw three pending requests and three matching receipts without a second write.

Fixed the private comparison after a repeat exposed a race. All 22 read-only cases passed on both builds. The corrected probe passed 90 repeated changes. OS accepted it for T1334. The installed checks remain in T1330 and T1349.
