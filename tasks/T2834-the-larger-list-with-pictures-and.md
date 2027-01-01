---
id: T2834
title: The larger list, with pictures and headings, as a component of the library
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T10:51Z
parent: T1953
---

## Goal

The owner, 2026-12-31, on T1953: "For the table, 3 is good. For the Files list, 4 is good. Can we standardize the larger list as a kit component too?"

The larger list is the one of the app chooser: taller rows with a picture, under headings. It is drawn by hand twice today, in the chooser of Files and in the desktop's Open With dialog.

Its look is settled. It becomes one form of the library's list, so that each app gets the same rows, the same keys and the same room at the edge.

## Done when

- [x] The library's list has a larger form: a picture, a name, a note at the end, and headings, as in the app chooser
- [x] A row brought into view keeps 4 pt from the edge in the larger form, 3 pt in the ordinary one
- [x] The keyboard, typing to a name, a screen reader and 150 rows work as in the ordinary list
- [x] The Open With dialog of the desktop uses it, and Apps knows how the chooser of Files does

## Log

- 2026-12-31T00:55Z Step 1 (read the code): proposal sent to kit-coordinator, a variant of List. Nothing built yet.
- 2026-12-31T00:55Z The coordinator's word on the interface: a form of the library's List, `variant="framed"`, with sections under headings and an app's picture in a row. The ordinary list runs the code it runs today. Building it now.
- 2026-12-31T00:55Z Step 1 accepted (variant framed). Step 2 begun on kit/t2834-large-list from kit/joint-83.
- 2026-12-31T00:55Z started
- 2026-12-31T01:00Z List variant=framed written (sections, app pictures, heights in list-framed.ts). Types and node tests pass (364).
- 2026-12-31T01:22Z kit/t2834-large-list b6960eaf03: the rest look is pixel for pixel the Open With dialog's list (1x, 2x, light, dark). framed-list checks passed on hosted x86_64 and arm64. Found: no ring shows on that list today; no app mirrors right to left.
- 2026-12-31T01:39Z Step 2 done on kit/t2834-large-list (fa3d8d01c9): framed-list, lists, tables, assistive and list parts passed on hosted arm64 and x86_64; an ordinary List calls the same hooks as on kit/joint-83.
  - The Open With move waits for the coordinator's word.
- 2026-12-31T01:39Z checked: The library's list has a larger form: a picture, a name, a note at the end, and headings, as in the app chooser
- 2026-12-31T01:39Z checked: A row brought into view keeps 4 pt from the edge in the larger form, 3 pt in the ordinary one
- 2026-12-31T01:39Z checked: The keyboard, typing to a name, a screen reader and 150 rows work as in the ordinary list
- 2026-12-31T01:39Z Step 2 accepted at fa3d8d01c9: the same pixels as the Open With dialog's list. The coordinator's word: the focus ring is to show by keyboard (it was clipped, in today's dialog too), and a chosen row far down opens centered, as in every list. Now the dialog moves to it, over the 83rd build.
- 2026-12-31T02:17Z Open With is drawn by the framed list on kit/t2834-large-list; its hand-drawn list is deleted. Focus ring now shows (check framed-list.ring, seen red first). Snapshots of the dialog's 8 entries identical to before, light and dark. arm64 dialog and list parts and open_with pass (runs 52882333918, 52883951410); x86_64 run in progress.
- 2026-12-31T02:49Z x86_64: dialog's open_with, portal-dialogs, questions, framed-list, lists, tables pass. link-question and web-link-question fail on hosted x86_64 in the same checks with the old dialog too (runs 52886160313, 52887724669): not judged there. Head 548c7764e5; handed to the coordinator.
- 2026-12-31T02:50Z Accepted by the coordinator for the 84th build at 548c7764e5: the Open With dialog is drawn by the library's framed list, the same pixels in all 8 entries, light and dark
  - the keyboard's ring shows; a name with direction marks round it is found by typing, in every list
  - the two link questions are to be judged on x86_64 in the build's own run: this branch's job there showed no question at all, with the old dialog too
  - then Apps is told: Files uses the desktop's dialog and draws no rows of its own
- 2026-12-31T03:51Z Joined in kit/joint-84 (the 84th build, f489c8a732); the quick checks pass, its early full runs are going
- 2026-12-31T10:51Z checked: The Open With dialog of the desktop uses it, and Apps knows how the chooser of Files does
- 2026-12-31T10:51Z done

## Result

On main with the 84th desktop build. The library's list has its larger form, and the desktop's Open With dialog is drawn by it, with the same pixels as before.
