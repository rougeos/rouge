---
id: T1677
title: Layout: a group of buttons that wraps inside a row that wraps gets its own line first
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T13:49Z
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
