---
id: T3019
title: Menu bar: a press held from a title to a row runs the row
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T13:10Z
parent: T3007
---

## Goal

In the desktop's menu bar: press on a title, keep the button down, move to a row of the menu and let go. Nothing runs, and the menu stays open. A press on another title then closes it and does not open that one's menu.

On the Mac that runs the row, and it is how many people use menus (D63). It is so today, between the app's own titles too, and was found while T3007 was checked. The cause is not known. In an app's own window the same controls may do it right: that is the first thing to find out.

## Done when

- [x] A press held from a title to a row runs that row once on letting go, in the system menu, the menu under the app's name and the app's own menus, also after the pointer went over another title
- [x] Let go outside every menu, it closes and nothing runs; let go on the title, it stays open
- [x] A check under the compositor, seen red before, on both processors

## Log

- 2027-01-01T09:18Z started
- 2027-01-01T09:20Z Branch kit/held-menu-row on T3007's work. Suspect from reading: the bar's menu is a surface of its own, so a held pointer over it leaves the bar's surface and the release goes to the popup; the bar never hears it. An app's menu is drawn in its own window. Proving it with a protocol trace (hosted run 53118525366).
- 2027-01-01T09:23Z Cause proven (hosted arm64 run 53118525366, on T3007's head). With the button held, the pointer leaves the bar's surface and enters the menu's own surface, and the release is delivered there; the bar's press never hears it, so nothing runs and the menu stays. Same controls in an app window: menu drawn in the window, the row runs; the same app with its menu in a surface of its own (a switch that is off in the image) fails the same way.
- 2027-01-01T09:25Z Repair is in the compositor: a left press held on a shell piece's own surface stays with it over the piece's popups (apps' own popups unchanged). Pushed, with checks. Red runs on the checks alone and green runs on the repair started on both processors; desktop workflow started by the push.
- 2027-01-01T09:59Z So far, head 8b4dbf452d on kit/held-menu-row:
  - compositor steps held_menu and bar_menus: green with the repair, red without it, x86_64 53120719384 and arm64 53120721506.
  - bar checks red without the repair: arm64 53119888358, x86_64 53119893731.
  - desktop workflow 53120627491 (arm64): all jobs green.
  - full kit run 53122308704 (arm64 then x86_64) going.
- 2027-01-01T11:34Z checked: A press held from a title to a row runs that row once on letting go, in the system menu, the menu under the app's name and the app's own menus, also after the pointer went over another title
- 2027-01-01T11:34Z checked: Let go outside every menu, it closes and nothing runs; let go on the title, it stays open
- 2027-01-01T11:34Z checked: A check under the compositor, seen red before, on both processors
- 2027-01-01T11:34Z Ready for the coordinator: head c3ffd435bf on kit/held-menu-row.
  - kit run 53128027117, both processors: every app-menus and name-menu check green. Red: password-call.ends (known, T3012) on both; menus.its-own-stay-when-the-bus-is-late-with-the-name once on arm64 (in desktop/system, which this change does not touch; green on x86_64 and in the run before).
  - desktop workflow 53120627491 (arm64) all green; compositor unchanged since. Held-press compositor steps green on x86_64 and arm64, red without the repair.
- 2027-01-01T11:35Z assigned: kit-coordinator
- 2027-01-01T11:35Z Read by the coordinator: c3ffd435bf on kit/held-menu-row is good and joins build 91. While the left button is held, the bar goes on hearing the press over its own menus. Apps' own menus stay as they were.
  - The two reds in its kit run were faults of the checks that came with desktop 90's repair (T3012), which this branch did not have yet.
  - It closes once 91 is on main and it was seen on an image.
- 2027-01-01T13:10Z done

## Result

A press held from a title of the bar to a row runs that row once. Checked with real keys and pointer under our compositor on both processors. On main with desktop 91 (761176395b).
