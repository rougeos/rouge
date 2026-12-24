---
id: T1424
title: Files — Follow the selected row when another window replaces the open folder
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:51Z
parent: T776
---

## Goal

A browser shows a selected item and another window moves that folder away. A folder with the same name can return before the next redraw. Check what the existing model shows and which item a pending action or Quick Look points to after the listing refreshes.

Keep the user’s other window and its navigation independent. A missing folder with no replacement and a normal edit of the same folder are useful comparisons.

## Done when

- [ ] Use the current shared Files code and generated folders. Compare refresh before and after a replacement appears, including a child with the same name. Report saved and visible selection, details and outstanding work at each change.
- [ ] Separate existing behavior from the proposed views. Give a minimal reproducible example of any action or detail still attached to an earlier item, or say what stayed correct. Do not choose a new selection policy or change the designs.

## Log

- 2026-12-24T11:50Z started
- 2026-12-24T11:51Z The current table resolves highlighted names against each listing. Restoring a saved window separately checks the folder and entry identities. Preparing a two-window comparison with held folder reads, including the exact Quick Look source and detail observers outside the production table.
