---
id: T2541
title: Dock: Quit item for running apps switching to Force Quit while Option/Alt is held
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T06:59Z
---

## Goal

Owner feedback from testing Station01 (2026-12-28): 'More things: the dock icons should have a "quit" option when the app is running. Which becomes force quit on ALT. Like on macOS.'

Update the dock context menu for running apps:
- Always show a 'Quit' item when the app is running (localized via <Tr> / intl).
- While Option/Alt is held (dynamically updating while the menu is open, as on macOS), 'Quit' changes to 'Force Quit' and triggers a force-quit / immediate termination of the app.

## Done when

- [ ] Every running app's dock icon context menu includes a 'Quit' item (absent when the app is not running)
- [ ] Holding Option/Alt dynamically switches 'Quit' to 'Force Quit' (and back when released), matching macOS
- [ ] Choosing 'Quit' requests graceful close and choosing 'Force Quit' immediately terminates the app
- [ ] Covered by unit/compositor checks

## Log

- 2026-12-29T04:50Z assigned: t2541-force-quit
- 2026-12-29T04:50Z Quit itself is being built already (T2501). Force Quit under Option, with the row that changes while the menu is open, is a piece of its own on top of it.
- 2026-12-29T04:51Z started
- 2026-12-29T04:57Z Built: MenuEntry alternate (with onAltKey heard by the focused menu) and the dock's Force Quit under Option (81e9981e08, 6969cfbbeb on kit/t2541-force-quit). Hosted jobs started: gh-52452589223 (arm64), gh-52452609036 (x86_64), plus one for pictures.
- 2026-12-29T06:22Z Checks run on hosted jobs. Found: Option already held as a menu opens is not heard, because the renderer's popup host drops the modifiers of a popup not yet mapped. Patch written as proposed (not in the pin), that case left out of the check. Final jobs: gh-52463722415 (arm64), gh-52463745785 (x86_64).
- 2026-12-29T06:59Z In the 70th joint branch, with the renderer's repair: a menu opened with Option already held says Force Quit at once, and the check of that case is back in the dock's part. A whole run is started on it.
- 2026-12-29T06:59Z assigned: kit-coordinator
