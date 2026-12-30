---
id: T2796
title: Web engine: pages come back when the engine stops answering
status: in-progress
owner: apps-t2796
area: kit
created: 2026-12-30
updated: 2026-12-30T17:38Z
---

## Goal

Today an engine that has stopped answering leaves its pages still: they are told as silent after five seconds and stay so until the app is restarted. An engine that ends by itself is started again; one that hangs is not.

Seen in a trial, not in daily use.

## Done when

- [x] When the engine stops answering for good, its pages say so and can be loaded again without restarting the app
- [x] A page that only takes long is not ended for it
- [x] A check covers it on both processors

## Log

- 2026-12-30T17:16Z started: Apps is carrying this for Kit on kit/t2796-web-recovery. Compare an unresponsive engine with an engine serving a slow page. Verify recovery on both processors. Kit reviews and lands.
- 2026-12-30T17:18Z The engine already answers a numbered question on its main thread, independently of page load. Reload can end a silent engine by hand. The timer itself stops at the first warning, so an engine that never replies can keep every page silent indefinitely.
- 2026-12-30T17:21Z The existing worker now ends a running engine after 30 seconds without the same numbered reply. Its pages still warn after five seconds and can reload immediately. A stopped page clears its loading flag so a toolbar can offer Reload during an interrupted visit. Added checks for per-page reload, profiles, shutdown and late messages.
- 2026-12-30T17:23Z Pushed bbd9d9e9cf on kit/t2796-web-recovery with the timer, the app-facing note and a live engine check. Hosted trials 52801768870 (arm64) and 52801786058 (x86_64) are running. The same local visit is tried first with a slow server and then with the engine held.
- 2026-12-30T17:24Z Hosted trial 52801894068 checks Kit web warnings, late replies, the new stand-in test and existing startup, recovery and shutdown cases before the full workflow.
- 2026-12-30T17:27Z Trial 52801894068 passed Clippy on all Kit web targets and the late-reply test. Cargo rejected the list of process tests before starting them. Retrying with the names passed to the test runner.
- 2026-12-30T17:30Z The real x86_64 engine passed in 52801786058. The slow page loaded in 32.09 seconds in its original engine. Holding the engine during the next visit made both pages warn at 5 seconds and stop at 30. Each reloaded separately. Run 52802423540 passed all five arm64 process cases, including slow startup, early Reload, recovery after a pause and app shutdown.
- 2026-12-30T17:30Z checked: When the engine stops answering for good, its pages say so and can be loaded again without restarting the app
- 2026-12-30T17:30Z checked: A page that only takes long is not ended for it
- 2026-12-30T17:30Z Pushed c96bab200f with the process and late-message regressions. Production code and the real engine check are unchanged from bbd9d9e9cf. The Kit workflow is next.
- 2026-12-30T17:32Z Live arm64 passed in 52801768870. The page took 32.02 seconds with no engine restart. Holding the engine made both pages warn at 5 seconds and stop at 30. Reload restored the last document on the interrupted page, then the other page in the same fresh process. Both web engine jobs have passed on Kit run 52803008761. The remaining jobs are running.
- 2026-12-30T17:32Z checked: A check covers it on both processors
- 2026-12-30T17:36Z The three-way comparison against download work at 9d4ac19858 is clean. Its pending save keeps an engine without a page alive. Cancel asks for an answer, so a missing answer follows the same 30-second limit. The combined behavior is under test by Apps.
- 2026-12-30T17:36Z Apps checked the live Cosmos window on arm64 against desktop 81. In 52802546865 the warning was still up at 40 seconds. In 52802385615 Stop changed to Reload after 30 seconds. The original address stayed visible. Pressing Reload restored the article with one new engine. See T503 for timings.
- 2026-12-30T17:38Z Apps verified the same recovery in the x86_64 Cosmos window in 52802589392. Both Linux targets kept the address and only revisited the page on Reload. I checked that the production sources on c96bab200f match both window trials.
- 2026-12-30T17:38Z Apps reports the Cosmos window, accessibility trees and visit count passed the arm64 trial on bbd9d9e9cf (52802385615). The same trial on desktop 81 stalled (52802546865).
