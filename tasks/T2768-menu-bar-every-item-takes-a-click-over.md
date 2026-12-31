---
id: T2768
title: Menu bar: every item takes a click over the bar's full height
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T15:33Z
---

## Goal

The owner, 2026-12-29, using the M1 laptop: "make it so that all menu bar items are clickable for the full height of the menu bar, even if their visual press state doesn't extend that far."

## Done when

- [x] Each item of the menu bar (the system menu, the app's menus, status icons of ours and of apps, Control Center, the clock, the desktops' dots) takes a press anywhere from the screen's top edge to the bar's lower edge
- [x] The pressed shape, the glyphs and the place where menus open are as before
- [ ] The owner has tried it on the M1 laptop

## Log

- 2026-12-30T09:14Z started
- 2026-12-30T09:14Z Taken over by a new agent: nothing built for this yet. Plan: each item's press target is the bar's whole height and its half of the gaps, with the pressed shape drawn inside it, in one shared element.
- 2026-12-30T09:43Z Built on kit/t2745-pressed (673f8701dc): one shared press target (barItem.tsx) is the bar's whole height and takes its side of the gaps; the pressed shape is drawn inside it and menus still open from the shape. Canvas entry 'pressed shapes' is pixel for pixel as before. A new check presses each item at the top and lowest rows; its runs are on.
- 2026-12-30T11:45Z Ready for the coordinator, kit/t2745-pressed at ef8e2000fd. The menubar part passes on a hosted runner at the suite's scale (94 checks, run 52740962433). The new full-height check failed without the change. Items are now as tall as a camera housing's bar too. Not judged here: the parts that need the compositor.
- 2026-12-30T11:45Z checked: Each item of the menu bar (the system menu, the app's menus, status icons of ours and of apps, Control Center, the clock, the desktops' dots) takes a press anywhere from the screen's top edge to the bar's lower edge
- 2026-12-30T11:45Z checked: The pressed shape, the glyphs and the place where menus open are as before
- 2026-12-30T11:46Z Joined to Build 81 (kit/joint-81). Its own check presses the top and the lowest row of pixels: red without the change, green with it. The 8 points at the screen's left and right ends still take no press.
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
