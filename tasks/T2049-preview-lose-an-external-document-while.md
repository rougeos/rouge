---
id: T2049
title: Preview — Lose an external document while a picture is loading
status: queued
owner: apps-disk-preview
area: apps
created: 2026-12-27
updated: 2026-12-27T12:21Z
parent: T2031
---

## Goal

Follow a picture from Files into Preview when the disk is removed during a read. A new connection can present a file with the same name.

Use generated data to check how the existing viewer treats a lost document and a late result. Keep another document open throughout.

## Done when

- [ ] Trace the current document reference and read lifetime. Reproduce loss during a read and a retry or resize with a replacement at the same name.
- [ ] Check whether an old read can update a newly opened picture, when the old reference is released and whether the other window stays usable. Separate simulated results from what needs the installed portal.
