---
id: T822
title: Split view: panes with a divider to drag
status: queued
owner: t135-draggable, after T817
area: kit
created: 2026-12-23
updated: 2026-12-23T12:50Z
---

## Goal

Panes with a divider the person can drag, for Files, Mail, Notes, Settings and the Tasks app.

Today every app lays out its panes itself, with fixed widths. The drag rules exist (D233, T135) and name this case: each pane keeps its least width, and a sidebar dragged past half of it collapses.

The widths are the app's to keep, in its database (D501), as with a table's columns.

## Done when

- [ ] A design in a few lines, with what an author writes for two and for three panes, read by the coordinator and the apps coordinator
- [ ] Two and three panes, a least and a preferred width for each, a sidebar that collapses and comes back, the pointer's shape on the divider, the keyboard
- [ ] The app is told the widths at the end of a drag, and gives them back at the next start
- [ ] A design round with the owner before the checks; then green on both architectures
