---
id: T291
title: Motion: a standard set of animation curves and durations for the system and for apps
status: in-progress
owner: motion agent
area: kit
created: 2026-12-21
updated: 2026-12-21T05:15Z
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

- [x] A research note with the references' published values and an inventory of every curve and duration we use today
- [x] A proposed named set, with a canvas entry where each curve is felt on real motions (a panel sliding, a popover appearing, a thing changing size, a dismissal)
- [ ] The owner has chosen; the choice is recorded as a decision
- [ ] Components and prototypes use the set, with a check that no one-off curve remains

## Log

- 2026-12-21T04:01Z Started: reading the Motion tokens, the style system, the components and prototypes, and the earlier tasks' feedback; web research on the references in parallel
- 2026-12-21T04:11Z Research gathered from the published sources (Apple HIG and developer documentation, WWDC23 'Animate with springs', Material 3 tokens in the Android, Web and Compose sources, Fluent UI tokens, Carbon, CSS Easing 2, Motion, react-spring, Reanimated, libadwaita, NN/g, WCAG 2.3.3).
  - Framework read:
  - springs are SwiftUI's duration and bounce exactly and retarget keeping their speed;
  - a cubic curve that stays inside 0..1 on a change is run as a spring of its duration (not the curve), an accelerating curve on a change is a build error, enter and exit play any cubic exactly;
  - no way to hand a gesture's speed to a spring from app code;
  - no delay;
  - reduced motion is the renderer's own and not visible to apps.
- 2026-12-21T04:17Z Pushed a first cut to kit/t291-motion (90a4facb, [skip ci]):
  - apps/canvas/entries/motion-set.ts (the purposes, the candidate sets A, B and C, today's values and nine reference sets, the curve arithmetic),
  - motion-standard.canvas.tsx (two entries in Foundations/Motion),
  - a unit test and a behaviour part 'motion-set' in shard 2 that reads each motion frame by frame.
  - Remote run 20261221-041728-7343 building and checking it; writing the note meanwhile.
- 2026-12-21T04:31Z Note written: kit/design/motion.md (references with values and sources, inventory of 26 values with 15 one-offs, the framework's limits, six purposes in three candidate sets, developer syntax, reduced motion, recommendation A).
  - Canvas entries pictured off-screen; text widths fixed.
  - The behaviour check's one failure was the inspect interface reporting a scaled element at rest as moving (its drawn rectangle differs from its layout's); the check now reads two agreeing frames for it.
  - Pushed 96b346c3 without [skip ci] for the workflow.
- 2026-12-21T04:42Z Behaviour check on the build machine:
  - a motion of set C jumped when a page-stepped fade's first instant frame landed in the same frame as the animated batch that started the spring beside it;
  - the page now waits 50 ms before its first stepped frame (values still timed from the start).
  - A motion that shows no frame between its ends is played once more and the check says so. Pushed f2856edd; workflow run and a double remote run of the part going.
- 2026-12-21T04:53Z Found the cause of the jumps: an instantly() commit that changes nothing leaves the next commit instant (packages/react/src/reconciler.ts, flush returns before clearing pendingAnimate).
  - Confirmed: stepping the panel's fade only when drawn made C's panel move again (two passes of the part clean on the build machine at 5480065c).
  - Not fixed in the reconciler (out of this task's scope); recorded in the note's limits. Pushed 6cdb247f; workflow run started.
- 2026-12-21T04:53Z checked: A research note with the references' published values and an inventory of every curve and duration we use today
- 2026-12-21T04:53Z checked: A proposed named set, with a canvas entry where each curve is felt on real motions (a panel sliding, a popover appearing, a thing changing size, a dismissal)
- 2026-12-21T05:15Z Coordinator relayed the owner's blur-fade request: added to the note (in every set where a fade is, radius an eighth of the smaller side, 2 to 12 pt, a choice for the owner); canvas will show it once T283's branch lands. Workflow run 50731240791 (6cdb247f): build, unit-pictures, conformance and behaviour-1 green; behaviour-2 still running after about 25 minutes, past the expected end; waiting on it.
