---
id: T1551
title: Compositor: a drag begun inside an open menu starts
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-25
updated: 2026-12-25T13:24Z
---

## Goal

An app's menu is open, and the person presses on something in it and drags it out: a bookmark from a browser's bookmarks menu is the usual case. On our desktop nothing happens.

Seen in a trial with our test client (hosted job gh-51791303705), on main's compositor and on T1550's branch alike. The app asks for the drag, no window is entered, nothing is dropped, and the app is not told that its drag was refused.

A drag from a window works, and so does one begun with the press that opened the menu.

The likely reason, read in the library's source and not yet shown: it allows a drag only for the press that began the pointer's current grab. While a menu is open that grab is the menu's own, so a later press inside the menu never matches.

No real browser has been tried yet.

## Done when

- [ ] A drag begun by a press inside an open menu enters the window under the pointer and drops there, in the headless check, on both painters; the check is red on the compositor before the repair
- [ ] A drag asked for with a press that is over, or with another app's press, is still refused, and the app is told so
- [ ] Tried once with a real browser: a bookmark dragged out of its menu
