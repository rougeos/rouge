---
id: T639
title: TextInput — Select part of an initial value for Rename in Files
status: in-progress
owner: t317-spell
area: kit
created: 2026-12-23
updated: 2026-12-23T06:31Z
parent: T634
---

## Goal

In Files, select Book list.txt and press Return. The name field should initially select Book list so typing replaces the name and preserves .txt.

TextInput can take focus in the dialog. It currently offers no initial selection range. This prevents keyboard rename in one typing step.

Files can choose the range for files, folders and dot names. Kit should apply it once and let the user change the selection normally.

## Done when

- [ ] Expose a supported initial selection in TextInput, including how to express ranges for Unicode names.
- [ ] Typing replaces just the selected part. Rerendering does not reset a selection the person changed. Tell Apps how to use it.

## Log

- 2026-12-23T06:16Z assigned: t317-spell
- 2026-12-23T06:16Z started
- 2026-12-23T06:25Z Started, in its own worktree on kit/t639-initial-selection (from origin/main d0f49219).
  - The shape, after reading the code:
  - Prop initialSelection: { start, end } on TextInput, in UTF-16 code units of the string the app holds. The wire prop is initial_selection: [start, end] (no new op). The core converts it to bytes, clamps it to the text, and snaps each end outward to a whole grapheme (unicode-segmentation, already in the lock).
  - For the Rust interface (designed, not built), the core type also takes byte offsets: a Rust string is indexed in bytes, and str::rfind gives bytes.
  - When it applies: the renderer only tells a keyboard focus from a pointer one by focus-visible, which an autofocus after a mouse-opened dialog may not set. So the backend sets the editor's selection before the first focus, at creation and again if the app replaces the text before then. At the first focus, by any means, it is spent: focus by code, Tab or autofocus shows it, and a click places its own caret over it. After that, no re-render, new prop object or later value changes it.
- 2026-12-23T06:31Z Committed and pushed to kit/t639-initial-selection (no workflow run): initialSelection on TextInput, the core's range, the backend, the canvas entry, protocol.md and changes.md; the type checks pass.
  - Found while writing the docs: lastIndexOf gives -1 for a name with no dot, and the core refused a negative end, which would have refused the whole batch of changes, not only the selection. An end outside the text is now read and clamped; a core test and a behaviour case cover it.
  - Added a check that a text the app changes after the first focus is not selected again.
  - One remote job is started: the core tests, the behaviour part (with spelling, autocorrect and focus-at-start), a picture, and two deliberate breaks that must fail.
