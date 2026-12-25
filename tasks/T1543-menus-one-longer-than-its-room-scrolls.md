---
id: T1543
title: Menus: one longer than its room scrolls
status: in-progress
owner: t1543-long-menus
area: kit
created: 2026-12-25
updated: 2026-12-25T10:15Z
parent: T535
---

## Goal

A menu that is longer than the room it has is shortened to that room, and the items past its end cannot be reached. The framework's page on overlays names it as not built yet. Read in the code and on that page on 2026-12-25, not run.

It matters more than it did. A select with many choices is short of room in any small window, and menus that may leave their window (T535) are only as good as the longest one.

The behavior follows the classic Mac's (D63): a menu that is too long shows at each end that has more that there is more, and scrolls there while the pointer rests on it. Two fingers or a wheel scroll it. The arrow keys bring each item into view.

## Done when

- [ ] A menu, a submenu, a context menu, a menu bar's menu and a select's list that are longer than their room can be scrolled to every item: with two fingers or a wheel, with the arrow keys, and by resting the pointer at an end that has more
- [ ] A select's list opens with its chosen row in view, and nothing changes for a menu that fits
- [ ] It is the same for a menu inside its window and one in a surface of its own (T535), and a screen reader hears every item
- [ ] Each new check was seen to fail with its fault put back, and the whole kit run is read
- [ ] The owner has seen how an end with more items looks

## Log

- 2026-12-25T09:54Z assigned: t1543-long-menus
- 2026-12-25T09:55Z started
- 2026-12-25T09:56Z Read the code. A trial (kit/t1543-trial, from joint-r; never lands) with a 60-row menu and select in a 400x300 window is set to run on a hosted runner once joint-r's module is built.
- 2026-12-25T10:03Z Today's behavior was run (hosted gh-51767076347): past the room, rows cannot be reached by pointer or wheel; the arrows and End highlight them unseen. A select, submenu and context menu get no height limit at all. Plan sent to kit-coordinator; waiting for the answer.
- 2026-12-25T10:04Z The agent showed what happens today (hosted job gh-51767076347, a trial branch that never lands), with 60 rows in a window of 400 by 300, and the coordinator looked at the pictures.
  - The pointer reaches rows 1 to 5 of a menu in the window, 1 to 15 in a surface of its own, 1 to 12 of a select's list in the window and 1 to 33 in a surface of its own.
  - The wheel moves nothing. The arrow keys highlight rows that cannot be seen, and Return picks them blind.
  - Only a menu below or above its trigger is held to its room. A select's list, a submenu and a context menu are not.
  - The plan is accepted: the rows become the scroll area, every menu is held to its room, an end with more has a strip of its own that scrolls while the pointer rests on it, and the keys keep the highlighted row in view.
- 2026-12-25T10:06Z Coordinator accepted the plan with nine points (no bounce, constant speed per frame, 8 points from the edges, popup places before first frame). Running the three unknowns on the trial branch (gh-51767725020).
- 2026-12-25T10:15Z Three unknowns run (gh-51767725020): width unchanged and no patch; strips can be right in the window's first frame; a popup's first frame is drawn before the kit hears the held height, so that needs holding in its layout. Waiting for the next build on main.
