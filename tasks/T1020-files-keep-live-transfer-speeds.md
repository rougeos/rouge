---
id: T1020
title: Files — Keep live transfer speeds consistent across views
status: in-progress
owner: t1020-transfer-rates
area: apps
created: 2026-12-23
updated: 2026-12-23T20:18Z
parent: T797
---

## Goal

Connect a nonvisual controller to the existing process queue for the collapsed summary, combined transfer window and separate transfers. The T797 preview uses examples, including an older rate calculation. Keep that preview unchanged.

Read one set of progress observations. Update on queue changes and while a displayed rate ages. Use the existing meter and combinedRate. Closing a view must never stop the job.

## Done when

- [ ] Exercise the controller with simultaneous views, a transfer moving between groups, an empty file, a rename, a slow copy, a stall and a final write. A positive speed needs at least a second of samples. Each operation contributes at most once to a displayed total.
- [ ] Check subscribe, close and remount, including no idle polling after the last reader leaves. Preserve current reads across renders. Run the focused checks and verify both Linux targets before landing. Keep user-facing design and desktop windows with T797 and T856.

## Log

- 2026-12-23T20:18Z started: Reading main’s T962 meter and shared TransferQueue against the T1018 review. Leaving the T797 examples and UI untouched.
