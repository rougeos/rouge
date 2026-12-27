---
id: T1856
title: Settings — Keep a pending account edit tied to the person shown
status: in-progress
owner: Settings accounts agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:06Z
parent: T498
---

## Goal

Kit has settled the interface for account fields in D248 and T1825. T1826 found that another Settings window can lose access while editing a row. Check the proposed caller with handles that expose only empty and matching states, plus a recording action. Work on the private example, without a screen or service.

Use generated account readings and opaque test handles only. Do not enter, create, store or transmit passwords or use any actual account or system service.

## Done when

- [x] Check the Change Password, Add and administrator controls for empty, expired and mismatched fields. Compare Return with the button during a pending change. Show which field a refusal refers to and whether the other edits survive.
- [ ] Switch the selected person or revoke rights in another window while editing and while a response is pending. Ensure a late answer cannot change another person’s form. Cover an unknown outcome and a subsequent revision without repeating a request or claiming success.
- [ ] Give a repeatable replay and a failing control. Separate what the caller can do with the published interface from what the native field and the account service must verify.

## Log

- 2026-12-27T00:03Z started
- 2026-12-27T00:04Z D248 is a settled interface with no native handle implementation yet. The example will keep only empty and matching booleans. I will use Kit watch and current with a generated local reading and an in-memory recorder, and check the original target and viewer again before accepting an action or its reply.
- 2026-12-27T00:05Z The private caller now uses one pending guard for Return and the button. A replacement reading retires old field handles. The pending result is kept separately for the same viewer and target because the list may change before a reply.
  - I will check both orders and compare a revision-only control when the target stays at the same revision but may changes.
- 2026-12-27T00:06Z Each of the seven field positions blocked both submission paths when empty or expired. Both repeat controls caught a mismatch. Button then Return and Return then button each yielded one recorded attempt.
  - The seven named refusal examples referred to the matching field and retained the other boolean edits. A stale submit callback made no second request.
- 2026-12-27T00:06Z checked: Check the Change Password, Add and administrator controls for empty, expired and mismatched fields. Compare Return with the button during a pending change. Show which field a refusal refers to and whether the other edits survive.
