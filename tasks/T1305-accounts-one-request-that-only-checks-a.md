---
id: T1305
title: Accounts: one request that only checks a password, for the lock screen
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T07:21Z
parent: T1276
---

## Goal

The lock screen can ask the account service whether a password is right, without anything being opened.

A second socket, /run/rouge-accounts/check, for programs outside a sandbox. The account is the caller's own, by the user ID that the kernel gives.

The answers: right, wrong, wait, not signed in, busy, not available.

A password with an accent can be typed in two ways that look the same. The service brings both into one form itself, wherever it takes a password, so that no caller has to think of it (RFC 8265, OpaqueString).

A check needs 512 MB for a moment. The service looks first whether that much is there, and otherwise says so, before the kernel ends somebody's app to make room.

Design: desktop/compositor/docs/proposals/lock-and-sign-in.md, sections 5 and 6. It follows T1178.

## Done when

- [ ] Right, wrong and busy are answered; nothing is opened, mounted or repaired by it
- [ ] A sandboxed app cannot reach the socket; nobody can ask about another account
- [ ] One check for an account at a time, a time limit for a connection that says nothing, and a limit of connections for each account
- [ ] A password typed with a composed or a separate accent opens the same account, after creation, a change and a repair
- [ ] With less than a check's memory free, the answer says so and no program is ended
- [ ] Spec 26 section 18.4 says what is built; both outside harnesses have read it
