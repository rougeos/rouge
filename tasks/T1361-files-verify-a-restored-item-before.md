---
id: T1361
title: Files — Verify a restored item before confirming Put Back
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:25Z
parent: T1355
---

## Goal

Use the existing pinned destination to check the restored name and item after Kit commits a Put Back. The record is already consumed at that point. Never retry or compensate for a mismatch.

Keep an unconfirmed move distinct from a refusal that leaves Undo available. Cover an old Undo and a change at the destination.

## Done when

- [ ] Show a controlled mismatch, missing item and failed read after a completed Put Back. Keep restored for a verified item. Close the handles and refresh the listing on every completed move.
- [ ] Exercise the normal and numbered cases including byte names, a refused request, and a late reply. Review both Linux targets and the integration with T1355.

## Log

- 2026-12-24T09:25Z started
