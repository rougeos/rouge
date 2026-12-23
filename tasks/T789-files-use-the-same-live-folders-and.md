---
id: T789
title: Files — Use the same live folders and history for every view
status: queued
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:12Z
parent: T775
---

## Goal

Keep T775’s design round independent. Use the existing folder cache, prepared rows and navigation controller for each view. Support an atomic visit to an ancestor or child with the intended exact selection.

Show no second copy of the listing. Keep an existing selection, search and history when only the view changes. A stale column must never act on a later folder.

## Done when

- [ ] Exercise generated directories with a real cache, duplicate-looking names, search, back and forward and a changed or removed ancestor. Keep the active view independent of a slow sibling and discard stale callbacks.
- [ ] Measure overlapping reads and active watches while moving down a deep tree and leaving it. Exercise window and dialog independence. Keep visual verification and view preference decisions in T775 and T786.
