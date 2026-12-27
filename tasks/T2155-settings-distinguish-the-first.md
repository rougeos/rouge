---
id: T2155
title: Settings — Distinguish the first permission dialog after reinstall
status: queued
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T17:55Z
parent: T1743
---

## Goal

OS T1733 added two optional Access fields on its branch at 0c5584913. Check how Settings and Software read this response through the current Kit service. After an app is removed and installed again, a saved answer can belong to the earlier installation even if the app ID, source, branch and build are identical.

Try the T1743 Settings model with generated responses only. Keep the proposed list of declared permissions distinct from fields the branch actually supplies. No installed calls or UI changes.

## Done when

- [ ] Check true, false, missing fields, unreadable answers and older service responses through Kit. Show what Software keeps and what Settings needs. Do not infer a permission request from a list of all possible permissions.
- [ ] Exercise a reinstall with retained data and a delayed older response. Check that an earlier answer cannot apply to the new installation. Report any Kit or OS gap with a minimal repeatable example.
