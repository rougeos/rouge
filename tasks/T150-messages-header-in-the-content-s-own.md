---
id: T150
title: Messages header in the content's own frosted material, name at the start; Tasks: sidebar level with the first row, two panels
status: in-progress
owner: apps restyle agent
area: kit
created: 2026-12-18
updated: 2026-12-18T05:55Z
---

## Goal

The owner, 2026-12-18, after seeing T128 in the canvas: "The Messages app header should be in a material that appears the same color as the background when nothing is under, but it blurs what's under when something is under. So it appears completely white when there's nothing under, but as you scroll, you see a little bit the shapes, or it appears completely black when there's nothing under, and you see the shapes as you scroll. This is like [the reference app]. Also, the name of the person should be at the left side and center aligned. vertically." And: "For the Tasks app, I don't want the first item in the sidebar to be aligned with the top of the panels, I want to be aligned with the first item in the panels. Also, let's try to have the list and the details be two different panels instead of one segmented panel." The reference app's bars that content scrolls under are the content surface's own color at 80% over a 12 px backdrop blur: our token frosted-1, which the design notes already assign to such bars.

## Done when

- [ ] Messages: the header over the thread is the thread's own surface color at 80% (frosted-1) over a backdrop blur, not the window chrome's material: with nothing under it, it is indistinguishable from the card (white in light, the dark surface in dark); with messages under it, their shapes show through blurred; a check holds both
- [ ] Messages: the contact's name is at the start side of the header, vertically centered in it
- [ ] Tasks: the first row of the sidebar is level with the first row inside the panels, not with the panels' top edge; a check measures it
- [ ] Tasks: the task list and the details are two separate panels with a gap between them, each with its own rounded corners, instead of one panel with a line; in the canvas window and in the real app
- [ ] The workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T05:48Z started
- 2026-12-18T05:55Z Started on kit/t150 from origin/main (eedc586). Messages: header now bg-frosted-1 with backdrop-blur-[12px] (the card is surface-1: white / #121212, so frosted-1 is that surface at 80%), no hairline, not tied to the window material; the name at the start, 16 pt in (the thread's Item px-4, where incoming bubbles start), vertically centred in the 36 pt header. Tasks: sidebar pt-[7px] so its first row (51) is level with the list's first row (card 44 + pane 4 + list inset 3), measured in the app; task list and details as two cards 8 pt apart (list card 300 wide, radius 10 both), panels="one" kept and a canvas compare entry 'Tasks: one panel or two (compare)' with a switch. Checks: messages.header-is-frosted-1, header-title-at-start, header-is-the-card-at-rest.{light,dark} and header-shows-what-is-under.{light,dark} (pixels); tasks.sidebar-level-with-first-row and tasks.two-panels (app); apps/tasks/test/layout.mjs over the canvas trees, added to snapshots.sh. Running locally now.
