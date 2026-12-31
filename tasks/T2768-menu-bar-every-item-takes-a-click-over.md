---
id: T2768
title: Menu bar: every item takes a click over the bar's full height
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T09:16Z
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
- 2026-12-31T07:50Z From the owner, 2026-12-30, said to the OS coordinator: "even more than taking clicks for the full height of the menu bars, the items at the edges (Rouge menu, notification center) should accept clicks anywhere in the corner past their own item. So full height + full width to the side."
  - What is missing is what the entry of 11:45Z names: the 8 points at the left and right ends of the bar still take no press.
  - To be done by the desktop: the first and the last item take a press as far as the edge of the screen, corner included; the pressed shape and the place of the menu as before.
- 2026-12-31T07:50Z assigned: t2768-bar-corners
- 2026-12-31T07:52Z Corners: the system menu and the clock now take the 8 points to the screen's edges (barItem's own look classes; the band's padding is gone). A corner check is added to the menubar part; its runs are next.
- 2026-12-31T08:15Z The real compositor hands the bar the pointer pushed into each corner, at scales 1, 1.75 and 2, and keeps a neighbor screen's column off it (run 52927032546, a one-off step). The first menubar runs showed a fault in the new check itself; fixed, running again on both processors.
- 2026-12-31T08:36Z arm64: the menubar part is green with the corner checks (all corners at scales 1, 1.75, 2; a screen on either side); type check, structure and style tests pass (run 52931418164). The red run and x86_64 are running.
- 2026-12-31T09:07Z Ready for the coordinator: kit/t2768-bar-corners at 22c77169a6. The first and last items take a press to the screen's edges, corner pixels included.
  - The menubar part passes on arm64 (run 52931418164) and x86_64 (run 52935077272); the corner checks fail without the change (runs 52932649396, 52932642073). 'pressed shapes' is pixel for pixel as before on both. Not tried on a real computer.
- 2026-12-31T09:09Z Read by the coordinator and joined to the 85th desktop build, meant for image 36. The bar's first and last item now reach the screen's corners, at every scale tried and with a second screen beside it; red without the change on both processors. Not tried on a real computer yet.
- 2026-12-31T09:16Z assigned: kit-coordinator
- 2026-12-31T09:16Z In the 85th desktop build, whose last whole runs on both processors are going now. It reaches main when they are green.
