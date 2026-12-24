---
id: T1239
title: Files — Refuse removal if the system inventory becomes uncertain after confirmation
status: queued
owner: Files dialog agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:07Z
parent: T771
---

## Goal

Kit T1159 now says explicitly when the system app list is incomplete. Files already refuses to offer either removal choice on an unknown value. Its input type still expects a boolean and the T836 test recipient treats unknown as absent.

Carry the current public type into the selection. Test both choices when the list changes after the answer and before a recipient applies it. Keep real removal off until OS T770 supplies the missing evidence about all installations. No visual changes.

## Done when

- [ ] Compare confirmed account, system and unknown inventory at selection, confirmation and receipt. A late unknown or a newer listing must not authorize removal or erasure. Show what a fresh list can enable.
- [ ] Check against the Kit reader, including an older reply. Keep a missing installation distinct from a known unrecorded one. Run Files checks and review the result with OS T770.
- [ ] Read the combined checks on both Linux architectures and land the reviewed change.
