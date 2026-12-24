---
id: T1215
title: Files — Check local navigation when the saved window cannot change
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:07Z
parent: T1211
---

## Goal

T1211 kept a failed external Open from losing a pending Save. Check what happens when someone instead opens a folder directly in Files while SQLite cannot accept the change.

Exercise the existing controller and mounted handlers on generated data. Separate an exception at a user action from a failed render or a session ending. Keep T1207 and the choice of notices open. No production or design changes in this review.

## Done when

- [ ] Try a folder press, selection, Back and Forward under a second writer and a real SQLite full condition if reproducible. Check the saved row, mounted state, history, selection, Save and queued work before and after release.
- [ ] Show which errors reach Kit, which lose work, and what can be retried. Give a bounded replay and the narrowest correction if needed, with limits. No screenshots or synthetic input on the owner’s machine.

## Log

- 2026-12-24T04:04Z started
- 2026-12-24T04:06Z At 9b1e0d475 navigation updates SQLite before changing search or history. Kit catches synchronous row and press handler exceptions in its event dispatcher. I will exercise the callbacks with a mounted Files view and generated databases, keeping the host and copy producer controlled.
- 2026-12-24T04:07Z The T1211 and T1212 patches are both in 9b1e0d475. Check the current window and pending Save directly on those sources.
