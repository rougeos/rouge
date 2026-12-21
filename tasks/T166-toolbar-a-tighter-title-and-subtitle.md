---
id: T166
title: Toolbar: a tighter title and subtitle pair
status: done
owner: toolbar title agent
area: kit
created: 2026-12-18
updated: 2026-12-18T08:57Z
---

## Goal

The owner, 2026-12-18: "The title/subtitle pair for windows doesn't really work anymore since we shrunk the padding. The gap needs to be smaller, and maybe the subtitle text smaller?"

## Done when

- [x] Measured first: the title and subtitle of a toolbar today (sizes, line boxes, the gap between the two inks, the space above and below the pair in the bar) beside macOS's own window title with a subtitle, as numbers
- [x] The gap between the title and the subtitle is smaller, so that the pair sits in the bar with room above and below; the default changes for the gap only
- [x] A smaller subtitle is shown as a choice in a compare entry (today's size and one or two smaller ones, each with the new gap), not made the default, since the owner said maybe;
  - the pair stays centered on the line of the bar's controls
- [x] Nothing else in the toolbar changes; a check holds the gap and the centering; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T07:12Z started
- 2026-12-18T07:22Z Measured before (our renderer, remote, scale 1 and 2): title 13/18 semibold and subtitle 13/18 in two stacked 18 pt line boxes (block 36 pt); title baseline to subtitle cap height 8 pt (7 at scale 1);
  - the pair's ink 28 pt, as tall as the 28 pt controls, so it reaches the controls' top and bottom with 8 pt left above and below in the 44 pt bar;
  - centred on the controls within 0.25 pt. macOS 27 (test VM, unified toolbar, an AppKit window with a title and subtitle):
  - title 13 pt bold in a 16 pt field, subtitle 11 pt regular in a 14 pt field directly under it, baseline to cap height 4 pt, pair ink 26 pt in a 52 pt bar (13 above and below), centred on the toolbar items;
  - a title alone is 15 pt semibold.
- 2026-12-18T07:29Z Default gap now 4 pt (baseline to cap height), by a top margin on the subtitle's line box (-4 at 13/18) rather than a tighter leading: truncate clips each line to its box, so a leading tight enough for 4 pt would cut descenders.
  - After (remote, scale 2 / 1): gap 4.0 / 3.0, pair ink 24.5 pt, centred on the controls within 0.25 pt; the title alone unchanged (ink centred within 0.5 pt, its block still 18 pt).
  - Trial sizes, each tuned to 4 pt: 12/16 with -3 (gap 4.0), 11/16 with -4 (3.5); descenders intact.
  - Compare entry 'Toolbar title: subtitle size (compare)' added; checks toolbar.title-gap, toolbar.title-pair-centred, toolbar.title-alone-centred in the desktop part (test/toolbar_title.py).
- 2026-12-18T07:34Z Remote: behaviour part desktop passes twice with the three new checks (gap 3.0 at scale 1, pair centred 0.0, title alone 0.5); typecheck and the components' unit tests pass.
  - One fix on the way: the title-alone window first sat in a column and stretched the joined buttons there (joined.jc.layout failed); moved to the end of the last row.
  - Pushed cd1b1a71; workflow run 50249141395. Pictures in build/t166/ of the main checkout (before, after, the three sizes active and inactive).
- 2026-12-18T07:35Z checked: Measured first: the title and subtitle of a toolbar today (sizes, line boxes, the gap between the two inks, the space above and below the pair in the bar) beside macOS's own window title with a subtitle, as numbers
- 2026-12-18T07:35Z checked: The gap between the title and the subtitle is smaller, so that the pair sits in the bar with room above and below; the default changes for the gap only
- 2026-12-18T07:35Z checked: A smaller subtitle is shown as a choice in a compare entry (today's size and one or two smaller ones, each with the new gap), not made the default, since the owner said maybe;
  - the pair stays centered on the line of the bar's controls
- 2026-12-18T07:53Z Workflow run 50249141395 on cd1b1a71 (the old 16-job workflow) passed every job, arm64, x86_64 and macOS. Then merged origin/main into kit/t166 (ac5ba7de, pushed [skip ci], no conflicts);
  - on the remote, on the merged tree, the component structure check passes with the new compare entry and no line added to its list, and the typecheck passes.
  - No run of the merged tree has been started yet; the coordinator decides whether to start one. Done-when items 1 to 3 met; item 4 waits on the coordinator.
- 2026-12-18T07:54Z Coordinator: the merged tree (ac5ba7de, pushed with a skip mark) had no run, so one was started by hand on kit/t166. It is also the first branch run under the new workflow (T152): expected 7 jobs.
- 2026-12-18T08:13Z Coordinator: the branch's run 50252013181 read (green on arm64, and macOS where it ran).
  - Combined with four other passed branches (T166, T157, T146, T169, T162, in that order) into five signed commits, one a task, pushed as kit/land46 so the workflow runs once on the combination before it reaches main:
  - T146 and T169 both extend the same line of the core's style merge (resolved keeping both sets of fields), and three branches change Rust that was never compiled together.
  - Run 50254704658.
- 2026-12-18T08:38Z Landed on main (one signed commit a task, the last of the series c8580417 with the workflow fix) on the combined run 50254966313, read by the coordinator: build, macOS compile, conformance, both behaviour shards green;
  - unit-pictures failed once on a process that printed all its checks as PASS and then did not exit (inline-text.mjs at scale 2), and passed when that one job was run again.
  - The Mac module is being rebuilt for the owner's canvas.
- 2026-12-18T08:40Z Module rebuilt (55 s), the owner's canvas reopened (rec-43): healthy, 160 entries from 35 files.
  - Rendered on the Mac's GPU renderer and looked at in dark by the coordinator: the compare entry: title and subtitle close together, the pair centered on the controls, active and inactive.
  - The entry's text says 'centred' twice (American spelling is the rule): to fix in the canvas cleanup.
- 2026-12-18T08:57Z checked: Measured first: the title and subtitle of a toolbar today (sizes, line boxes, the gap between the two inks, the space above and below the pair in the bar) beside macOS's own window title with a subtitle, as numbers
- 2026-12-18T08:57Z checked: The gap between the title and the subtitle is smaller, so that the pair sits in the bar with room above and below; the default changes for the gap only
- 2026-12-18T08:57Z checked: A smaller subtitle is shown as a choice in a compare entry (today's size and one or two smaller ones, each with the new gap), not made the default, since the owner said maybe;
  - the pair stays centered on the line of the bar's controls
- 2026-12-18T08:57Z checked: Nothing else in the toolbar changes; a check holds the gap and the centering; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer
- 2026-12-18T08:57Z done

## Result

On main (23689948). The title and its subtitle sit 4 pt apart; the subtitle's size is unchanged, and the entry 'Toolbar title: subtitle size (compare)' puts 13, 12 and 11 pt to the owner.

Main's run 50258584269 on c8580417 passed:
- arm64 and macOS green, and the x86_64 test jobs ran again (12 jobs);
- one x86_64 job, conformance, failed on the timing check canvas.switch (a late switch to the long lists example, worst 6.19 frames), which reports without failing a run.

Looked at on the Mac's GPU renderer in dark.

Open for the owner: the size.
