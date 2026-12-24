---
id: T1301
title: Files — Share outstanding removal confirmations across windows
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:09Z
parent: T771
---

## Goal

T1299 showed that accepting a removal request is too early to let another window submit the same choice. Keep the current question and work state for each app consistent across Files windows. A different app should remain independent.

Start at T1265. Bind this to the Files session through the existing injected recipient. Keep unconfirmed outcomes distinct from a successful removal. Do not enable removal or data erasure, touch a live service or change the design.

## Done when

- [x] With two mounted readers, accept one confirmation per app until its result and a fresh inventory. Retire stale questions and reads across views, even after the first window closes. Cover overlapping choices, replacement, lost reply and unrelated work.
- [x] Preserve both explicit choices and the existing default. Never reinterpret erase as keep. Verify focused tests, types and structure and review the combined tree on both Linux architectures before landing.

## Log

- 2026-12-24T07:10Z started
- 2026-12-24T07:12Z The current hook creates a separate confirmation model in every window. I will reproduce the overlap with two mounted readers and a held reply, then share pending app IDs through one injected Files session.
- 2026-12-24T07:13Z Confirmed on 67126f11f with two mounted Files controllers. The second window still had a live Delete question after Keep was submitted in the first. The new regression failed and 144 existing tests passed, with 10 Linux-only checks skipped.
- 2026-12-24T07:14Z The first guarded replay passed. Starting a submission invalidates existing questions and held reads across windows. Only a fresh inventory after reconciliation can offer the next choice. I am checking replacement, lost replies and simultaneous work on another app.
- 2026-12-24T07:16Z checked: With two mounted readers, accept one confirmation per app until its result and a fresh inventory. Retire stale questions and reads across views, even after the first window closes. Cover overlapping choices, replacement, lost reply and unrelated work.
- 2026-12-24T07:16Z Two mounted readers reproduced both failures before the change. The second question stayed open and an earlier List could open a new one during delivery.
  - The session now holds the app through reconciliation, even after the first window closes. Both tests pass, including a late read, replacement, a lost result and a different app with the same display name.
  - Files types, controller structure and whitespace passed. Focused checks passed 146 with 10 skips. The full suite passed 457 with 89 skips on macOS.
  - Uncommitted diff c97c70cd1050 is ready for review. No live recipient is enabled. Combined Linux checks remain open.
- 2026-12-24T07:16Z I replayed both failures on the earlier controller. The second window could keep an old Delete question or open a new one while the first had work outstanding.
  - The signed change 35987e5f7 follows 67126f11f. Types and structure passed. I repeated the complete Files suite on macOS with 457 passes and 89 skips. T1302 follows the exact job. No real removal is enabled.
- 2026-12-24T07:16Z blocked: Waiting for the shared check after T1265 with Kit T1254 on both Linux architectures, then landing on main.
- 2026-12-24T08:52Z blocked: Landed on main in 85473d891. The arm64 checks passed. Waiting for the x86_64 half of 51544126181.
- 2026-12-24T09:09Z unblocked
- 2026-12-24T09:09Z Checked the change on main at 85473d891. The Apps tree matches 424c7cddf. Arm64 passed first and x86_64 verification finished after Kit landed the batch.
  - T1320 records the passing app and Files window checks on both targets. T1351 tracks the separate Kit name reader failure.
- 2026-12-24T09:09Z checked: Preserve both explicit choices and the existing default. Never reinterpret erase as keep. Verify focused tests, types and structure and review the combined tree on both Linux architectures before landing.
- 2026-12-24T09:09Z done

## Result

An active job retires questions about that app across windows. An erase choice cannot become an app-only request. Landed in 85473d891.
