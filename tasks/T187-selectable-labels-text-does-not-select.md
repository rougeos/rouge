---
id: T187
title: Selectable labels: text does not select under the pointer in a headless session
status: done
owner: t642-table-pictures
area: kit
created: 2026-12-18
updated: 2026-12-23T22:44Z
---

## Goal

Found during T181 (2026-12-18): a label with selectable text (the select-text class) at 13 pt showed no selection in a headless session under a slow pointer drag or a double click, so its highlight could not be measured.

Either selectable labels do not select under the pointer, or the test's synthetic pointer does not reach them.

By the code, a label's highlight is the whole line box (18 pt at 13 pt text) while a field's is now the caret's height (16 pt): the owner should see both side by side once a label can be selected.

## Done when

- [x] Said which it is, with evidence: a bug in selectable labels or in the test input; fixed
- [x] A check that a drag and a double click select text in a selectable label; a picture of a label's selection beside a field's at the same size, with both heights

## Log

- 2026-12-18T09:51Z assigned: kit coordinator
- 2026-12-23T19:36Z assigned: t642-table-pictures
- 2026-12-23T19:36Z started
- 2026-12-23T19:36Z assigned: t642-table-pictures
- 2026-12-23T19:38Z Taken from the table of old tasks. A small app is written: selectable text on one line, over three lines, with a bold run, and in a row that is pressed, beside a field at the same size.
  - A hosted job drags and double-clicks in each on today's main, and copies what is selected into a field (gh-51421056034).
- 2026-12-23T19:41Z First answer from today's main (gh-51421056034): the test's pointer reaches a label, and the label selects.
  - A slow drag and a double click both work on one line, over a wrapped paragraph, across a bold run and in a row that is pressed: what is copied and pasted into a field is the right words.
  - Text without select-text copies nothing, as it should.
  - But the picture shows no highlight. That picture is the renderer's own snapshot, which may draw a field's highlight only. A second job looks at the screen itself, at both scales, light and dark (gh-51421686949).
- 2026-12-23T19:49Z Said: neither the pointer nor the selecting was at fault, the highlight's color was. The renderer's own is white at 20 %: not to be seen on a light surface, gray on a dark one. A label selected and copied all the time.
  - Repaired on kit/t187-label-selection: selectable text takes the design's selection color, as the fields do, and selection:bg-* on the text still wins.
  - The check drags and double-clicks in four kinds of label, light and dark, reads the highlight from the screen, and compares it with the same word selected in a field. A hosted job builds and runs it, with the caret and inline text parts (gh-51422682034).
- 2026-12-23T19:57Z Repaired and checked on kit/t187-label-selection, head 035ec77fc2 (job gh-51422682034, hosted, arm64: 177 checks pass, 0 fail, with the core's tests for the color).
  - What it was: selecting worked all along, with a drag and with a double click. The highlight was the renderer's own faint white, which cannot be seen on a light surface and is gray on a dark one.
  - Now it has the color of a field's selection, in light and dark.
  - Both heights at the same text size: 16 points in a label, 16 points in a field.
  - Pictures read: the word in the label and in the field, light; the label and the wrapped paragraph, dark.
  - Not checked: x86_64, macOS, a finger's selection.
- 2026-12-23T19:57Z checked: Said which it is, with evidence: a bug in selectable labels or in the test input; fixed
- 2026-12-23T19:57Z checked: A check that a drag and a double click select text in a selectable label; a picture of a label's selection beside a field's at the same size, with both heights
- 2026-12-23T21:45Z blocked: Finished and reported; the branch is in the joint tree (kit/joint-e0, 0658efee2). Waits for that tree to land on main, which is the coordinator's.
- 2026-12-23T22:44Z done

## Result

On main in b138e1588: a selected label's highlight can be seen, 22 of 22 checks; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).
