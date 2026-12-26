---
id: D68
title: The icon set is Lucide, with filled twins and overrides we draw ourselves, for now
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/13-app-framework.md
---

# D68: The icon set is Lucide, with filled twins and overrides we draw ourselves, for now

The component library and the desktop use the Lucide icon set. Lucide has no filled icons, so we draw a filled twin for each icon that needs one, and we replace individual Lucide icons with our own drawings where they fall short.

**Status:** decided on 2026-12-15 by the owner, "for now".

## Context

D62 asked for a new icon set in place of plain Lucide: the owner's complaints were that Lucide has no filled icons and that the alignment between its icons is poor, which had led the reference app to redraw a number of them. Fourteen open sets were then compared, measured at 16 px on 53 concepts (`kit/design/icons/README.md`), and filled twins were drawn for Lucide's 36 shape concepts as a trial (`kit/design/icons/lucide-filled/`).

## Options considered

- **Material Symbols** and **Fluent UI System Icons:** complete filled pairs, and Fluent is drawn separately at small sizes. Ruled out by the owner on character: "Material is too Google, and Fluent is too Microsoft coded".
- **MingCute:** the owner liked it. Its free tier (two styles, Apache-2.0) can be shipped; its paid tier and its animated pack forbid redistribution in tools, templates or source files, so they cannot be given to third-party developers or kept in a public repository. A letter asking its makers about a platform licence was drafted for the owner.
- **Tabler:** "aren't half bad actually. And the range of icons is great." A quarter of its icons have a filled twin.
- **Phosphor** and the others: not chosen.
- **Lucide with filled twins we draw (chosen).**

## Why

The owner's words: "I think Lucide is still my favorite of the others, but we would need to draw the filled versions ourselves", and, after seeing the trial twins: "I like Lucide with our fills. Let's go with that for now. Knowing that we'll override some of them".

What the comparison measured, for the record: Lucide's centring is in the middle of the field, not worse than the others; what sets it apart is proportion (its shapes fill 91% of the icon box, the most of any set, while its plus and cross span about 60%). The trial twins keep the outline's footprint to within 0.2 px at 16 px.

## Costs and accepted consequences

- Every filled icon is ours to draw and maintain. The trial's estimate: about 300 twins take two to four days of drafting with rendered review, then a designer's pass; about one in six needs a real decision.
- Overrides are ours to keep in step with Lucide's style as it evolves; an override takes precedence over Lucide's drawing of the same name.
- Lucide is ISC licensed; its notice travels with the icons. Our twins and overrides are derived from it.
- "For now": the choice may change, for instance if a platform licence for another set is obtained. The icon component does not depend on the set.

## Refinement, 2026-12-15: the set ships with the framework

