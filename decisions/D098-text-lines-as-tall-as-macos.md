---
id: D98
title: A line of text is as tall as macOS makes it for the same font and size
status: decided
date: 2026-12-18
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/13-app-framework.md
---

# D98: A line of text is as tall as macOS makes it for the same font and size

The framework's type scale takes its line heights from macOS: for each size of our fonts, a line is as tall as AppKit makes it, which is the font's ascender plus its descender, each rounded to a whole point. For Inter that is 12/15, 13/16, 14/17, 16/20 and 20/24, where the scale had 12/16, 13/18, 14/20, 16/24 and 20/28.

**Status:** decided on 2026-12-18 by the owner. The measurement and a live switch between the two scales were built the same day under task T212; making the new scale the default follows under the same task.

## Context

The design language's first scale (D62) took its line heights from the reference app's components and from Tailwind's defaults, adjusted so that every line was a whole number of points: 13 pt text on an 18 pt line was the workhorse.

On 2026-12-18 the owner reviewed text selection. An earlier change had made the caret and the selection highlight as tall as the font's own line, shorter than our line box, as on macOS, and a selection across several lines then looked uneven. The owner's reading was that the caret, the selection and the line height should be the same thing, as they are in AppKit, where the caret and the highlight are always the height of the line; that meant shorter lines in text inputs (task T207). The owner then asked for the whole scale beside macOS's ("Can you show me in a table how our text size + line height compare to macOS'?") and, on seeing it: "Could we match the macOS line heights at a same given font size?"

So macOS's line height was measured for our own font files at every size we use, in AppKit on the macOS test machine, read four ways that agreed (the layout manager's default line height, the pitch of a three-line text view, its first line fragment, a text field's cell). The rule turned out to be simple: ascender plus descender, each rounded to a whole point. A switch was added to the canvas that flips every text in every screen between the two scales, live.

## Options considered

- **Keep our scale everywhere**, with text inputs alone on the font's own line (T207).
- **macOS's line heights everywhere** (chosen).
- **macOS's for controls and dense lists, ours for flowing text.**

## Why this option

The owner compared the two in the canvas with the switch and answered: "Yeah the new line heights are good. We'll need indeed to tweak the window header." No further reason was given: it is a judgment of the look, made on the running screens, after asking whether the scale could match macOS's. It also removes the difference that started the question, since with these lines the caret, the selection and the line are the same height everywhere and not only in inputs.

## Costs and consequences accepted

- Flowing text is tighter: measured on the canvas's screens, the Tasks prototype's lowest text sits 70 points higher, Messages' 17, a dialog's 5. Screens that were tuned around the old lines need a look; the first known case is a window's title and subtitle, which nearly touch (the owner: "We'll need indeed to tweak the window header").
- The scale no longer follows Tailwind's line heights, and several lines are an odd number of points (15, 17, 21). In a control of even height such a line is centered on a half point, so each control size carries a small offset that keeps its label on the same device pixels at scales 1 and 2. That offset is part of the control scale and is measured, not guessed.
- The rule depends on the font: a different interface font would give different lines, to be measured the same way. Code text follows the same rule with its own font (Fira Code 12/15, 13/16).
- Line heights given as ratios (a display size with `leading-none`, for example) are not changed by this.
- Every picture of the framework changes once, when the new scale becomes the default.

## Links

- [specs/13-app-framework.md](../specs/13-app-framework.md), section 8.
- `kit/design/tokens.md`, "macOS's line heights": the measured table and how it was measured.
- [D62](D062-design-language-first-choices.md): the design language's first choices, whose line heights this replaces.
- [D63](D063-the-classic-macos-guidelines-are-the-ux-reference.md): the classic macOS guidelines as the reference for behavior.
- Tasks T212 (the measurement, the switch, the new default) and T207 (text inputs: caret, selection and line at one height).
