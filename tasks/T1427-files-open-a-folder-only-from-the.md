---
id: T1427
title: Files — Open a folder only from the current listing
status: queued
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:55Z
parent: T776
---

## Goal

When a second browser renames the parent, a displayed folder can refer to the previous directory until refresh. Make Open use the listing the person actually saw.

## Done when

- [ ] The T1424 same-name, file and absent replacements cannot navigate or change history from the invalidated listing.
- [ ] Opening a folder from an unchanged listing or the refreshed replacement still works. Record the focused checks.
