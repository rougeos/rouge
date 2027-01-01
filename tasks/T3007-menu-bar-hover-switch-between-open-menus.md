---
id: T3007
title: Menu bar: hover-switch between open menus on the left strip only
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T17:34Z
---

## Goal

When a menu in the top menu bar's left strip (Rouge menu, app menu, File/Edit/View/etc.) is open, moving the pointer over another item in the left strip must immediately switch to that other menu. Status icons on the right side of the menu bar must not switch on hover.

Owner (2026-12-31): "Menu bar feedback: when I open a menu from the left strip, moving to another item should switch to that other menu. Not for status icons on the right though."

- Applies across all left-strip items (Rouge menu + focused app menus) while any left-strip menu is open, matching classic macOS menu bar tracking (D63).
- Moving from an open left-strip menu onto a right-side status icon (Wi-Fi, Bluetooth, Sound, Battery, Clock, third-party status icons) must NOT open or switch to that status icon's menu.
- Likewise, while a right-side status icon's menu is open, moving across other status icons or left-strip items must NOT switch menus on hover (a click is still required).

## Done when

- [x] With any left-strip menu open in the top menu bar, moving the pointer onto another left-strip item immediately closes the current menu and opens the hovered item's menu without clicking
- [x] Moving over right-side status icons while a left-strip menu is open (or moving across items while a right-side status icon menu is open) does not switch menus on hover
- [x] Covered by an automated desktop/menu-bar check and verified on a live session

## Log

- 2027-01-01T07:57Z started: Started: branch kit/t3007-bar-follow from main 663d92c16b. First step: see under the compositor what the pointer does today (title to title, mark to title, title to mark).
- 2027-01-01T08:06Z Seen today, under the compositor (hosted arm64 run 53110238670 of the new checks on the unchanged bar, head 0e04fcd4e7):
  - title to title (and the app's name to a title): follows already.
  - mark's menu open, pointer on the name or a title: nothing changes, the system menu stays.
  - title's menu open, pointer on the mark: nothing changes.
  - held press from the mark: goes nowhere.
  - right items, both ways round: nothing switches (already as wanted).
  - Cause: the system menu is a Menu and the titles are a MenuBar; only a MenuBar's own titles follow the pointer. No fault of the popup grab.
- 2027-01-01T08:06Z Plan: a MenuGroup in the component library (menus that follow the pointer among themselves); the bar only says which belong together.
- 2027-01-01T08:18Z Fix on the branch (f0f3298e33). Checks seen red: on the unchanged bar app-menus.follows, .follows-from-the-keys, .follows-held (arm64 and x86_64); with the right side put in the group, bar-walk.pointer-keeps-the-end and .pointer-keeps-to-a-press-at-the-end; with the held pointer not shared between the menus, app-menus.follows-held. Runs of every part that touches menus are going on both processors.
- 2027-01-01T08:36Z On the branch now (9b7114e8a2). The first full runs of the menu parts found one red, app-menus.follows-held, on both processors: a held press released on a row chose nothing. The bar as it was does the same between its own titles (looked at with a probe on both): press on a title, drag onto a row, release: nothing runs, the menu stays, and the next press closes it. An older fault of the bar's popups, not part of this task: left as it is, for the coordinator. The bar check now follows a held press along the titles only; that a held press chooses a row in the group's second menu is a unit test (menuGroup.test.mjs, seen red with the shared handle taken away). The other parts that touch menus passed (runs 53110861191 arm64, 53110872033 x86_64: 551 PASS, 0 FAIL).
- 2027-01-01T09:17Z checked: With any left-strip menu open in the top menu bar, moving the pointer onto another left-strip item immediately closes the current menu and opens the hovered item's menu without clicking
- 2027-01-01T09:17Z checked: Moving over right-side status icons while a left-strip menu is open (or moving across items while a right-side status icon menu is open) does not switch menus on hover
- 2027-01-01T09:17Z Ready for the coordinator: head 9b7114e8a2.
  - kit run 53114022952: every behaviour check of the change green; the one red is password-call.ends (known on every branch from main 58d9383cfd until T3012), which also turns its shard's stage line red.
  - app-menus and bar-walk on their own: arm64 53114027613 and x86_64 53114035474, 46 PASS, 0 FAIL each.
  - No desktop run: nothing its workflow watches changed. Left: the third item's live session, on an image.
- 2027-01-01T09:18Z Read by the coordinator: 9b7114e8a2 on kit/t3007-bar-follow is good and joins build 91. The library has a MenuGroup, and the bar's left side is one. 46 of 46 bar checks are green on both processors; the branch's kit run has only the known red of main (T3012). What is left is a look on an image that has it.
- 2027-01-01T10:58Z The work is finished and read by the coordinator. It is in the joint branch of build 91 and waits for that build's whole runs. No agent is at work on it.
  - It closes once 91 is on main and it was seen on an image.
- 2027-01-01T10:58Z assigned: kit-coordinator
- 2027-01-01T13:10Z On main with desktop 91 (761176395b). Left: seen once on an installed system, with image 41
- 2027-01-01T14:50Z On main since desktop 91. Nobody works on it now: it waits for image 41, to be seen once there, and is then closed
- 2027-01-01T14:50Z assigned: kit-coordinator
- 2027-01-01T15:36Z Seen on image 41, x86_64 hosted (run 53157634097), real pointer: right. From an open left menu each other left menu opens in its turn, the icons on the right open nothing by hovering, and with a right card open or no menu open nothing switches.
- 2027-01-01T16:33Z checked: Covered by an automated desktop/menu-bar check and verified on a live session
- 2027-01-01T16:33Z done
- 2027-01-01T17:34Z Image 42, x86_64 hosted (run 53171655252): the same hover checks, all right again.

## Result

Seen on image 41 with a real pointer: with a menu open, moving over the left side opens each menu in its turn, both ways, and nothing opens from there to the icons on the right.
