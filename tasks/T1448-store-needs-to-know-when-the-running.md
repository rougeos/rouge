---
id: T1448
title: Store needs to know when the running build changes
status: queued
owner: t1448-open-builds
area: os
created: 2026-12-24
updated: 2026-12-25T06:58Z
parent: T1445
---

## Goal

In T1443 an installed update left version one open on version two. After normal exit a fresh List cleared Restart within 63 ms in two arm64 trials. Watch correctly kept the completed job’s original result. A Store page left open gets no new inventory reading. An exit reported before the list changes can also leave the page out of date.

## Done when

- [ ] Provide or identify an account-scoped change indication for current running builds once a new List can see the change. Preserve completed job history. Include the same number of processes after a replacement, where the commit changed.
- [ ] Show the smallest supported consumer example for Kit and Store. Check a normal exit, immediate relaunch and interrupted reading without assuming a failed request means the app stopped.

## Log

- 2026-12-25T06:53Z assigned: t1448-open-builds
- 2026-12-25T06:54Z Reading done: how List finds open builds and how Watch works. Writing the one-page design.
- 2026-12-25T06:55Z One-page design written and sent to the coordinator. Nothing built yet; waiting for the answer.
- 2026-12-25T06:56Z The design is read and accepted: List and Watch both carry a short mark that stands for the builds open now. When the two differ, the page asks for the list again, so a page left open corrects itself within about a second.
  - The desktop and Apps are told of the two new fields before anything lands. Building starts.
- 2026-12-25T06:58Z Committed: a start of an app that wrote no pid no longer counts as open (test red without the fix). Building the mark next.
