---
id: T2238
title: Files — Distinguish a full disk service queue from a busy drive
status: queued
owner: apps-disk-busy
area: apps
created: 2026-12-27
updated: 2026-12-27T22:50Z
parent: T2031
---

## Goal

Two windows and the chooser can share the disk service’s allowance of eight requests. Show what happens when the next Open or Eject cannot start while an earlier request still owns a slot.

Compare a limit refusal to an eject that leaves a particular volume busy. Inspect which state can guide a person to retry safely after the list changes.

## Done when

- [ ] Reproduce both busy replies with generated service readings and the current proposed interface. Check an expired queued Open, a lost reply after closing starts and a replacement at the same name before an explicit retry.
- [ ] Count requests and effects across the two windows and a chooser. Show the smallest example of any confused result, leave a reproducible comparison and name the real service checks still needed. Keep the design open.
