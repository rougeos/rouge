---
id: T2998
title: Kit: a second double click in a row opens an item again and again (Table, IconGrid)
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T07:52Z
parent: T2992
---

## Goal

`Table` calls `onOpen` on every press whose count is 2 or more (`(e?.count ?? 1) >= 2` in table.tsx), and `IconGrid` behaves the same. Four quick clicks on a row therefore call it three times.

Seen in Files on both the List and Large Icons views (T2992's window check): two quick double clicks on a document handed it to its app three times. An app cannot tell these calls from separate ones.

Suggested: open on a count of 2 only, so a longer run of clicks opens once.

## Done when

- [x] Four quick clicks on a row or an icon call onOpen once

## Log

- 2027-01-01T04:58Z assigned: t-list-open
- 2027-01-01T05:01Z started
- 2027-01-01T05:11Z Landing head 07956ff4ac on kit/list-open: Table and IconGrid open on a count of 2 only.
  - Unit tests red first, then green; type check and notices pass.
  - Window part table-open passes on arm64 (gh-53091974299) and x86_64 (gh-53091983188), and four-quick-presses-open-once is seen red with the fault put in.
  - IconGrid's new window check has not run: it needs our compositor, which a hosted job of this branch has no build of.
  - Not changed: the compositor's title bar pairs presses, so four quick presses zoom and unzoom; left for the coordinator to judge.
- 2027-01-01T05:12Z Coordinator: read and joined into the small build after the 89th (kit/joint-89b). The icon grid's own window check runs with that build's whole run.
- 2027-01-01T05:12Z assigned: kit-coordinator
- 2027-01-01T07:52Z checked: Four quick clicks on a row or an icon call onOpen once
- 2027-01-01T07:52Z done

## Result

On main in the small build after the 89th (58d9383cfd). Four quick presses open once, in a table, a list and an icon grid; the grid's check ran in the whole run and passes. The compositor's title bar still pairs presses, so four quick ones zoom and zoom back.
