---
id: T1427
title: Files — Open a folder only from the current listing
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:58Z
parent: T776
---

## Goal

When a second browser renames the parent, a displayed folder can refer to the previous directory until refresh. Make Open use the listing the person actually saw.

## Done when

- [ ] The T1424 same-name, file and absent replacements cannot navigate or change history from the invalidated listing.
- [ ] Opening a folder from an unchanged listing or the refreshed replacement still works. Record the focused checks.

## Log

- 2026-12-24T11:56Z started
- 2026-12-24T11:58Z Both Open routes share FilesTable’s callback. Preparing a focused mounted browser regression with a stale read, same-name directory, file and missing row. A valid new listing should become usable as soon as it commits.
