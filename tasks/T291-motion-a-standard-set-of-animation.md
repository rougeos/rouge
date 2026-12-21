---
id: T291
title: Motion: a standard set of animation curves and durations for the system and for apps
status: in-progress
owner: motion agent
area: kit
created: 2026-12-21
updated: 2026-12-21T04:01Z
---

## Goal

The owner, 2026-12-21, answering the notifications task (T203):

"let's have another agent work on standard animation curves that we can use throughout the system (and offer to apps) so that we stop re-inventing the wheel every time. Let's make sure to find reference and best practices online for this work."

What exists: a Motion section in the design tokens with a few durations, three cubic curves and two springs, and many one-off curves and durations in components and in the desktop prototypes (window entrance, overlays, the notification column, the launcher, the lock screen).

To do:
- Find what the established systems publish (their sets of durations, easing curves and springs, and the rules for which to use when) and what we use today, every one-off included.
- Propose one small named set for the system and for apps: what each is for, its values, how a developer writes it in TSX and in Rust, and what happens under reduced motion.
- Show the set in the canvas so each can be felt and compared with the references.
- After the owner's choice: move the components and prototypes onto it.

## Done when

- [ ] A research note with the references' published values and an inventory of every curve and duration we use today
- [ ] A proposed named set, with a canvas entry where each curve is felt on real motions (a panel sliding, a popover appearing, a thing changing size, a dismissal)
- [ ] The owner has chosen; the choice is recorded as a decision
- [ ] Components and prototypes use the set, with a check that no one-off curve remains

## Log

- 2026-12-21T04:01Z Started: reading the Motion tokens, the style system, the components and prototypes, and the earlier tasks' feedback; web research on the references in parallel
