---
id: T1409
title: Files — Confirm a completed move at the destination the person chose
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:58Z
parent: T1405
---

## Goal

When the destination folder was renamed or put in Trash, T1405 found eight moves that Files still reported as confirmed at the original location. A fresh folder with the old name did not correct this.

Recheck the location before reporting confirmation. Keep a successful native move final. An uncertain destination must leave a result for the person to see, without retrying the move.

## Done when

- [ ] Reproduce the misplaced confirmation and compare the corrected answer after rename, Trash and reuse of the old path. A move confirmed before a later folder change must stay complete. Also check an unrelated change and a failed check.
- [ ] Reuse existing folder and transfer facilities. Keep the item check, release every handle, and leave copy and conflict behavior intact. Review a small permanent regression and the mounted comparison. Confirm the two Linux targets and compare main before landing.

## Log

- 2026-12-24T10:58Z started
