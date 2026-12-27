---
id: T2144
title: Accounts — Expose the app data switch to Settings and Files
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T17:11Z
parent: T1607
---

## Goal

Extend the shared account reader from T1830 and the account calls for T1607. Settings needs the saved value and permission to change it separately. Files reads the value and revision for its own account.

A person can have editing off with permission to enable it or on with permission only to disable it. An older image omits the value. Preserve the whole account list in that case and read the value as off.

## Done when

- [ ] Check the OS examples, including absent, on and off values and the independent allowed action. Let Files detect a stale or changed own row across two windows.
- [ ] Expose SetAppDataChanges(account, revision, app_data_changes) with no password. Check changed, not_allowed and the later desktop refusal declined. Report the API and which stages remain unavailable.
