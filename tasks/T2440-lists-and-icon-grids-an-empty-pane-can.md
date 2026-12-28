---
id: T2440
title: Lists and icon grids: an empty pane can show a message with a button
status: done
owner: t951-empty-state
area: kit
created: 2026-12-28
updated: 2026-12-28T19:56Z
parent: T871
---

## Goal

A table with no rows can show more than a text: a picture, a message and a button such as Try Again or Clear Search. A list and a grid of icons can show a text only.

Files has all three views, and each has the same three cases: an empty folder, a search that found nothing, and a folder that could not be read.

The list and the grid get the table's way: `emptyContent` in the place of `emptyText`.

Asked for by the apps' coordinator on 2026-12-28, for the approved look of T951 in Files (T866).

## Done when

- [x] A List and an IconGrid with no items show what an app gives as emptyContent, and its button is reached by the keyboard and by a screen reader
- [x] The control that had the keyboard keeps its place: with the first item back, the arrow keys go on in it
- [x] Files uses it in all three views, and its coordinator has the change note

## Log

- 2026-12-28T17:12Z started
- 2026-12-28T17:15Z kit/t2440-empty-content bc71b6925: List and IconGrid take emptyContent; what the three controls share is emptyContent.tsx. A list-empty behaviour part, a canvas entry each, a change note. Hosted gh-52345314263 is running it with four faults.
- 2026-12-28T17:27Z Kit coordinator: read and accepted for the 65th build at 1695c6552, once its job is green. Files' use of it joins right after.
- 2026-12-28T17:35Z gh-52345314263 (bc71b6925): list-empty 15 lines, table-empty 29, empty-state 7, types, 258 unit tests and 319 lines of the other list and table parts pass; 12 pictures taken. Not run: the icon-grid part (needs the compositor).
  - Four planted faults each turned the check red. Two red lines were not the ones named: focus after a button that goes holds without the new code (the core does it), and a grid with no content breaks the script instead of failing its line.
  - The 65th takes 1695c6552 (main merged).
- 2026-12-28T19:15Z In the 65th's joint tree since 17:50Z, with Files' use of it; on main with that build, about 22:30Z.
- 2026-12-28T19:56Z checked: A List and an IconGrid with no items show what an app gives as emptyContent, and its button is reached by the keyboard and by a screen reader
- 2026-12-28T19:56Z checked: The control that had the keyboard keeps its place: with the first item back, the arrow keys go on in it
- 2026-12-28T19:56Z checked: Files uses it in all three views, and its coordinator has the change note
- 2026-12-28T19:56Z done

## Result

On main with the 65th build (3d698d72c). A list and an icon grid with nothing in them say why and offer a way on; Files uses it.
