---
id: T2144
title: Accounts — Expose the app data switch to Settings and Files
status: in-progress
owner: apps-store-writer
area: kit
created: 2026-12-27
updated: 2026-12-27T17:31Z
parent: T1607
---

## Goal

Extend the shared account reader from T1830 and the account calls for T1607. Settings needs the saved value and permission to change it separately. Files reads the value and revision for its own account.

A person can have editing off with permission to enable it or on with permission only to disable it. An older image omits the value. Preserve the whole account list in that case and read the value as off.

## Done when

- [ ] Check the OS examples, including absent, on and off values and the independent allowed action. Let Files detect a stale or changed own row across two windows.
- [ ] Expose SetAppDataChanges(account, revision, app_data_changes) with no password. Check changed, not_allowed and the later desktop refusal declined. Report the API and which stages remain unavailable.

## Log

- 2026-12-27T17:12Z The words of the interface are agreed with OS and Apps. Begins when the base's branch has the interface file and its examples.
- 2026-12-27T17:27Z The base's interface and examples stand on base/app-data-switch (a72bd1006). Apps begins; it lands after the base's branch, because the copy of the examples must equal the one on main.
- 2026-12-27T17:28Z assigned: apps-store-writer
- 2026-12-27T17:28Z Kit requested the reader, call and tests from Apps. Prepare kit/t2144-app-data from main using a72bd1006 for the examples. Kit reviews for joint 44 after T1607. No change to either app in this step.
- 2026-12-27T17:31Z started
