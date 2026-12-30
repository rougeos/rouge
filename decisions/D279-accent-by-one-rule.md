---
id: D279
title: Our apps and the desktop follow the accent a person chose, by one rule
status: decided
date: 2026-12-29
decided_by: kit coordinator
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/13-app-framework.md
---

# D279: Our apps and the desktop follow the accent a person chose, by one rule

Our apps and the desktop's own parts follow the accent that a person chooses, while they run and from their first frame. Every other color that comes from it is made by one rule, in the core of the framework.

**Status:** decided by the desktop's coordinator on 2026-12-29 (task T1530), and built.

## Context

The settings portal has told other makers' apps an accent for some time. Ours did not follow it: a class of the accent was compiled to our yellow, so nothing could tell the accent from any other yellow.

## The options

One written rule was what the task asked for. No other way was weighed before it was built.

## Why

- An app needs no change: the theme names the colors that follow, and the core makes them.
- The rule gives our own yellow back to the bit, so nothing looks different until someone chooses.
- Words on the accent stay at a contrast of 4.5:1 or more for every color, checked over a grid of 5,832.

## What it costs

- A color picked for its looks alone may come out a little darker, or less strong in dark, since the rule holds its lightness between limits.
- White marks on the accent and the focus ring stay as light as the owner chose them for the yellow: 1.9:1 and 1.3:1 at the lowest, under the 3:1 usually asked. Whether that is right for other accents is settled with the accents that are offered.
- We carry one more patch on the renderer, for shell surfaces and the painter.
- The cursor files for other makers' apps keep our yellow, as they are built into the image.
- On macOS our apps keep our yellow.

## Open

Which accents are offered is the owner's, in the design of Settings (T372).

## Links

- [accent.md](../kit/design/accent.md)
- [13-app-framework.md](../specs/13-app-framework.md)
