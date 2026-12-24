---
id: T1299
title: Files — Follow Remove App Only through a queued removal and a reinstall
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:07Z
parent: T771
---

## Goal

T1265 hands a confirmed choice to a recipient. The current service can keep app data, and it can accept a job before it discovers that a branch was reinstalled. Check what Files can tell the person at each step.

Use the real Files and Kit controllers against an isolated generated service. Never contact a real service or enable removal. Leave the design, the separate app data choice and all saved files untouched.

## Done when

- [ ] Check a complete two-branch request, a change before execution, a lost answer, an open app, a replacement and a service restart. Check what a second press or second window can do before a terminal answer. No retry without a fresh confirmation.
- [ ] Keep accepted, completed and unknown distinct. Demonstrate how Files can avoid reporting an unconfirmed removal, prove that a request to erase data can never be downgraded to keeping it, and report the smallest missing step.

## Log

- 2026-12-24T07:04Z started
- 2026-12-24T07:05Z The Files confirmation retires the used question until another List, but its reply contains no job ID. Kit Remove carries all install IDs, with no erase field. Watch can show the terminal answer first.
  - Testing two mounted controllers with a shared generated socket and delayed answers, then a private recipient that tracks the acknowledged job. Only the keep-data choice may reach that socket.
- 2026-12-24T07:06Z The receipt-only control sent three Remove requests for the same two branches before any terminal answer. The generated service returned one pending job for all three.
  - A second press on the same question was closed. A second mounted controller’s existing confirmation and a fresh question in the first after a new List could both reach the recipient. Testing shared pending state and exact job matching.
- 2026-12-24T07:07Z The private shared recipient sent one complete two-branch request from overlapping confirmations. A waiting job could fail Changed after a beta reinstall. Only a new question supplied the new branch. When Watch arrived before the receipt, only the acknowledged job could confirm completion.
  - A lost receipt stayed unknown even with a done row for the same app after reconnect. A known receipt that went missing after restart stayed unconfirmed until its Interrupted row arrived. Delete, incomplete installation IDs, an unknown image inventory and a changed preflight produced no Remove.
