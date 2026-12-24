---
id: T1301
title: Files — Share outstanding removal confirmations across windows
status: queued
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:10Z
parent: T771
---

## Goal

T1299 showed that accepting a removal request is too early to let another window submit the same choice. Keep the current question and work state for each app consistent across Files windows. A different app should remain independent.

Start at T1265. Bind this to the Files session through the existing injected recipient. Keep unconfirmed outcomes distinct from a successful removal. Do not enable removal or data erasure, touch a live service or change the design.

## Done when

- [ ] With two mounted readers, accept one confirmation per app until its result and a fresh inventory. Retire stale questions and reads across views, even after the first window closes. Cover overlapping choices, replacement, lost reply and unrelated work.
- [ ] Preserve both explicit choices and the existing default. Never reinterpret erase as keep. Verify focused tests, types and structure and review the combined tree on both Linux architectures before landing.
