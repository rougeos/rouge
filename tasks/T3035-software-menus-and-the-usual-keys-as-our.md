---
id: T3035
title: Software: menus and the usual keys, as our other apps have
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T11:09Z
parent: T2981
---

## Goal

Seen on image 39 by two agents: the keys for Close Window and Quit do nothing in Software, and the menu bar shows its name alone. Software is our only app that gives no commands to the desktop (useCommandRegistry).

It gets what Notes and Settings have: a File menu with Close Window, an Edit menu for its search field, Quit by its key, and the commands it already has as buttons, such as searching and going back, with their usual keys.

No new button and no new look in the window. Checking for updates now has its own design (T2982) and gets its place in a menu there.

## Done when

- [ ] Close Window and Quit work by their keys, also with the search field in use
- [ ] The bar shows Software’s menus while it is in front, and each command works from there
- [ ] Seen on an installed image, on both processors

## Log

- 2027-01-01T10:53Z started: On kit/software-menus, from desktop 90, for desktop 91.
- 2027-01-01T11:09Z Red first: the five new unit tests failed on both processors without the menus (gh-53128525844, gh-53128534788). With them, the window check passes for Find, Back, Close Window and Quit by their real keys, with and without the search field in use. Found: a focused sidebar also takes Alt-Left, because the kit matches a claimed arrow without looking at Alt.
