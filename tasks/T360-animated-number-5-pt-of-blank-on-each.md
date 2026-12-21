---
id: T360
title: Animated number: 5 pt of blank on each side that nobody put there (an empty text element is a space wide)
status: done
owner: framework agent
area: kit
created: 2026-12-21
updated: 2026-12-21T23:13Z
---

## Goal

Found while reading the port's pictures (T042): an animated number is 10 pt wider than its text at 18 pt, 5 pt of blank before its first digit and 5 pt after its last.

The cause is on main today. The number always emits a prefix and a suffix cell; with no prefix or suffix each is an empty text element, and the renderer at main's pin lays out an empty text element one space wide (0.28 em). Upstream's head lays it out at no width.

So in "Unread 8 messages" the number has 11 pt on each side where every other pair of words has 6. The owner designed the number's motion on main with that blank around it, without anyone knowing it was there.

The fix is in the component, not the renderer: no cell for an empty prefix or suffix. It is made on main now, on its own, so that the look changes where the owner can see it and say so, and not inside the pin move.

## Done when

- [x] A check that an animated number's box is as wide as the same text beside it (plain and steady width, with and without a prefix), seen failing on main first
- [x] No cell is emitted for an empty prefix or suffix; the number's motion checks pass unchanged
- [x] The three entries' pictures before and after, read by the coordinator; the owner told what changed

## Log

- 2026-12-21T22:42Z started
- 2026-12-21T22:45Z Step 1, the check: animated-number.width.plain, .prefix and .steady. - Three numbers at rest (1,204; $1,204; 1,204 with steady width) are added below the test app's buttons, each beside the same text as plain text (tabular figures for the steady one). - Each number's width in the tree must equal its text's within 0.5 pt. - Pushed as 1b4b074e [skip ci]; running it at main's state on the remote machine, with the three entries' pictures before the fix.
- 2026-12-21T22:50Z The check fails on main, as it should (remote machine, at 1b4b074e). - animated-number.width.plain: the number 61.1 pt wide, its text 50.3. - .prefix ($1,204): 68.3 against 62.9, the suffix's blank only. - .steady: 67.9 against 57.2. - That is 5.4 pt for each empty prefix or suffix at 20 pt, 0.27 em. The other 41 checks of the part passed.
- 2026-12-21T22:53Z Step 2, the fix: an empty prefix or suffix keeps its element and takes no width (`w-0` on the empty Mark, src/animatedNumber.tsx). - Why not drop the cell: number-cells.ts says a sign that comes or goes changes the prefix's text and never adds or removes a cell, and its unit test asserts it. - A cell that is removed leaves on the row's exit roll, so a minus sign going away would roll out where today it vanishes. Keeping the element keeps every key and every motion as they are. - Nothing in the renderer or kit-core. Step 3, on the remote machine at 015db9d1: the part passes, 44 PASS, no FAIL and no UNJUDGED, the motion checks unchanged. The typecheck passes. Step 4, pictures before and after: the three entries, cropped; sent to the coordinator. Run started: 50919215764 (workflow_dispatch, arm64).
- 2026-12-21T23:12Z Run 50919215764 on 015db9d1 passed on arm64: every job green. It was started by workflow_dispatch, because the branch's two commits were pushed [skip ci]. - The branch merges into main at 9c9e3d48 without conflict. - Report sent to the coordinator.
- 2026-12-21T23:13Z checked: A check that an animated number's box is as wide as the same text beside it (plain and steady width, with and without a prefix), seen failing on main first
- 2026-12-21T23:13Z checked: No cell is emitted for an empty prefix or suffix; the number's motion checks pass unchanged
- 2026-12-21T23:13Z checked: The three entries' pictures before and after, read by the coordinator; the owner told what changed
- 2026-12-21T23:13Z done

## Result

Landed on main as a626c3c8 (branch 015db9d1, run 50919215764 green on arm64, 15 jobs).
The check came first and failed on main at 20 pt: plain 61.1 against the text's 50.3; with a prefix 68.3 against 62.9; steady width 67.9 against 57.2. That is 5.4 pt for each empty prefix or suffix.
The fix is in the component only: an empty prefix or suffix keeps its element and takes no width. Dropping the cell was not chosen (the agent's reason, accepted): a sign that goes away would then roll out and blur where today it just disappears, which would change the motion the owner designed. All 41 motion checks pass unchanged, with the three new width checks.
Pictures before and after read by the coordinator: "Unread 8 messages" and "Time left 2:05" now have ordinary word spacing around the number where they had a double space.
Also found, not changed: a Select with nothing chosen and no set width, and a table cell with no value in a column sized by its content, each hold an empty text element and will lose 0.28 em when the renderer's pin moves to upstream's head.
