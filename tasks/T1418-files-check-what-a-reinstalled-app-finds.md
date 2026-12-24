---
id: T1418
title: Files — Check what a reinstalled app finds after Remove App Only
status: queued
owner: Store and Files delivery agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:30Z
parent: T771
---

## Goal

T1415 observed an empty installation list after removal. That tells us nothing about the data the person wants to keep. Use only a generated app, a disposable account and the same local test source in an arm64 TEST guest.

Follow a sample written by the app through Update, the existing removal that keeps data, and a fresh installation from that same source. Compare the outcome with D520 and the outstanding work in T770. This trial does not offer deletion or exercise the Files window.

## Done when

- [ ] Record what the generated app itself can save and reopen across an update and a same-source reinstall. Compare program inventories and the app’s own persistent and temporary files, distinguishing unknown results and unsupported operations.
- [ ] Review the ordinary service calls and the observations independently. Stop the guest, report any missing platform behavior, and leave the decisions and deletion path unchanged.
