---
id: T3248
title: Icon grid: an item can be an app, with its icon, and paler when it is not installed
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T11:18Z
parent: T2985
---

## Goal

Files shows the installed apps as icons inside Apps (T2985, T771). The library's icon grid cannot draw an item that is an app.

It gets the table's two props, with the same names and meaning: app puts the app's icon in our shape and shadow, isAbsent draws it paler when the app is uninstalled and its data was kept.

Kit read the draft on kit/t2985-places and agreed on 2027-01-02. It comes as a commit of the library by itself, before Files' places.

## Done when

- [ ] Tests of the component: an app with an icon, one without, one that is absent; pictures at 64 and 96 in light and dark
- [ ] A screen reader hears that an app is not installed, as in the table
- [ ] A scroll of a large folder without apps costs nothing more, measured before and after
- [ ] An entry in kit/docs/changes, and the commit is given to Kit

## Log

- 2027-01-02T10:58Z started
- 2027-01-02T10:59Z Started. Read the draft on kit/t2985-places and the table. The table says nothing to a screen reader about an absent row by itself: its prop comment asks the app to say it in one of the row's cells. The grid has no cells beside the name. Told the apps coordinator; no mechanism of my own is added.
- 2027-01-02T10:59Z The table's isAbsent tells a screen reader nothing: its words are in a cell, which a grid does not have. So the grid gets an optional description for an item, heard after its name, as a Sidebar row has. Kit is told.
- 2027-01-02T11:06Z Commit 1d1c9c190c on kit/t3248-grid-apps (signed, marked to start no run): IconGrid takes app, isAbsent and, on the coordinator's word, description.
  - Locally: types clean, components' unit tests 456 passed and none failed, translations whole. The canvas entry "Icon grid: apps" (64 and 96, light and dark) was drawn off screen and looked at.
  - Running on hosted runners: the icon grid's window checks and a before and after scroll measure on arm64 and x86_64, and unit-first.
- 2027-01-02T11:16Z Hosted runs of 1d1c9c190c all passed, each made to fail on a FAIL or UNJUDGED line.
  - Window checks (icon-grid, drawn-icons): arm64 53288640061 and x86_64 53288648910, 139 icon-grid passes each, the absent app heard with its name and description among them.
  - unit-first: 53288682006.
  - Scroll of 10,000 files, no app, isAbsent or description, processor ms a frame, 10 runs each in turns on one runner, before then after: arm64 2.43 (sd 0.08) and 2.43 (sd 0.06), run 53288659287; x86_64 3.64 (sd 0.09) and 3.65 (sd 0.08), run 53288669196. No difference seen.
  - Started a whole kit run on the commit, 53289667860.
- 2027-01-02T11:18Z Handover. Done: the library commit 1d1c9c190c54ce9c6103e9a519d316a714ccfe02, pushed on kit/t3248-grid-apps. Tests, canvas entry, changes entry, window checks on both processors, scroll figures and unit-first are all done and passed (entry above).
  - Still going: only the whole kit run 53289667860 of that commit. Its result has not been read.
  - Next: read it (kit/tests/tools/ci status kit/t3248-grid-apps), then give the commit to Kit.
  - The pictures are in build/t3248/pictures in the main checkout (icon-grid-apps, light and dark).
  - To tell Kit: a non-app item that is absent keeps its sign at full strength (only an app's icon and the name are paler, as in the draft); app, isAbsent and description must be given as the grid appears. VoiceOver on macOS was not checked.
