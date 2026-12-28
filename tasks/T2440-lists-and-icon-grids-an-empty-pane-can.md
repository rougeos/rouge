---
id: T2440
title: Lists and icon grids: an empty pane can show a message with a button
status: in-progress
owner: t951-empty-state
area: kit
created: 2026-12-28
updated: 2026-12-28T17:15Z
parent: T871
---

## Goal

A table with no rows can show more than a text: a picture, a message and a button such as Try Again or Clear Search. A list and a grid of icons can show a text only.

Files has all three views, and each has the same three cases: an empty folder, a search that found nothing, and a folder that could not be read.

The list and the grid get the table's way: `emptyContent` in the place of `emptyText`.

Asked for by the apps' coordinator on 2026-12-28, for the approved look of T951 in Files (T866).

## Done when

- [ ] A List and an IconGrid with no items show what an app gives as emptyContent, and its button is reached by the keyboard and by a screen reader
- [ ] The control that had the keyboard keeps its place: with the first item back, the arrow keys go on in it
- [ ] Files uses it in all three views, and its coordinator has the change note

## Log

- 2026-12-28T17:12Z started
- 2026-12-28T17:15Z kit/t2440-empty-content bc71b6925: List and IconGrid take emptyContent; what the three controls share is emptyContent.tsx. A list-empty behaviour part, a canvas entry each, a change note. Hosted gh-52345314263 is running it with four faults.
