---
id: T521
title: Filled icons in the table content list for Files
status: done
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T18:16Z
parent: T484
---

## Goal

The owner requested filled icons in the main Files content list in T484. Tables currently only accept outline icons.

Support the filled variant for a column without changing existing rows or the sidebar.

## Done when

- [x] Files can choose a filled glyph in the name column, and existing table columns retain their defaults.

## Log

- 2026-12-22T14:46Z started
- 2026-12-22T14:46Z Taken by the kit coordinator on the apps' coordinator's request (the owner asked for filled icons in the Files content list in T484's round).
  - The interface, decided: TableColumn gains isIconFilled (a column's icons drawn as their filled twins; a glyph without one keeps its outline; default as today). The same name Button uses; a column's choice, not a row's.
  - Given to an agent on kit/t521-table-filled-icon, with a canvas entry and its picture. The Files design branch may use the same name for its preview meanwhile. It lands through kit's checks, one arm64 run, proven on the remote machine first (runners are short today).
- 2026-12-22T14:49Z Added isIconFilled to TableColumn, a canvas entry "Table: filled icons" and the docs (changes.md, design/components.md).
  - The icon element takes filled as a constant of the row's template; false sends nothing on the wire, so tables without it are unchanged.
  - Commit a736918a on kit/t521-table-filled-icon, pushed with [skip ci]. Checks on the remote machine next.
- 2026-12-22T14:50Z Remote run 20261222-145047-5bf4 started: type check, the components' unit tests, and every components, prototypes and examples picture rendered before and after the change, compared by hash.
- 2026-12-22T14:53Z First remote run failed on my script (an output folder not made), not on the change; type check and the components' unit tests passed there. Second run 20261222-145315-bc37 started.
- 2026-12-22T15:01Z Remote run 20261222-145315-bc37 passed (a736918a):
  - type check and the components' 62 unit tests pass;
  - pictures before and after the change, components at scale 1 and 2, prototypes and code examples at scale 2: 630 before, 634 after; every one of the 630 byte-identical, the 4 new ones the new entry's (light, dark, two scales);
  - looked at the entry at scale 1, dark: the filled glyphs sit in the outline's place and size and take the selection's ink (accent ink on the accent, primary on the tint, secondary on the gray); the spreadsheet, image and audio files keep their outlines.
  - checks.mjs passes at scale 1 and reports a failure at scale 2, not yet read; rerun next with its failure lines.
- 2026-12-22T15:30Z Landed together with T523 on the same branch; one workflow run for both: https://github.com/rougeos/rouge/actions/runs/51096458417 (arm64). The row check now leaves a table row's leading icon out of the text band, as a list row's.
- 2026-12-22T15:35Z The coordinator's remarks (#2230), commit 44596fb4 [skip ci]:
  - the rule for a selected row's icon written down exactly (entry note, prop doc, changes.md, components.md): on the accent its ink, on the tint the primary ink, on a gray fill its own tone;
  - a picture check of the three, test/table-icon-ink.mjs, in the pictures stage;
  - changes.md says both props are opt-in.
  - Proof on the remote machine: run 20261222-153513-0ece.
- 2026-12-22T16:15Z Run 51096458417 on 24483282 read by the coordinator: arm64 green but two jobs. behaviour-4: the stored assistive tree of the tables, as the agent predicted. behaviour-3, not predicted: the four files.secondary-columns lines, a check that still holds the older rule (other columns lighter than the name) which the owner's later word on the table's text replaced; the prototypes' part had not been run before the push.
  - Ruling: the check is brought to the new rule (every column primary, the old expectation seen to fail), anything else holding the old rule is found and fixed, and the landing is on this run plus remote proof of behaviour-3 and behaviour-4 whole at the merged head. Anything else red there means a second run.
- 2026-12-22T16:55Z Proof at 995462e4, remote 20261222-162227-cd1c: everything green (see T523's log). Ready for the coordinator to land.
- 2026-12-22T16:56Z Landed on main as 8197b0d9, with T523, on run 51096458417 (red only on two checks that held the old rule) plus remote proof 162227-cd1c of the fixed checks: behaviour-3 whole 584 PASS, behaviour-4 whole 457 PASS, assistive three passes, pictures and table-icon-ink 36 PASS, nothing failed or unjudged. The proven head was merged with main from before the pin moved to l; main's next run covers the combination.
- 2026-12-22T16:57Z Landed by the coordinator as 8197b0d9 (with T523), on run 51096458417 and the remote proof 20261222-162227-cd1c. My work on it is finished.
- 2026-12-22T18:16Z checked: Files can choose a filled glyph in the name column, and existing table columns retain their defaults.
- 2026-12-22T18:16Z done

## Result

A table column can show a filled glyph, and Files uses it for its name column; the other columns keep their defaults.

Main's run 51129720537 on bacd3199, read by the coordinator: every job green on both architectures; 717 picture lines, 252 conformance lines and the four behaviour shards pass with nothing failing; the only unjudged lines are the parts that run under our compositor on x86_64, which never gets one there (kit/docs/ci.md).
