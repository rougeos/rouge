---
id: T2475
title: Launcher: app names that begin alike can be told apart
status: in-progress
owner: t160-cursors
area: kit
created: 2026-12-28
updated: 2026-12-31T02:12Z
waiting: the owner
parent: T780
preview: canvas kit/t2475-preview: Launcher: names that begin alike
---

## Goal

Seen on the test PC on 2026-12-28: six of LibreOffice's apps are called "LibreOffice…" or one letter more in the launcher, so a person has to know them by their icons.

Files' icon view already gives a name two lines and cuts it in the middle. The launcher takes the same rule.

The owner's look can come after it is on main.

## Thread

- 2026-12-28T21:28Z agent, iteration 1: In the launcher a name that does not fit one line now has two, and is cut in the middle if it needs more, as in Files' icon view.
  - Rows keep their height and the panel still shows four: two lines fit in a cell. The icons sit 5 pt higher, so that they stay in line whatever the names need.
  - A very long name reads as in Files: 'Remot…on' over 'Manager'.
  - Pictures (German, rows of one and of two lines, one tile selected): build/worktrees/t2475-names/build/t2475/launcher-names-light.png and launcher-names-dark.png.
  - Your look can come after it is on main.
- 2026-12-31T02:11Z owner: Can I see what this looks like in a preview?
- 2026-12-31T02:11Z agent, state: Seen: a preview of the launcher with long names. Some minutes.
- 2026-12-31T02:12Z agent, iteration 2: Press Open Preview: the launcher with LibreOffice's apps side by side, as it works today.
  - A name that does not fit on one line takes two, so LibreOffice Calc and LibreOffice Draw can be told apart.
  - A name that needs more than two lines is cut in the middle, as in Files' icon view: the last one in the third row, "Remot…on Manager".
  - The icons are stand-ins, since the preview has no installed apps. You can type in the field.
  - Your turn: is this right, or what should change?

## Done when

- [x] A name that does not fit one line has two, and is cut in the middle if it needs more, as in Files' icon view
- [x] The names of LibreOffice's apps can be told apart, in the longest of our languages too
- [x] Pictures in light and dark, with rows of one and of two lines, are in the task's thread for the owner's look

## Log

- 2026-12-28T21:01Z started
- 2026-12-28T21:02Z Branch kit/t2475-names from kit/joint-66. The tile takes the grid's rule (two lines, cut in the middle); cells keep 88 pt, each with room for two lines. Hosted job gh-52384978642 checks it, new and old.
- 2026-12-28T21:37Z Head ff9508ec0d. Hosted: gh-52387292800 launcher part 62/0 with the new tile; with the old one two new lines red. gh-52389366404, one line instead of two: a-long-one-has-two-lines and told-apart red. Pictures in the thread. No kit workflow run yet.
- 2026-12-28T21:37Z checked: A name that does not fit one line has two, and is cut in the middle if it needs more, as in Files' icon view
- 2026-12-28T21:37Z checked: The names of LibreOffice's apps can be told apart, in the longest of our languages too
- 2026-12-28T21:37Z checked: Pictures in light and dark, with rows of one and of two lines, are in the task's thread for the owner's look
- 2026-12-28T21:38Z On the tree of the 67th build (ff9508ec0d). Both pictures looked at by the coordinator. How a long first word is cut is T1603.
- 2026-12-28T23:09Z In the 67th's joint tree (kit/joint-67), whose whole runs are going; closed once it is on main.
- 2026-12-29T00:03Z On main with the sixty-seventh build (d3b0f05777). The owner's look can come at any time; the task stays open for it.
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.
- 2026-12-31T02:12Z preview: canvas kit/t2475-preview: Launcher: names that begin alike
