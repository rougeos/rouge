---
id: T3035
title: Software: menus and the usual keys, as our other apps have
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T17:01Z
parent: T2981
---

## Goal

Seen on image 39 by two agents: the keys for Close Window and Quit do nothing in Software, and the menu bar shows its name alone. Software is our only app that gives no commands to the desktop (useCommandRegistry).

It gets what Notes and Settings have: a File menu with Close Window, an Edit menu for its search field, Quit by its key, and the commands it already has as buttons, such as searching and going back, with their usual keys.

No new button and no new look in the window. Checking for updates now has its own design (T2982) and gets its place in a menu there.

## Done when

- [x] Close Window and Quit work by their keys, also with the search field in use
- [x] The bar shows Software’s menus while it is in front, and each command works from there
- [x] Seen on an installed image, on both processors

## Log

- 2027-01-01T10:53Z started: On kit/software-menus, from desktop 90, for desktop 91.
- 2027-01-01T11:09Z Red first: the five new unit tests failed on both processors without the menus (gh-53128525844, gh-53128534788). With them, the window check passes for Find, Back, Close Window and Quit by their real keys, with and without the search field in use. Found: a focused sidebar also takes Alt-Left, because the kit matches a claimed arrow without looking at Alt.
- 2027-01-01T11:56Z The code is read and good. Both runs of Command-Q under our own desktop stopped before the first key: the check starts the compositor with an option that it refuses. The check is being repaired.
- 2027-01-01T11:57Z Proved on both processors with c5c018d85c: Command-Q and Command-W by real keys under our own desktop, also while the search field is in use (53134129192, 53134135343). The fault of before was how the test’s desktop had been built. Handed to Kit for desktop 91.
  - Runs together with Kit’s latest 91 are going.
  - Left: an installed image, and the Air.
- 2027-01-01T11:59Z In desktop 91, which Kit closed at 48317fb163. Its full check is running. It comes to people with image 41.
- 2027-01-01T12:17Z At d2dd32462d (with kit/joint-91), on both processors: window checks pass, including Command-Q and Command-W by real keys under our compositor, with and without the search field in use; types, structure, translations and plan test pass; unit 313 of 323, the 10 red ones all T3037's (gh-53136048562, gh-53136058456). Not checked: the bar on a running desktop, an installed image.
- 2027-01-01T12:17Z Checked together with desktop 91 (d2dd32462d, 53136048562 and 53136058456): Command-Q and Command-W by real keys, and every key in a window. The ten red tests in that run were the helper repaired since.
  - Two smaller things have tasks: Alt-Left where the shortcut key is Control (T3054, Kit), and Find that selects the old words (T3055).
  - Left: the menus in the bar, and the keys, on an installed image from 41 on.
- 2027-01-01T13:10Z On main with desktop 91 (761176395b), green on both processors. It comes to people with image 41, where it is looked at.
- 2027-01-01T16:01Z Seen on image 41, x86_64 hosted (runs 53157809326, 53159646112, 53161366604): Control-W and Control-Q close and quit, also with the cursor in Search; the bar's Software, File, Edit and Go commands work. Alt-Left does nothing while the sidebar has the keyboard (T3054); Control-[ and the menu's Back work. arm64 not seen.
- 2027-01-01T16:01Z checked: Close Window and Quit work by their keys, also with the search field in use
- 2027-01-01T16:01Z checked: The bar shows Software’s menus while it is in front, and each command works from there
- 2027-01-01T16:33Z All right on image 41, x86_64: Close Window, Quit, Find, Back and each menu. On the M1 Air the batch checks Quit and the menus; then it can be closed.
- 2027-01-01T17:01Z checked: Seen on an installed image, on both processors
- 2027-01-01T17:01Z done

## Result

Software has its menus in the bar, and the usual keys close its window, quit it, find and go back. Seen on image 41: each menu and key on x86_64, and Quit by key with the app’s start on the M1 Air.
