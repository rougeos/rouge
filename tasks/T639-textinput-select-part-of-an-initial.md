---
id: T639
title: TextInput — Select part of an initial value for Rename in Files
status: done
owner: t317-spell
area: kit
created: 2026-12-23
updated: 2026-12-23T08:04Z
parent: T634
---

## Goal

In Files, select Book list.txt and press Return. The name field should initially select Book list so typing replaces the name and preserves .txt.

TextInput can take focus in the dialog. It currently offers no initial selection range. This prevents keyboard rename in one typing step.

Files can choose the range for files, folders and dot names. Kit should apply it once and let the user change the selection normally.

## Done when

- [x] Expose a supported initial selection in TextInput, including how to express ranges for Unicode names.
- [x] Typing replaces just the selected part. Rerendering does not reset a selection the person changed. Tell Apps how to use it.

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
- 2026-12-23T06:42Z The remote job is green, on e1458a04 ([skip ci], no workflow run).
  - Core: every kit-core test passes, nine of them for the range. The behaviour part passes its 11 lines in 9 s: the name replaced and .txt kept, an emoji sequence, a combining mark, an empty range, ends past the text and before it, the person's own selection kept over re-renders, a text the app changes later not selected again, and a click on the selected name taking the click's caret.
  - Seen to fail: with the prop kept off the wire, 7 of the 11 fail; with the range never spent, the check of the later text fails.
  - focus-at-start (sway), spelling and autocorrect still pass. A picture of the first field shows the name selected and the extension not.
  - Not checked: macOS (the part is Linux only), and the case under our own compositor (UNJUDGED, no binary there).
  - The plain Node tests on the Mac are not a verdict: the react package's timing tests fail at random there under load, on both my branches, and passed on a repeat. They are run on Linux next.
- 2026-12-23T07:27Z On main at 1d35177c5. The branch's own run (51268595040) was clean on both processors and macOS.
  - The branch was five landings behind, with a few lines in common files, so the joint tree is proven only by main's run 51276051060. The task stays open until that run is read.
- 2026-12-23T07:28Z checked: Expose a supported initial selection in TextInput, including how to express ranges for Unicode names.
- 2026-12-23T07:28Z checked: Typing replaces just the selected part. Rerendering does not reset a selection the person changed. Tell Apps how to use it.
- 2026-12-23T07:28Z Landed on main as 1d35177c by the coordinator, who told the apps' coordinator how to use it. Both 'Done when' items hold: the checks are in the behaviour part initial-selection, the use in kit/docs/changes.md. main's run 51276051060 on the joint tree is the coordinator's to read; macOS stays unchecked.
- 2026-12-23T08:04Z main's run 51276051060 (1d35177c5) read job by job: every job green, 0 FAIL on arm64, x86_64 and macOS. It is the proof on main that the landing still owed.
- 2026-12-23T08:04Z done

## Result

A text field can open with part of its text selected: initialSelection on TextInput, in the string's own units, widened to whole characters.
Typing replaces only the selected part, and a selection the person changed is never reset.
On main, and main's full run 51276051060 is green on arm64, x86_64 and macOS.
