---
id: T1299
title: Files — Follow Remove App Only through a queued removal and a reinstall
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:10Z
parent: T771
---

## Goal

T1265 hands a confirmed choice to a recipient. The current service can keep app data, and it can accept a job before it discovers that a branch was reinstalled. Check what Files can tell the person at each step.

Use the real Files and Kit controllers against an isolated generated service. Never contact a real service or enable removal. Leave the design, the separate app data choice and all saved files untouched.

## Done when

- [x] Check a complete two-branch request, a change before execution, a lost answer, an open app, a replacement and a service restart. Check what a second press or second window can do before a terminal answer. No retry without a fresh confirmation.
- [x] Keep accepted, completed and unknown distinct. Demonstrate how Files can avoid reporting an unconfirmed removal, prove that a request to erase data can never be downgraded to keeping it, and report the smallest missing step.

## Log

- 2026-12-24T07:04Z started
- 2026-12-24T07:05Z The Files confirmation retires the used question until another List, but its reply contains no job ID. Kit Remove carries all install IDs, with no erase field. Watch can show the terminal answer first.
  - Testing two mounted controllers with a shared generated socket and delayed answers, then a private recipient that tracks the acknowledged job. Only the keep-data choice may reach that socket.
- 2026-12-24T07:06Z The receipt-only control sent three Remove requests for the same two branches before any terminal answer. The generated service returned one pending job for all three.
  - A second press on the same question was closed. A second mounted controller’s existing confirmation and a fresh question in the first after a new List could both reach the recipient. Testing shared pending state and exact job matching.
- 2026-12-24T07:07Z The private shared recipient sent one complete two-branch request from overlapping confirmations. A waiting job could fail Changed after a beta reinstall. Only a new question supplied the new branch. When Watch arrived before the receipt, only the acknowledged job could confirm completion.
  - A lost receipt stayed unknown even with a done row for the same app after reconnect. A known receipt that went missing after restart stayed unconfirmed until its Interrupted row arrived. Delete, incomplete installation IDs, an unknown image inventory and a changed preflight produced no Remove.
- 2026-12-24T07:08Z The negative control failed the one-request check with three requests. Two full runs produced identical records. An erase choice was refused without a Remove, and the same question could not then confirm keep. A fresh confirmation after reconciling a missing reply encountered a stopped test socket and correctly reported notSent.
  - Use one Files-session owner for keep-only jobs. Retire older questions across views, preserve the job ID independently of selection, match Watch even before the receipt and recheck List. A lost receipt cannot be reconstructed from the app ID. Report current state separately. Keep erasure unavailable until T770.
  - Replay with bash build/t1299/replay. Add expect-one for the intentional failure. Only generated replies on a disposable socket were used.
- 2026-12-24T07:08Z checked: Check a complete two-branch request, a change before execution, a lost answer, an open app, a replacement and a service restart. Check what a second press or second window can do before a terminal answer. No retry without a fresh confirmation.
- 2026-12-24T07:08Z checked: Keep accepted, completed and unknown distinct. Demonstrate how Files can avoid reporting an unconfirmed removal, prove that a request to erase data can never be downgraded to keeping it, and report the smallest missing step.
- 2026-12-24T07:10Z Independently repeated the failing one-request check. Two readers using the receipt alone sent three calls for one pending job. In the private trial one shared recipient sent just one. A lost reply stayed unknown after an unrelated result for the same app. A separate erase choice sent nothing.
- 2026-12-24T07:10Z done

## Result

The service can accept a request before a branch is replaced. Track the exact job for every window and read the current installation again after it ends. These checks used a generated service. No app or data was removed.
