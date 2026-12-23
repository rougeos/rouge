---
id: T873
title: Text fields: where the caret is, and an insert at the caret
status: queued
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T15:05Z
---

## Goal

An app can place something at a text field's caret, and insert text there as typing would.

Smallest example: `native.caretRect(input)` gives the caret's rectangle in the window, and `native.insertText(input, "👍")` inserts at the caret.

Blocks: the emoji picker (T616) inside our own app's window. Its canvas entry stands a hidden copy of the text in for the caret, and adds the emoji at the end of the text.

It does not block the system's picker: there, both come through the compositor (T332).

Close to T791, which saves and gives back a note's selection. Worth one design for the two.

Found in T616, `kit/docs/proposals/emoji-picker.md`, section 8.

## Done when

- [ ] An app can read the caret's rectangle in the window, for a text field and a text area, scrolled and wrapped text included
- [ ] An app can insert text at the caret: it replaces the selection, is one undo step, and tells the app of the change as typing does
- [ ] Behaviour checks cover both, and kit/docs/changes.md says so

## Log

- 2026-12-23T15:05Z The interface, agreed with T791's agent, who writes the first part. From reading code; nothing is tried yet.
  - native.caret(input) gives { start, end, rect }, or null for what is not a text field, is not drawn yet, or is secure. One request; there is no separate caretRect.
  - start and end are offsets into the text as JavaScript counts them, the shape initialSelection takes. A bare caret has both equal. A field without the keyboard answers with the selection it had.
  - rect is where the caret is drawn, in the window, as native.rect gives an element's place. With a selection it is the end that moves with Shift and an arrow. A caret scrolled out of view keeps its true place, and the caller compares it with the field's.
  - onSelectionChange({ start, end }) tells an app as the caret moves, at most once a frame. A secure field sends none, since it would tell a password's length.
  - native.insertText(input, text) replaces the selection or inserts at the caret, and leaves the caret after the text. It is one undo step of its own.
  - The app hears the insert as typing: onChangeText first, then onSelectionChange, in the same frame. Autocorrect does not run on it. A disabled or read-only field ignores it. It travels with the commit, as native.focus does.
  - Who: T791 writes start, end and onSelectionChange on kit/t791-caret. T873 adds rect and insertText on top, once a run of that branch is green.
