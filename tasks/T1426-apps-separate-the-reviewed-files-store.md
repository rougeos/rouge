---
id: T1426
title: Apps — Separate the reviewed Files, Store and Settings changes from window restoration
status: in-progress
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T11:53Z
parent: T118
---

## Goal

The eleventh shared build has passed both architectures. The coordinator has not landed the new window interface yet. T1422 confirmed that Preview requires it. Check which other changes can be delivered with the existing public interface without introducing a conflict for the incoming desktop.

Use the reviewed Files, Store and Settings sources. Keep Preview, the disk reader and all Kit and desktop changes separate.

## Done when

- [ ] Compare all fourteen independent changes with the reviewed sources. Check the existing Kit interface and both merge orders locally before deciding whether to run a separate build. Avoid duplicate work if the shared changes have already landed.
- [ ] If needed, check a single combined branch on both targets, read the applicable cases and compare the actual result on main. Keep the older delivery status visible in the parent tasks.

## Log

- 2026-12-24T11:53Z started
- 2026-12-24T11:53Z The two Linux results for T1373 were known by 10:59 UTC. At 11:53 the public app sources still match the earlier Kit revision, except for the Files guide. Kit’s message listener has been unavailable since 10:36. T1422 confirms the dependency for Preview. The other fourteen changes have no known dependency on the newer interface.
