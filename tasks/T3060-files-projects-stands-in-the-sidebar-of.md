---
id: T3060
title: Files: Projects stands in the sidebar of a window, as in Open and Save
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T18:56Z
parent: T2985
---

## Goal

The dialogs for Open and Save offer Files, Documents, Downloads and Projects. The sidebar of a Files window has no Projects. Seen with images 39 and 40.

Both are to show the same places, from one list. Where there is no Projects folder, neither shows it.

## Done when

- [x] One list of places for the window and the dialogs, with a test
- [x] Seen on an installed image

## Log

- 2027-01-01T12:47Z started
- 2027-01-01T12:52Z On kit/t3060-projects the window's sidebar and Open and Save take their places from one list; Desktop, which Open and Save never had, leaves the sidebar. Files tests pass on the Mac (904, 104 Linux ones skipped); hosted runs on both processors started.
- 2027-01-01T13:22Z kit/t3060-projects is green on both processors: Files' whole suite on Linux (1008 pass, 1 skipped) and the window check (225). On arm64 one window-order check after Quit failed in 2 of 3 runs, and fails the same way on the base without this change. Not seen on an installed image.
- 2027-01-01T13:23Z Read and accepted by the coordinator for desktop 92: kit/t3060-projects, 3ab5a0f07d. Window and dialogs take their places from one list: Files, Documents, Downloads and Projects, each where the account has it.
  - Desktop no longer stands in the window’s sidebar. New accounts have no such folder, and the dialogs never had it. A folder of that name is still in the list of Files.
  - Whole suite on Linux 1008 passed, 1 skipped; window check 225 passed (53143793872, 53143086084). The order of windows after Quit is T3057.
- 2027-01-01T13:25Z Kit has joined it into desktop 92 (kit/joint-92, 2db3c50f0a).
- 2027-01-01T13:25Z For later, seen by Kit: an open window keeps the names in the sidebar in the old language when the language is changed, until it opens again.
- 2027-01-01T15:07Z checked: One list of places for the window and the dialogs, with a test
- 2027-01-01T15:07Z On main with desktop 92 (466f14c760), in image 42. Left: seen on an installed image.
- 2027-01-01T18:40Z Image 42, x86_64 hosted (runs 53179442633, 53180914239): the window's sidebar, the Open dialog, the Save dialog's 'Where' list and its full browser all read Files, Documents, Downloads, Projects. After a language change: not seen, setting LANG and LANGUAGE for Files' unit left it in English and there is no setting for it.
- 2027-01-01T18:40Z checked: Seen on an installed image
- 2027-01-01T18:56Z done

## Result

Files’ windows and its dialogs show one list of places, in one language. Seen on an installed image 42, x86_64, in English.
