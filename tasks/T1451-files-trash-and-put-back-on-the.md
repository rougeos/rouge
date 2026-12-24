---
id: T1451
title: Files Trash and Put Back on the installed account
status: in-progress
owner: Files recovery agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:46Z
parent: T1339
---

## Goal

Follow the main Files controllers through a move to the private Home Trash and a restore on the sealed arm64 test system. T783 covers the mount and T1355 and T1361 check completed moves. Confirm the installed paths agree with those checks.

## Done when

- [ ] In one private generated account record the selected item’s identity and contents before Trash and after Put Back. Reopen the reader between steps. Check the name conflict flow with a second generated item occupying the original name. A collision must leave both contents recoverable.
- [ ] Use only generated items on a fresh disposable test clone. No real data, emptying Trash, privileged calls, grants or windows. Report the first missing support, verify shutdown, keep the replay and limits.

## Log

- 2026-12-24T12:46Z started
