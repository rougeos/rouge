---
id: D214
title: Content that changes in place cross-fades with a blur, through one standard control (CrossFade); the blur fade is the framework's standard fade
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D201]
specs:
  - kit/packages/components/README.md
  - kit/packages/style/README.md
  - specs/13-app-framework.md
---

# D214: A standard blur cross-fade for content that changes

When a piece of content changes in place (a title, a status line, an icon, a small group), the
old content leaves where it stood, blurring as it fades, while the new one sharpens as it fades
in. The component library has one control for this, `CrossFade`, and the fade that blurs
("blur fade") is the framework's standard fade for entrances, exits and changes, not a one-off of
the animated number.

**Status:** decided on 2026-12-21 by the owner, in three remarks the same day (below). It refines
[D201](D201-controls-to-build-first.md), which had agreed one lively piece, the animated number,
and said the exceptions to the motion rules that others would need were not agreed: this is a
second agreed exception, for a control's own changes only.

## Context

The design's rule is that nothing animates in or out by default (no entrance animations; D63's
classic guidelines). The animated number (D201, task T283) was the first agreed exception. While
judging it, and then a prototype of a "now playing" item in the bar (task T313) whose title
changed with the same effect done by hand, the owner asked for the effect as a standard.

## Options considered

No list of options was put to the owner. What existed before: a plain fade for the animated
number; the same effect written by hand in each prototype that wanted it (the now-playing item,
the lock screen's centered group).

## The decision, in the owner's words

- On the animated number (T283): "It should blur fade and not just fade. That will be the case
  for many animations, so let's make sure we support that."
- On the now-playing prototype (T313): "The blurcrossfade is a good effect, we should have a
  standard control for this, other than animated number."
- On the control's first version, in its design round (T318): "Looks good for a first version,
  ship it!"

## Why

The owner's reasons are in the remarks: the effect is good, and it will be wanted in many places,
so it should exist once. No further reason was given.

What "a first version" was when the owner approved it (the agent's defaults, judged in the
round): a fade of 0.25 s; the blur sized from the content (an eighth of its smaller side, 2 to 12
points); the box taking the new content's size on a spring, so that what sits beside it slides;
a change that arrives during a cross-fade waiting for it to end and then going to the latest;
under reduced motion, a short plain fade.

## Costs and consequences accepted

- A second standing exception to "nothing animates in or out", for a control's own changes only.
  It does not make entrances animate by default anywhere else.
- The blur at text sizes is weak with the by-size rule (a line of text blurs by 2 to 3 points),
  and the blur keeps step with the fade. The owner's round on the animated number is settling a
  rule for text sizes and a blur that trails the fade; when those land, this control takes them
  with no change of its own. Until then its look on text is the first version's.
- Not checked in motion on a real GPU by an agent: the middle of a change was seen in held stills
  and frame by frame through the frame recorder. Right-to-left alignment waits for the layout to
  map it.
- The hand-written copies in prototypes move to the control when their own rounds end.

## Refined 2026-12-22 (T342): a change during a cross-fade is held

Decided by the owner in a design round (task T342).

A change that comes while a cross-fade plays waits for it to end, and then the control goes to the
latest content, skipping those in between. This is now the control's one behaviour: the option
that chose between ways (`whileChanging`) is removed.

The question came from the now-playing round (T313), where quick presses on Next made the title
lag behind what changed with it. The owner compared three ways side by side in the control's
entry:

- **Held**: wait for the fade in progress to end, then go to the latest (the first version's).
- **At once**: start every change at once, the content that was arriving leaving from where it is.
- **At once, replacing a young arrival**: put the latest content in place of what is arriving
  while it is young, and start at once after.

The owner, 2026-12-22: "Ok yeah the held strategy is good. Ship it."

Measured on the workflow's runners with a fade of 250 ms:

- Three changes 60 ms apart: held shows the latest 260 ms after the first, as two fades back to
  back, and never shows the middle one; at once shows the latest at 126 ms, with up to four
  layers drawn in one frame; replacing, at about 150 ms.
- A stream of changes every 5 ms, or every frame: with held, the most opaque layer never falls
  under about half (the lowest seen 0.50, where one fade crosses the other; median 0.91); at once
  was near blank, under half in 53 of 68 frames (median 0.03).

Cost accepted: under quick changes the latest content comes up to one fade later than it could.



Refines D201. Supersedes nothing.

## Where the detail lives

- The control: `kit/packages/components/src/crossFade.tsx`, its entry "Blur cross-fade" in the
  canvas, and its row in `kit/packages/components/README.md`.
- The fade itself (`blur-fade` classes): `kit/packages/style/README.md`.
- Tasks T318 (the control), T283 (the animated number), T313 (the now-playing prototype).
