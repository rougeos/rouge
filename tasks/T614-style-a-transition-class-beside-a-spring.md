---
id: T614
title: Style: a transition class beside a spring class silently overrides the spring
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T04:25Z
---

## Goal

Found by the motion agent while writing the inventory of animations (T291), 2026-12-23, confirmed by reading the style resolver in TypeScript: a `transition` class written beside a spring class overrides the spring, whatever the order of the two.

So `transition spring-smooth` moves on the plain 0.15 s transition and not on the spring. The now-playing pill's title is written that way and moves in 0.15 s where 0.5 s was meant. The Rust resolver reads the same way; it was not run.

To do:

- decide the rule (the coordinator's lean: a spring or motion class always wins over a bare `transition`, in both resolvers, since nobody writes a spring to have it ignored) and write it in the style package's README;
- a unit test in both resolvers, and a check over the library, the shell and the apps for every place the pair is written today, with what each place does before and after;
- the places the owner has already judged (the pill's title among them) do not change their motion without the owner seeing it: each is listed with its before and after, and shown in a compare where the difference can be seen.

## Done when

- [ ] The rule written and held by a test in both resolvers
- [ ] Every place that writes the pair listed with its motion before and after; nothing the owner judged changes unseen
- [ ] Landed on main; the apps coordinator told
