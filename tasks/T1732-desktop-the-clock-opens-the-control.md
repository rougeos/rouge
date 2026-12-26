---
id: T1732
title: Desktop: the clock opens the Control Center, with the tiles that work today
status: in-progress
owner: t1732-column
area: kit
created: 2026-12-26
updated: 2026-12-26T17:26Z
parent: T1599
---

## Goal

The first real version of the column that the owner approved on 2026-12-26 (T203): "Rest of design is good. Let's ship that for not. We'll iterate for details later."

It holds the tiles that a service of the system stands behind today: volume, brightness of the built-in screen, the battery, Dark Mode, and Accessibility with contrast and motion. Notifications come in the next step; until then nothing is said under the tiles.

Nothing on main writes the file that says Dark Mode, contrast and motion. So a new family of the framework's helper comes first.

The page: kit/docs/proposals/notifications-and-controls.md, sections 1, 7 and 9. The look: kit/design/notifications.md, section 15.

## Done when

- [ ] Dark Mode, Increase Contrast and Reduce Motion are changed from an app or the desktop through the framework's helper, and the file survives two writers at once and a full disk
- [ ] The clock opens and closes the column in the desktop's program, with the approved look, by the pointer and by the keyboard
- [ ] Volume, brightness, the battery, Dark Mode and Accessibility work in it, and a tile without its service is not there
- [ ] Seen under our compositor with real windows, and by the owner on the real system

## Log

- 2026-12-26T17:25Z assigned: t1732-column
- 2026-12-26T17:25Z started
- 2026-12-26T17:26Z Read the brief, the page and the code. Branch kit/t1732-column from origin/kit/joint-hh-2. Plan sent to kit-coordinator; waiting for the answer before code.
