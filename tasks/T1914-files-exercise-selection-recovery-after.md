---
id: T1914
title: Files — Exercise selection recovery after the first folder read fails
status: done
owner: Files restore test agent
area: apps
created: 2026-12-27
updated: 2026-12-27T03:34Z
parent: T1906
---

## Goal

Cover T1906 with a deterministic regression through the real Files restore and folder cache logic. Check restoration of the same item and rejection of a replacement. Supersede recovery with a newer action, including closing during the wait.

Keep the tests in the existing Files suites. Production changes have a separate owner.

## Done when

- [x] The original code fails on a temporary error with the original folder returned. A new item with the same name stays unselected.
- [x] Check independent cancellation cases, including late results, with a focused replay. Report the exact checks that ran and those still waiting for the shared run.

## Log

- 2026-12-27T02:19Z started: Reading the previous replay and the existing Files tests at eb14b58d04. Memory pressure is elevated, so test runs wait for normal pressure.
- 2026-12-27T02:21Z The existing windowless launch harness uses real window state, SQLite and folder reads. A generated nested folder can be moved aside and returned, then prepareForOpen can trigger a fresh read without a timer.
- 2026-12-27T02:23Z The six-case patch in build/t1914/test.patch applies cleanly to eb14b58d04. It uses the restore offer and checks its answer before retrying.
  - It covers an unchanged item, a replacement, search, navigation, Close and a new selection during the identity lookup. Pressure is still 2. The baseline and T1913 copies are ready for focused replays at level 1.
- 2026-12-27T02:23Z At pressure 1 under the Apps lock, node --test --test-name-pattern="saved selection after a folder returns" test/launches.test.mjs reproduced the missing highlight on eb14b58d04.
  - Three of six failed. The original stayed clear, the replacement had no identity read, and the delayed selection test could not start its lookup. Search, navigation and Close passed.
  - With T1913 applied, all six passed. The replacement had one identity read and stayed clear. A delayed reply left the newer choice selected.
- 2026-12-27T02:23Z checked: The original code fails on a temporary error with the original folder returned. A new item with the same name stays unselected.
- 2026-12-27T02:24Z Repeated both copies with the pinned Kit TypeScript config. The baseline failed the same three cases. All six passed with T1913 in 440 ms.
  - Replay with bash build/t1914/replay case and bash build/t1914/replay paired. The launch host and identity answers were simulated. Real folder reads and SQLite ran locally.
  - Shared checks on Linux arm64 and x86_64 remain, including native identity support. No visual or full suite checks ran here.
- 2026-12-27T02:24Z checked: Check independent cancellation cases, including late results, with a focused replay. Report the exact checks that ran and those still waiting for the shared run.
- 2026-12-27T02:25Z Following up on the desktop Open race reported in T1913. Holding Open preparation across folder recovery will test both a valid destination and a refusal.
- 2026-12-27T02:25Z I ran the launch, window state and folder cache tests on the first pair. 170 passed and 35 skipped under the Mac test setup. Add a check for the overlap between recovery and a desktop Open still in progress.
- 2026-12-27T02:26Z With the first T1913 patch and a held prepareRequest, the original highlight returned. Open to the parent folder then answered false. This is the same failure seen in the recorder.
  - The six earlier cases still passed. Testing the revision against both a readable and a missing destination.
- 2026-12-27T02:26Z The missing-target case could give a false positive if Open was refused before reading any destination. The tests now verify the request is still active after the highlight returns.
  - That check failed on the initial T1913 version for both targets. The six initial cases still passed. The baseline fails five of eight, including both Open cases because it cannot restore the highlight.
- 2026-12-27T02:27Z With T1913 revision 9d2760a0, all eight cases passed through the launch callback. Open to Work reused the same placement and cleared the selection. Open to a missing destination returned false with the saved location and recovered highlight intact.
  - A second run added the three existing “Open answers refuse both the held and queued request” cases. All 11 passed, including local navigation, Close and session end. Both runs used the Apps lock at pressure 1.
  - The final patch and replay commands are in build/t1914. Shared Linux and native identity checks remain.
- 2026-12-27T02:31Z I reviewed the eight launch cases and signed them with the implementation in db9d5668b. With the delayed Opens included, the local launch, folder cache and window state tests gave 172 passes and 35 skips. The combined thumbnail replay also passed the launch cases. Hosts and identity responses are simulated.
- 2026-12-27T02:31Z blocked: Waiting for Kit’s combined Linux checks on arm64 and x86_64 and review of the changes on main.
- 2026-12-27T02:48Z Kit included 73ef4acd7 in 1ec1f6959 for combined run 36. Framework run 52045782160 and desktop run 52045794668 cover that revision.
- 2026-12-27T03:19Z In combined run 36, Kit 52045782160 passed on arm64 and x86_64, including unit, picture and all six behaviour jobs on each. The source tree at a453c12090 is identical to 1ec1f6959.
  - After 37 minutes, desktop 52045794668 still reported three of four arm64 parts. Asked Kit once for its status.
- 2026-12-27T03:19Z blocked: Waiting for Kit to land the combined changes, then a comparison of the Files changes on main.
- 2026-12-27T03:20Z Kit confirmed that the desktop run is making progress. The fourth arm64 part is repeating a check of window movement at the edge of the screen. Kit will compare the result before landing.
- 2026-12-27T03:34Z unblocked: The change landed in 8ab8296fc.
- 2026-12-27T03:34Z Verified combined run 36 at a453c12090. The Files directory on main at 2446c6049 matches exactly (26a792674). Desktop 52045794668 passed all four parts on both architectures.
  - I read the Files results in both unit logs from 52045782160. Each passed 726 of 727 with zero failures. Only the case for a missing helper was skipped. The held thumbnail retry and all eight saved selection cases ran on each target.
- 2026-12-27T03:34Z done

## Result

All eight saved-selection cases passed on arm64 and x86_64. They cover the original item, a replacement, search, navigation, Close, a new selection and accepted or refused Open requests.
Landed in 8ab8296fc.
