---
id: T614
title: Style: a transition class beside a spring class silently overrides the spring
status: in-progress
owner: t451-window-align
area: kit
created: 2026-12-23
updated: 2026-12-23T18:22Z
blocked: waiting for the owner's answer
waiting: the owner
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
