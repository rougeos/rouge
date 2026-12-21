---
id: T278
title: Canvas: a large hot reload can leave the window blank (host errors: unknown node)
status: in-progress
owner: hot reload agent
area: kit
created: 2026-12-21
updated: 2026-12-21T02:51Z
---

## Goal

Found 2026-12-21 while adding a canvas entry: the owner's running canvas had an empty tree (its root held nothing but the overlay layer), so its window was blank. Its log showed a hot reload of 2171 modules (a landing pulled into the main checkout) followed by 287 host errors of the kind 'patch: unknown node N' and 'insert: unknown parent N'; a later reload of one file gave two more. Reopening the canvas cured it. Whether an app in dev mode can lose its tree the same way is not known.

## Done when

- [ ] The sequence that empties the tree reproduced in a check (a large reload while batches are in flight), on Linux
- [ ] The cause found: the reload path, or the host dropping nodes that the reconciler still names
- [ ] Fixed, or the canvas reloads itself whole when the host reports an unknown node

## Log

- 2026-12-21T02:51Z started
