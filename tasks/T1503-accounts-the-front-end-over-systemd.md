---
id: T1503
title: Accounts: the front end over systemd-homed is removed
status: in-progress
owner: t1503-homed-out
area: os
created: 2026-12-24
updated: 2026-12-27T23:34Z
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

## Log

- 2026-12-27T23:18Z assigned: t1503-homed-out
- 2026-12-27T23:19Z started
- 2026-12-27T23:19Z Started on branch base/homed-out, cut from base/joint-15. Reading the cache keys before the removal.
- 2026-12-27T23:34Z Removal pushed (c648019642f0). Before the push: check-sources 33 passed, 0 failed, 3 not run here; service-check passes; the crate's unit tests 414 names, the same before and after (331 pass, 83 ignored), with and without the test hook.
  - Cache keys (images, both architectures and the Mac variant): the account service, the machine area and what depends on either, and the images. Kernel, bootc, Node and the framework's native module keep their keys.
