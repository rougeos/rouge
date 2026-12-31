---
id: D229
title: The standard motion is a set of springs with no bounce, one per purpose; the switch keeps its own
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D249, D254, D274]
refines: []
specs:
  - kit/docs/motion.md
  - kit/design/motion.md
  - kit/design/theme.css
  - kit/design/tokens.md
---

# D229: The standard motion

Everything that moves in the system and in apps takes one of six purposes, each a spring with no bounce given by its duration: Appear (0.25 s in, 0.2 s out), Move (0.4 s, 0.3 s), Resize (0.3 s), State (0.2 s), Follow (0.3 s, from the gesture's speed) and Dismiss (0.4 s, 0.25 s). The switch keeps the motion it has.

**Status:** decided on 2026-12-23 by the owner, in the design round of task T291, "for now": the owner means to look again at a little bounce after some use.

## Context

Every prototype and component had chosen its own curve and duration. A survey of the code found 26 motion values in use or declared, 15 of them one-offs, and no two prototypes sharing a value; the tokens' durations formed no scale. The owner's feedback on those prototypes kept returning to the end of a movement ("faster, with less bounce, and a smooth end"; "a softer end for the curve of the movement").

The owner asked for a standard on 2026-12-21, answering the notifications task (T203): "let's have another agent work on standard animation curves that we can use throughout the system (and offer to apps) so that we stop re-inventing the wheel every time. Let's make sure to find reference and best practices online for this work."

The work gathered what Apple, Google's Material, Microsoft's Fluent and IBM's Carbon publish, listed what we used, and proposed one set of six purposes in three forms (`kit/design/motion.md`). The owner was asked to choose between them, with a tempo and a bounce, and answered instead on 2026-12-21: "Can you give me a preview here so that we can quick iterate? Ask the coordinator for info on how to do this." The choice was then made in a design round: a canvas window where each set played seven real motions (a panel, a popover, a card resizing, a toggle, a row removed, a notification cleared, a card dragged and let go) beside the references, with a tempo switch, slow motion and reduced motion.

## Options considered

- **A: springs for everything, no bounce.** Apple's model since 2023. One model; it never jumps when interrupted; a spring with no bounce has a long, soft end. An exit cannot accelerate away: it is short and fades.
- **B: cubic curves on a duration scale.** Material's easing tokens on desktop durations, as Fluent and Carbon work. Exits accelerate away and durations are exact; an interrupted motion turns back with a jump, and gestures still need springs, so two models.
- **C: springs to move, curves to fade.** Material's newer split. Fades end at a known time while movement keeps its soft end; two curves on one element, the most to build.
- **A+: A with a little bounce on every spring**, added in the round at the owner's request (2026-12-22: "Could we have a springs option with just a little bit of bounce?"), starting at 0.15 with a slider from 0 to 0.4.
- With each: a tempo (quicker ×0.8, as proposed, calmer ×1.25), and whether anything bounces by default.

## Decision and reasons

The owner, 2026-12-23: "Let's go for option A for now (springs no bounce). We'll see after some use if a little bounce can be useful. Don't update the current switch animation, I like it as-is."

The reason given is the owner's eye on the running preview, and the choice is stated as provisional: "for now … We'll see after some use if a little bounce can be useful." No other reason was given. The tempo was not named, so the durations are those proposed. The switch's motion (its thumb on a 250 ms overshoot curve played exactly, its track's color in 250 ms) stays as it is, by the owner's word.

## What it costs

- The framework runs A fully today: it is the renderer's own springs. What a purpose cannot do yet is in `kit/docs/motion.md`: one spring per element for both ways (an exit on a purpose's shorter `-out` spring needs the core to take an exit curve per element), no way to hand a gesture's speed to a spring from app code, no delay.
- An exit cannot accelerate away, as a curve's can; it relies on being short and fading.
- A spring with no bounce is still moving, by less than a pixel, for a while after it looks done; a check reads its end at about 1.5 times the duration.
- Moving the components, the core's defaults and the prototypes onto the set is work of its own, place by place; places the owner has settled in their own rounds are left as they are unless the owner says otherwise.

## What it does not decide

- Whether a little bounce is used anywhere (the owner will look again after some use; the canvas keeps A+).
- The blur fade's radius (an eighth of the element's smaller side, 2 to 12 pt, as proposed; not asked in this round).
- Which places adopt the set first: asked of the owner separately (the notification center named first, 2026-12-23: "Let's explore that parts of the system could benefits from these curves today. I'm thinking probably the notification center worker for example."). Answered the same day; see the next section.

## Where it is used (added 2026-12-23)

The owner, in T291's thread, asked about four places: "1. Notification column: the agent working on it already picked the standard spring. Coordinate with it. I believe the delay and maybe other values to be lower. 2. For appearing and leaving, yes let's move to the spring. For dropdowns and menus: instant entrance, and standard exit. 3. Motion: yes. 4. Resize: yes."

- The notification column keeps what its own round settles (T203).
- What appears and leaves, a dragged thing's return and changes of size take the set (T291).
- Dropdowns and menus open at once and leave with the standard exit (T760). Until it is built they also close at once.
- Tooltips and dialogs were not asked about and stay as they are.

## Links

- Task T291 (the research, the round, its thread).
- `kit/docs/motion.md`: the standard, its classes and tokens, reduced motion.
- `kit/design/motion.md`: the references' published values and the inventory.
- `kit/design/theme.css` (`--motion-*`) and `kit/packages/style/utilities.css` (`motion-*`).
