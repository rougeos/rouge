---
id: T2834
title: The larger list, with pictures and headings, as a component of the library
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T01:22Z
parent: T1953
---

## Goal

The owner, 2026-12-31, on T1953: "For the table, 3 is good. For the Files list, 4 is good. Can we standardize the larger list as a kit component too?"

The larger list is the one of the app chooser: taller rows with a picture, under headings. It is drawn by hand twice today, in the chooser of Files and in the desktop's Open With dialog.

Its look is settled. It becomes one form of the library's list, so that each app gets the same rows, the same keys and the same room at the edge.

## Done when

- [ ] The library's list has a larger form: a picture, a name, a note at the end, and headings, as in the app chooser
- [ ] A row brought into view keeps 4 pt from the edge in the larger form, 3 pt in the ordinary one
- [ ] The keyboard, typing to a name, a screen reader and 150 rows work as in the ordinary list
- [ ] The Open With dialog of the desktop uses it, and Apps knows how the chooser of Files does

## Log

- 2026-12-31T00:55Z Step 1 (read the code): proposal sent to kit-coordinator, a variant of List. Nothing built yet.
- 2026-12-31T00:55Z The coordinator's word on the interface: a form of the library's List, `variant="framed"`, with sections under headings and an app's picture in a row. The ordinary list runs the code it runs today. Building it now.
- 2026-12-31T00:55Z Step 1 accepted (variant framed). Step 2 begun on kit/t2834-large-list from kit/joint-83.
- 2026-12-31T00:55Z started
- 2026-12-31T01:00Z List variant=framed written (sections, app pictures, heights in list-framed.ts). Types and node tests pass (364).
- 2026-12-31T01:22Z kit/t2834-large-list b6960eaf03: the rest look is pixel for pixel the Open With dialog's list (1x, 2x, light, dark). framed-list checks passed on hosted x86_64 and arm64. Found: no ring shows on that list today; no app mirrors right to left.
