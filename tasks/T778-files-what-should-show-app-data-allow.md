---
id: T778
title: Files — What should Show App Data allow?
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T11:55Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T771
---

## Goal

Decide which parts of one app’s storage a person can browse from the Apps location (Q31). The view applies to installed apps and apps removed with data retained. It does not change what other apps can open through Files.

## Choice

In Files → Apps, what should “Show App Data” let you do?

I recommend browsing and copying out data, settings and saved state. You could recover a document without changing files an app may be using. Removal and reset would stay separate actions.

The view would start at those folders and show all their contents. The installation and permissions record, caches and temporary files would stay outside it.

1. Browse and copy out saved data, settings and state.
2. Also allow changes to those files when the app is closed.
3. Show the apps and their storage size only. Leave out browsing.

Lean: 1

## Done when

- [ ] Record the owner’s choice in the Files spec and tell OS for Q31 and T770. Keep the app list and launching independent.

## Log

- 2026-12-23T11:55Z started
- 2026-12-23T11:55Z asked: In Files → Apps, what should “Show App Data” let you do? I recommend browsing and copying out data, settings and saved state. You could recover a document without changing files an app may be using. Removal and reset would stay separate actions. The view would start at those folders and show all their contents. The installation and permissions record, caches and temporary files would stay outside it. (1: Browse and copy out saved data, settings and state.; 2: Also allow changes to those files when the app is closed.; 3: Show the apps and their storage size only. Leave out browsing.)
