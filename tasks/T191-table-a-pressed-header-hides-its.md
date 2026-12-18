---
id: T191
title: Table: a pressed header hides its separators, resizable columns, lighter secondary columns in Files
status: in-progress
owner: table agent
area: kit
created: 2026-12-18
updated: 2026-12-18T10:19Z
---

## Goal

The owner, 2026-12-18: "Table feedback: 1. Pressed header should hide separators. 2. Columns should have an option to be resizable (parent app is responsible for storing values). 3. In Files apps, the columns other than icon and name should be slightly lighter color."

## Done when

- [ ] A pressed column header hides the separators on both of its sides for as long as it is pressed, as joined buttons do for a pressed member; nothing changes on hover; a check holds it
- [ ] A table's columns can be made resizable: a column is dragged by its header's trailing separator, with a minimum and an optional maximum width; the widths are given by the app and every change is reported to it (the table stores nothing between runs); the resize cursor; keyboard and accessibility for it proposed; a canvas entry and checks (a drag changes the width by the drag's distance, the minimum holds, the other columns keep their widths, 10,000 rows stay smooth)
- [ ] In the Files window, the columns other than the icon and the name are drawn in a slightly lighter ink than the name, in rows at rest and in a selected row in a way that still reads, light and dark; the ink is one of our tokens, named in the report
- [ ] The workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T10:19Z started
