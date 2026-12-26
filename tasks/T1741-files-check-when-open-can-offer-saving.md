---
id: T1741
title: Files — Check when Open can offer saving the selected documents
status: in-progress
owner: Files dialog agent
area: apps
created: 2026-12-26
updated: 2026-12-26T17:46Z
parent: T659
---

## Goal

Kit T1718 lets Files offer a choice of reading or saving when another app asks to open documents. Check whether Files can tell if the entire current selection can be saved. Use generated files and the existing chooser in a private trial.

Keep the permission decision in the service. This trial does not present a dialog, grant access or advertise the choice. The visible design stays with T659.

## Done when

- [ ] Check a writable file, a read-only file, both together and a change to the selection while a reading is pending. Preserve the requested starting choice only for the current request. A request without a choice has no control.
- [ ] Check cancellation, replacement and separate simultaneous requests. Explain which observations Files can make directly and give Kit any missing operation with a small example.

## Log

- 2026-12-26T17:46Z started
