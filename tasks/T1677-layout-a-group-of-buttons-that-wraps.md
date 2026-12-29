---
id: T1677
title: Layout: a group of buttons that wraps inside a row that wraps gets its own line first
status: in-progress
owner: t1677-wrap
area: kit
created: 2026-12-26
updated: 2026-12-29T04:25Z
parent: T1664
---

## Goal

A row of buttons that may wrap should break where its groups end.

A dialog's last row holds a second choice on the left, and Cancel with the default on the right (T1664). When the three do not fit on one line, Cancel and the default should move to a line of their own, and stack only when the two alone do not fit.

Our layout engine gives a box that may itself wrap about the width of its widest child when it stands in another box that wraps. So the pair stays on the first line and breaks there. Eighteen ways of writing it in classes did not change that.

Until then the pair does not wrap: labels that are too long together run past the edge.

## Done when

- [ ] The smallest example is a case of the renderer's or of ours, seen red before the repair
- [ ] A dialog whose Cancel and default do not fit beside the second choice puts the two on a line of their own; when the two alone do not fit, they stack
- [ ] No picture of the canvas changes that is not meant to

## Log

- 2026-12-26T14:36Z The smallest example, from T1664's trials (gh-51954418247).
  - A row 350 pt wide that wraps, with a gap of 8, holds a button of 208 pt and a box. The box wraps too, with a gap of 8, and holds buttons of 93 and 110 pt.
  - Expected: the box is 211 pt wide, does not fit beside the first button, and takes the second line with its two buttons side by side.
  - What happens: the box stays on the first line in the 134 pt that are left, and its two buttons stand one above the other.
  - Without its own wrap the box is measured right. So the width of a box that wraps, inside a row that wraps, is the thing to look at.
  - An older fault for the same task: a dialog whose Cancel and default button are together wider than the row runs past the panel's left edge (gh-51957234837).
- 2026-12-29T04:19Z assigned: t2330-app-icon
- 2026-12-29T04:19Z started
- 2026-12-29T04:24Z assigned: kit-coordinator
- 2026-12-29T04:24Z Waits for a fresh agent: what is known so far is written down, and the work goes on with one piece at a time.
- 2026-12-29T04:25Z assigned: t1677-wrap
