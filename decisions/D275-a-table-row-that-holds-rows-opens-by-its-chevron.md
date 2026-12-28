---
id: D275
title: A table's row that holds rows opens by its chevron, and its rows are indented
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D63]
specs:
  - specs/13-app-framework.md
---

# D275: A table's row that holds rows opens by its chevron, and its rows are indented

A row of a table that holds other rows has a chevron, which opens and closes it. A press anywhere else on the row selects it. The rows it holds are indented under it, and their other columns stay in line.

**Status:** decided by the owner on 2026-12-28, after the round of task T506, which shows this part of task T1661. It is built.

## Context

Task Manager shows an app that runs twice as one row. A person has to see that it opens and choose one of the two. The first drawing opened it with a double press. On 2026-12-27 the owner said:

> The doubleclick to expand is not obvious at all. Let's instead take inspiration from the finder list view where an item can both be selected, and also expanded collapsed when clicking specifically on the chevron.

> Let's indent the subprocesses so that it's clear they're under the parent.

## The options

- **A double press on the row,** as first drawn. Refused.
- **A chevron, as in the Finder's list view.** Chosen.

## The owner's answer

To the drawing with the chevron:

> Indentation and chevron are good.

## Why

A double press "is not obvious at all". The indent makes it clear that the rows are under their parent. The model is the list view of the Mac's Finder.

## What it costs, and what follows

- It is part of the framework's table, so any app's table can have rows that open.
- The chevron stands in the first column, before the row's icon.
- Keys: the right arrow opens a row, and the left arrow closes it or goes to the row above.

## Links

- [13-app-framework.md](../specs/13-app-framework.md), section 8
- [D63](D063-the-classic-macos-guidelines-are-the-ux-reference.md): the Mac as the reference for behavior
