---
id: T1964
title: Software — Reopen each window with the catalog choice it saved
status: in-progress
owner: Software window agent
area: apps
created: 2026-12-27
updated: 2026-12-27T05:40Z
parent: T508
---

## Goal

Try restoring two independent Software pages from Kit’s live database (D501). T1963 passed a selection through a private JSON caller. Check the persistence boundary when the disposable catalog index is rebuilt or an edit cannot be saved.

Use generated examples only. Keep the storage shape private while the app design is under review.

## Done when

- [ ] Reopen two windows in a fresh process after an index rebuild. Keep direct lookup separate from catalog selection. Show what happens for unchanged, replaced and incomplete sources and when a window is closed.
- [ ] Refuse a save, retry it and check both readers and the next process. Record any question for the owner before committing to a storage design.

## Log

- 2026-12-27T05:40Z started: Checking two saved choices across a search index rebuild in a private database.
