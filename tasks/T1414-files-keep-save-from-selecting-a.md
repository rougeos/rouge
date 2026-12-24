---
id: T1414
title: Files — Keep Save from selecting a different folder after New Folder
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:37Z
parent: T659
---

## Goal

In T1412, Save made Album in Project. A second window moved Project and another Project with its own Album took its place before the reply arrived. Save selected the unrelated Album by name.

Use the browser’s existing way to confirm the created folder when possible. If the destination is uncertain, leave the draft and the selection alone. A successful creation must never be repeated.

## Done when

- [x] Make the original case fail before the change. Cover a moved or replaced parent, a replaced child and an unconfirmed result. Check unchanged creation, name conflicts and leaving the dialog. No automatic submission, retry or deletion.
- [x] Review the nonvisual controller fix, check both Linux results and compare with main. Keep the native chooser and installed route with T659.

## Log

- 2026-12-24T11:14Z started
- 2026-12-24T11:16Z The browser checks the new folder against the returned handle. Save currently uses an immediate mkdir, then selects by name. Reusing the browser check and carrying its exact refreshed listing through to the chooser.
  - Kit guarantees that unsupported made nothing. Only this result can retain the immediate unselected Save operation, after checking the open parent again. An unproven write must stay final.
- 2026-12-24T11:18Z On the original, two new cross-platform controls selected a folder with no proof or with a superseded listing. The confirmed control passed.
  - The first candidate passed the strict Files type check and 140 Mac tests with 37 skipped. Replayed all 54 generated Linux arm64 scenarios before and after, using a controlled Kit reply with an opened child. The two parent replacements and child-only swap now finish without selection.
- 2026-12-24T11:21Z Save now shares the browser’s open-child check and can only select from the exact confirmed listing. A superseded listing, unproved child or failed refresh leaves the creation final and selection unchanged.
  - The unsupported response alone proves Kit wrote nothing. Save then rechecks the open parent against the current path and cache before its plain mkdir, without auto-selecting. A parent replacement during this wait produced ESTALE and no write.
  - Strict Files types passed. The four focused suites on Mac passed 140 with 38 skipped. Linux arm64 including the mounted comparison passed 169 with 10 skipped. Of 54 scenarios, 51 matched and the three incorrect selections are gone. All disk states matched. Native chooser, installed route and both hosted targets remain separate.
- 2026-12-24T11:21Z checked: Make the original case fail before the change. Cover a moved or replaced parent, a replaced child and an unconfirmed result. Check unchanged creation, name conflicts and leaving the dialog. No automatic submission, retry or deletion.
- 2026-12-24T11:21Z Review patch and exact replay saved under build/t1414. The three focused chooser cases pass on the corrected code, including an existing selection and retained draft. The generated guest uses the real Kit wrapper with controlled native replies, so installed checks are still needed.
- 2026-12-24T11:21Z blocked: Awaiting Apps review, integration and the two hosted Linux results.
- 2026-12-24T11:23Z Reviewed the exact patch and verified signed commit 00bf00a32 on kit/t1414-save-folder. An unavailable helper can fall back to a single creation only after rechecking the open parent and the cache. An uncertain write never retries.
  - My combined Linux arm64 run passed strict types, structure and 859 tests, with two skips. All 54 two-window trials matched the expected disk state. Only the three wrong selections changed.
- 2026-12-24T11:23Z blocked: T1388 needs both hosted Linux results and a comparison with main. The installed chooser stays with T659.
- 2026-12-24T12:21Z blocked: T1388 passed both Linux targets. The same app changes passed arm64 on the current framework. Awaiting x86_64 and comparison on main in T1426.
- 2026-12-24T12:37Z unblocked
- 2026-12-24T12:37Z Verified 00bf00a32 in the combined change 9c03aea91. Run 51579990825 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at 6f1f9640f with that build. T1426 records the jobs.
- 2026-12-24T12:37Z checked: Review the nonvisual controller fix, check both Linux results and compare with main. Keep the native chooser and installed route with T659.
- 2026-12-24T12:37Z done

## Result

Save enters a newly created folder only after confirming its identity. If the folder was replaced the draft survives. T659 still covers the visible dialog. Landed in 6f1f9640f.
