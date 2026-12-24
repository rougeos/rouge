---
id: T1318
title: Store — Retire old offers after a missed first job reading
status: queued
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:39Z
parent: T851
---

## Goal

T1316 reproduced an available Install action for an app that was already installed. The inventory arrived during installation and the first successful Watch came after the last record of the job disappeared.

Check current local state before allowing that old offer to act. Handle the service reporting AlreadyInstalled even when an installation finishes immediately after a good reading. Keep ordinary starts and duplicate readings inexpensive. No new authority, persistent receipt, design or automatic network lookup.

## Done when

- [ ] Prove the failure first. Cover a lost first Watch, a delayed first success beyond job retention, a clean start and an installation racing the press. Old controls cannot submit another change. Count the local reads and remote lookups.
- [ ] Review the controller and tests, rerun the related Store checks, then read the results on both Linux targets and verify the change on main.
