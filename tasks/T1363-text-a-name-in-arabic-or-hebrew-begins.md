---
id: T1363
title: Text: a name in Arabic or Hebrew begins beside its icon, not at the far end of its row
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T10:02Z
parent: T251
---

## Goal

In Files, a name that begins in Arabic or Hebrew stands at the far right of the Name column, away from its icon. Seen by the OS side in a picture from the test PC; the apps side confirmed that Files gives every row the same column.

In an interface that reads from left to right, a name begins beside its icon. Only its letters run from right to left.

So the edge a text stands at comes from the interface, not from the text's first letter. The rule belongs in the framework: every label, row, button and title has it, not only the table of Files.

## Done when

- [ ] Which layer chooses the edge, and what each kind of text does today: a label, a table's cell, a title that is cut, a text field, a text of several lines
- [ ] A name in Arabic or Hebrew begins beside its icon, whole and cut, in a table, a list, a menu, a button and a window's title; the order of its letters is as before
- [ ] Text fields and texts of several lines keep what they do today, or the change is argued and shown to the coordinator first
- [ ] Selection, copying and the screen reader still have the name's own characters
- [ ] A check in pictures that fails without the change; pictures looked at by the coordinator

## Log

- 2026-12-24T09:30Z started
- 2026-12-24T09:32Z Findings: the renderer chooses the edge (start anchors by the text's own base direction when no El::dir); our side cannot say otherwise without changing letter order or which end is cut. Sent to kit-coordinator; waiting for the word on a renderer change.
- 2026-12-24T09:33Z Coordinator accepts a renderer patch as default (one unwrapped line, no El::dir, right to left, fits: stands by the interface; Start and End). Building it as a proposed patch.
- 2026-12-24T09:38Z Patch, pictures check and Rust cases committed on kit/t1363-text-edge (9f90c31c0); hosted job gh-51557368343 builds without and with the patch.
- 2026-12-24T10:02Z kit/t1363-text-edge at 6fd897489, ready for the coordinator.
  - Without the patch (job gh-51557368343): text-edge 13 FAIL, 6 PASS; the backend's new tests 1 failed, 2 passed.
  - With it: the backend's tests 70 passed; text-edge 19 PASS, 0 FAIL (job gh-51560299759).
  - Waiting on: the patch on the fork, the pin, and a kit run (macOS).
