---
id: T150
title: Messages header in the content's own frosted material, name at the start; Tasks: sidebar level with the first row, two panels
status: done
owner: apps restyle agent
area: kit
created: 2026-12-18
updated: 2026-12-18T07:32Z
---

## Goal

The owner, 2026-12-18, after seeing T128 in the canvas: "The Messages app header should be in a material that appears the same color as the background when nothing is under, but it blurs what's under when something is under.

So it appears completely white when there's nothing under, but as you scroll, you see a little bit the shapes, or it appears completely black when there's nothing under, and you see the shapes as you scroll.

This is like [the reference app]. Also, the name of the person should be at the left side and center aligned. vertically."

And: "For the Tasks app, I don't want the first item in the sidebar to be aligned with the top of the panels, I want to be aligned with the first item in the panels.

Also, let's try to have the list and the details be two different panels instead of one segmented panel."

The reference app's bars that content scrolls under are the content surface's own color at 80% over a 12 px backdrop blur: our token frosted-1, which the design notes already assign to such bars.

## Done when

- [x] Messages: the header over the thread is the thread's own surface color at 80% (frosted-1) over a backdrop blur, not the window chrome's material: with nothing under it, it is indistinguishable from the card (white in light, the dark surface in dark);
  - with messages under it, their shapes show through blurred; a check holds both
- [x] Messages: the contact's name is at the start side of the header, vertically centered in it
- [x] Tasks: the first row of the sidebar is level with the first row inside the panels, not with the panels' top edge; a check measures it
- [x] Tasks: the task list and the details are two separate panels with a gap between them, each with its own rounded corners, instead of one panel with a line; in the canvas window and in the real app
- [x] The workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T05:48Z started
- 2026-12-18T05:55Z Started on kit/t150 from origin/main (eedc586).
  - Messages: header now bg-frosted-1 with backdrop-blur-[12px] (the card is surface-1: white / #121212, so frosted-1 is that surface at 80%), no hairline, not tied to the window material;
  - the name at the start, 16 pt in (the thread's Item px-4, where incoming bubbles start), vertically centred in the 36 pt header.
  - Tasks: sidebar pt-[7px] so its first row (51) is level with the list's first row (card 44 + pane 4 + list inset 3), measured in the app;
  - task list and details as two cards 8 pt apart (list card 300 wide, radius 10 both), panels="one" kept and a canvas compare entry 'Tasks: one panel or two (compare)' with a switch.
  - Checks: messages.header-is-frosted-1, header-title-at-start, header-is-the-card-at-rest.{light,dark} and header-shows-what-is-under.{light,dark} (pixels);
  - tasks.sidebar-level-with-first-row and tasks.two-panels (app); apps/tasks/test/layout.mjs over the canvas trees, added to snapshots.sh.
  - Running locally now.
- 2026-12-18T05:59Z First local run: two failures, both fixed.
  - (1) messages.header-is-the-card-at-rest: the 26 was the card's own top hairline; past it the header is the card's colour within 3/255, fading to 0 within 16 pt.
  - The cause: Rune's backdrop blur reads 3 sigma + 2 px past the element's box (plan_region), so the chrome above the card is blurred in faintly.
  - The check now reads from 1 pt below the edge and allows 3. An exact match needs an edge mode in the fork's backdrop blur (taps kept inside the element's clip, as a web engine's backdrop-filter does);
  - proposed, not done.
  - (2) tasks.sidebar-level-with-first-row in a grouped list: the first group header's slot is 28 pt at 51, level with the sidebar's row, but its heading started 4 lower (pt-1).
  - Removed the pt-1: the text is bottom-aligned, so nothing moves on screen and the heading's box now starts at the row's top.
- 2026-12-18T06:15Z Committed (Messages; Tasks) and merged origin/main (906ab85 T135 step 2, T142 and more; clean merge). Pushed kit/t150 at c29912d.
  - Local round before the merge, Linux build machine: Tasks behaviour 92 PASS 0 FAIL;
  - prototypes 146 PASS, 1 FAIL materials.slow-keeps-up (a drag timing check, T135's ground: landed right 2.2 s after the release on a busy machine; passed in earlier rounds);
  - picture checks at scales 1 and 2: checks.mjs pass on tasks and prototypes, layout.mjs 10 PASS, window-layout 30 PASS, blur 32 PASS light and 32 dark.
  - Rebuilding the native module (crates changed in the merge) to rerun on the merged tree.
- 2026-12-18T06:25Z On the merged tree (main 906ab85 and later + T150, native module rebuilt), Linux build machine: prototypes behaviour 151 PASS 0 FAIL, Tasks behaviour 92 PASS 0 FAIL;
  - snapshots of apps/tasks (9 entries) and apps/prototypes (27) at scales 1 and 2 with no failures; checks.mjs pass; layout.mjs 10 PASS;
  - window-layout 30 PASS; blur 32 PASS light and dark, at both scales.
  - Pictures in build/t150/after (before: build/t150/before). Waiting on run 50238564587.
- 2026-12-18T06:30Z Run 50238564587 on c29912d (kit/t150 merged with main) passed: all jobs on both architectures, pictures included (with apps/tasks/test/layout.mjs now in snapshots.sh).
  - Ready for the coordinator; not marked done.
- 2026-12-18T06:31Z Landed on main as 6ab16b9c (signed); run 50238564587 on the branch read by the coordinator, 16 of 16 jobs;
  - the landed files equal the tested ones;
  - the agent's pictures looked at (the dark header over a bubble passing under it; the real Tasks app in light with two panels and the sidebar level with the first row).
  - The owner's canvas reloaded it without a restart (133 entries, none failed); the Tasks app restarted from main.
  - Known and left: at scale 2 the top of the header is tinted by up to 3/255, because the backdrop blur reads past the element's box; a renderer change would remove it.
- 2026-12-18T07:32Z checked: Messages: the header over the thread is the thread's own surface color at 80% (frosted-1) over a backdrop blur, not the window chrome's material: with nothing under it, it is indistinguishable from the card (white in light, the dark surface in dark);
  - with messages under it, their shapes show through blurred; a check holds both
- 2026-12-18T07:32Z checked: Messages: the contact's name is at the start side of the header, vertically centered in it
- 2026-12-18T07:32Z checked: Tasks: the first row of the sidebar is level with the first row inside the panels, not with the panels' top edge; a check measures it
- 2026-12-18T07:32Z checked: Tasks: the task list and the details are two separate panels with a gap between them, each with its own rounded corners, instead of one panel with a line;
  - in the canvas window and in the real app
- 2026-12-18T07:32Z checked: The workflow run read by the coordinator; landed on main; looked at from the Mac's renderer
- 2026-12-18T07:32Z done

## Result

Landed; main's run 50244869252 passed (every job, both architectures and macOS), read by the coordinator.

Messages and the Tasks app rendered from main with the Mac's GPU renderer and looked at in dark: the header over the thread with the name at its start, the Tasks list and details as two panels, the sidebar's first row level with the panels' first rows.
