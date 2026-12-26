---
id: T1602
title: Text: lines broken to about equal length, and no lone short last word
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T10:20Z
parent: T951
---

## Goal

A text that takes several lines can say how they are broken, so that a short paragraph reads well.

Two ways are wanted, each for one text and not for the whole app:

- **Balanced** (`text-balance`): the lines come out about equally long, and there are no more of them than before. "Choose a conversation from the list, or start a / new one." becomes "Choose a conversation from / the list, or start a new one."
- **Pretty** (`text-pretty`): the lines stay as full as they can be, but the last one is never a single short word.

The owner, on 2026-12-26, in the thread of T951: "when breaking long lines, can we trying breaking them roughly in the middle? Does the toolkit support different line break modes for prettier paragraphs? If not, we might need it."

What there is today, read in the sources and not tried:

- The toolkit has neither. `text-balance` is a listed gap in `kit/design/gaps.md`, where the tooltip needs it, with its box shrunk to the longest line.
- The renderer has the pretty way (`pretty.rs`), as one switch for the whole app that a text can opt out of. It looks at a paragraph's last four lines at most. We do not turn it on or offer it.
- The renderer has no balanced way.

First users: the empty state (T951), dialogs and tooltips. Until this exists, the empty state's prototype sets its line widths by hand.

## Done when

- [ ] A text can ask for balanced lines: they are about equally long, never more of them than without, on Linux and on macOS, with a behaviour check
- [ ] A text can ask that its last line is not one short word, without changing the app's other texts
- [ ] Text with a soft hyphen, a right-to-left text and one that is cut after a number of lines keep working in both ways
- [ ] The empty state, dialogs and tooltips use it, and the width set by hand is gone
- [ ] What it costs to lay out a long text and a list of many is measured
