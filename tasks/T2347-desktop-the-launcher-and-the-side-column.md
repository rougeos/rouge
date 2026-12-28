---
id: T2347
title: Desktop: the launcher and the side column close on the screen they were opened on
status: done
owner: t2413-popup-check
area: kit
created: 2026-12-28
updated: 2026-12-28T19:56Z
parent: T2208
---

## Goal

When the main screen is removed while the row of apps is up, the row is left on the screen that becomes the main one.

The first reading named the launcher and the side column instead. That was wrong: the main screen changes only when it is removed, and its layer surfaces go to the new main one with it, so the two that take themselves from "the main screen now" are right. The row of apps (T2208) takes itself from the screen it was put on, which is gone by then. Nobody is to "repair" the launcher for this.

## Done when

- [x] A step of the compositor's check removes the main screen while the launcher, the side column and the row of apps are up, and is red on main for the row
- [x] Each closes on the new main screen leaving nothing, and opens there next

## Log

- 2026-12-28T16:52Z assigned: t2413-popup-check
- 2026-12-28T16:53Z started
- 2026-12-28T16:53Z By reading: the main screen changes only when it is removed, and remove_screen moves its layer surfaces to the new main one. So the launcher and the column close right. The row of apps is the one that would be left behind (shown_on keeps the gone output). Told kit-coordinator; a check step with a screen removed will settle it.
- 2026-12-28T16:56Z reworded the goal; it was:
  - When another screen becomes the main one while the launcher or the side column is open, closing it can leave its surface behind on the first screen.
  - Both are taken away from the main screen as it is at that moment, not from the one they were put on (`launcher_shut`, and the column's side in `edge.rs`). Found by reading, while the row of apps was built (T2208), which does it right.
  - It takes two screens and a change of the main one, so it is rare.
- 2026-12-28T17:20Z gh-52342079046 (pre-merge head 2bbe9ce55): clippy both forms, 561 unit tests, new steps 46/46 and the touched ones 887/887. Each fault put back was seen red, the row as it was on main among them ('the row closes there and leaves nothing'). Merged main at the 64th; gh-52346327003 runs the clean checks on 5c63872e3.
- 2026-12-28T17:24Z Kit coordinator: read and accepted for the 65th build, with T2402. The row of apps goes with the main screen's surfaces to the next one, as the launcher does.
- 2026-12-28T17:39Z reworded item 1 of 'Done when'; it was: A step of the compositor's check changes the main screen while the launcher and the side column are open, then closes them, and is red on main
- 2026-12-28T17:39Z checked: A step of the compositor's check removes the main screen while the launcher, the side column and the row of apps are up, and is red on main for the row
- 2026-12-28T17:39Z reworded item 2 of 'Done when'; it was: Both are taken from the screen they were put on, wherever the main screen is by then
- 2026-12-28T17:39Z checked: Each closes on the new main screen leaving nothing, and opens there next
- 2026-12-28T17:39Z Proven on head 5c63872e3 (main at the 64th merged): gh-52346327003, clippy both forms, 563 unit tests, new steps 46/46, touched steps 1040/1040. The faults were seen red in gh-52342079046 on the head before the merge.
- 2026-12-28T19:19Z In the 65th's joint tree (kit/joint-65), on main with that build, about 22:30Z. The compositor's run of that tree is green on both processors.
- 2026-12-28T19:56Z done

## Result

On main with the 65th build (3d698d72c). The row of apps goes with the main screen to the next one, as the launcher and the side column do.
