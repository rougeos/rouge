---
id: T873
title: Text fields: where the caret is, and an insert at the caret
status: done
owner: t616-emoji-picker
area: kit
created: 2026-12-23
updated: 2026-12-23T18:08Z
---

## Goal

An app can place something at a text field's caret, and insert text there as typing would.

Smallest example: `native.caretRect(input)` gives the caret's rectangle in the window, and `native.insertText(input, "👍")` inserts at the caret.

Blocks: the emoji picker (T616) inside our own app's window. Its canvas entry stands a hidden copy of the text in for the caret, and adds the emoji at the end of the text.

It does not block the system's picker: there, both come through the compositor (T332).

Close to T791, which saves and gives back a note's selection. Worth one design for the two.

Found in T616, `kit/docs/proposals/emoji-picker.md`, section 8.

## Done when

- [x] An app can read the caret's rectangle in the window, for a text field and a text area, scrolled and wrapped text included
- [x] An app can insert text at the caret: it replaces the selection, is one undo step, and tells the app of the change as typing does
- [x] Behaviour checks cover both, and kit/docs/changes.md says so

## Log

- 2026-12-23T15:05Z The interface, agreed with T791's agent, who writes the first part. From reading code; nothing is tried yet.
  - native.caret(input) gives { start, end, rect }, or null for what is not a text field, is not drawn yet, or is secure. One request; there is no separate caretRect.
  - start and end are offsets into the text as JavaScript counts them, the shape initialSelection takes. A bare caret has both equal. A field without the keyboard answers with the selection it had.
  - rect is where the caret is drawn, in the window, as native.rect gives an element's place. With a selection it is the end that moves with Shift and an arrow. A caret scrolled out of view keeps its true place, and the caller compares it with the field's.
  - onSelectionChange({ start, end }) tells an app as the caret moves, at most once a frame. A secure field sends none, since it would tell a password's length.
  - native.insertText(input, text) replaces the selection or inserts at the caret, and leaves the caret after the text. It is one undo step of its own.
  - The app hears the insert as typing: onChangeText first, then onSelectionChange, in the same frame. Autocorrect does not run on it. A disabled or read-only field ignores it. It travels with the commit, as native.focus does.
  - Who: T791 writes start, end and onSelectionChange on kit/t791-caret. T873 adds rect and insertText on top, once a run of that branch is green.
- 2026-12-23T15:43Z started
- 2026-12-23T15:43Z Written on top of T791's branch, committed on the Mac and not pushed. Nothing is compiled or run yet.
  - The place is the renderer's own answer for a field's caret, with the keyboard or without. No change to the renderer.
  - It is taken after each drawn frame. Asked from onSelectionChange, it is the place before the move, so an app asks when it opens its panel.
  - For a field in a popup that is a surface of its own, the place is not known yet and is null.
  - The insert is a paste to the editor: over the selection, one undo step, told as typing is. A one-line field takes a line break as a space.
  - Two core tests and 12 on-screen checks are written with it, in T791's test app.
  - Next: T791's green run, then a build of both.
- 2026-12-23T15:47Z Pushed as kit/t873-caret-place, on top of T791's branch. Its types pass and the 98 tests of the React package pass. No Rust is compiled yet: that is the hosted run, once T791's is green.
  - The limit is written where an app's author reads it: a field in a popup that is a surface of its own has no place yet.
- 2026-12-23T16:09Z T791 is green, so the first compile and the full checks of this branch run now (kit run 51377800587).
- 2026-12-23T16:40Z The first full run on arm64 and the Mac (51377800587) failed one of the new checks, and it was a real fault: a text inserted in a field whose app answers nothing was in the field, but not drawn until the next change.
  - Repaired: the insert now asks for the frame itself.
  - While an input method composes in the field, the inserted text waits, and goes in after what was composed. Before, it ended the composition and lost it.
  - A secure field ignores an insert, as it answers no caret request. Both are in the protocol's page.
  - main is merged into the branch (nine files met the changes of T779 and others). A short run on a hosted runner (51384414924) checks all this, and once more with the waiting taken out, to see its check fail.
- 2026-12-23T16:45Z Read whole by the coordinator, the Rust side, the React side and the check, at 0344afa1b: accepted for a joint tree. An insert waits while an input method composes, and a secure field refuses it.
- 2026-12-23T16:50Z The short run (51384414924): the repaired drawing and the refusal in a secure field pass three times of three. The insert during a composition waits as meant, but went in just before the composed text instead of after it. Being repaired; the check stays as it is.
- 2026-12-23T16:52Z The insert during a composition: the input method ends the composition and gives its text as two inputs, and the second could still be held behind the first when the waiting text went in. Now the text waits for that one too.
  - T791's 9ce552ef7 is merged (its trial passed): one head for both, 581087950 on kit/t873-caret-place. A short run on Linux tries the caret's checks five times, and twice without the repair (51387046233).
- 2026-12-23T17:02Z The short run passed (51387046233, Linux arm64): the core's tests, the types, the caret's checks five times of five, scroll-into-view once. Without the repair the composition's check fails, twice of twice.
  - Main's 829a6291c is merged: the head for landing, with T791, is b45fdbc0b on kit/t873-caret-place. Not run on that merge itself, nor on macOS and x86_64: the joint tree's run covers them.
- 2026-12-23T18:08Z checked: An app can read the caret's rectangle in the window, for a text field and a text area, scrolled and wrapped text included
- 2026-12-23T18:08Z checked: An app can insert text at the caret: it replaces the selection, is one undo step, and tells the app of the change as typing does
- 2026-12-23T18:08Z checked: Behaviour checks cover both, and kit/docs/changes.md says so
- 2026-12-23T18:08Z done

## Result

On main in ac8a7b9e6. An app reads where the caret is and puts a text there as one undo step; changes.md says how.
