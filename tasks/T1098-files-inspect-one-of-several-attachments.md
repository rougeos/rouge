---
id: T1098
title: Files — Inspect one of several attachments without deselecting the rest
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-24T03:02Z
parent: T659
---

## Goal

T1095 found that using selection to preview one picture removes the others from the attachment list. Give Quick Look a temporary target within the active selection without writing to the chooser. Keep the design and keys for T659.

Use the shared picture reader. No new cache, permission, on-disk preference or automatic attachment.

## Done when

- [x] Compare two selected files without changing their order, identities or eventual confirmation. Check a late decode, sorting, filtering, a new listing, other requests sharing the same folder and explicit dismissal. Keep normal single-file behavior and Save intact.
- [x] Retire the preview when it loses its target. Never let a stale request or listing select a file or submit a choice. Show the failing control, check types and structure and review the nonvisual integration.
- [ ] Verify the signed change with Kit on both Linux architectures before landing. Leave visible controls and interaction with the desktop in T659.

## Log

- 2026-12-23T23:06Z started
- 2026-12-23T23:07Z Replaying the missing temporary target on T1092 and preserving T1095’s real picture checks. Testing two requests sharing the same snapshot, refresh, sorting and single selection separately.
- 2026-12-23T23:09Z The three added Attach checks fail on signed T1092. The shared chooser returns no picture for the requested name while two files are selected. Testing a target that carries the stable dialog, full listing and exact name only into Quick Look.
- 2026-12-23T23:12Z The controller now accepts a temporary name scoped to the dialog and full listing, preserving ordinary single-selection behavior. Twelve focused checks passed. The affected suites passed 217 checks, and 225 with T1088, each with the macOS-only skip. Files types and structure passed.
  - Eleven additional generated picture probes passed on each copy. A held pin republished the chooser while retaining its exact dialog and preview without restarting the read. A second Attach in the same folder rejected the first target. No live grant or desktop involved.
- 2026-12-23T23:12Z checked: Compare two selected files without changing their order, identities or eventual confirmation. Check a late decode, sorting, filtering, a new listing, other requests sharing the same folder and explicit dismissal. Keep normal single-file behavior and Save intact.
- 2026-12-23T23:12Z Prepared the two-file change against 45c7e3251. Replay instructions, reviewed sources, logs and checksums are in build/t1098. Diff SHA-256 10f09758a7e8f2b1d97cbb0227ffaec16b53d9622eb925d643c6d3377e71da10. No signing, workflow or push.
- 2026-12-23T23:12Z blocked: Waiting for Apps review before signing. Joint checks and landing remain open.
- 2026-12-23T23:14Z Verified the two-file patch 10f09758a7e8 against 45c7e3251. Reproduced three failures on the old code. With T1088 applied the new code passed scoped types, structure, 225 checks with one platform skip and 11 picture cases. All 18 reads closed and 17 results were released. Approved for local signing.
- 2026-12-23T23:14Z checked: Retire the preview when it loses its target. Never let a stale request or listing select a file or submit a choice. Show the failing control, check types and structure and review the nonvisual integration.
- 2026-12-23T23:14Z unblocked: Apps approved local signing. Confirmed the reviewed files and diff on 45c7e3251.
- 2026-12-23T23:14Z Verified the signature, parent and exact patch on 7839c48a8. Sent to Kit after T1092 for the next available combined checks.
- 2026-12-23T23:15Z Signed 7839c48a881d16d21d5df87cf178a48f9f9ce905 on kit/t1098-attach-look with parent 45c7e32516f05a064542fba03f432c2687478524.
  - Verified signature against the configured public key, tested file hashes, clean worktree and exact reviewed two-file diff 10f09758a7e8f2b1d97cbb0227ffaec16b53d9622eb925d643c6d3377e71da10. No push or workflow.
- 2026-12-23T23:15Z blocked: Waiting for joint Kit verification on arm64 and x86_64 and landing by Apps. T659 retains visible controls and gestures.
- 2026-12-23T23:15Z Kit included 7839c48a8 in the sixth tree. Files types and 407 plain checks passed there. Full Linux verification remains ahead.
- 2026-12-24T02:26Z Kit landed 8cbd71d3f in b6fe0bf4e while x86_64 was still building. Compared all of apps and kit with 584242e90 in 51486420154. Both directories match. The arm64 and macOS checks passed.
- 2026-12-24T02:26Z blocked: On main. Waiting for the x86_64 result of 51486420154 before closing this task.
- 2026-12-24T03:02Z Run 51486420154 on 584242e90 passed on both Linux targets. Kit reported 492 Files tests passed and one skipped per target, with no failures.
  - The apps and kit directories match the merge at b6fe0bf4e. Kit agreed to wait for both results before the next merge.
- 2026-12-24T03:02Z done

## Result

Quick Look can inspect an individual attachment without disturbing the order or selection of the others. Old replies cannot change the submitted choice. T659 retains live input. Landed at 8cbd71d3f.

Both Linux suites passed. The final item remains unchecked because x86_64 finished after landing.
