---
id: T861
title: Text — Keep both ends of long filenames visible
status: done
owner: t131-emoji
area: kit
created: 2026-12-23
updated: 2026-12-23T18:31Z
parent: T855
---

## Goal

At 680 × 360 the Files Name column renders two PDF revisions and another document as three identical lines. Kind is File in each case. Large Icons also loses the extension. Selection does not reveal it.

Can the shared text or table control preserve the end as well as the beginning of a long name, with the full name accessible? Files needs this for List, Large Icons and dialogs. Keep the exact file identity separate from the display text.

## Done when

- [x] Name the supported control or deliver a shared option, including narrow bounds, Unicode and the complete accessible label.
- [x] Compare names differing at the revision and extension at Files minimum size in both themes.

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
- 2026-12-23T15:46Z Files at 680 × 360, with two revisions and two extensions of one long name: today three identical lines; with the cut each line can be told apart, in light and dark.
  - "North coast survey,…bor office rev 1.pdf", "…rev 2.pdf" and "…rev 2.txt". Drawn by Files itself with `cut: "middle"` on its Name column. That one line in Files is the apps area's to add; it is not on my branch.
  - The corrected check passes on the one-line cut: for four names (two revisions, emoji and accents, Hebrew), in both themes, the picture equals the longest text that fits, to the pixel.
  - The two-line form and the tooltip are compiled and checked now in a hosted job on kit/t861-tooltip (8624ac92a, main merged in). The full run follows if it holds.
- 2026-12-23T15:57Z The hosted job (8624ac92a) shows the tooltip working in the table and the list, light and dark; two of its checks failed, and both causes are known.
  - Tooltip: nothing before the delay, then the whole name; it stays while the pointer moves along the name, goes when it leaves, and never shows for a text that fits. Pictures looked at.
  - After a scroll under a still pointer the check found no tooltip: it scrolled 300 pt, 12 and a half rows, so the pointer stood between two names. The check now scrolls whole rows (806724b88).
  - Two lines: "North coa… / rev 1.pdf" is drawn where "North coast / s… rev 1.pdf" fits. The renderer looks for the longest beginning by halving, and here a shorter one does not fit while a longer one does.
  - That needs a small patch of the renderer: 16 lines, on a branch of its own (kit/t861-two-lines, d2f222c3f), as a proposed patch with the strict check. A hosted job builds with it now.
  - It does not hold up the cut on one line and the tooltip: on kit/t861-tooltip two lines tell the revisions apart, and the documentation says how they are drawn.
- 2026-12-23T15:57Z The full hosted run is started on kit/t861-tooltip at 806724b88: the cut on one line and the tooltip together.
- 2026-12-23T16:06Z The hosted job with the proposed renderer patch passes (gh-51375273027, kit/t861-two-lines at d2f222c3f): two lines are now the design.
  - "North coast / s… rev 1.pdf" beside "North coast / s… rev 2.pdf": the first line is, to the pixel, the one drawn without the cut, in light and dark. Without the patch it was "North coa… / rev 1.pdf".
  - The tooltip after a scroll passes too: it shows the name now under the still pointer, in the table and the list.
  - The patch is built and drawn on arm64 Linux only. The renderer's own tests were not run, and `truncate-fade` is the only other part run with it.
  - The full run of the cut and the tooltip (806724b88) is still going.
- 2026-12-23T16:20Z Main (46d500b7d) is merged into both branches, for the renderer's next pin that takes the two-line patch.
  - kit/t861-two-lines is at 2a6d878bf, pushed. The file the patch changes is the same at the new pin as at the old one.
  - kit/t861-tooltip holds the same merge locally; it is pushed when its full run (on 806724b88) has ended.
  - Four conflicts, both sides kept in each. Types pass; the unit tests pass but for two that fail only on a Mac. The Rust side of the merge is compiled in a hosted job now (gh-51380217051), with the patch on the new pin.
- 2026-12-23T16:27Z checked: Compare names differing at the revision and extension at Files minimum size in both themes.
- 2026-12-23T16:27Z The full run of the cut and the tooltip is green (run 51375305570 on 806724b88: arm64 and macOS), and I have looked at its pictures.
  - One line, two lines and the tooltip, in light and dark: right. The macOS job builds and passes; the tooltip's own check runs on Linux only.
  - Since that run: main merged in, and one line of documentation. kit/t861-tooltip is now at d02091d4a, kit/t861-two-lines at c379603bc. The merge itself has had no full run; a hosted job compiles it now, with the two-line patch on the new pin.
  - Compared at Files' minimum size, 680 × 360, in both themes: done, the names are told apart with the cut. Files needs `cut: "middle"` on its Name column for it, which is the apps area's to add.
- 2026-12-23T16:28Z The merge with main compiles and passes, with the two-line patch on the renderer's new pin (hosted job gh-51380217051, kit/t861-two-lines at 2a6d878bf, arm64 Linux).
  - Protocol and style tests pass; the parts `truncate-middle` (its strict form), `truncate-fade` and `table-in-view` pass.
  - Only documentation changed after that commit. Both branches are ready: kit/t861-tooltip (d02091d4a) lands alone, kit/t861-two-lines (c379603bc) with the next pin.
- 2026-12-23T16:31Z Ready and waiting for the landing, by the coordinator's word: no more run of its own.
  - kit/t861-tooltip (d02091d4a) goes into the next joint tree, which has a full run with x86_64.
  - kit/t861-two-lines (now c379603bc, one word added to the patch guide's crate list) goes with the renderer's next pin.
- 2026-12-23T16:31Z Correction to the entry before: no word was added to the patch guide.
  - Its crate list already names `rune-dbus` since main's own pin move, which is merged into both branches.
  - kit/t861-two-lines is unchanged at c379603bc.
- 2026-12-23T16:44Z The two-line patch is on the renderer's fork, in the work branch for the next pin; the coordinator put it there.
  - When tonight's batch is on main and its commit is named, main is merged into kit/t861-two-lines, without touching the pin. Then one tree with all the patches gets one full run.
- 2026-12-23T16:55Z Tonight's main (829a6291c) is merged into both branches and pushed, for the coordinator's two joint trees.
  - kit/t861-tooltip is at 038aa4439 (the tree without a new renderer), kit/t861-two-lines at 367569a73 (the tree with the new one).
  - Types pass; the unit tests pass but for the two that fail only on a Mac. The Rust side of this merge is first compiled by the joint tree's run.
- 2026-12-23T18:08Z Landed on main in 171946f81's train. What the open items name is left.
- 2026-12-23T18:12Z In the joint tree's full run (51398035679, arm64), with the renderer's pin that has the two-line change, the check truncate-middle passes: 29 of 29 lines, 14 seconds. truncate-fade passes too.
- 2026-12-23T18:31Z checked: Name the supported control or deliver a shared option, including narrow bounds, Unicode and the complete accessible label.
- 2026-12-23T18:31Z done

## Result

On main (0cbea5168, 0520df03e): a long name is cut in its middle and shown whole when the pointer rests on it. Read in run 51398035679 on arm64 and macOS.
