---
id: T1756
title: Desktop: a key opens a menu out of the desktop's own surfaces
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T19:02Z
parent: T1599
---

## Goal

A menu of the desktop's own surfaces, such as the menu bar or the Control Center, opens by a press only. With the keyboard on the arrow of the Accessibility tile, Return does nothing.

The reason: a menu out of such a surface takes the keyboard for itself, and today that is given for a press of the pointer alone (`kit/docs/shell-surfaces.md`, "No key opens a menu of the bar yet").

Whoever uses the keyboard alone, or a screen reader, cannot reach what is in these menus. In the Control Center that is Increase Contrast and Reduce Motion, which are there for just these people.

Found on 2026-12-26, while the Control Center's checks were written (T1732).

## Done when

- [ ] In the Control Center, Return, Space or the down arrow on the Accessibility tile's arrow opens its menu, the first item is chosen, and Escape closes the menu alone
- [ ] The same holds for a menu of the menu bar, once the bar can be reached from the keyboard
- [ ] An app cannot take the keyboard this way without a key that the person pressed in it; seen red once
