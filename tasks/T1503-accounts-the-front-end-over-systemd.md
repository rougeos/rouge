---
id: T1503
title: Accounts: the front end over systemd-homed is removed
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T20:27Z
parent: T1389
---

## Goal

The account service is the only one: os/accounts/homed, rouge/accounts-homed.bst, the cargo feature, the project option `accounts`, the workflow input `accounts-service` and the homed branches in the service go. The owner decided the replacement as a whole and its condition is met.

When: after T1305 and T803 have landed, which work in the same crate.

## Done when

- [ ] `git grep -i homed` finds only history in specs and decisions, and what keeps systemd-homed itself from starting on the image.
- [ ] The decision record and spec 23 say it was removed, when, and the last commit that holds it.
- [ ] A full base run and accounts-root are green on the branch.
- [ ] The cache key names that carried the option are checked: `main`'s first run after the merge restores our elements rather than building them all.
