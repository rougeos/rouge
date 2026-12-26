---
id: T1557
title: Accounts: a sign-in does not wait for the resize of another person's folder
status: queued
owner: coordinator
area: os
created: 2026-12-25
updated: 2026-12-25T17:21Z
parent: T1117
---

## Goal

Nobody waits longer than the limit at a sign-in, a sign-out or the making of an account because the service is resizing somebody else's folder at that moment.

A reading of the code on 2026-12-25 found that these requests may wait up to 30 seconds for the service's own locks, and a sign-out longer. Their limits are 5 to 7 seconds.

It has not been seen: in the tests' runs the slowest sign-in took 1.8 seconds. The case to try is a nearly full disk with one person signed in and a second one signing in.

It touches files that the joint branch changes, so it starts after that has landed (T1521).

## Done when

- [ ] Measured: the slowest sign-in, sign-out and creation on a nearly full disk while another person's folder is being resized
- [ ] A request somebody waits for goes before a resize that nobody waits for
- [ ] A test of that case, held to the same limits as the others
