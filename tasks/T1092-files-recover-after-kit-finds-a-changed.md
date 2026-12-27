---
id: T1092
title: Files — Recover after Kit finds a changed Save destination
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-24T03:02Z
parent: T659
---

## Goal

Kit can report that a new file took a free name, or that the listed file changed, while Files still shows the same folder. Try the real chooser and request adapter with a delayed folder update. See whether a person can review the destination and act again without editing the name.

Follow the existing Kit contract for a changed item. Keep the first document grant decision in T929 separate.

## Done when

- [x] Reproduce a changed reply after Save and after Replace in a generated Home. Distinguish an item change from a timeout. Check if a repeated action submits old evidence or skips a new confirmation.
- [x] For an observed failure, keep the draft and filter while the current folder is read again. Require deliberate review, Save and any new Replace. Ignore superseded requests. Cover the timeout and cancellation paths.
- [ ] Review the controller and the public Kit contract. Verify any code on both Linux targets before landing. Leave the actual dialog and desktop checks in T659.

## Log

- 2026-12-23T22:51Z started
- 2026-12-23T22:52Z Testing a delayed folder update with the signed T1090 chooser and request adapter. Comparing a changed Save destination with an unanswered pin request, stale replies and cancellation.
- 2026-12-23T22:54Z Confirmed on 1732b50fc with the real chooser and request server. Kit returned changed after a previously free name was taken, after a replacement and with identical directory entries. Repeating the old action produced a second pin in all three cases. The adapter currently reduces every refusal to false.
- 2026-12-23T22:57Z The current Save pin now retires its observation and prior Replace before reading the folder again. The rejection remains visible until review or a new destination. A timeout still retried with the exact original observation.
  - Forty focused checks passed. Editing a name or losing its caller while the refresh was paused prevented a stale rejection from reaching the replacement view.
- 2026-12-23T22:57Z checked: Reproduce a changed reply after Save and after Replace in a generated Home. Distinguish an item change from a timeout. Check if a repeated action submits old evidence or skips a new confirmation.
- 2026-12-23T22:58Z checked: For an observed failure, keep the draft and filter while the current folder is read again. Require deliberate review, Save and any new Replace. Ignore superseded requests. Cover the timeout and cancellation paths.
- 2026-12-23T22:58Z On the reviewed inputs, signed T1090 failed all three changed cases and passed the two timeout and supersession controls. The candidate passed all 40 focused checks. Nine suites passed 214 Linux arm64 tests and 222 with T1088 applied separately, each with one macOS-only skip. Types and structure passed across all 39 Files sources.
  - Checked the public Kit PinResult contract. The changed reply requires a new observation and decision. The timeout permits ordinary retry. Open, T929 and the presentation remain separate.
- 2026-12-23T22:58Z blocked: Waiting for Apps review before signing and joint Kit checks on both Linux targets.
- 2026-12-23T22:59Z unblocked: Apps approved the four files after reading the change and replaying the original failures and the combined checks. Signing the exact patch locally.
- 2026-12-23T22:59Z Signed 45c7e32516f05a064542fba03f432c2687478524 locally on kit/t1092-save-changed with [skip ci]. Verified the signature, parent 1732b50fc, exact approved patch and all four tested file hashes. The worktree is clean.
- 2026-12-23T22:59Z blocked: Waiting for joint Kit verification on both Linux targets and coordinator landing.
- 2026-12-23T22:59Z Reproduced all three failures and passed 222 cases with T1088. The one skipped check requires macOS. Verified the signed patch at 45c7e3251 and sent it to Kit for joint verification after T1090.
- 2026-12-23T23:01Z Kit read 45c7e3251 and merged it into the sixth combined tree after T1090. Local type checks and Files tests passed there. Both Linux results remain open.
- 2026-12-24T02:26Z Kit landed 49abb975c in b6fe0bf4e while x86_64 was still building. Compared all of apps and kit with 584242e90 in 51486420154. Both directories match. The arm64 and macOS checks passed.
- 2026-12-24T02:26Z blocked: On main. Waiting for the x86_64 result of 51486420154 before closing this task.
- 2026-12-24T03:02Z Run 51486420154 on 584242e90 passed on both Linux targets. Kit reported 492 Files tests passed and one skipped per target, with no failures.
  - The apps and kit directories match the merge at b6fe0bf4e. Kit agreed to wait for both results before the next merge.
- 2026-12-24T03:02Z done

## Result

When Kit reports a changed destination, Save keeps the draft, refreshes the folder and requires a new review. A previous Replace decision cannot carry over. T659 retains the window. Landed at 49abb975c.

Both Linux suites passed. The final item remains unchecked because x86_64 finished after landing.
