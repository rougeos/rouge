---
id: T523
title: Table body text contrast and vertical padding
status: done
owner: table agent (t521-table)
area: kit
created: 2026-12-22
updated: 2026-12-22T18:16Z
parent: T484
---

## Goal

The owner, 2026-12-22, on Files T484

“Let's have the table content text be white, not grey (change base component).”

“The table should have a little bit of y padding (change base component).”

## Choice

The table's text: which white (and black)?

You asked: "Does macOS use pure black white?" No. macOS's standard text color, the one a Finder list's file names use, is black at 85% in light and white at 85% in dark (the system's published values; not measured today).

Our library's primary text is at 90%, so it is already a little stronger than macOS's. The sidebar's rows, titles and labels use it.

The Files preview you approved drew the table's text pure (100%). The base table is built with the library's primary (90%) for now; your answer flips one value.

1. The table uses the library's primary text color, like the sidebar (90%; macOS is at 85%)
2. Make the library's primary text pure black and white everywhere (100%), tables included
3. Only the table's text is pure black and white

Lean: 1

## Answer

- 2026-12-22T15:47Z option 1: The table uses the library's primary text color, like the sidebar (90%; macOS is at 85%)

## Done when

- [x] Apply the agreed text contrast and a small vertical inset to the base Table, preserving selection readability in both appearances.
- [x] Coordinate the final values with Files T484 and check alignment, scrolling and row hit testing.

## Log

- 2026-12-22T14:53Z started
- 2026-12-22T14:53Z Taken by the kit coordinator and given to the agent already in the table's file (T521), on the same branch, so that one run checks both.
  - The coordinator's reading of the owner's two remarks, for the base table:
  - (1) Content text: every cell's text is the primary text color (white in dark, black in light). The column's lighter tone, added on 2026-12-18 at the owner's earlier request for Files, goes: the owner's newer word replaces it, and it fits 'fewer grays'. A selected row keeps its ink; a disabled row keeps its dimmed text.
  - (2) A small inset above the first row and below the last, inside the scrolling content, so rows scroll under the header as today; the value is settled with the Files preview.
  - The same answer in the Files thread also says: "The folders should be a different colors than the files." That needs the base table to let a column give its icon a tone by row; taken here too, as a fixed set of named tones (primary, secondary, accent), never a free color.
- 2026-12-22T14:54Z assigned: table agent (t521-table)
- 2026-12-22T14:54Z The Files preview (iteration 3 of T484) shows the owner: a 4 pt inset above and below the list, rows of 26 pt instead of 24, every column primary, and an accent icon for folders with secondary for the rest.
  - 'A little bit of y padding' can mean the inset, taller rows, or both: the base takes the inset now; its row heights stay until the owner says, and the preview's 26 pt uses the table's existing row height prop.
- 2026-12-22T14:56Z started
- 2026-12-22T15:00Z The owner, 2026-12-22T14:58Z, in the Files thread (T484), after seeing a 4 pt inset with 26 pt rows:
  - "More y padding."
  - "Have the table bounce scroll always."
  - The coordinator's decisions for the base: the inset is one fixed value, not a prop, now 8 pt, and follows what the owner settles; the base's row heights stay, the 26 pt being Files' own; Files sets the table's existing bounce prop.
  - Whether bounce becomes the base table's default waits on one measurement: a short table with bounce on inside a scrolling page must still let the page scroll.
- 2026-12-22T15:05Z Implemented on kit/t521-table-filled-icon (b8fbef7e, [skip ci]):
  - TableColumn.tone removed, every cell primary; its use in the Files prototype removed.
  - TableColumn.iconTone (primary, secondary by default, accent); a selected row's icon takes the row's ink.
  - An 8 pt inset above the first row and below the last (py-2 on the rows' scroller), the scroll bar's ends written so its track does not move.
  - The keyboard's move to the first or last row shows the list's start or end (the inset with it); End scrolls to the end with the inset.
  - New behaviour checks in the tables part: the inset at start and end, a press in it selects nothing, the arrows to the first and last row show it; the held-down check counts the inset.
  - Canvas: "Table: filled icons" now has rows with tones; new entry "Table: the rows' inset" (a long table at its start and its end).
  - Remote run 20261222-150455-b581 started: type check, unit tests, pictures before and after, the tables, lists, table-columns and assistive behaviour parts.
- 2026-12-22T15:11Z The owner approved the Files design (T484, iteration 4), 2026-12-22T15:10Z: "Ok yeah that's pretty good. At least good enough to implement a first version. The rest will be UI tweaks later."
  - So for the base table: the inset is 8 pt; the icon tone by row and the filled icon stand; the 26 pt rows and the bounce stay Files' own settings. Whether bounce becomes the base's default still waits on the nested-scroll measurement.
- 2026-12-22T15:12Z The Files agent reports the owner approved iteration 4 (2026-12-22T15:10Z): an 8 pt inset in the base table, accent folders, neutral files, filled icons. The base uses 8 pt.
- 2026-12-22T15:16Z Remote run 20261222-150455-b581 (b8fbef7e):
  - type check and the components' unit tests pass;
  - behaviour parts tables, lists, table-columns: every check passes (188), the 6 new inset checks among them, each reading 8.0 pt;
  - assistive.tree.tables fails as expected: the stored tree lists one row fewer in view now that the rows start 8 pt lower; re-recording it next;
  - pictures: 630 before, 638 after; changed are the 9 table entries of the components (both scales), 35 prototypes pictures (the Files windows and the desktops that show them), and the code examples' Table page; nothing else;
  - checks.mjs at scale 2 failed on the new entry only: a filled icon (and an outline one on the accent) counted in the row's text band. Fixed in the check (1b9aa137): a table row's leading icon is left out as a list row's is.
  - Next run 20261222-151633-38e1: the workflow's whole pictures stage, the tables tree re-recorded, and the nested scrolling measurement the coordinator asked for.
- 2026-12-22T15:18Z asked: The table's text: which white (and black)? You approved the Files preview, where the table's text is pure white in dark and pure black in light (100%). The component library has one primary text color, at 90%: the sidebar's rows, titles and labels all use it. It was set when you asked for white and black sidebar rows instead of grays. So in a Files window the table would be the one place a little brighter than the sidebar next to it. The base table is being built with the library's primary for now; your answer flips one value. (1: The table uses the library's primary text color, like the sidebar (90%); 2: Make the library's primary text pure black and white everywhere (100%), tables included; 3: Only the table's text is pure black and white)
- 2026-12-22T15:23Z Run 20261222-151633-38e1 (1b9aa137):
  - the tables tree re-recorded: one row fewer in view in each table under the 8 pt inset, and the last rows' visibility states; assistive passes with it (committed 24483282);
  - the workflow's pictures stage still failed on the new entry: an outline folder on a selected row's rounded corner was not found as an icon (the corner's ground read as ink). The check now looks for a table row's icon 6 pt in;
  - a first nested scrolling probe: over a short table with bounce on, two fingers stretch the table (52 pt) and the page does not move. Rerunning with a control (bounce off) and a check that the page scrolls at all.
  - Final proof run 20261222-152337-5eb6 started.
- 2026-12-22T15:30Z Final remote proof, run 20261222-152337-5eb6 (24483282), passed:
  - type check; the components' 62 unit tests;
  - the workflow's whole pictures stage (snapshots.sh): every check passes; 182 pictures at each scale, 234 prototypes, 32 of the Tasks app at each scale, 40 code examples;
  - assistive: the tables tree passes; the controls tree (no table in it) failed once on visibility states of its output lines, where it had passed in the two runs before on the same tree: not from this change, to watch in the workflow run.
  - One workflow run started by hand (arm64): https://github.com/rougeos/rouge/actions/runs/51096458417 .
- 2026-12-22T15:31Z The coordinator looked at the agent's pictures (remote run 20261222-152337-5eb6): the filled icons with a tone by row in the four selection looks, light and dark; the inset at a table's start and end; kit's Files prototype in dark with primary text. They are as asked. One thing made exact: on a gray selection an icon keeps its own tone, on the accent it takes the accent's ink, on the tint it becomes primary; the note and a check are to say so.
- 2026-12-22T15:34Z The nested-scroll fact, measured by the agent (remote run 20261222-153033-09b1): a table that fits, with bounce on, inside a scrolling page takes the whole trackpad gesture (the page moves 0 pt, the table stretches 21 pt); without bounce the same gesture scrolls the page. So bounce stays off by default in the base table, and an app whose table fills its window turns it on, as Files does.
- 2026-12-22T15:35Z Nested scroll, measured (remote 20261222-153033-09b1): a short table in a 500 pt page; two fingers over it toward the end. With shouldBounce the table stretched 21 pt and the page did not move; without it the page scrolled 120 pt. A mouse wheel scrolls the page either way.
  - The default stays off (coordinator); the measurement is in the prop's doc (44596fb4).
- 2026-12-22T15:45Z answered: Does macOS use pure black white?
- 2026-12-22T15:46Z The owner asked in the answer field, 2026-12-22T15:45Z: "Does macOS use pure black white?"
  - The coordinator's answer: no. macOS's standard text color (the system's label color, which a Finder list's file names use) is black at 85% in light and white at 85% in dark; its secondary is at about 50% and 55%. These are the system colors' published values, not measured today.
  - Ours: primary at 90%, so already a little stronger than macOS's; secondary at 58%.
  - The question is asked again with this in it.
- 2026-12-22T15:46Z asked: The table's text: which white (and black)? You asked: "Does macOS use pure black white?" No. macOS's standard text color, the one a Finder list's file names use, is black at 85% in light and white at 85% in dark (the system's published values; not measured today). Our library's primary text is at 90%, so it is already a little stronger than macOS's. The sidebar's rows, titles and labels use it. The Files preview you approved drew the table's text pure (100%). The base table is built with the library's primary (90%) for now; your answer flips one value. (1: The table uses the library's primary text color, like the sidebar (90%; macOS is at 85%); 2: Make the library's primary text pure black and white everywhere (100%), tables included; 3: Only the table's text is pure black and white)
- 2026-12-22T15:47Z answered: option 1 (The table uses the library's primary text color, like the sidebar (90%; macOS is at 85%))
- 2026-12-22T15:48Z The owner answered, 2026-12-22T15:47Z: option 1, the table uses the library's primary text color, like the sidebar (90%). Nothing to flip: the base table is already built with it.
  - Measured afterwards on the macOS test VM, through the system's public color interface, both appearances:
  - label and control text (what a table's cells and a sidebar's rows use): black at 85% in light, white at 85% in dark;
  - secondary label: 50% in light, 55% in dark; tertiary: 26% and 25%;
  - the text color of text a person edits (a text field's or a text view's own text): pure black and pure white.
  - So the 85% told to the owner holds for tables and labels; the one place macOS is pure is edited text.
- 2026-12-22T16:12Z The tables tree, recorded again (c58dcd06):
  - cause of the split: assistive.py run on its own in a scale-2 session, whose output is 960 by 540 pt, smaller than the test windows; the rows it cuts off read as not showing. behaviour.sh's session is at scale 1, as the workflow's;
  - tables.txt is now recorded through behaviour.sh: against main only one row fewer in view in each 300 pt table; the wide table is as on main;
  - three passes of the tables, lists, table-columns and assistive parts, 189 PASS 0 FAIL each (remote 20261222-155051-977a);
  - assistive.py now refuses a session not at scale 1, and its doc and the rune README say the trees are recorded through behaviour.sh.
  - Workflow run 51096458417: behaviour-4 failed on assistive.tree.tables as predicted (the earlier recording). Final proof of c58dcd06: remote 20261222-161231-bcaa.
- 2026-12-22T16:22Z Run 51096458417 (24483282), read by the coordinator: two red jobs.
  - behaviour-4: assistive.tree.tables, as predicted (recorded at the wrong scale).
  - behaviour-3: files.secondary-columns, NOT predicted. My fault: I did not run the prototypes' behaviour part before the push. The check held the old T191 rule (other columns lighter than the name), which the owner's T523 word ends.
  - Fixed (642537f5): the check is now files.primary-columns: every column equal to the name within 4%, the name within 10% of the primary token over the row's ground, at rest and selected, light and dark. The old rule is seen failing on the new tree in that run (every column 214, dark, at rest).
  - Searched the checks, pictures and docs for the old rule (the tone, secondary columns, T191's lighter ink): nothing else holds it.
  - Cause of the assistive split, proven (remote 20261222-161231-bcaa): on its own at scale 1 both trees pass; at scale 2 the check now refuses with its reason.
  - Main merged (995462e4). Full proof, behaviour-3 and -4 whole, three assistive passes, pictures, type check: remote 20261222-162227-cd1c.
- 2026-12-22T16:55Z Proof at 995462e4 (main merged), remote 20261222-162227-cd1c, passed. No FAIL or UNJUDGED line anywhere:
  - type check;
  - behaviour-3 whole: 584 PASS, 3 KNOWN. files.primary-columns: every column equal to the name, and within 1 of the token;
  - behaviour-4 whole: 457 PASS;
  - assistive through behaviour.sh three times: 5 PASS each;
  - pictures: every check passes, table-icon-ink 36 PASS; 182+182 components, 234 prototypes, 32+32 Tasks, 40 examples.
  - Sent to the coordinator for landing on run 51096458417 plus this proof.
- 2026-12-22T16:56Z Landed on main as 8197b0d9 with T521: every cell in the primary ink, TableColumn.tone removed, iconTone, the 8 pt inset. The apps coordinator and the Files agent are told.
- 2026-12-22T16:57Z Landed by the coordinator as 8197b0d9 (with T521). My work on it is finished. Two lessons, mine:
  - run every behaviour part that a change of a shared component can reach (here the prototypes') before the one push;
  - record a stored tree the way the workflow reads it.
- 2026-12-22T18:16Z checked: Apply the agreed text contrast and a small vertical inset to the base Table, preserving selection readability in both appearances.
- 2026-12-22T18:16Z checked: Coordinate the final values with Files T484 and check alignment, scrolling and row hit testing.
- 2026-12-22T18:16Z done

## Result

The base Table's content text is primary (the owner: "Let's have the table content text be white, not grey (change base component).") and its rows have the vertical inset the owner asked for, in both appearances.

The values were settled with the Files window's round, which the owner closed with: "Ok yeah that's pretty good. At least good enough to implement a first version. The rest will be UI tweaks later."

Main's run 51129720537 on bacd3199, read by the coordinator: every job green on both architectures; 717 picture lines, 252 conformance lines and the four behaviour shards pass with nothing failing; the only unjudged lines are the parts that run under our compositor on x86_64, which never gets one there (kit/docs/ci.md).
