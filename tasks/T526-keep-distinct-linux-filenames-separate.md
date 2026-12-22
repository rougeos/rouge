---
id: T526
title: Keep distinct Linux filenames separate in Files
status: queued
owner: Files cache agent
area: apps
created: 2026-12-22
updated: 2026-12-22T15:17Z
parent: T117
---

## Goal

Files uses the decoded name for row identity, selection and navigation. Two distinct Linux names can decode to the same string. Check this with generated folders before the first version lands.

Preserve every directory entry and its identity through display, selection, opening and SQLite restoration. Keep ordinary names and existing saved state working. Follow D90 and spec 16.

## Done when

- [ ] Show the issue or rule it out with generated Linux filenames, including a valid name containing the replacement character.
- [ ] Prove each row stays distinct and opens the intended folder before and after restoring selection, without changing normal names.
