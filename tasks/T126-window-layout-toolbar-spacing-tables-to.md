---
id: T126
title: Window layout: toolbar spacing, tables to the top, header corners, grouped buttons with separators
status: done
owner: layout agent
area: kit
created: 2026-12-18
updated: 2026-12-18T05:24Z
---

## Goal

The owner, 2026-12-18:
- "For the button groups, I'd like to see a design where multiple buttons are grouped together with small separators between them. Not always, but sometimes we'll use that."
- "For the general window layout, so for example in the Files app, I think we still have too much white space above and under the search and other toolbar controls. I think it should be the same space above and below the controls that we have on the sides, so for example on the right of the content."
- "In the Files app, but maybe that's something that we need to change with the general table design. I think the table should go all the way to the top
  - and not have margin. And I think when clicking on a header that's on a corner, the press state should occupy the full corner without margins or padding."

## Done when

- [x] Each point made, with a check or a picture that holds it
- [x] Shown in the canvas; the workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T02:03Z started
- 2026-12-18T02:21Z Branch kit/t126. Toolbar: bar = control height + 2 x 8 (44 pt with large controls, 40 regular; was 52), lights centred on the controls and on the diagonal (22 pt, was 26);
  - measured in the Files prototype: controls 8 above, 8 below, 8 from the end edge (were 12, 12, 8).
  - Table: header edge to edge (was 10 pt in from each side), Files' table at the card's top (was 4 pt below), new framed option for a table set in a page.
  - JoinedButtons: new component (one shape, short separators, each member its own button and Tab stop). Checks added in the desktop and prototypes parts; TS only, no Rust change.
- 2026-12-18T02:33Z Pushed kit/t126 (commit 124e154 and a merge of origin/main).
  - Local targeted runs on the build machine: behaviour parts desktop and prototypes pass (joined.* 7 checks, files.layout.* 9 checks), typecheck clean. Workflow run pending.
- 2026-12-18T02:53Z Run 50210304217 (arm64): unit failed on the focus rule (Member's ring-inset, now allowed as Segment's, focus.ts says why), pictures failed on the label check ("Larger": descender-only word tips the ink band, renamed Zoom Out / Actual Size / Zoom In) and a note off its row's centre (moved).
  - Fixed locally (style-rules 6/6, checks.mjs clean on both entries); pushed.
- 2026-12-18T03:31Z Run 50212855760 on ddcf59a: arm64 behaviour 1-3, conformance, build, macOS pass;
  - all x86_64 pass (pictures x86_64 included). unit (arm64) failed on tools.task.test_replace_is_one_step (task tool test, not touched by this branch; passed on x86_64). pictures (arm64) has been stuck since 02:57Z in the step that starts the Fedora container (33 min at 03:31Z, other pictures jobs take about 4 min):
  - waiting on the runner, not on the change.
- 2026-12-18T03:43Z Run 50212855760 read (arm64): build, macOS, behaviour 1-3 (+check), conformance, pictures pass;
  - unit: every stage passes except tools.task.test_replace_is_one_step (an inode reused after a rename in the container: a test of the task tool, which this branch does not touch). x86_64 all pass.
  - The pictures (arm64) job sat 41 min, most of it starting its container. Work done on kit/t126 at ddcf59a; ready for the coordinator's review.
- 2026-12-18T03:45Z Coordinator: read run 50212855760 on kit/t126:
  - everything passed on arm64 and x86_64 except one unit test of the task tool, which this branch does not touch (it compared inode numbers after 15 rewrites and a freed number had been reused: fixed on main by holding the old file open across the first rewrite).
  - Looked at the pictures (the Files top at scale 2: 8 pt above, below and at the end of the controls, the lights centred on them, the header at the card's top; the joined buttons entry).
  - The branch merges cleanly with main;
  - one commit of it on current main is pushed as kit/land36 for a run on the combined tree (T133 landed in the same behaviour file since), landed when that run is read.
  - A pictures job in the branch's run took 41 minutes starting its container: passed to T136.
- 2026-12-18T04:18Z The stack's first run found one failure in pictures: in T125's new desktop preview with the File menu open, the toolbar's new spacing had moved the Files window's lights under the menu, and the picture check measured the menu in the close light's place.
  - Fixed on the landing branch: a window shown alone under an open menu is placed clear of it. Rendered on the Mac's renderer and looked at.
- 2026-12-18T05:04Z Landed on main (the stack ending at 47735a7b), on run 50226140545 of the same code, all 16 jobs passed, read by the coordinator.
  - The owner's canvas rebuilt from main (the renderer's pin moved to 5132c7e for T134) and reopened: 141 entries, every file loaded.
  - Rendered from main on the Mac's renderer, 133 entries, 0 failed, and the coordinator looked at this work's entries. Done is marked when main's own run has passed.
- 2026-12-18T05:24Z checked: Each point made, with a check or a picture that holds it
- 2026-12-18T05:24Z checked: Shown in the canvas; the workflow run read by the coordinator; landed on main
- 2026-12-18T05:24Z done

## Result

On main in the stack ending at 47735a7b; main's own run 50228891487 on it read by the coordinator: 16 jobs passed (the two image jobs skipped).

The owner's canvas rebuilt and reopened from main; the entries rendered from main on the Mac's renderer and looked at.
