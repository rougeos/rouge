---
id: T1258
title: Files — Confirm removal against every installed branch of an app
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:43Z
parent: T771
---

## Goal

Use Kit T1254 to bind both choices in the existing nonvisual Files removal model to the complete set of installations. Moving an app to Trash must never authorize acting on another version added after the question appeared.
Keep the preview unchanged. Preserve T1239 and all existing checks on system apps and data. Do not call a live service or enable erasure.

## Done when

- [ ] Use the actual Kit reader and installationsOf. Check one branch, several, unrecorded branches and older replies. Check what happens when the order changes, an installation is replaced or a branch appears or disappears before the answer or at receipt.
- [ ] Keep data by default. Show both choices refusing on uncertain evidence, with a fresh confirmation after a change. Run the focused checks and types and report integration dependencies.

## Log

- 2026-12-24T05:40Z started
- 2026-12-24T05:41Z The Files model still checks a single installation and permits Keep for explicit not-recorded. The T516 contract now requires the entire set even for Keep. Testing the public T1254 reader in isolation on 46e65381a with the e62bb126e Kit delta.
- 2026-12-24T05:42Z The public reader with generated answers refused an empty installation and missing branch list. Repeated installation IDs did pass installationsOf, and List kept only the first row for duplicate app IDs. Reported both to the coordinator. Files can reject repeats in the set but cannot see a discarded row.
- 2026-12-24T05:43Z Sent both ambiguous lists to Kit. The change in 58dc1475c makes installationsOf return undefined when the app is repeated in List and when two branches claim one installation. Recheck with that reader.
- 2026-12-24T05:43Z The isolated Files checks passed all 12 cases with e62bb126e. They now use the public reader and installationsOf at both ends, compare whole sets regardless of order, and require a new question after any set change. Replaying with Kit’s duplicate handling at 58dc1475c.
