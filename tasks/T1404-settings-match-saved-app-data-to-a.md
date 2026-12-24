---
id: T1404
title: Settings — Match saved app data to a removal record across Files and Store
status: in-progress
owner: Settings storage agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:47Z
parent: T1129
---

## Goal

Files will distinguish an installed app, a removal that kept data and an app that is gone using T770. Settings gets a separate measurement in T803. Establish what counts as retained when a program is absent but a folder remains, or when Files and Settings are looking at different moments.

Use T1327 and T1395 on generated records. Check what the app service needs to supply before its second storage report is built. Do not read user folders or change removal policy.

## Done when

- [ ] Compare retained, erased, unrecognized and unavailable data, interrupted removal, a system copy and a replacement install. Distinguish a complete inventory from evidence that a particular app owned the data.
- [ ] Report the smallest producer requirement with a repeatable example or show the existing breakdown already covers it. Keep all work private to the trial. No window, service or data format changes.

## Log

- 2026-12-24T10:47Z started
