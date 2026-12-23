---
id: T740
title: Files — Measure the cost and limits of checking a restored selection
status: queued
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T11:00Z
parent: T739
---

## Goal

Use generated folders to compare matching a selection by name, by name and kind, and by the identity already available from the filesystem. Give T739 evidence about the difference between replacing a document and saving it in place.

Keep this in a disposable trial. Do not choose persistence or retention rules, change the database or read personal files.

## Done when

- [ ] Check a same-path replacement, an in-place edit, saving through rename, a different kind, a missing item, and a temporarily unavailable folder. State what the identifiers can and cannot distinguish.
- [ ] Compare the extra work of remembering and checking one, one hundred and 12,000 selected entries. Count directory reads and metadata queries and report timing and uncertainty. Avoid touching unrelated entries.
- [ ] Report the measured trade-offs to the coordinator in T739. Leave production behavior unchanged.
