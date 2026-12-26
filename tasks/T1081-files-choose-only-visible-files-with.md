---
id: T1081
title: Files — Choose only visible files with Select All in Attach
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-24T03:02Z
parent: T659
---

## Goal

A multiple-file request can select every row including folders and links that are only useful for navigation. Confirmation then refuses the entire selection. A person attaching the pictures in a folder should be able to select those files in one action.

Keep navigation and deliberate mixed selections separate. Do not drop files silently to make an invalid choice fit. Use the existing listing and selection proof in the controller.

## Done when

- [x] Reproduce in an Open request for several files with a folder, regular files, a folder link and an unavailable row. Select All chooses only eligible visible files in displayed order, including after search, filter or sort changes.
- [x] Check the exact ordered answer and the 1,000-file limit. No silent truncation, submission of a mixed selection or stale action. Retain folder navigation, single-file and Save behavior. Run focused controller checks and types.
- [x] Review the controller, verify both Linux targets and land with Kit. Real keyboard and menu wiring stays in T659.

## Log

- 2026-12-23T22:20Z started: Reproducing Select All in multiple-file Open on the signed chooser controller. Checking order, filter, search, navigation and whether the complete selection fits the desktop limit.
- 2026-12-23T22:23Z Reproduced on 6ab033e20 with a generated mixed folder. Select All included Notes and the navigable places link alongside all three files. The broken link was disabled.
  - Single-file Open retained its mixed selection. In a folder of only files, 1,001 remained selected without a pin and 1,000 produced one complete ordered pin.
- 2026-12-23T22:24Z Scoped Select All to regular files in the displayed order for requests allowing several files. The selection and confirmation guards stay in place.
  - The two generated mixed listings failed against 6ab033e20. The corrected branch passed both and the single-file control, including the exact 1,000-file pin after search.
- 2026-12-23T22:24Z checked: Reproduce in an Open request for several files with a folder, regular files, a folder link and an unavailable row. Select All chooses only eligible visible files in displayed order, including after search, filter or sort changes.
- 2026-12-23T22:25Z checked: Check the exact ordered answer and the 1,000-file limit. No silent truncation, submission of a mixed selection or stale action. Retain folder navigation, single-file and Save behavior. Run focused controller checks and types.
- 2026-12-23T22:25Z Offline arm64 Linux passed all three focused cases, scoped Files types, controller and component structure for 39 files and 200 tests across nine suites. One macOS-only helper case skipped.
  - The four-file review patch on 6ab033e20 is 8d53dc50e5e5ec41d502368d7d30e4e356bcb6dc3df6a66e605fd8d5199c2e69. The fixtures use controlled Kit replies. T659 retains real menu and keyboard checks.
- 2026-12-23T22:25Z blocked: Waiting for Apps review before local signing and joint Kit verification on both Linux targets.
- 2026-12-23T22:27Z unblocked: Apps reviewed and replayed the two original failures and the passing Linux checks. Approved the same four files for local signing.
- 2026-12-23T22:27Z Signed c02cc60c355f739e8e4c1ccc46d90126b199baf2 locally on kit/t1081-attach-select-all, parent 6ab033e20544f0362251f3a7acd9e284d0207c0a.
  - Verified the signature, all four tested file hashes and the exact reviewed patch before and after signing. The worktree is clean. No push.
- 2026-12-23T22:27Z blocked: Waiting for the joint Kit workflow on both Linux targets and coordinator landing.
- 2026-12-23T22:27Z I replayed the two failures and verified the patch, including the 1,000-file answer in order and the refusal of 1,001 files. The Linux arm64 replay passed 200 cases with one macOS skip. Types and structure passed.
  - Checked the signature, parent and exact diff for c02cc60c3. Requested joint checks with Kit after T1078.
- 2026-12-23T22:29Z Kit confirmed that c02cc60c3 follows T1078 in the next combined run. The current run covers T1072 and earlier changes.
- 2026-12-24T02:26Z Kit landed 1b9969df1 in b6fe0bf4e while x86_64 was still building. Compared all of apps and kit with 584242e90 in 51486420154. Both directories match. The arm64 and macOS checks passed.
- 2026-12-24T02:26Z blocked: On main. Waiting for the x86_64 result of 51486420154 before closing this task.
- 2026-12-24T03:02Z Run 51486420154 on 584242e90 passed on both Linux targets. Kit reported 492 Files tests passed and one skipped per target, with no failures.
  - The apps and kit directories match the merge at b6fe0bf4e. Kit agreed to wait for both results before the next merge.
- 2026-12-24T03:02Z checked: Review the controller, verify both Linux targets and land with Kit. Real keyboard and menu wiring stays in T659.
- 2026-12-24T03:02Z done

## Result

Select All in Attach uses the visible eligible files in display order and preserves the 1,000-file limit. Keyboard and menu wiring remain in T659. Landed at 1b9969df1.

Both Linux suites passed. Kit landed the change before the x86_64 result.
