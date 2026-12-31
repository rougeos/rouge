---
id: T2923
title: Settings and Task Manager — Keep newer window details when saving older ones
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T10:04Z
parent: T2919
---

## Goal

After a system rollback, saving a window in an older app must keep the details a newer version added. Settings and Task Manager replace the entire record today.

Update the existing row in place. Keep first use, the saved size, the Settings page, Task Manager search and sort, and the response to incompatible versions. This prepares for future window settings. It does not add any columns.

## Done when

- [ ] Change both window stores to update only their known fields. Check the first open and later saves, preserving an extra field that has a non-default value.
- [ ] Check both processors, hand the changes to Kit together and verify the version that lands.

## Log

- 2026-12-31T10:04Z started
- 2026-12-31T10:04Z I read both window controllers. They write a single row with INSERT OR REPLACE. A new field added later would lose its value on the next save. Both apps have identical source in the Notes trial and desktop 85, so they can join the same Apps submission for desktop 86.
