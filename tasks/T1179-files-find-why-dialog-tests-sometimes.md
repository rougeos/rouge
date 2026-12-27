---
id: T1179
title: Files — Find why dialog tests sometimes wait indefinitely for a listing
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:06Z
parent: T659
---

## Goal

Kit saw two timeouts in eight runs on the combined tree. One stalled while checking a reused request ID during transfer preparation. Another stalled while checking a list of distinct visible files. The same suite had previously stalled for eleven minutes.

Find the point where progress stops, determine whether the application or the fixture is responsible, and correct it before the next shared build. Preserve both assertions and keep the existing time limits.

## Done when

- [x] Produce a repeatable ordering that explains the stall or capture where both waits stop. Check whether the real window can encounter the same problem.
- [x] Show that the check now finishes with the problematic ordering and repeat the affected suite. Report times and how many runs completed. Keep the other dialog checks.
- [x] Review the change, then confirm it on both Linux architectures in the shared tree before landing.

## Log

- 2026-12-24T02:23Z started
- 2026-12-24T02:23Z Inspecting where both tests wait in the combined tree, starting with the shared listing observer and request reuse. Will force the troublesome order and preserve all assertions and time limits.
- 2026-12-24T02:27Z On macOS one of 12 unforced traced runs delivered rename events for item-998.png and item-999.png from setup during confirmation. The new listing correctly retired the old choice. Open then waited on a result that needed a fresh selection.
  - Injected the same ordering in each check. The reused ID test lost its evidence and reported reselect, so the target read could not begin. Both had already received their listing.
  - An unavailable watch passed a trial but causes a new subscription read. Using a quiet registered watch for stable confirmation checks preserves that distinction. Existing live and unavailable-watch coverage stay separate.
- 2026-12-24T02:28Z checked: Produce a repeatable ordering that explains the stall or capture where both waits stop. Check whether the real window can encounter the same problem.
- 2026-12-24T02:29Z The test-only revision keeps a registered quiet watch for confirmations relying on unchanged rows or identity checks. An unexpected refusal now fails before the dependent wait. No application change or wait increase.
  - On macOS, 24 of 24 full dialog runs completed in 294–470 ms each, averaging 355 ms. All 49 applicable checks passed each time, with the two Linux byte-path checks skipped. Separate FolderCache run passed 27 and skipped 15, including a passing live replacement check.
- 2026-12-24T02:30Z Reviewed the test change and repeated the dialog suite eight more times. All eight passed 49 checks and skipped two Linux cases. Signed f3ea6b0ba and handed it to Kit. The real chooser still rejects a selection whose listing changed.
- 2026-12-24T02:31Z Pinned the replay to baddffb8e and repeated it at f3ea6b0ba. All four original runs caught both dependent waits. All four revised runs completed both checks. The signed change matches the reviewed single-file patch.
  - A real chooser can see the same invalidation and ask for a fresh choice or accept cancellation. The test stalled because it waited for success without either action.
- 2026-12-24T02:31Z checked: Show that the check now finishes with the problematic ordering and repeat the affected suite. Report times and how many runs completed. Keep the other dialog checks.
- 2026-12-24T02:31Z blocked: Awaiting the shared Kit check on both Linux architectures and coordinator landing.
- 2026-12-24T02:50Z Verified that e69a28390 in kit/joint-g0 carries the reviewed f3ea6b0ba change. Applying the eleven Apps changes to main reproduced every Apps file at 5064ce351. The shared Linux checks are still pending.
- 2026-12-24T04:11Z In shared Kit run 51506102329 at 02425fd8d. Applied the 17 Apps changes to main separately and matched the complete Apps source tree. Arm64 was still running at 04:08 UTC. The x86_64 jobs follow it. T1212 tracks the joint follow-up.
- 2026-12-24T04:16Z T1216 isolates late setup events for the two additional static tests. The previous and next real folder watchers retain their normal behavior. The new tests are in the next batch after 51506102329.
- 2026-12-24T05:06Z unblocked
- 2026-12-24T05:06Z Landed as 016dc7f37 on main. Compared all of apps and kit at 3687a4105 with the tested 02425fd8d8. Both match. Read the arm64 and x86_64 results of 51506102329. Each passed 630 app tests and 65 Files window checks. Two tests for an absent decoder skipped on each.
- 2026-12-24T05:06Z checked: Review the change, then confirm it on both Linux architectures in the shared tree before landing.
- 2026-12-24T05:06Z done

## Result

Delayed setup notifications could invalidate a selection in two dialog tests. The tests now keep their listings stable and fail immediately on an unexpected refusal. Four forced replays caught the old waits and all four completed after the change. The real dialog still rejects stale choices.
