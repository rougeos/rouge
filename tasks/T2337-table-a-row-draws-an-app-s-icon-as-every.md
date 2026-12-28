---
id: T2337
title: Table: a row draws an app's icon as every other place does
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T08:43Z
parent: T2330
---

## Goal

One control draws the icons of apps everywhere (T2330). The rows of a Table cannot use it, because a Table draws its rows from a template and not from components.

So a full square stays a square in a table, an app with no icon gets nothing in its place, and Task Manager, which shows both, waits (T506).

Asked for by the apps' coordinator on 2026-12-28. The proposed form: a column says which app a row belongs to, or none. An app whose icon is missing is not the same as a row that names no app.

## Done when

- [ ] A column of Table can name an app for a row, and the row draws its icon with the same tile, shadow and stand-in as AppIcon; a row that names none keeps its own sign
- [ ] A row keeps its own picture after sorting while a picture is still being read
- [ ] The task manager's first column can use it: a group of windows with its app's icon, one without an icon, and a launch with a clock
