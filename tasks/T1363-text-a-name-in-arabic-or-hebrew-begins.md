---
id: T1363
title: Text: a name in Arabic or Hebrew begins beside its icon, not at the far end of its row
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T18:27Z
parent: T251
---

## Goal

In Files, a name that begins in Arabic or Hebrew stands at the far right of the Name column, away from its icon. Seen by the OS side in a picture from the test PC; the apps side confirmed that Files gives every row the same column.

In an interface that reads from left to right, a name begins beside its icon. Only its letters run from right to left.

So the edge a text stands at comes from the interface, not from the text's first letter. The rule belongs in the framework: every label, row, button and title has it, not only the table of Files.

## Done when

- [x] Which layer chooses the edge, and what each kind of text does today: a label, a table's cell, a title that is cut, a text field, a text of several lines
- [x] A name in Arabic or Hebrew begins beside its icon, whole and cut, in a table, a list, a menu, a button and a window's title; the order of its letters is as before
- [x] Text fields and texts of several lines keep what they do today, or the change is argued and shown to the coordinator first
- [x] Selection, copying and the screen reader still have the name's own characters
- [x] A check in pictures that fails without the change; pictures looked at by the coordinator

## Log

- 2026-12-24T09:30Z started
- 2026-12-24T09:32Z Findings: the renderer chooses the edge (start anchors by the text's own base direction when no El::dir); our side cannot say otherwise without changing letter order or which end is cut. Sent to kit-coordinator; waiting for the word on a renderer change.
- 2026-12-24T09:33Z Coordinator accepts a renderer patch as default (one unwrapped line, no El::dir, right to left, fits: stands by the interface; Start and End). Building it as a proposed patch.
- 2026-12-24T09:38Z Patch, pictures check and Rust cases committed on kit/t1363-text-edge (9f90c31c0); hosted job gh-51557368343 builds without and with the patch.
- 2026-12-24T10:02Z kit/t1363-text-edge at 6fd897489, ready for the coordinator.
  - Without the patch (job gh-51557368343): text-edge 13 FAIL, 6 PASS; the backend's new tests 1 failed, 2 passed.
  - With it: the backend's tests 70 passed; text-edge 19 PASS, 0 FAIL (job gh-51560299759).
  - Waiting on: the patch on the fork, the pin, and a kit run (macOS).
- 2026-12-24T10:09Z checked: Which layer chooses the edge, and what each kind of text does today: a label, a table's cell, a title that is cut, a text field, a text of several lines
- 2026-12-24T10:09Z Read and taken into the eleventh build (kit/joint-k0), with the renderer's pin of 2026-12-24, the fourth, which has the change.
  - The coordinator looked at the pictures before and after: names in Hebrew and Arabic, and one with Latin letters and a number in it, begin at the left in a list and in a table; fields, wrapped text and centered text stand where they did.
- 2026-12-24T18:27Z checked: A name in Arabic or Hebrew begins beside its icon, whole and cut, in a table, a list, a menu, a button and a window's title; the order of its letters is as before
- 2026-12-24T18:27Z checked: Text fields and texts of several lines keep what they do today, or the change is argued and shown to the coordinator first
- 2026-12-24T18:27Z checked: Selection, copying and the screen reader still have the name's own characters
- 2026-12-24T18:27Z checked: A check in pictures that fails without the change; pictures looked at by the coordinator
- 2026-12-24T18:27Z done

## Result

On main in 44276cf37, with the renderer's patch in the pin of the same landing: one line of text that runs from right to left starts where the interface starts; kit run 51562471688 and desktop run 51562476324, both processors and macOS, and kit run 51640088752 on the tree that landed, read job by job. The coordinator has looked at the pictures before and after.
Seen in pictures: rows of tables and lists, tiles, labels, whole and cut. A menu, a button and a window's title draw their text the same way and were judged by reading, not by a picture.
