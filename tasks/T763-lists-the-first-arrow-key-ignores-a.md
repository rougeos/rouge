---
id: T763
title: Lists: the first arrow key ignores a selection the app has set
status: in-progress
owner: t317-spell
area: kit
created: 2026-12-23
updated: 2026-12-23T11:23Z
---

## Goal

When an app sets a list's selection, the first Down jumps to the first row and the first Up to the last, instead of the row beside the selected one.

Found while searching for T697, by running the selection's code; not yet seen in a running app. By reading, it concerns the Tasks app's lists, and Files' table when it opens with a row already selected.

The list's cursor should start on the selected row. That also gives such a list our own mark on keyboard focus, in place of the default ring.

## Done when

- [ ] Seen in a running app before the change: selection set by the app, one Down, the wrong row
- [ ] Down and Up go to the neighbor of the selected row in List, TemplateList, Table and Sidebar; with several rows selected, from the last one touched; a selection the app changes later moves the cursor too
- [ ] A check that fails without it, a run read, changes.md, landed

## Log

- 2026-12-23T11:23Z started
