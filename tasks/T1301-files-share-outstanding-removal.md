---
id: T1301
title: Files — Share outstanding removal confirmations across windows
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:14Z
parent: T771
---

## Goal

T1299 showed that accepting a removal request is too early to let another window submit the same choice. Keep the current question and work state for each app consistent across Files windows. A different app should remain independent.

Start at T1265. Bind this to the Files session through the existing injected recipient. Keep unconfirmed outcomes distinct from a successful removal. Do not enable removal or data erasure, touch a live service or change the design.

## Done when

- [ ] With two mounted readers, accept one confirmation per app until its result and a fresh inventory. Retire stale questions and reads across views, even after the first window closes. Cover overlapping choices, replacement, lost reply and unrelated work.
- [ ] Preserve both explicit choices and the existing default. Never reinterpret erase as keep. Verify focused tests, types and structure and review the combined tree on both Linux architectures before landing.

## Log

- 2026-12-24T07:10Z started
- 2026-12-24T07:12Z The current hook creates a separate confirmation model in every window. I will reproduce the overlap with two mounted readers and a held reply, then share pending app IDs through one injected Files session.
- 2026-12-24T07:13Z Confirmed on 67126f11f with two mounted Files controllers. The second window still had a live Delete question after Keep was submitted in the first. The new regression failed and 144 existing tests passed, with 10 Linux-only checks skipped.
- 2026-12-24T07:14Z The first guarded replay passed. Starting a submission invalidates existing questions and held reads across windows. Only a fresh inventory after reconciliation can offer the next choice. I am checking replacement, lost replies and simultaneous work on another app.