The owner, the same day: "That means we will also ship the icon set as part of kit, with the filled variants + fixed icons." So the icons are not private to our own components: the framework ships the whole set (Lucide's outlines, our filled twins, our overrides) as a package of its own, for every developer who builds on it, in both the TypeScript and the Rust interface.

Consequences accepted with that:

- The drawing work grows from the few hundred icons a desktop needs towards the whole set. Lucide has about 2,300 icons; most of the shapes among them need a filled twin. At the trial's pace that is weeks of drafting and review, not days, so the set ships with twins for part of the icons first, and the interface says per icon whether a filled twin exists (asking for a missing one is a build error, never a silent outline).
- The set is a public interface: icon names are stable, a corrected drawing replaces the old one under the same name, and removals follow the framework's deprecation rules.
- Licence: Lucide's ISC notice ships with the package; our twins and overrides are derived works published under the framework's licence.

## Refinement, 2026-12-15: which filled twins are drawn first

The first pass covers every icon the reference app (D60) uses, not the whole of Lucide: "Let's draw the [filled] versions for all the icons used in [the reference app] as a first pass, but not the full set for now." Icons that are pure strokes with nothing to fill get no twin, by design.

## Refinement, 2026-12-16: icons are fitted to whole pixels on a 1x display

Asked whether icons should be fitted to whole pixels on a 1x display, the owner chose, in the task board's app (T034): "Fit them: crisper than the reference". The other option, and the orchestrator's recommendation, was not to fit them for now and to match macOS, which was measured not to fit its own symbols on a 1x display (10 to 45% of the pixels an outline symbol touches are fully opaque; stems straddle two columns). The owner gave no further reason, and none is added here.

What it means: on a display at scale 1, an icon's stems and edges land on whole pixels, so ours are crisper there than macOS draws its own. How it is done (fitted drawings for the small sizes, or fitting when the icon is drawn) is not decided; it is task T041's first step, with a compare entry in the canvas before anything becomes the default (decided since: the refinement of 2026-12-24 below). Displays at scale 2 and above are not changed.

## Refinement, 2026-12-16: the three redrawn filled twins are taken

Three of the first filled twins were judged weak and redrawn: calendar, share and copy. Shown the first versions beside the redraws in the canvas, the owner chose, in the task board's app (T031): "All three redraws: calendar, share and copy". The orchestrator had recommended the calendar redraw only. The work is T043.

## Refinement, 2026-12-24: how icons are fitted on a 1x display

On a display at scale 1 an icon of up to 16 px is fitted when it is first drawn, not made ahead. Its stems have their edges on whole pixels; a line on the icon's center stays centered, and soft. A larger icon, and any icon at another scale, is drawn as it is.

The question was the line in the middle. At 12, 14 and 16 px an icon's center falls between two pixels, so a line one pixel wide is either sharp and half a pixel off, or centered and soft. The first fitted drawings were sharp, and the owner saw it on 2026-12-22: "for icons like the + button that are centered, the fitted version is off of center."

Seven ways were shown side by side at the three sizes (T041):

- today's drawing;
- a stroke of a whole number of pixels, with nothing moved;
- every stem fitted;
- every stem fitted, only in icons that have a straight one;
- the same, with the lines on the center kept centered and soft (chosen);
- the same, with those lines two pixels wide, so centered and sharp but heavier than the lines beside them;
- every line two pixels wide.

The orchestrator leaned to the fifth: it is centered and even, at the price that a plus and its like stay soft. Two-pixel center lines make an icon uneven, with a bold plus beside a thin check. Two pixels everywhere is even but about twice as heavy as the same icon at scale 2, and closes up small shapes.

The owner chose it, in the task board's app: "Yes for centered lines kept, soft. But let's schedule some testing on a real 1x screen at some point so that I can confirm that it's really the best approach. We can always switch to option 1 later if it turns out not to be amazing." Option 1 is the first of the seven, today's drawing. The owner gave no further reason, and none is added here.

The limit of 16 px is the orchestrator's, set the same day: the owner chose from icons of 12, 14 and 16 px. Above them a line's width would jump, at the controls' stroke from 1 px in an icon of 20 px to 2 px in one of 22, which nobody had been shown.

So the choice is made from pictures and stands until that look, which is task T1131. It shows icons of 18 to 24 px both ways too, and the owner decides there whether the fit goes further. The way back is a switch, `KIT_ICON_FIT=0`.

What was accepted: a plus, a minus and other centered lines stay as soft as they were. Fitting costs about 0.09 ms the first time an icon is drawn at a size, and nothing after. Fitted drawings made ahead, the other way to build it, would have added about 1 MB to the icon package for three sizes only, and a component would have had to know its display's scale.

## Supersedes and superseded by

Answers Q81. Completes the icon item of D62.

## Where the detail lives

- [kit/design/icons/README.md](../kit/design/icons/README.md)
- [kit/design/icons/lucide-filled/README.md](../kit/design/icons/lucide-filled/README.md)
- [kit/docs/icons-at-1x.md](../kit/docs/icons-at-1x.md): icons on a display at scale 1
- [specs/13-app-framework.md](../specs/13-app-framework.md), section 8
