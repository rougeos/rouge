---
id: T709
title: Files — Keep Quick Look on the current version of the selected item
status: queued
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:02Z
parent: T650
---

## Goal

Connect the current folder listing to the item Quick Look displays. Keep a picture through an unrelated rename. Change it if the file at the same name is edited or replaced. Retain the selected thumbnail while the row scrolls away.

Reuse the shared reader in T706. Keep the design in T650 and the panel in Kit T102. Use generated files and a controlled reader to exercise changes before the decoder arrives.

## Done when

- [ ] Build a nonvisual source for the browser and dialogs. Keep filenames with the same display text distinct.
- [ ] Exercise selection changes, file changes during a read, closing and reopening, scrolling and cancellation. Show that no superseded item or thumbnail can return.
- [ ] Review the code with the shared reader and Kit panel. Land the checked Files change when its dependencies are available.
