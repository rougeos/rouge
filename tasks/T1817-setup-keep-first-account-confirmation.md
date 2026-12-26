---
id: T1817
title: Setup — Keep first account confirmation and the sign-in handoff together
status: queued
owner: t1817-first-account
area: kit
created: 2026-12-26
updated: 2026-12-26T22:38Z
parent: T497
---

## Goal

Apps needs a typed way for the system setup program to follow first-account creation through sign-in (D528, OS T863 and T1757, spec 26 section 6.9). Only the system handles secrets. Personal Onboarding starts after actual sign-in.

For example, the person confirms their recovery step. If the answer arrives, the system can continue on that connection. If the answer is lost, setup checks the current account state. It cannot assume who is signed in or start again on its own.

## Done when

- [ ] Agree with OS and Apps on a setup-only interface. Keep the one operation together through confirmation and a single handoff. Keep passwords and the recovery key out of general app state, saved drafts, logs and the personal app.
- [ ] Distinguish progress from the final result and a missing reply. Expose a way to check the current state after interruption. Never repeat a submission automatically. Leave the session and fallback sign-in screen with the system.
- [ ] Give Apps a repeatable example with generated stages and no secrets. Cover a lost confirmation, restart, a late result from the previous visit and a failed handoff. State which installed checks remain.

## Log

- 2026-12-26T22:38Z assigned: t1817-first-account
- 2026-12-26T22:38Z Taken by Kit. First a page, kit/docs/proposals/first-account.md: the interface with a worked example, every way it can end, where the password and the key are held, the stand-in for Apps. OS and Apps read it before any code; the code goes to both outside readers.
