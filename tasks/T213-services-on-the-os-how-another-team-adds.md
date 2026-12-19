---
id: T213
title: Services on the OS: how another team adds one, with the hardening and the caller check built in
status: queued
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T22:43Z
---

## Goal

Brick 5 of the plan (specs/os-plan.md): other teams will ship services on the OS (the desktop's helpers, Apple ecosystem integration services). What they need from the core is a written, working way to add one: the element, a unit template with the hardening we require, where its state and its secrets live (the user's config folder, the machine area, TPM-bound credentials), how it learns who is calling (the one checked rule from a socket's peer to a user and an app, as a small library: the part of T113 and T198 worth keeping), how it is tested in the VM suite, and what review a privileged one must pass. With a skeleton service that builds and passes.

## Done when

- [ ] A guide in os/docs and a skeleton service (system and per-user) that builds as an element and is tested in a VM
- [ ] The caller rule as a library with its tests, used by the account service and the skeleton
- [ ] The review rule for a privileged service written where service authors will read it
