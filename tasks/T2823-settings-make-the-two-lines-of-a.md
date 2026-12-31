---
id: T2823
title: Settings — Make the two lines of a settings row easier to distinguish
status: in-progress
owner: unassigned
area: kit
created: 2026-12-30
updated: 2026-12-31T00:12Z
waiting: the owner
parent: T497
preview: canvas kit/t2823-section-row: Settings rows, two lines; Settings rows, two lines: real pages
---

## Goal

The owner, 2026-12-30, in T497

“These two line setting rows are still not great, we need to tweak their design. Is the 2nd line already a smaller size?”

The Privacy page in Apps/Onboarding/Privacy on kit/t497-round5 uses SectionRow with a label, detail and a Switch. The label is 13 pt, the detail is 12 pt and both use 16 pt line spacing. One example is “Send error reports” with “Help the Rouge team find and fix errors.”

Please try a clearer distinction between the two lines in the shared control. This affects setup and Settings. Apps is shortening the location text independently in T497.

## Thread

- 2026-12-31T00:12Z agent, iteration 1: Four versions of the settings rows with two lines, side by side. Press Open Preview; the second tab shows them on real pages.
  - You asked if the second line is already smaller: yes, but only by one point (12 against 13), with no space between the two lines. So they read as one block.
  - A: the second line is clearly smaller (11), with a little space between the lines and around the row.
  - B: the first line is heavier.
  - C: the same sizes as today with more space, so pages get longer.
  - Your turn: A, B or C? I would take A: the difference shows, and pages stay almost as short as today.

## Done when

- [ ] Show a shared SectionRow with a short detail, a wrapped detail and a control. Check the design with the owner in the context of setup or Settings.
- [ ] Tell Apps which preview to use for T497 and T498. Check wrapping, larger text and both appearances before adoption.

## Log

- 2026-12-30T23:49Z started
- 2026-12-30T23:49Z Design piece taken by a delegated agent: branch kit/t2823-section-row from kit/joint-83; studying the row and its history.
- 2026-12-31T00:11Z preview: canvas kit/t2823-section-row: Settings rows, two lines; Settings rows, two lines: real pages
- 2026-12-31T00:11Z Three candidates are ready to look at on kit/t2823-section-row (nothing on main; the shared row looks as before without the preview's switch).
  - A: detail 11/14, 2 pt between the lines, row 48. B: label medium, detail 12/15, row 49. C: detail 12/15, 4 pt more above and below, row 53. Today is 44.
  - Why today reads as one block: the ink of the two lines is 3 to 5.5 pt apart, a wrapped detail's own lines 4 pt, and the sizes differ by 1 pt.
  - The delegated agent's lean is A. Already tried elsewhere: 1 pt more between the lines, a trial on T372 with no answer from the owner.
  - Checked: types, component tests, canvas tests, off-screen pictures of the focused canvas (light, dark, zoom, scroll). Not checked: a real window, the setup page in each candidate (its app is not on this branch).
- 2026-12-31T00:12Z Iteration 1 posted at c2b4210115, looked at by the coordinator at 100% beside the thread, both entries. The shared row on main is unchanged until the owner chooses.
  - With A, the size of the note under a panel (12) is decided too. T372's one point of space between the lines gives way to what is chosen here.
