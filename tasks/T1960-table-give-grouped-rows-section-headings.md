---
id: T1960
title: Table — Give grouped rows section headings in Files
status: in-progress
owner: t1661-expand
area: kit
created: 2026-12-27
updated: 2026-12-27T05:28Z
parent: T1957
---

## Goal

Files needs headings for groups in the same table (T771, T1957, D553). The Applications sample orders rows by status but has no way to show a heading for each group. A heading must stay out of the app selection and the menu’s action targets.

Use the Apps entry on kit/t771-context as the example. Six installed apps precede Music and Sketchbook, both uninstalled. Sorting by Name Z–A should keep Uninstalled last. Choosing None should give a single list.

Please propose the shared Table support and tell Apps how to use it.

## Done when

- [ ] Show a grouped table with headings that label their rows for readers. Keyboard navigation and selection should move between actual rows. A context click on a heading must never offer an app’s actions.
- [ ] Show what happens when search hides a group and when a row changes status. Keep one set of column widths and a single scroll area. Check both appearances after design approval.

## Log

- 2026-12-27T05:17Z assigned: t1661-expand
- 2026-12-27T05:17Z started
- 2026-12-27T05:18Z Plan sent to kit-coordinator and apps-coordinator: a groupTitle per row, rows in group order.
- 2026-12-27T05:28Z Built on kit/t1960-table-groups (group(row) => key and title, headings as lines of the list, canvas entry 'Table: groups'). A hosted trial and pictures are running.
