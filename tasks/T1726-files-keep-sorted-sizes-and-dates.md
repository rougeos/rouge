---
id: T1726
title: Files — Keep sorted sizes and dates current while a folder changes
status: queued
owner: Files listing agent
area: apps
created: 2026-12-26
updated: 2026-12-26T17:04Z
parent: T1133
---

## Goal

Prepare the shared folder reading List needs for date and size order. Use T1479 to update the affected rows without keeping every detail observation live. Keep the existing visible rows responsive and the work private until the design is settled.

## Done when

- [ ] Two readers of one folder share the work. After a single edit, a burst and an edit during the last lookup, both readers withdraw outdated results and agree with a fresh reading. Bound outstanding requests and retries.
- [ ] Handle changes with no name, watch loss, replacement, budget exhaustion and either reader leaving. No partial reading appears complete. Show the cost on generated files and leave the preview and stored preferences unchanged.
