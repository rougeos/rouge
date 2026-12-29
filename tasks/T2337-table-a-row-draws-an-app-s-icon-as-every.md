---
id: T2337
title: Table: a row draws an app's icon as every other place does
status: done
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T17:17Z
parent: T2330
---

## Goal

One control draws the icons of apps everywhere (T2330). The rows of a Table cannot use it, because a Table draws its rows from a template and not from components.

So a full square stays a square in a table, an app with no icon gets nothing in its place, and Task Manager, which shows both, waits (T506).

Asked for by the apps' coordinator on 2026-12-28. The proposed form: a column says which app a row belongs to, or none. An app whose icon is missing is not the same as a row that names no app.

## Done when

- [x] A column of Table can name an app for a row, and the row draws its icon with the same tile, shadow and stand-in as AppIcon; a row that names none keeps its own sign
- [x] A row keeps its own picture after sorting while a picture is still being read
- [x] The task manager's first column can use it: a group of windows with its app's icon, one without an icon, and a launch with a clock

## Log

- 2026-12-28T14:59Z started
- 2026-12-28T14:59Z t2330-app-icon takes it, on the coordinator's word, from kit/joint-63, for the 64th. Branch kit/t2337-table-icons.
- 2026-12-28T15:04Z Implemented at a9c09697b (a column's `app`; AppIconPicture shared with AppIcon). Local node tests 52 (table, records, icons, structure) green, 4 faults in the table caught. Hosted run gh-52321730708 out: types, all tests, table and icon behaviour parts, pictures, launcher times.
- 2026-12-28T15:23Z Run gh-52321730708 at a9c09697b: types ok; 3276 tests, 3269 pass, 0 fail, 7 skipped; table and icon parts 445 PASS 0 FAIL; pictures of a table with apps' icons looked at, light and dark: right. 4 parts UNJUDGED there (launcher, notices, switcher, dock: no compositor kept for arm64), so a second run, gh-52325144288, builds it and runs them and the launcher's times before and after.
- 2026-12-28T15:36Z Ready to land, head a9c09697b (kit/t2337-table-icons, from kit/joint-63). Behaviour with AppIconPicture (gh-52325577901, over kit/t2392-proof-62, whose compositor was kept): launcher, notices, switcher, dock 124 PASS, 1 FAIL (launcher.right-at-another-scale, T2396's), 0 UNJUDGED.
  - Launcher with and without T2392's shadow, 4 runs each by turns: ready 1645 ms with, 1654 without (medians); first page listed 2010 and 2021; key to screen 17.2 to 17.3 both. No cost that shows.
  - Not run: x86_64, macOS, the other behaviour parts.
- 2026-12-28T15:36Z checked: A column of Table can name an app for a row, and the row draws its icon with the same tile, shadow and stand-in as AppIcon; a row that names none keeps its own sign
- 2026-12-28T15:36Z checked: A row keeps its own picture after sorting while a picture is still being read
- 2026-12-28T15:36Z checked: The task manager's first column can use it: a group of windows with its app's icon, one without an icon, and a launch with a clock
- 2026-12-28T15:39Z Merged kit/joint-63 (c096ddacb, T772) at 69f770a2c: an app's icon now fades with tile, shadow and plate in an absent or disabled row (a node test; the fault is caught). Hosted run gh-52328103749 out: types, all tests, table parts, pictures.
- 2026-12-28T16:11Z Ready, head 69f770a2c (kit/joint-63 c096ddacb merged). Table parts 445 PASS, 0 FAIL, 0 UNJUDGED and pictures (gh-52328103749); types ok, 3295 tests, 3288 pass, 0 fail, 7 skipped (gh-52332653791). isPictureIcon: only the Table canvas' absent-rows entry uses it for apps' icons; proposed to remove it once that entry uses app.
- 2026-12-28T17:17Z done

## Result

On main with the 64th build (642944739). A table's row draws an app's icon as every other place does.
