---
id: T861
title: Text — Keep both ends of long filenames visible
status: in-progress
owner: t131-emoji
area: kit
created: 2026-12-23
updated: 2026-12-23T15:34Z
parent: T855
---

## Goal

At 680 × 360 the Files Name column renders two PDF revisions and another document as three identical lines. Kind is File in each case. Large Icons also loses the extension. Selection does not reveal it.

Can the shared text or table control preserve the end as well as the beginning of a long name, with the full name accessible? Files needs this for List, Large Icons and dialogs. Keep the exact file identity separate from the display text.

## Done when

- [ ] Name the supported control or deliver a shared option, including narrow bounds, Unicode and the complete accessible label.
- [ ] Compare names differing at the revision and extension at Files minimum size in both themes.

## Log

- 2026-12-23T14:26Z assigned: t317-spell
- 2026-12-23T14:26Z The coordinator's design. As on a Mac, a file's name that does not fit is cut in the middle, so that its end (the revision, the extension) stays: "North coast surv...rev 2.pdf".
  - A text utility beside today's two ways to cut, usable in a table's cell, a list's row and a dialog, one line only. It cuts between whole letters, never inside an emoji or an accented letter, and right-to-left names are measured too.
  - The whole name stays the accessible label, and the tooltip shows it when it is cut. Two lines under a large icon are the second step: first line whole, second cut in the middle.
  - It is measured in a table of 10,000 rows: only the visible rows pay.
- 2026-12-23T14:51Z started
- 2026-12-23T14:51Z Where the cut is made: it belongs in our code, no change to the renderer's fork is needed for it. Read in the source at main's pin, nothing drawn yet.
  - Today's two ways to cut are made by the renderer; our code only names the mode. The renderer already has a third, in the middle of one line: between whole letters, the whole text kept for the accessible name and for copying.
  - Plan: a utility `truncate-middle` beside `truncate` and `truncate-fade`. Two lines under a large icon can follow with `line-clamp-2 truncate-middle`, which the renderer also has.
  - Open: the tooltip that shows the whole name only when it is cut. Nothing tells our Tooltip that a text is cut today; checking whether our backend can ask the renderer.
  - Work is on the branch kit/t861-middle, from main.
- 2026-12-23T14:52Z assigned: t131-emoji
- 2026-12-23T14:57Z The cut in the middle is written and pushed (kit/t861-middle, 0e4e24c2f, [skip ci]); a first compile and its checks run on the build machine.
  - The utility `truncate-middle`, `cut: "middle"` on a table's column, `titleCut="middle"` on a list, and `line-clamp-2 truncate-middle` for two lines under a large icon.
  - The check draws every cut that could have been made as plain text and asks that the renderer's cut is the longest that fits: file names, joined emoji and accents, a Hebrew name, light and dark.
  - A dialog needs no option of its own: its title is a fixed phrase, and the file's name goes in the description, which wraps (the owner's rule of 2026-12-21).
  - The tooltip for a name that is cut is the next piece. The renderer knows which texts are cut; how our side asks it is not settled yet.
- 2026-12-23T14:59Z The hosted run is started by hand on kit/t861-middle at 0e4e24c2f: the first compile of the cut, and every check.
  - The build machine has a long line (11 jobs before mine), so it is not the first compile after all. My job there stays in the line for the measurement in 10,000 rows.
  - The tooltip needs no patch of the renderer: a handler can read which texts of the last frame are cut. Read in the source, not tried yet; it is being written.
- 2026-12-23T15:05Z The tooltip is written and committed locally; it is pushed when the hosted run of the cut has ended.
  - `CutTextTooltip` goes around a table, a list or a grid and shows the whole of the cut name the pointer rests on. A table's column with `cut: "middle"` and a list with `titleCut="middle"` have it by themselves.
  - The renderer is asked only once the pointer has rested, so nothing is paid while it moves.
  - Checked so far: types, and the unit tests of the packages. The Rust side is not compiled yet, and no tooltip has been seen on a screen.
  - Next on the build machine: the tooltip with a real pointer, and Files itself at 680 × 360 with two revisions and two extensions, light and dark, as today and with the cut.
- 2026-12-23T15:23Z Measured in 10,000 rows: a name cut in the middle costs what one cut at the end costs.
  - Processor time per frame while the table scrolls, 9 rounds: middle 2.90 ms, end 2.62 ms at scale 1; middle 2.54 ms, end 2.61 ms at scale 2. A table of 200 rows is the same (2.64 and 2.74), so only the rows in view pay.
  - The first compile passes, and the two style resolvers agree on all 777 class lists.
  - My new check stopped early, through two faults of its own: it looked for elements the inspect tree does not hold. So whether the cut falls where it should is not confirmed yet. Fixed in cd0c21456, not run yet. The hosted run under way (0e4e24c2f) will show that one part as failed.
  - The tooltip is pushed on a branch of its own (kit/t861-tooltip, d708df30a), so that the cut can land first.
  - The build machine has no room for a new job at the moment (14 GB free, 15 needed).
- 2026-12-23T15:34Z The hosted run of the cut (0e4e24c2f) is green but for my new check, which had two faults of its own. Its pictures are the first look at the cut.
  - One line is right in light and dark: "North coast…rev 1.pdf" beside "North coast…rev 2.pdf", emoji and accents whole, a Hebrew name cut at the right place.
  - Two lines were not the design: one revision had its ellipsis on the second line, the other at the end of the first. Now the first line stays whole and the second is cut, the last ten letters kept. Not compiled yet, and the check now asks for that shape.
  - By the coordinator's word, the cut and the tooltip go on one hosted run, on kit/t861-tooltip, and land together if it is green. First the corrected check runs in a local Linux machine with that run's module, so that its next mistake is not found by a run.
