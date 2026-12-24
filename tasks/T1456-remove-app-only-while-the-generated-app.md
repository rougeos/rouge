---
id: T1456
title: Remove App Only while the generated app is still running
status: in-progress
owner: Files removal agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:54Z
parent: T771
---

## Goal

T1418 checked recovery after reinstall. T1444 read the behavior of a running app in the service source. Check the normal Remove App Only route with a generated app that is still running, on one disposable account. Never request data deletion.

## Done when

- [ ] Trace the Files and service reply, installed list, the test app’s own liveness marker and its generated saved data before and after the request. Distinguish a refusal from a completed job and a completed job from an exit. If supported, check that a normal reinstall from the same source can still see the test document after the original process exits.
- [ ] Use only an identified app created for this test inside a fresh private TEST guest. No real users or apps, privilege changes, grants, forced exits or unrelated operations. Verify shutdown and retain a replay. Stop at the first unsupported step.

## Log

- 2026-12-24T12:54Z started
