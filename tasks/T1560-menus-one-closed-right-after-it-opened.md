---
id: T1560
title: Menus: one closed right after it opened loses its blur as it fades
status: in-progress
owner: t1543-long-menus
area: kit
created: 2026-12-25
updated: 2026-12-25T18:18Z
parent: T535
---

## Goal

A menu that leaves its window has the desktop's blur behind it (T1529). When it closes, the compositor keeps a picture of it and fades that. Closed right after it opened, the picture is made without the blur: what lies behind the menu jumps sharp for the time of the fade, a quarter of a second.

Found on 2026-12-25 while T1543's checks were read. It is on main: 20 of 40 tries at twice the scale (hosted job gh-51826979177), and none of 40 with 0.3 seconds between the menu's first picture and Escape. T1543's branch has it as often.

The check of T1529 did not show it. It held an older menu's picture on the screen by mistake, and what it read was decided by that.

What is known of the cause: the compositor finds that the blur it last drew does not fit the menu as it is now (`as_drawn` in `desktop/compositor/src/blur.rs` says no). Which part does not fit is not known yet.

It is seen only where menus are in a surface of their own: today the menu bar's menus have no blur, and a window's menus are there behind a switch. So it is no fault that a person meets on today's image, and it is to be gone before that switch is turned on (T535).

## Done when

- [ ] The cause is known from the compositor's own words in a red try, not from reading alone
- [ ] A menu closed at any moment after it opened leaves with the blur it was last seen with: at once, in the next frames and later, at scale 1 and 2, on both painters
- [ ] The check closes a menu at once after its first picture and after a rest; the first was seen red on main
- [ ] The compositor's whole check and the framework's are green on the tree that lands

## Log

- 2026-12-25T18:18Z On main and on T1543's branch alike; the compositor's words in every red try: the blur it has does not fit the menu as it is now. Next: which part of it does not fit.
- 2026-12-25T18:18Z started
