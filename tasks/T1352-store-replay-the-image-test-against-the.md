---
id: T1352
title: Store — Replay the image test against the shared job controllers
status: in-progress
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:13Z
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
