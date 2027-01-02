---
id: D287
title: "A window's three buttons are lit from above with no border, in neighbors of the accent; the gray ones are see-through"
status: decided
date: 2027-01-02
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D62]
specs:
  - specs/13-app-framework.md
---

# D287: Window buttons are lit from above, without a border

The three buttons at a window's top left are lit from above and have no border. Close is the accent and the other two turn toward neighboring colors of it; the gray ones are see-through with an outline in light; all of them sink in the same way under a press.

**Status:** decided on 2027-01-02 by the owner, in a design round (task T2306). It refines [D62](D062-design-language-first-choices.md) and replaces the hairline edge that the buttons were given on 2026-12-18 (task T124).

## Context

D62 made the three buttons discs in the accent, each a step lower in brightness so that they can be told apart, with their signs shown while the pointer is over them. T124 added a half-point border so that a button stands off the title bar.

The owner, 2026-12-28: "I want to rework the look of the traffic lights. The border looks bad. I'd like to give them a bit more of a 3D effect and better hover state."

## The decision in full

- **Shape.** Lit from above: a little lighter at the top than at the bottom, a fine darker rim inside the top edge with a light line under it in light mode, and a small shadow below. No border around a colored button.
- **Color.** Close is the accent. Minimize and zoom are deeper by turning toward a neighboring color (yellow, amber, orange), not by black over the accent. The colors follow the accent by one rule in the core.
- **Gray.** A button that is not available, the three of a window behind, and Peek's close are see-through and take the color of what is under them. In light they have a dark outline all the way round, fainter than their colored neighbors' edge. In dark they have none.
- **Pointer.** The pointer over the group shows the signs and changes nothing else.
- **Press.** The button loses its light and sinks in: darker, with a shadow inside its upper edge. It is the same for colored and gray.

## What is open

Peek's own close button. The owner took this look for normal windows and asked to try Peek's inverted (black in light, white in dark, see-through, with the cross cut out). Until they choose, Peek's button is the gray one described here.

## Options considered

- **The pointer.** A hover effect on the lit look, or none. The owner: "I like the lit design, but without hover effect."
- **Colors.** Five sets: the steps as they were, closer ones, wider ones, quieter ones, and neighboring colors. Chosen: neighboring colors.
- **Gray.** Solid, or see-through at three strengths. Chosen: see-through, the faintest.
- **Top edge in light.** The one from dark mode, a soft one or a clear one. Chosen: clear on the colored buttons, soft on the gray.
- **Gray in light.** A top edge alone, or an outline all the way round. Chosen: the outline. At the strength that matched the colored buttons' edge, then at half, then at four fifths of the first.

## Why

In the owner's words, in the order they were said.

- Colors: "I like the rich approach a lot."
- Gray: "we should make it with transparency and test on different window backgrounds (with wallpaper under)."
- Light mode: "the top highlights is very visible in dark mode (good!) but not at all in light mode."
- Strength: "On the colors, clear is needed otherwise it's almost not visible. On the grey, soft might be better otherwise it stands out too much. A is better than B."
- Outline: "It's like it doesn't have the sort of black outlines that the others have. When they're in a row like that, they need to look consistent. Not a problem in dark mode."
- The outline's strength: "Can we try the black outline half as strong on the grey icons?" and then "Too light. Maybe 80% of iteration 6?"
- Press: "the pressed state for the peek button isn't consistent with the pressed state for the color buttons."

At the end, 2027-01-02, on the outline at four fifths: "The new iteration is perfect. That's the right one for normal windows. For peek: let's try inverted colors. Black in light mode, white in dark mode (not full opacity in either case). With the shape inside as a cutout"

## Costs and accepted consequences

- Fourteen color tokens for the buttons, and more made from the accent at run time.
- The fine lines are half a point: on a screen at 100 percent little of them is left.
- In light the gray buttons' outline is fainter than the colored ones' edge, so a row of the two is less even than at full strength.
- An app that draws its own copy of a window's buttons does not follow; it should use `WindowControl`.

## Where the detail lives

- [kit/design/](../kit/design/README.md), "Window frame"
- [kit/design/accent.md](../kit/design/accent.md), the window controls' colors
