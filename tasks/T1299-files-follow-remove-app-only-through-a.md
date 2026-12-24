---
id: T1299
title: Files — Follow Remove App Only through a queued removal and a reinstall
status: queued
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:04Z
parent: T771
---

## Goal

T1265 hands a confirmed choice to a recipient. The current service can keep app data, and it can accept a job before it discovers that a branch was reinstalled. Check what Files can tell the person at each step.

Use the real Files and Kit controllers against an isolated generated service. Never contact a real service or enable removal. Leave the design, the separate app data choice and all saved files untouched.

## Done when

- [ ] Check a complete two-branch request, a change before execution, a lost answer, an open app, a replacement and a service restart. Check what a second press or second window can do before a terminal answer. No retry without a fresh confirmation.
- [ ] Keep accepted, completed and unknown distinct. Demonstrate how Files can avoid reporting an unconfirmed removal, prove that a request to erase data can never be downgraded to keeping it, and report the smallest missing step.
