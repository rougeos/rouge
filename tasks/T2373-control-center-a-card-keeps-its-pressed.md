---
id: T2373
title: Control Center: a card keeps its pressed look while its menu is open
status: done
owner: t2224-client
area: kit
created: 2026-12-28
updated: 2026-12-28T13:44Z
parent: T1732
---

## Goal

In the Control Center, the part of a card that opens its menu keeps its pressed look for as long as the menu is open, as a toolbar's button and the menu bar's items do. Today only the press itself is shown, and the card looks at rest under its own menu.

The owner saw it on the test computer on 2026-12-28 (relayed by the lead coordinator): Control Center cards don't keep their pressed or active state when opening their menus.

The image there was the desktop's build 45. It is the same on main today: the card's arrow has a look for a press and none for an open menu.

## Done when

- [x] While a card's menu is open, its arrow has the look of a press, on a card that is on and on one that is off, light on black as the column is drawn
- [x] It goes with the menu, however the menu is closed: a choice, Escape, a press elsewhere, a second press on the arrow
- [x] A check reads the look while the menu is open and after it, seen red without the change

## Log

- 2026-12-28T12:47Z The repair is small: the chevron of a tile (quickTile.tsx) has a look for being pressed and none for its menu being open. Tiwi has the open: variant, as the bar's status items use it. One line and a check. For t2224-client or whoever comes next.
- 2026-12-28T12:56Z started
- 2026-12-28T12:58Z Branch kit/t2373-card-menu from the joint-57a build, head 09dc4a1f0: open: beside active: on the tile's arrow, on and off; a new part card-menu. Red and green hosted jobs running (gh-52299776621, gh-52299785704).
- 2026-12-28T13:04Z Hosted: red with the two open: lines taken out (gh-52300211768): 10 PASS, 8 FAIL, all eight open-before-* (arrow drawn as at rest under its menu). Green (gh-52300226800): 18 PASS, 0 FAIL, head 45190cb95. Pictures looked at. Whole kit run of the branch started.
- 2026-12-28T13:19Z In the 59th build (kit/joint-59a); both whole runs started.
- 2026-12-28T13:24Z checked: While a card's menu is open, its arrow has the look of a press, on a card that is on and on one that is off, light on black as the column is drawn
- 2026-12-28T13:24Z checked: It goes with the menu, however the menu is closed: a choice, Escape, a press elsewhere, a second press on the arrow
- 2026-12-28T13:24Z checked: A check reads the look while the menu is open and after it, seen red without the change
- 2026-12-28T13:24Z Whole kit run 52300735975 of 45190cb95 passed, arm64 and macos (x86_64 not run): 8283 PASS, 0 FAIL, 13 UNJUDGED in other parts, 29 KNOWN; card-menu 18 PASS in behaviour-9. Ready to land after joint-57a.
- 2026-12-28T13:44Z On main with the 59th build (dee5decaf).
- 2026-12-28T13:44Z done
