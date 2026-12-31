---
id: T2791
title: Renderer: a one-line field wider than its room keeps its caret in sight when its text ends at the right
status: done
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T23:24Z
parent: T497
---

## Goal

Setup's account step gets real password rows that look like the name rows (T497, T2787).

Today the renderer cuts off the start of a right-aligned line that is too long, and the caret goes out of sight. TextInput's row variant works around it by measuring the text, which a password never gives.

Repair it in the renderer, as a commit on our fork, together with the next move of the pin.

## Done when

- [x] A right-aligned one-line input whose text is wider than its room shows its start at rest and follows its caret while typed in
- [x] TextInput variant="row" takes a password, and its own measuring of the text is gone
- [x] Checked on both processors, with a password longer than the row

## Log

- 2026-12-30T13:56Z assigned: Kit agent (row field)
- 2026-12-30T13:56Z started
- 2026-12-30T14:01Z Fork commit bf341249 (tag pin-2026-12-30c, on 7070a906): a one-line field wider than its room starts at its start and fades at its end at rest. Kit on kit/t2791-row-field: the measuring is gone, PasswordInput takes variant="row". main's pin is not moved. Next: checks on hosted runners.
- 2026-12-30T14:02Z Check added (behaviour part row-field) at 7c88adf337. Running with and without the repair on hosted arm64 (gh-52765503721) and x86_64 (gh-52765520795); macOS module for the pictures: run 52765530331.
- 2026-12-30T14:25Z Renderer now at 831390ff29 (tag pin-2026-12-30d). First hosted arm64 run: caret and resting position right, the resting fade did not draw (a text input ignores truncate_fade), repaired in the fork. New runs: gh-52769576374 (arm64), gh-52769595819 (x86_64); module 52769605904.
- 2026-12-30T14:40Z checked: A right-aligned one-line input whose text is wider than its room shows its start at rest and follows its caret while typed in
- 2026-12-30T14:40Z checked: TextInput variant="row" takes a password, and its own measuring of the text is gone
- 2026-12-30T14:40Z checked: Checked on both processors, with a password longer than the row
- 2026-12-30T14:40Z Checked on arm64 (gh-52769576374) and x86_64 (gh-52769595819): 13 of 13 pass with the renderer change, 9 of 13 fail without it; the left-aligned field draws the same pixels both ways. Pictures light and dark made off screen. Kit head 85baf2f36e on kit/t2791-row-field, fork patched-2026-12-30d at 831390ff29. Not landed; main's pin not moved.
- 2026-12-30T14:40Z Read by the coordinator at 85baf2f36e, with its picture: accepted for desktop 82. It goes in with the document editor (T791), whose renderer revision it builds on.
- 2026-12-30T15:41Z assigned: kit-coordinator
- 2026-12-30T15:41Z Finished and accepted; joined into the branch of the desktop's 82nd build (771f99a111). Nobody works on it now: it waits for that build's full run.
- 2026-12-30T23:24Z done

## Result

On main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build.
