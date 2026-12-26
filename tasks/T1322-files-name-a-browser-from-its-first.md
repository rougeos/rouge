---
id: T1322
title: Files — Name a browser from its first frame for desktop restore
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:09Z
parent: T118
---

## Goal

The accepted T426 design ignores a window ID supplied after the first frame. Files on main gives a visible window its ID after a folder check. Carry the T1229 finding through the current launcher, preserving the T1214 answer to each Open.

A new window may reserve an opaque key, but only a successful visit creates a saved row. Reopening uses the original key. Leave the future restore launch protocol and temporary windows with their own tasks.

## Done when

- [x] On the actual Files and Kit launch path, show the failure before the change and the same ID from the first frame after it. Check visible and windowless starts, an early Open, a refused visit, close and reopen, an early resize and old callbacks. No stray rows or recycled IDs.
- [x] Compare the public behavior with T426 step 2, review and verify the change on both Linux targets and main. Keep the desktop restart trial separate.

## Log

- 2026-12-24T07:49Z started
- 2026-12-24T07:51Z Kit confirmed that the new desktop launch files in T1315 are independent of the browser ID. No competing change to Files. Use the original request order.
- 2026-12-24T07:51Z The current launcher takes a restored key only on first Activate. A first Open creates a separate row. Checking the initial frame and both requests with a recording Kit host and generated folders.
- 2026-12-24T07:53Z The current branch reproduced 11 changed-ID warnings across 10 cases using Kit’s step 2 React changes in a private archive. Visible Activate and early Open both started unnamed. A windowless start already had the correct ID when it first showed a browser.
- 2026-12-24T07:54Z The added launch assertions failed in all five visible-start cases against the old Files code. Both windowless controls passed. The first correction passed the scoped TypeScript and structure checks and 129 Mac tests with 21 skips. Checking the recorded first commits against both Kit versions.
- 2026-12-24T07:56Z The final patch adds the retired-key regression. Six visible cases failed with the new tests on the old code and both windowless controls passed. The corrected startup passed types, structure and 130 tests, with 21 Linux cases skipped on Mac.
  - With the current Kit and again with the proposed step 2 React changes, all 18 final browsers carried their saved ID from first commit, up from 9. All 20 Open outcomes were preserved in each comparison. The 11 late-ID warnings disappeared. The host recorded real Kit JS batches. No native desktop restart was attempted.
- 2026-12-24T07:56Z checked: On the actual Files and Kit launch path, show the failure before the change and the same ID from the first frame after it. Check visible and windowless starts, an early Open, a refused visit, close and reopen, an early resize and old callbacks. No stray rows or recycled IDs.
- 2026-12-24T07:56Z blocked: Awaiting Apps review of the three-file patch and Kit joint Linux verification. No commit or push.
- 2026-12-24T07:57Z Reviewed and signed 2ce3a9625. I reproduced six failures on the original launcher, then 130 passes, 21 Linux skips, strict types and the structure checks. Both dispatch traces matched independently across 22 cases. All 18 final browsers kept the right ID from their first frame. All 20 answers stayed the same.
  - The request that replaces a restored window gets its own instance. A failed insert or refused folder leaves no provisional row. Sent to Kit for joint Linux checks. Native desktop restore remains separate.
- 2026-12-24T07:57Z blocked: Awaiting both Linux checks in the shared Kit build and verification on main.
- 2026-12-24T08:00Z Read and taken into the ninth build by kit's coordinator.
- 2026-12-24T08:01Z Kit accepted 2ce3a9625 as 186cb10b2. The complete Files tree matches. Kit reports 62 launch checks and 10 Linux skips locally. Both hosted results remain pending.
- 2026-12-24T08:52Z blocked: Landed on main in 728904e8b. The arm64 checks passed. Waiting for the x86_64 half of 51544126181.
- 2026-12-24T09:09Z unblocked
- 2026-12-24T09:09Z Checked the change on main at 728904e8b. The Apps tree matches 424c7cddf. Arm64 passed first and x86_64 verification finished after Kit landed the batch.
  - T1320 records the passing app and Files window checks on both targets. T1351 tracks the separate Kit name reader failure.
- 2026-12-24T09:09Z checked: Compare the public behavior with T426 step 2, review and verify the change on both Linux targets and main. Keep the desktop restart trial separate.
- 2026-12-24T09:09Z done

## Result

Files supplies its window identity on the first frame. The immediate identity check rose from 9 to 18 out of 18 with all 20 Open outcomes preserved. T426 keeps the installed restart trial. Landed in 728904e8b.
