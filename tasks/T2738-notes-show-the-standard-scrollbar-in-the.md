---
id: T2738
title: Notes — Show the standard scrollbar in the document editor
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T15:33Z
parent: T791
---

## Goal

Scroll a long note in the T496 preview. The page moves but its right edge has no scrollbar. Keep the document as a single editor with its own scrolling and use the shared scrollbar tokens and rounded corner handling (T2336).

The owner, 30 December 2026 UTC, in T496

“We're missing a scrollbar in the content though. Make sure to use our standard tokens to fit the rounded corners.”

Open Apps/Notes/Long note on kit/t496-editor-preview at 5b29fb0772. Inside WindowContent, DocumentEditor at 98d674a590 uses a multiline input. The shared scrollbar currently attaches to scroll areas and lists. The preview predates automatic frame insets. This blocks the next Notes design round.

## Done when

- [ ] While scrolling a long document, the standard scrollbar follows the text and clears the rounded corners of the content panel at both ends. A short note needs no bar.
- [ ] Apps can show the fix in T496 at the usual and minimum window sizes with the list visible or hidden. Keep selection, caret scrolling and a single scroll position.

## Log

- 2026-12-30T06:35Z assigned: kit-coordinator
- 2026-12-30T06:37Z started
- 2026-12-30T06:37Z Cause found: the bar is attached before the document's own scrolling box is built, so the box never gets one. Fix is in kit/t2738-editor-bar, cut from kit/joint-79.
- 2026-12-30T06:37Z The preview line comes first: the editor's branch with the corner handling of T2336 and the bar, and a Mac module for Apps. The same change goes to main on a branch of its own.
- 2026-12-30T06:39Z Bar on multi-line fields is on kit/t2738-editor-bar with checks scroll-bar.field.*; hosted job 52696396722 runs them with and without the change.
- 2026-12-30T07:02Z The coordinator looked at the Notes window drawn with the bar: right. Branch kit/t2738-notes bfe84629d3 and its checked module went to the Apps coordinator, who puts them into the Notes preview (T496). Not tried yet: scrolling it by hand.
- 2026-12-30T07:03Z Pictures of the Notes entry (24: two sizes, list shown and hidden, top, middle, bottom, light and dark) are in build/t2738/pictures; the bar clears the panel's corners in all. Module for kit/t2738-notes made by the branch's own run 52697467580.
- 2026-12-30T07:11Z Found by the check on Linux: a press on the bar or a drag of it, while typing, takes the keyboard from the field. The repair is written and being proven. The Notes preview that the owner has (T496, iteration 5) has the fault; the look is not touched.
- 2026-12-30T07:33Z A press on a field's bar leaves the field its focus, caret and selection (the check caught that it did not). Proven on 7191a008fc, hosted job gh-52700877169: all field checks pass; drag and track press fail without the fix. Full kit run 52701782827 is running.
- 2026-12-30T07:33Z The lost keyboard is repaired and proven at 7191a008fc: a press or a drag on the bar keeps the text's selection. Handed to Apps as a patch for the Notes preview. The full run goes on; then Build 81.
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
