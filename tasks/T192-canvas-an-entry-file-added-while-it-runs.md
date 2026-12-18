---
id: T192
title: Canvas: an entry file added while it runs drops out of the list at the next hot update
status: in-progress
owner: canvas agent
area: kit
created: 2026-12-18
updated: 2026-12-18T12:12Z
---

## Goal

Found by the coordinator on 2026-12-18 in the owner's running canvas: three entry files added to the folder after the canvas had started (landed one after another during the morning) were listed after their own hot update, then all three dropped out of the list at the next hot update of an unrelated file; health still answered ok with no failed file (156 entries from 34 files, where a fresh listing of the folder finds 37 files). A restart brought them back. So an entry file created while the canvas runs is not kept across later updates, and health does not notice that the list is short.

## Done when

- [ ] The cause found; an entry file created while the canvas runs stays listed across every later hot update; a check: add a file, change another twice, the new file's entries are still listed
- [ ] The health request compares the listed files with the entry files in the folders and reports a file that is on disk and not listed

## Log

- 2026-12-18T12:12Z assigned: canvas agent
- 2026-12-18T12:12Z started
