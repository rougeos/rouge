---
id: T1602
title: Text: lines broken to about equal length, and no lone short last word
status: in-progress
owner: t1118-zoom
area: kit
created: 2026-12-26
updated: 2026-12-29T02:52Z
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

## Log

- 2026-12-29T02:07Z assigned: t1118-zoom
- 2026-12-29T02:07Z Begun: first a page here on where the two ways belong and what a text says to ask for them, then the renderer's half, then the classes and their first users.
- 2026-12-29T02:07Z started
- 2026-12-29T02:10Z The page: where the two ways belong, what a text says, and what happens at the edges. Read in the renderer's sources (pin-2026-12-29a), not tried yet.
  - **Where.** In the renderer's line breaking, once the text is shaped and broken as today. Above it, in our interface, a text would be measured many times over, and we would have to guess its box.
  - The renderer has a third thing the goal does not name: its diagrams' labels take "the narrowest width that needs no more lines", by halving. It is of the diagrams alone and measures from outside, but the rule is the right one, and it is the web engines' too.
  - **Balanced.** Break as today: n lines. Then the narrowest width that still gives n lines, and the text is broken at that. The box and the alignment stay as they are. Every line is made by the usual breaker, so a soft hyphen, a right-to-left text, a chip in a line and a word that must not break need no case of their own.
  - **Pretty.** The renderer's own way, asked for by one text instead of the whole app. It leaves a paragraph with any right-to-left letters as it is: I want to lift that, in the same commit, for ours only.
  - **What a text says.** `text-balance`, `text-pretty`, and `text-wrap` to take either back in a variant. On the text itself, beside `whitespace-normal`, which it still needs.
  - **The edges**
  - Cut after n lines: a text that is cut keeps full lines, or it would show less. One that fits is balanced. (The web's rule, cut first and then balance, comes to the same.)
  - A line break in the text: each paragraph by itself, as the web's rule says.
  - A word longer than its line, broken inside: left as it is.
  - A text that is typed: a field never does either. A text that grows while it is read should not ask for it.
  - **Resized:** the narrowest width for n lines is the text's own, and not the box's. So the lines stand still while the box changes, and change only where the number of lines does: at most five times between one line and six. The width has to be exact for that, and not to within a point; a check reads it at each width.
  - **The limit: six lines.** Past it, as today. Chrome stops at six and the standard allows ten; the reason given is the cost of trying widths (developer.chrome.com, css-text-wrap-balance; CSS Text 4). A longer text is read, not looked at, and pretty is for that.
  - **The box shrunk to its longest line** (the tooltip): a text whose box takes the text's width should get it by itself, as its measured width is its longest line. To be seen in the check.
  - **The proof** is our own behavior check; the renderer's tests are written and not run.
- 2026-12-29T02:23Z The first build of both ways is on a hosted runner (gh-52432609657), from trial branches.
  - In the renderer: pretty for one text, right to left too; balanced as in the page, the width found exactly by halving and then one try just below the longest line. Ours: text-balance, text-pretty and text-wrap in both class readers.
  - The job also lays out 500 random texts at 70 widths each (Latin, Hebrew, both, soft hyphens, line breaks) and asks for the promises of the page, then measures the cost.
- 2026-12-29T02:52Z Both ways are drawn right on arm64 (gh-52435240141), from the trial branches; without the renderer's half the same check has 14 red lines of 19 (gh-52433725790).
  - The promise holds on 500 random texts at 70 widths each, 35,000 layouts, no fault (gh-52433705003): Latin, Hebrew, both in one text, soft hyphens, several paragraphs. As many lines as before, the narrowest that does it, and the same lines at every width that needs as many.
  - Cost on a hosted arm64 runner: a row of two lines 2.7 us as before, 3.0 pretty, 13.0 balanced; at a new width 1.3, 1.6 and 11.3. A list of 2,000 such rows, all laid out at once: 5.4, 6.0 and 26 ms. A text of 66 lines: 83, 86 and 91 us, since it is not balanced.
  - Found on the way: a tooltip of two lines and a field's reason of two lines were as wide as they may be (288 pt), whatever their lines. A balanced text alone does not change that, so the two now take their longest line's width.
  - A dialog's description: balanced, after seeing both. Pretty changed nothing in our examples.
  - Running: the parts that touch what changed and pictures before and after (gh-52436470434), x86_64 (gh-52435254385), a Mac (gh-52435258030).
