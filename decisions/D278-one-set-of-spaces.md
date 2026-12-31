---
id: D278
title: One set of spaces for the framework and the apps, with a recipe for each kind of place
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D251]
specs:
  - specs/13-app-framework.md
---

# D278: One set of spaces for the framework and the apps, with a recipe for each kind of place

Padding, margins and gaps take one of ten values: 2, 4, 6, 8, 10, 12, 16, 20, 24 or 32 points. A table says which value each kind of place takes, and a test refuses a value outside the set. A dialog's edge is 20 points, and the text under its title is on a line of 19.

**Status:** decided by the owner on 2026-12-28, at the end of the rounds of tasks T454 and T1612. It is built for fields, menus and dialogs; the rest of the library follows.

## Context

The owner, 2026-12-22:

> I think we should start work on standardizing the padding/margin options used throughout kit. Have the coordinator have a new task+agent for that. Things are all over the place right now.

A count found 24 different values, and places of one kind that disagreed: an icon stood anywhere from 3 to 12 points from its label.

## The options

- **Which set:** ten steps, from 2 to 32 (recommended), the same without 10 and 20, or 4, 8, 16, 24 and 32 only. The owner asked to see the last one with 12 added.
- **A dialog's edge:** 16 or 20 points. The agent recommended 16 in the end.
- **The line of a dialog's text,** at 13 points: 16, 18, 19 or 20. The agent recommended 19.

## The owner's answers

On the sets:

> I tend to think that less is often beneficial when it comes to this, at least early on. Could you try expanding C with 12?

Then, after seeing it, for the ten-step set, which is the one in the recipes:

> Alright. Let's keep the macOS steps for now. But let's start a review of all base controls to see where we can tighten and make more consistent use of padding/margin/spacing. Make me a proposal with side by side comparison.

> Also, we need a set of guidelines on where to use what spacing, so that designing agents just need to apply the recipes.

On the dialog:

> Let's go for 20pt for dialogs for now. After some use I'll decide if 16pt is better.

On the last open point of the controls, the space in a text area:

> Go for proposed option (6pt).

The coordinator read this as a yes to the whole drawing, which also had 8 points in menus and between the items of a toolbar, and said so to the owner.

On the line of a dialog's text:

> Go for 19.

## What was decided

- The set of ten values, and a recipe for each kind of place, so that a screen is built by looking the place up.
- A dialog's edge at 20, for now.
- The sentence under a dialog's title on a line of 19. It was on a line of 16.

The recipes are in [spacing.md](../kit/docs/spacing.md).

## Why

The values were chosen component by component before. For the set itself the owner gave no reason beyond "for now".

## What it costs

- A new value is not written by whoever needs it: the table has to grow first.
- Each family of controls changes its look a little as it moves to the table.

## Open

- A dialog's edge at 16, to be judged after use.

## Links

- [spacing.md](../kit/docs/spacing.md)
- [13-app-framework.md](../specs/13-app-framework.md), section 8
