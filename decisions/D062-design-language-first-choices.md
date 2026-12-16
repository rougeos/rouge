---
id: D62
title: The design language: first choices
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/13-app-framework.md
---

# D62: The design language: first choices

The first choices for the look of the component library and the desktop: Inter and Fira Code; a warm yellow accent that users can change; no visual change on hover; short fades for popups; our own window frame with accent-coloured controls; continuous-curvature corners; and a new icon set in place of Lucide.

**Status:** decided on 2026-12-15 by the owner. Several items are marked "for now" by the owner and are to be judged in the canvas (D61).

## Context

The design language was written down from a reference app (D60, `kit/design/`). That work left questions the reference could not answer for a native platform: it uses Apple's system fonts, which cannot be shipped on our OS; it sits in a macOS window frame; its controls change text and icon colour on hover, which the renderer cannot do cheaply; and it uses the Lucide icon set with a number of icons redrawn.

## Options considered and what was chosen

- **Fonts.** Inter, Geist, IBM Plex or Noto for the interface; several monospace candidates. Chosen: **Inter**, and **Fira Code with its ligatures off**, "for now".
- **Accent.** Keep the reference's warm yellow or choose another; fixed or user-changeable. Chosen: **keep the warm yellow for now, and make the accent configurable.**
- **Primary buttons.** The reference's primary text button is monochrome and only its primary icon button is accented. Chosen: **keep that split for now.**
- **Motion.** Popups instant as in the reference, or animated. Chosen: **try a short fade for menus and tooltips, and add a little more motion to dialogs.**
- **Select.** Open below the trigger, or over it at the selected item as macOS does. Chosen: **below for now, and build the macOS way as well, so both can be tried side by side in the canvas.**
- **Window frame.** Design ours now or with the shell. Chosen: **design our own now, inspired by the macOS frame, with the window controls at the top left in the accent colour, each a step lower in brightness so the three can be told apart.**
- **Corners.** The reference uses curvature-continuous corners in many places. Chosen: **we must support them.**
- **Hover.** Change text and icon colour on hover as the reference does (asking for a renderer change, or re-running the view), or not. Chosen: **start with no change on hover, as macOS controls do, and see whether that is annoying.**
- **Icons.** Keep Lucide or change. Chosen: **change; the set is to be picked by the owner from a comparison of candidates.**

## Why

The owner's words, by item. Fonts: "Yes for Inter. For mono let's do Fira Code with no ligatures for now." Accent: "Keep the warm yellow accent for now. But we'll make it configurable." Motion: "Let's try a short fade, and for dialogs we'll work on adding a little more motion too." Select: "Let's keep under for now, but let's try the macOS way as well so that I can try both side by side on canvas." Window frame: "Yes, let's design our own. Inspired by the macOS one, but with accent color controls at the top left, that decrease in brightness to have a difference between the 3. Careful that the reference uses curvature continuity for a lot of corners, we will need to support that." Hover: "MacOS doesn't hover states for any of their controls, so I'm tempted to follow suit. [...] Let's start with no change on hover maybe, and we'll see if it's annoying." Icons: "We will also need to find a different icon set, I don't like that lucide doesn't have any filled icons, and their inter-icon alignment is poor (which is why we ended up overriding a lot of them)."

## Costs and accepted consequences

- Continuous corners are a renderer feature; whether Rune has them was not known when this was decided. If it does not, it is a patch on our fork (D67).
- No hover change removes the costliest gap between the reference look and the renderer, and departs from the reference. Rows in menus and lists still show which item the pointer is on; that is selection tracking, not a hover style.
- A select with two placements and a configurable accent are extra work in the first components.
- The window frame is designed before the shell exists, so it is judged in the canvas first.
- The icon set is open until the owner picks one (Q81).

## Supersedes and superseded by

Answers Q80 except for the icon set. Builds on D49 and D60. The user-experience reference is D63.

## Where the detail lives

- [kit/design/](../kit/design/README.md)
- [specs/13-app-framework.md](../specs/13-app-framework.md), section 8
