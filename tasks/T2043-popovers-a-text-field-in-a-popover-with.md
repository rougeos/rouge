---
id: T2043
title: Popovers: a text field in a popover with a surface of its own ends the app
status: queued
owner: t1592-press
area: kit
created: 2026-12-27
updated: 2026-12-27T12:05Z
---

## Goal

Seen on main while a check for T1592 was written (hosted job 52104226127): an app draws its menus and popovers in surfaces of their own. A menu's choice opens a popover with a text field. The app ends at that moment.

The renderer lays a popup's content out with a state of the popup's own, not the app's. Everything a person can press in it is sent on by name, but a text field works on the app's state directly, and that cannot be there.

Who meets it today: nobody that we know. In the apps' windows popovers are drawn inside the window; surfaces of their own are off there but for tests. The desktop's own pieces always use them, and none of them has a popover with a field yet. The first that wants one will be the network's password in the Control Center (T1897, piece 3).

## Done when

- [ ] A popover with a text field, opened from a shell surface's menu, does not end the app: it takes what is typed, or it is drawn in the window where that is possible; what happens where neither is possible is written down
- [ ] The same for a field that arrives while the popover is open, and for a field in a list's row
- [ ] A check in the overlay surfaces' part, seen red on today's main
- [ ] docs/overlays.md says what a popup in a surface of its own can hold
