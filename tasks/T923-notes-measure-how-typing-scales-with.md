---
id: T923
title: Notes — Measure how typing scales with library size
status: queued
owner: Notes data agent
area: apps
created: 2026-12-23
updated: 2026-12-23T16:52Z
parent: T496
---

## Goal

The T496 Notes controller reads a short preview for every note in the library. A change after the first 120 characters can refresh that list even if none of the previews change.

Measure the synchronous edit path for this controller with generated libraries and ordinary text, including edits inside and outside the preview. Use the same rendered controller each time. Keep the saved note authoritative and the editor and list current in the same cycle (D501, spec 10).

This is independent of the T496 layout review. Leave the registered preview and storage format untouched.

## Done when

- [ ] Record the time from the edit callback to a committed list and editor for a small and a large generated library. Separate SQLite time and rows read from rendering work where possible.
- [ ] Check immediate consistency, query reuse, a burst of edits and a failed write. Compare any promising improvement in isolation and report the tradeoffs before changing the data model.
