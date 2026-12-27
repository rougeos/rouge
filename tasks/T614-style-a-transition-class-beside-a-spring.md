---
id: T614
title: Style: a transition class beside a spring class silently overrides the spring
status: in-progress
owner: t451-window-align
area: kit
created: 2026-12-23
updated: 2026-12-26T09:53Z
waiting: the owner
preview: canvas kit/t614-notch-title: Desktop: a new song's title under the notch, three speeds
---

## Goal

Found by the motion agent while writing the inventory of animations (T291), 2026-12-23, confirmed by reading the style resolver in TypeScript: a `transition` class written beside a spring class overrides the spring, whatever the order of the two.

So `transition spring-smooth` moves on the plain 0.15 s transition and not on the spring. The now-playing pill's title is written that way and moves in 0.15 s where 0.5 s was meant. The Rust resolver reads the same way; it was not run.

To do:

- decide the rule (the coordinator's lean: a spring or motion class always wins over a bare `transition`, in both resolvers, since nobody writes a spring to have it ignored) and write it in the style package's README;
- a unit test in both resolvers, and a check over the library, the shell and the apps for every place the pair is written today, with what each place does before and after;
- the places the owner has already judged (the pill's title among them) do not change their motion without the owner seeing it: each is listed with its before and after, and shown in a compare where the difference can be seen.

## Choice

In the now playing prototype around the notch, the title of a new song opens out of the black for a moment. How fast should the black grow?

Today it takes 0.15 s. It was written to take 0.5 s, and a fault in our styles hid that. The fault is repaired, and I kept 0.15 s so that nothing you have seen changes unasked.

I recommend 0.3 s: it is our standard motion for a change of size, and the panel beside it opens in the same time.

1. 0.3 s, the standard motion for a change of size
2. 0.15 s, as today
3. 0.5 s, as it was first written
4. Show me the three side by side first

Lean: 1

## Answer

- 2026-12-26T09:45Z wrote: Show me what you're talking about in a preview.

## Thread

- 2026-12-26T09:47Z agent, state: making a small preview: the three speeds one above the other, playing by themselves
- 2026-12-26T09:49Z agent, state: the preview is made; checking that it plays before I say so, a few minutes
- 2026-12-26T09:53Z agent, iteration 1: Press Open Preview: the three speeds are one above the other, and the same song changes on all three at once.
  - what it is: on a laptop with a notch, when the song changes, the black under the notch grows for 3 seconds to show the new title, then goes back up
  - the question is only how fast the black grows and goes back: 0.15 s as today, 0.3 s (our standard for a change of size, what I recommend) or 0.5 s
  - it plays by itself every 5 seconds; choose "When I press" to play it with Next Song instead
  - your turn: which of the three, or another time to try

## Done when

- [x] The rule written and held by a test in both resolvers
- [x] Every place that writes the pair listed with its motion before and after; nothing the owner judged changes unseen
- [ ] Landed on main; the apps coordinator told

## Log

- 2026-12-23T17:18Z assigned: t451-window-align
- 2026-12-23T17:19Z started
- 2026-12-23T17:32Z The rule, in both resolvers on kit/t679-style-drops: a spring-* or motion-* class wins over transition beside it, whatever the order, at rest or under a variant. A duration-* or ease-* beside a spring is an error (it would do nothing), but where it times an entrance and an exit alone. Of a spring and transition-none, the later one wins.
  - Every place that writes the pair, from the compiled styles of all 375 modules: three, all of the notch's title pill, which the owner has seen.
  - the pill (nowPlayingNotch.tsx, Pill): 0.15 s before; 0.5 s, no bounce, by the rule
  - the pill's inside curves that travel with it (nowPlayingNotch.tsx, Shape): the same
  - the curves' fade (barFillet.tsx): the same
  - They keep their 0.15 s: spring-smooth is taken out of the three, and their compiled motion is the same as before. What they take is the owner's to say.
- 2026-12-23T17:50Z The three places are with the coordinator as a question for the owner: 0.3 s (the standard Resize, recommended), 0.15 s as today, or 0.5 s as it was written. Nothing waits for it: they keep 0.15 s until then.
- 2026-12-23T17:56Z asked: In the now playing prototype around the notch, the title of a new song opens out of the black for a moment. How fast should the black grow? Today it takes 0.15 s. It was written to take 0.5 s, and a fault in our styles hid that. The fault is repaired, and I kept 0.15 s so that nothing you have seen changes unasked. I recommend 0.3 s: it is our standard motion for a change of size, and the panel beside it opens in the same time. (1: 0.3 s, the standard motion for a change of size; 2: 0.15 s, as today; 3: 0.5 s, as it was first written; 4: Show me the three side by side first)
- 2026-12-23T18:22Z checked: The rule written and held by a test in both resolvers
- 2026-12-23T18:22Z checked: Every place that writes the pair listed with its motion before and after; nothing the owner judged changes unseen
- 2026-12-26T09:45Z answered: Show me what you're talking about in a preview.
- 2026-12-26T09:47Z The owner asks to see it: a design round on kit/t614-notch-title, a canvas entry with the three speeds playing the same change of song at once
- 2026-12-26T09:49Z preview: canvas kit/t614-notch-title: Desktop: a new song's title under the notch, three speeds
- 2026-12-26T09:49Z The preview is on kit/t614-notch-title at a87c4eb13: one entry, the three speeds one above the other, the same song changing on all three
  - types clean, drawn off screen in light and dark
  - a hosted run (gh-51930508972) plays it and reads the three frame by frame before it is posted
- 2026-12-26T09:53Z The preview plays as meant, read frame by frame in a headless canvas (gh-51930508972), and is posted to the owner as iteration 1
  - 0.15 s: 90% of the way after 99 ms, at rest after 211 ms
  - 0.5 s: 90% after 323 ms, at rest after 709 ms
  - 0.3 s: between the two; only its end was timed cleanly, 211 to 241 ms from 90% to rest, as a 0.3 s spring gives
  - "When I press" stops it changing by itself, and Next Song plays one change
  - the branch is for choosing only: the speed that is chosen replaces the $pace variants, then the checks and a run
