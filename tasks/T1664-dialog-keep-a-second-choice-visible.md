---
id: T1664
title: Dialog — Keep a second choice visible beside Cancel and the default
status: done
owner: t1664-dialog-choice
area: kit
created: 2026-12-26
updated: 2026-12-26T15:26Z
parent: T644
---

## Goal

Files needs three actions in the standard Dialog. Open With offers Open Once, Always Open and Cancel (T644). Changing an extension offers two possible names and a return to editing (T634). Both come from the owner’s requests for two buttons in place of a checkbox.

The current Dialog has Confirm and Cancel. A third button in the body would scroll out of view in a short window with a long list (T860).

## Done when

- [x] Allow a distinct second action in the fixed action area. Each choice can be disabled independently. A single press runs just that choice, Escape returns to editing or cancels, and Return cannot set a default app unintentionally.
- [x] Check the three localized labels at the smallest supported sizes with long contents, including focus order. Existing two-button dialogs retain their current behavior.

## Log

- 2026-12-26T13:19Z assigned: t1664-dialog-choice
- 2026-12-26T13:19Z started
- 2026-12-26T13:22Z Plan sent to the Kit coordinator. Finding: with TSX alone the layout cannot stack the three buttons only when they do not fit (flex-wrap breaks some and keeps one order). Waiting for the answer before writing code.
- 2026-12-26T13:25Z Props and look pushed on kit/t1664-dialog-choice (types checked, not yet run): the second choice stands at the left; in a narrow row it takes its own line above Cancel and the default.
- 2026-12-26T13:28Z Checks, canvas entry, changes.md and components.md on kit/t1664-dialog-choice (dd3b28047). Running them in hosted job gh-51954418247, with a picture comparison of the existing Dialog entries.
- 2026-12-26T13:36Z Hosted job gh-51954418247: keys, focus, disabled, one press and the existing Dialog pictures pass; 4 layout lines fail. The layout engine gives a wrapping box of two buttons the wrong width, so the pair shares the second choice's line and breaks. A label longer than the row needs a wrapper to be cut. Trying variants in hosted jobs.
- 2026-12-26T13:47Z Asked the Kit coordinator: ship the pair without its own wrap (TSX only) and file the layout engine's fault, or fix the engine first.
- 2026-12-26T14:00Z Layout engine fault, smallest example (for its own task):
  - A flex-row flex-wrap gap-2 row 350 pt wide holds a 208 pt button and a box that is itself flex-row flex-wrap gap-2 with buttons of 93 and 110 pt.
  - Expected: the box is 211 pt, does not fit beside the first, and takes the second line with its two buttons in one row.
  - Given: the box stays on the first line at the 134 pt left, about its widest child, and its two buttons break onto two lines (job gh-51954418247).
  - Without flex-wrap the box is measured right. 18 class variants (grow, shrink, w-fit, w-full, max-w-full, a box per child) did not change it.
  - Old fault found on main, for the same task: a dialog whose Cancel and default together exceed the row runs past the panel's left edge (cancel at x 56 in a panel from 148; gh-51957234837).
- 2026-12-26T14:08Z Result on kit/t1664-dialog-choice 8c92c85e1, hosted job gh-51958023083:
  - typecheck and the dialog-choice, dialog-height and dialogs parts pass; all ten faults turn their own lines red.
  - The 8 existing Dialog pictures and two over-long two-button dialogs are identical to c3e6d8b65.
  - Long two-button dialogs run past the panel's left edge on main too: old fault, for the engine's task.
  - Not run: the full kit run, x86_64, macOS.
- 2026-12-26T15:26Z checked: Allow a distinct second action in the fixed action area. Each choice can be disabled independently. A single press runs just that choice, Escape returns to editing or cancels, and Return cannot set a default app unintentionally.
- 2026-12-26T15:26Z checked: Check the three localized labels at the smallest supported sizes with long contents, including focus order. Existing two-button dialogs retain their current behavior.
- 2026-12-26T15:26Z done

## Result

On main in 4d1679ffb: a dialog can have a second choice beside the default one, each switched off by itself, in place of a checkbox; the whole runs 51964774395 (kit) and 51965202683 (desktop) read job by job.
- Cancel keeps the opening focus, so Return sets nothing by accident.
