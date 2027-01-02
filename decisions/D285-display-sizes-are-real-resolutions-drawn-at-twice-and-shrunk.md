---
id: D285
title: The sizes a display is offered are real resolutions, drawn at the next whole scale and shrunk; 1440x900 is the default on the M1 Air
status: decided
date: 2027-01-01
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D208]
specs:
  - specs/02-desktop-environment.md
  - specs/kit-plan.md
  - desktop/compositor/docs/proposals/display-scale.md
---

# D285: Display sizes are real resolutions, drawn larger and shrunk

For now, Settings offers a display a short list of sizes, each one a resolution that real screens have (1440x900, for example). The desktop is drawn for that size at the next whole scale and the picture is shrunk once to the screen's own pixels. On the M1 Air, 1440x900 is the default for every account. Drawing at the exact scale stays in the compositor beside it, and the choice between the two ways is still open.

**Status:** decided on 2027-01-01 by the owner, after using 1440x900 in their own account on the M1 Air (task T2901). It refines [D208](D208-display-scales-offered-default-and-x11-switch.md): the steps of 25 percent and "exact drawing, for now" give way, for now, to this. Not built yet: the list, the default and the locked screen at such a size (task T3204).

## Context

D208 offered scales in steps of 25 percent, each moved a little so that the screen divides into whole points, and used exact drawing between whole scales. On a 2560x1600 panel, 1440x900 is a scale of 16/9. The protocol that tells apps a scale speaks in 120ths, and no 120th is 16/9: the nearest gives 1443x902. Drawn at 2 and shrunk, the size can be exact, since apps are only told 2.

The compositor was given that (T2901), and the owner's account on the M1 Air was set to 1440x900 in place of 1280x800.

Measured there, the whole machine at the same brightness: 4.46 W at rest before and 4.48 W after; 5.22 W and 5.29 W while a window is dragged, at 59 pictures a second both times and none late.

## The decision, in the owner's words

Owner, answering T2901, where the first option was 1440x900 as the default on the M1 Air:

> option 1: Yes, 1440x900 as the default on the M1 Air; Yes this looks good. Let's keep it like this for now. I haven't fully decided between exact scaling vs shrink, so let's keep both possible, but for now, let's design our settings around shrink, with each size matching a real world resolution that we then shrink to the physical display.

## Options

1. **1440x900 as the default on the M1 Air, for every account.** Chosen.
2. **1280x800 stays the default**, and the owner keeps 1440x900 in one account.
3. **Back to 1280x800** there too.

## Why

The owner tried it and it "looks good". No further reason was given. That a size should be one real screens have is the owner's wish, stated with the answer.

## What is not decided

- Exact drawing against drawing larger and shrinking. Both stay, with the switch between them and the checks of both.
- The default on other screens. Until the owner has looked at one, a screen other than the M1 Air's keeps the default it has.
- What a screen is offered whose shape no common resolution has.
- What the sign-in window follows when the accounts of a computer differ (task T3110).

## Costs accepted

- Text may be a touch softer than when it is drawn at the exact scale.
- Every app draws more pixels than the screen has: 2880x1800 for a 2560x1600 panel, about a quarter more.
- Two ways are kept and checked until one is chosen.

## Links

- [D205](D205-display-scale-exact-drawing-and-whole-pixel-lines.md) and [D208](D208-display-scales-offered-default-and-x11-switch.md).
- Tasks T2901 (the exact size and its trial), T372 (the design of Settings), T3110 (the accounts and the sign-in window).
