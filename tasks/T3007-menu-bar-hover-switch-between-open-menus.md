---
id: T3007
title: Menu bar: hover-switch between open menus on the left strip only
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T07:16Z
---

## Goal

When a menu in the top menu bar's left strip (Rouge menu, app menu, File/Edit/View/etc.) is open, moving the pointer over another item in the left strip must immediately switch to that other menu. Status icons on the right side of the menu bar must not switch on hover.

Owner (2026-12-31): "Menu bar feedback: when I open a menu from the left strip, moving to another item should switch to that other menu. Not for status icons on the right though."

- Applies across all left-strip items (Rouge menu + focused app menus) while any left-strip menu is open, matching classic macOS menu bar tracking (D63).
- Moving from an open left-strip menu onto a right-side status icon (Wi-Fi, Bluetooth, Sound, Battery, Clock, third-party status icons) must NOT open or switch to that status icon's menu.
- Likewise, while a right-side status icon's menu is open, moving across other status icons or left-strip items must NOT switch menus on hover (a click is still required).

## Done when

- [ ] With any left-strip menu open in the top menu bar, moving the pointer onto another left-strip item immediately closes the current menu and opens the hovered item's menu without clicking
- [ ] Moving over right-side status icons while a left-strip menu is open (or moving across items while a right-side status icon menu is open) does not switch menus on hover
- [ ] Covered by an automated desktop/menu-bar check and verified on a live session
