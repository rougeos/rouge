---
id: T1333
title: Files — Recheck Open and Save with the current window and focus events
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:14Z
parent: T948
---

## Goal

The dialog now has the T1235 confirmation guard and Kit exposes T949. Review the older T948 work with those changes and the current public Kit event order. Determine exactly which nonvisual cases we can check before the T659 design and T935 portal are ready.

Use the shared tree, isolated generated requests and no operating system portal. Keep live app windows, synthetic input on the owner’s machine, new UI and approval of the design out of this check.

## Done when

- [ ] Follow focus, first appearance, replacement, dismissal and a second request with the same identifier through the real Files and Kit handlers where possible. Verify that only the intended visible chooser can accept a press.
- [ ] Compare the replay with Kit’s current hosted evidence. Identify a minimal remaining native check or give an exact reproduction of a mismatch. Do not claim actual display or change the design.

## Log

- 2026-12-24T08:13Z started
- 2026-12-24T08:14Z Comparing main 0bdebd639 with the T948 and T1235 replays. Kit classifies each input in the backend. Files now owns the window key and guards confirmation. I will feed the public handlers both focus and presentation orders and reuse an ID while the first choice is pending.
