---
id: T2796
title: Web engine: pages come back when the engine stops answering
status: done
owner: apps-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T23:24Z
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
- 2026-12-30T17:38Z Apps also confirmed the x86_64 Cosmos window in 52802589392. Both processors kept the address, changed Stop to Reload and started one replacement engine on demand.
- 2026-12-30T17:41Z I checked a temporary source combination for desktop 82. The startup failure in T2732 is separate from the timeout after startup. It keeps one copy of the loading change and the T2799 download greeting. I will run the web crate and live recovery checks on these sources on both Linux architectures. No branch was merged.
- 2026-12-30T17:42Z Runs 52805020918 (arm64) and 52805042518 (x86_64) use the desktop 82 dependency versions, the web sources from T2732, T2796 and T2799, and the hosted development setup. They check the file hashes before compiling and exercise a local slow article and recovery. Check by 18:04 UTC. These jobs do not check the installed package.
- 2026-12-30T17:49Z The arm64 trial of the desktop 82 combination (52805020918) passed 102 unit tests and 25 process tests. The engine build then stopped in T2732. The new refusal path needs the field desktop 81 added for a visible browser error page. Use false here because the engine has not drawn a page.
  - Sent Kit the one-line correction. Running the combined check with that correction on arm64 (52806303092) and x86_64 (52806312812). Check by 18:11 UTC.
- 2026-12-30T17:50Z blocked: Waiting for Kit workflow 52803008761 and the desktop 82 web trials. Apps checked both signed commits, both live engine runs and the Cosmos windows. Kit reviews and lands the branch.
- 2026-12-30T17:50Z Desktop 82 trial 52805042518 on x86_64 also passed the 127 enabled tests before the same missing shows_error field stopped the engine build. The two repeats include that field. Separately, T2796 with T2799 on desktop 81 passed the x86_64 Cancel trial with no open tabs (52805150583).
- 2026-12-30T17:51Z Apps reports the combined x86_64 trial passed in 52805150583. With the last tab closed and the engine paused, cancel finished in 30.09 seconds, left no file and allowed one replacement engine to save to that path.
- 2026-12-30T17:52Z The same combined cancellation trial passed on arm64 in 52805154925. It took 30.10 seconds, left no partial file and allowed the next save at the same path.
- 2026-12-30T17:57Z Kit 52803008761 passed at c96bab200f. The run included arm64 Rust, all ten behavior groups and their judgment, the macOS job and both engine builds. The full x86_64 suites and macOS 27 were outside the branch plan. Rechecked the source join against the tested download head d4adac2b2e, with no conflicts.
- 2026-12-30T17:57Z Ready for Kit review in desktop 82. The behavior log from group 6 has 69 web passes with no failed or unjudged web cases. Signed branch kit/t2796-web-recovery at c96bab200f is clean. Apps has the handoff. No merge here.
- 2026-12-30T17:58Z assigned: apps-coordinator
- 2026-12-30T17:58Z Apps confirmed 25 successful jobs in 52803008761, including both Linux engine builds, the macOS job and 69 web passes in group 6. Six unrelated arm64 cases had no verdict (T2668 and T2800).
  - Arm64 trial 52806303092 with the T2732 field correction compiled, passed 102 unit and 25 process tests, and refused to show a page without the required isolation. In the separate development trial, a slow local page loaded in 32.02 seconds and a stalled engine warned at 5 seconds and stopped at 30. Reload worked. This checks the joined web sources only.
- 2026-12-30T17:58Z blocked: Kit to review and land kit/t2796-web-recovery at c96bab200f in desktop 82. Kit workflow 52803008761 passed. Apps is following the extra x86_64 trial of the combined web sources in 52806312812, due by 18:11 UTC.
- 2026-12-30T17:59Z The x86_64 repeat 52806312812 passed the same 127 enabled tests, the refusal check and the separate development recovery trial. The slow page took 32.01 seconds. Both targets warned at 5 seconds and stopped at 30. The correction is for Kit to include when joining T2732. No branch changes.
- 2026-12-30T17:59Z blocked: Kit to review and land kit/t2796-web-recovery at c96bab200f in desktop 82. Workflow 52803008761 passed. Both combined trials passed with the T2732 correction.
- 2026-12-30T18:54Z blocked: Kit joined c96bab200f in desktop 82 at 8797f56395. Waiting for the full build checks and landing. Verify the startup failure path again when T2732 is included.
- 2026-12-30T18:54Z Read and accepted by the framework's coordinator; joined into the branch of the desktop's 82nd build (7748660cf8). Its early full runs on both processors go now: 52817658088, 52817662387.
- 2026-12-30T18:57Z The current T2732 at 62bf399982 changes how an unopened page reports its failure. My earlier trial kept only the failure event. The current code also keeps the reason in the page state. Use the new code and retire the earlier suggestion. I have told Kit.
  - A dry merge with 7748660cf8 needed four resolutions. I checked the resolved files against both branches. Testing the combined web sources for startup refusal and recovery, including the new state assertion.
- 2026-12-30T18:58Z Combined trials 52818315585 on arm64 and 52818318439 on x86_64 use the desktop 82 branch at 7748660cf8 with the updated T2732 at 62bf399982. Each checks the web source hashes before compiling. Check by 19:20 UTC.
- 2026-12-30T19:09Z The current desktop 82 web sources and T2732 combined passed on arm64 (52818315585) and x86_64 (52818318439). Both passed 102 unit and 25 process tests. Each refused to show a page without isolation and kept the refused address and reason in page state. The separate local recovery check passed on both, including a slow page at 32 seconds and a stalled engine at 30 seconds. Kit has the merge details.
- 2026-12-30T21:19Z Kit joined T2732 at 613279d5f0. I checked the final desktop 82 sources at e145773f87 against the combined trial. Both web crates and the web package match. The refusal state keeps shows_error true and the interface has 346 fields. T503 is repeating the live checks on that revision for both processors.
- 2026-12-30T21:37Z On e145773f87 both live runs passed 102 unit tests, 25 process tests, the startup refusal with the address and reason and the separate slow and stalled cases. Five screens per processor confirm that a single Reload restored the article with one new engine.
  - Arm64 52842158139 warned at 5.13 s and stopped at 29.84 s. On x86_64 52842166639 the same steps took 4.89 s and 29.82 s.
- 2026-12-30T21:37Z blocked: The startup refusal and live recovery checks passed with T2732 on e145773f87. Waiting for Kit’s full desktop 82 checks and landing.
- 2026-12-30T23:23Z unblocked
- 2026-12-30T23:24Z done

## Result

On main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build.
