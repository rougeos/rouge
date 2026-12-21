---
id: T164
title: Lists: no focus ring when the selection itself shows the keyboard focus
status: done
owner: menus agent
area: kit
created: 2026-12-18
updated: 2026-12-18T08:57Z
---

## Goal

The owner, 2026-12-18: "For item lists that have a very clear keyboard focus state already (the item selection becomes accent when focused) we don't need the list to have an outline on keyboard focus."

## Done when

- [x] A list, table or sidebar whose selected row turns to the accent while the list has the keyboard focus draws no focus ring around the list on keyboard focus;
  - one whose selection looks the same with and without the focus keeps its ring
- [x] It follows from the selection look the list uses, not from a prop set by hand per list; the case of a focused list with no selected row is shown and stated (what tells the user where the focus is)
- [x] A behaviour or picture check holds both cases, light and dark; the design notes say the rule with the owner's words;
  - the canvas's compare entry about the focus ring in lists is answered and removed or updated
- [x] Nothing else about lists or focus rings changes; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T07:05Z Built: selectionShowsFocus(look) in selection-look.ts (the accent look);
  - List and Table draw no ring on a selected cursor row in it (and none around the list with focusRing=list while a row is selected); the sidebar's accent tone has no ring.
  - Gray and tint keep the ring; a cursor row off the selection keeps it.
  - Found: with the default ring on the keyboard's row, a focused list with nothing selected has no cursor and so already draws no ring (unchanged; to be put to the owner).
  - Rule in design/README.md with the owner's words; the compare entry 'where the focus ring goes' turned into 'Lists: the focus ring and the selection' (same file and export).
  - Check: test/focusring.py in the tables part (click against keyboard pictures, light and dark). Remote unreachable: running in the local build machine through the lock.
- 2026-12-18T07:17Z Local run 1: the gray look draws its ring (650 px between click and keyboard pictures, light and dark);
  - the accent look still differed by 100 px: the renderer's own default focus ring (AppKit's, 3 pt, blue) around the list, drawn when no row draws one for it.
  - So the outline the owner saw is likely that default ring, and a focused list with nothing selected has it today.
  - Added outline-none (core style ring_off, both style resolvers, the backend's no_focus_ring), used by List, Table and Sidebar only while a row is selected in the accent look;
  - a rules test keeps it to those three. Run 2 under way.
- 2026-12-18T07:24Z Local run 2 (build machine through the lock; the remote unreachable):
  - 14 ring.selection-look checks pass, light and dark (gray list, table, sidebar: ring; accent list, table, sidebar: no ring, 0 pixels differ; accent with nothing selected: the ring around the list kept),
  - with the tables part's existing ring checks, typecheck, style-rules (new: outline-none only in the lists), the style package and kit-core and style-resolve tests.
  - Pictures in build/t164 (fl-none-*-keys-around.png: the nothing-selected case, the renderer's default 3 pt blue ring). Merged origin/main; pushed 107f0858.
- 2026-12-18T07:43Z Run 50247906502 (107f0858): every behaviour shard passed on arm64 and x86_64, the new ring.selection-look checks included;
  - pictures failed only on the canvas entry 'Lists: the focus ring and the selection' reaching outside its 700 pt stage (the bottom row ends at 724). Stage raised to 760; pushed again.
- 2026-12-18T07:56Z Run 50250468491 (81c22646): pictures failed on the entry's accent list row 'Summer Photos' at scale 2, text -1.02 pt off centre.
  - A measurement fault, not a placement one: the text is on the same device rows as on the gray row (checked in the run's pictures), but the row's rounded accent fill leaves white corners in the measured area, which the check takes for ink (no other components entry has a list row on the accent).
  - Held as NOT_HELD for that row only, with the reason. Merged origin/main (T152 workflow, T167 sidebar edges); focusring.tsx rewritten to the component rules for the new structure check.
  - Local: typecheck, every components unit test (31) and the tables part pass. Pushed.
- 2026-12-18T08:13Z Run 50252330875 (c009054c) passed: build, unit-pictures, conformance, both behaviour shards (the 14 ring.selection-look checks included) and macOS. x86_64 not run (nothing architecture-specific).
  - Ready for the coordinator; not looked at on the Mac's renderer.
- 2026-12-18T08:13Z checked: A list, table or sidebar whose selected row turns to the accent while the list has the keyboard focus draws no focus ring around the list on keyboard focus;
  - one whose selection looks the same with and without the focus keeps its ring
- 2026-12-18T08:13Z checked: It follows from the selection look the list uses, not from a prop set by hand per list;
  - the case of a focused list with no selected row is shown and stated (what tells the user where the focus is)
- 2026-12-18T08:13Z checked: A behaviour or picture check holds both cases, light and dark; the design notes say the rule with the owner's words;
  - the canvas's compare entry about the focus ring in lists is answered and removed or updated
- 2026-12-18T08:14Z Coordinator: run 50252330875 read (green).
  - Added as the sixth commit of the combined landing branch kit/land46 (conflicts with the window animation's and the inline text's fields in the core's style merge and its describe list, resolved keeping every field);
  - the combination's run replaces 50254704658.
- 2026-12-18T08:38Z Landed on main (one signed commit a task, the last of the series c8580417 with the workflow fix) on the combined run 50254966313, read by the coordinator: build, macOS compile, conformance, both behaviour shards green;
  - unit-pictures failed once on a process that printed all its checks as PASS and then did not exit (inline-text.mjs at scale 2), and passed when that one job was run again.
  - The Mac module is being rebuilt for the owner's canvas.
- 2026-12-18T08:40Z Module rebuilt (55 s), the owner's canvas reopened (rec-43): healthy, 160 entries from 35 files.
  - Rendered on the Mac's GPU renderer and looked at in dark by the coordinator: the entry: the ring on the gray selection's row, none on the accent selection, none drawn in the still for the nothing-selected case (it shows only from the keyboard).
- 2026-12-18T08:57Z checked: A list, table or sidebar whose selected row turns to the accent while the list has the keyboard focus draws no focus ring around the list on keyboard focus;
  - one whose selection looks the same with and without the focus keeps its ring
- 2026-12-18T08:57Z checked: It follows from the selection look the list uses, not from a prop set by hand per list;
  - the case of a focused list with no selected row is shown and stated (what tells the user where the focus is)
- 2026-12-18T08:57Z checked: A behaviour or picture check holds both cases, light and dark; the design notes say the rule with the owner's words;
  - the canvas's compare entry about the focus ring in lists is answered and removed or updated
- 2026-12-18T08:57Z checked: Nothing else about lists or focus rings changes; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer
- 2026-12-18T08:57Z done

## Result

On main (cd32787a). No focus ring on a list, table or sidebar whose accent selection shows the focus; gray and tint keep the ring on the keyboard's row.

Main's run 50258584269 on c8580417 passed:
- arm64 and macOS green, and the x86_64 test jobs ran again (12 jobs);
- one x86_64 job, conformance, failed on the timing check canvas.switch (a late switch to the long lists example, worst 6.19 frames), which reports without failing a run.

Looked at on the Mac's GPU renderer in dark.

Open for the owner: a focused list with nothing selected keeps the renderer's default ring around itself (keep, use our token, or drop).
