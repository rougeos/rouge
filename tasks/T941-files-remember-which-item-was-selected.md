---
id: T941
title: Files — Remember which item was selected in an Open dialog
status: queued
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:32Z
parent: T659
---

## Goal

Files can display a folder for a long time before someone confirms a selection. If an item changes under the same name, the chooser needs to know that before handing it to the desktop.

Try the identity supplied by Kit when a person selects a row. Compare with identifying every item as the folder opens. Keep the trial separate from real grants, window design and the policy in T929.

## Done when

- [ ] Check the identity of a folder and each selected item under the Kit T935 contract. Distinguish a confirmed change, an unavailable folder, an unsupported item and a file system without stable identities.
- [ ] In a generated folder with 10,000 entries, compare identifying a single item, 1,000 items and the entire listing. Measure time and open handles while the person waits.
- [ ] Exercise a replacement under the same name, a second selection, cancellation and an out-of-order reply. Report what Files can pass to Kit before applying the choice in T929.

## Log

- 2026-12-23T17:32Z Kit confirmed the initial handoff in T935. Each request owns its pending choice. A retry or cancellation releases the old one. A late answer from a previous attempt cannot replace a newer selection.
  - Record identity at selection and compare its cost with reading the whole folder. The prototype issues no grants.
