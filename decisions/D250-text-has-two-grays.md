---
id: D250
title: Text has two strengths, what cannot be used has one color, and words are never in the accent
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D62]
specs:
  - specs/13-app-framework.md
---

# D250: Text has two strengths, what cannot be used has one color, and words are never in the accent

Text is drawn in the primary color or in one gray, the secondary color. What cannot be used takes one color of its own, the same rule in light and in dark. Words are never drawn in the accent color. Each of these is a named color of the theme, and no component writes its own.

**Status:** decided on 2026-12-26 by the owner, in the design round of task T862. It is being built.

## Context

The page number in the image viewer, the counts under a window's title and the words "This folder is empty" were hard to read. They were in a third gray, lighter than the secondary one. Its contrast is 2.0 to 2.1 to 1 in light and 2.1 to 2.7 in dark, on every background it stands on. Small text needs 4.5 to 1 (WCAG 2).

Two more faults were found on the way. A yellow "See All" on white has a contrast of 1.9 to 1. And a disabled button in dark was faded so little that it looked like ordinary gray text.

## What was considered

For the faint text:

1. **Two strengths of text, shortcuts in menus included.** Chosen.
2. The same, with the shortcuts in menus left lighter, as the owner had asked before.
3. Three grays, as before.

A third gray that can be read is not possible. In light, 4.5 to 1 takes black at 54 to 58%, and the secondary color is black at 58%: the two would look the same.

For words in the accent: a darker shade of each accent in light, or no words in the accent at all.

For the secondary color on see-through material, in dark over a white window, where it reached only 3.8 to 1: the primary color for that text, a stronger gray there, or a denser material.

## Decision and reasons

The owner's words, over two rounds:

- "I'm good with your proposals. Though when you say "2.4 light, 3.0 dark", should that be a standard color?"
- "I don't think we should use the accent as text for now. Let's go with black/white."
- "For when a window is in background, I think the sidebar text too should move to 2nd gray."
- "Yes to all the proposed."
- "These colors need to be standard tokens, not just arbitrary values used in components."

So:

- **Two strengths.** What the third gray drew takes the secondary color: counts, a sidebar's headers, empty lists, a menu's shortcuts and group labels, a field's placeholder.
- **One color for what cannot be used:** the primary color at 40%, in light and in dark. A control with a surface of its own fades whole by the same amount.
- **No words in the accent.** An action's words are black or white. Icons, marks and fills keep the accent.
- **A window behind another:** its sidebar's names and icons take the secondary color, as its title does.
- **On see-through material, in dark,** the secondary color is a little stronger, 68% white, which reaches 4.5 to 1 over a white window.

The reason for "no accent on words" is the owner's preference, given as "for now".

## What it costs

- Headers, counts and placeholders are darker than on the screens the owner had seen and liked. Shortcuts in menus were made lighter on 2026-12-18 at the owner's request (D62); this takes that back.
- A window behind another differs less from the one in front.
- A disabled button in dark is much fainter than before: about 3 to 1 on a panel. It is meant to look out of reach, and nothing else is that faint.
- An app that chose the third gray by its name has to choose again.

## Open

- The shortcut of a menu item that cannot be used. The owner: "The shortcut color for a disabled item in a menu is too close to the enabled color." It is drawn again before it is built.

## Links

- [D62](D062-design-language-first-choices.md): the first choices for the design, with the lighter shortcuts of 2026-12-18
- [specs/13-app-framework.md](../specs/13-app-framework.md)
