---
id: T1432
title: Files — Keep grouped Open with the visible documents
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:06Z
parent: T644
---

## Goal

T1431 found that grouped Open can send two paths to a replacement folder while the previous listing is on screen. Keep the group together and use the existing single-document checks as a reference. This is the Files controller used by the proposed document commands.

## Done when

- [ ] An invalidated selection submits no paths. Live and refreshed groups still open exactly once, in the original order, with duplicate names handled as before.
- [ ] A late reply cannot attach to a replacement selection. Keep explicit cancellation and the distinction between navigation and withdrawal. Exercise both ordinary changes and a refresh that preserves identical rows.

## Log

- 2026-12-24T12:05Z started
- 2026-12-24T12:06Z The existing job compares ordered row objects. I will check the displayed folder listing and window state at the group press, outside that job identity. This keeps delivery and cancellation independent of an unrelated refresh.
