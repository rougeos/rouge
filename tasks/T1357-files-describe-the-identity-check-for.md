---
id: T1357
title: Files — Describe the identity check for Trash and Put Back
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T10:03Z
---

## Goal

The framework documents the time between the last identity comparison and the rename in moveWithoutReplacing. The Trash section promises a replacement will not be moved. The same underlying operation performs these moves.

Apps T1353 showed a controlled case where the original moved after comparison, and Trash renamed the new occupant. T1355 will verify what arrived. Help other callers interpret these results consistently.

## Done when

- [x] Compare both Trash directions with the native implementation and the existing move contract. Explain what callers can rely on, including which changes are final and when a destination needs a fresh check.

## Log

- 2026-12-24T09:22Z started
- 2026-12-24T09:22Z Written into the tenth tree: kit/packages/fs/README.md, 'What the two moves promise', with the two functions' own descriptions and an entry in changes.md. The code is as it was.
  - The same comparison and rename as moveWithoutReplacing, on both ways. Nothing is ever replaced or deleted.
  - trashed and restored do not prove which item was moved: compare what arrived.
  - After trashed of another item, putBack with the record's item answers otherItem; without it, the item goes back if its place is free.
  - After restored of another item, its record is gone.
- 2026-12-24T09:22Z checked: Compare both Trash directions with the native implementation and the existing move contract. Explain what callers can rely on, including which changes are final and when a destination needs a fresh check.
- 2026-12-24T10:03Z done

## Result

On main in e4ed62ed7: packages/fs/README.md, 'What the two moves promise'. Nothing is ever replaced or deleted; trashed and restored do not prove which item was moved, and the page says how a caller finds out. The code did not change.
