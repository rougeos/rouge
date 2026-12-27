---
id: T1624
title: Files — Use the shared 24 point row and verify the current Apps changes
status: done
owner: Apps delivery agent
area: apps
created: 2026-12-26
updated: 2026-12-26T13:21Z
parent: T118
---

## Goal

The owner accepted the standard row height in T642. Bring Files onto the default, then recheck the pending Files removals and transfer meter changes and the Store selection fix against the latest Kit. The first combined Store run failed on a dialog test.

## Done when

- [x] Check all uses of the previous Files height and of the retired cursor API. Keep 16 point icons, 13 point names and the approved table behavior. Account for the first visible rows at the new height.
- [x] Verify the combined sources in a targeted build followed by both Linux workflows. Check the previous dialog failure and all app suites. Compare the code on main before landing.

## Log

- 2026-12-26T12:01Z started
- 2026-12-26T12:03Z On origin/main d9c50ed5c the only height override is in FilesTable. No Apps source or test mentions cursor, Cursor or a focus color override. The standard Kit Table uses a 24 point row, regular 13 point text and a 16 point glyph.
  - The existing reopen check compares every drawn frame against the settled listing. Its minimum of 16 accepts both the old and new heights. I will check the actual row measurement and expected coverage at 980 × 600.
- 2026-12-26T12:06Z In the recorded Files row the estimated and templated heights both changed from 26 to 24. Text stayed at 13, glyphs at 16 and the rest of the list template matched exactly. At 980 × 600 expect 22 rows including the last partial one, up from 20.
  - The reopen check now uses the list bounds and checks the first row height. Generated frames rejected a missing last row on the first frame and at rest. Files strict types and both bundles passed. The four focused test files gave 73 passes and 11 skips on the Mac. Linux frames remain for the combined run.
- 2026-12-26T12:06Z checked: Check all uses of the previous Files height and of the retired cursor API. Keep 16 point icons, 13 point names and the approved table behavior. Account for the first visible rows at the new height.
- 2026-12-26T12:07Z Signed local candidate 96b26c9bf on kit/t1624-files-rows. Repeated the focused checks on that commit and verified the stored diff. The Files worktree is clean. No push.
  - Apps has the candidate and replay for review. The combined Linux unit and behaviour-1 runs still need to confirm the first real frames and broader changes.
- 2026-12-26T12:08Z Replayed the four signed changes on eb7dbe2f2. All eleven app files applied cleanly. The first check of 42072baa0 is running on arm64 in 51945491263 with the matching native modules from 51943043124.
  - Check the build, Clippy, unit tests, Files opening and the two-window case. Review by 12:25 UTC. Both architectures still need the full workflow.
- 2026-12-26T12:21Z Hosted trial 51945491263 passed on arm64. Preparation took 49 s and the command took 476 s. Clippy, types, unit suites, answering.two and 65 Files cases passed. All three openings drew 22 correct rows, none stale or empty.
  - The spec-only push did not trigger a build. Dispatched 51946648963 on e9c5898f6 for both architectures at 12:18 UTC. The app and framework trees match the trial. Check by 12:58 UTC.
- 2026-12-26T12:43Z In 51946648963 the arm64 app suites passed 881 cases with two decoder-absence skips. Verified all 135 targeted cases, all 65 Files behavior cases and answering.two. All three openings showed 22 correct rows.
  - Shard 4 stopped on an empty size reply after window.min-prop.opens, blocking x86_64. Five isolated runs with the same modules passed the next size in 51948814021. Requested one retry of failed jobs at 12:43 UTC on the same commit. Check by 13:23 UTC.
- 2026-12-26T13:00Z The retry of behaviour-4 on arm64 passed in job 160617664728. The x86_64 build is running in job 160622565490 on the same e9c5898f6 tree. No repeat of the empty window size reply.
- 2026-12-26T13:17Z The x86_64 unit job 160624236199 passed, including the 135 targeted app checks. Files passed 658 and skipped one helper fallback. Preview passed 26 and skipped one unsupported decoder case. Store passed 136. The full window jobs are still running.
- 2026-12-26T13:21Z Run 51946648963 on e9c5898f6 passed on retry. Reviewed both unit logs and both window logs. Each Linux target passed 881 app tests with two expected helper skips, 65 Files cases and answering.two. Three opens each showed 22 current rows. The last x86_64 window job took 16 minutes 31 seconds.
  - The signed commit 0fbfabbdb is on main. Its apps tree exactly matches the tested tree. The only intervening Kit changes were CI documentation and the prototype timeout. This checks the branch on Linux. A fresh installation remains separate.
- 2026-12-26T13:21Z checked: Verify the combined sources in a targeted build followed by both Linux workflows. Check the previous dialog failure and all app suites. Compare the code on main before landing.
- 2026-12-26T13:21Z done

## Result

Files uses the approved 24 point rows. The removal, speed and Store changes landed together in 0fbfabbdb after both Linux targets passed. A clean installed check is still needed before presenting the result.
