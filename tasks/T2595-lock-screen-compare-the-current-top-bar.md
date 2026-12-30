---
id: T2595
title: Lock screen — Compare the current top bar with softer controls
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T00:54Z
waiting: the owner
parent: T497
preview: canvas kit/t2595-lock-controls: Lock controls: four ways side by side; Lock controls A: today; Lock controls B: setup's soft controls; Lock controls C: dark smoke; Lock controls D: softer shape; Lock controls: states, dark background; Lock controls: states, bright picture; Lock controls: states, busy picture
priority: high
---

## Goal

Have a separate Kit agent show how the softer system controls from the fourth onboarding preview work on the lock screen. Compare them with the existing bar, including the open menus. Use the soft controls entry on kit/t497-look as a reference.

Owner, 2026-12-29, in T497

“For the soft controls, the look is interesting, but I need to see how it interacts with the lock screen. Get another agent to work on this in a different task and give me options. Not a blocker for you (re-use the existing look for now).”

## Thread

- 2026-12-29T11:28Z agent, iteration 1: Four looks for the lock screen's controls: A today, B setup's soft ones, C dark smoke, D today's color with a softer shape.
  - Start with 'four ways side by side', then open each one: its knobs change the background, the open menu, sign-in, and reduced transparency.
  - B can't be read on a bright picture. I'd pick C: soft like setup's, always readable; D is the smallest change.
  - The first Open Preview may take a few minutes to build.
  - your turn: B as it is anyway, C, D, or keep today's?

## Done when

- [ ] Give the owner lock screen options in Open Preview. Show the existing controls and the softer alternative against both bright and dark backgrounds with a menu open.
- [ ] Record the owner’s choice and tell Apps. Setup keeps the current standard bar while the comparison is open.

## Log

- 2026-12-29T11:20Z assigned: t2595-lock-controls
- 2026-12-29T11:28Z started
- 2026-12-29T11:28Z preview: canvas kit/t2595-lock-controls: Lock controls: four ways side by side; Lock controls A: today; Lock controls B: setup's soft controls; Lock controls C: dark smoke; Lock controls D: softer shape; Lock controls: states, dark background; Lock controls: states, bright picture; Lock controls: states, busy picture
- 2026-12-29T11:28Z Four ways on the canvas at 210729e1b4 (kit/t2595-lock-controls): today, setup's soft controls, dark smoke, today's color with a softer shape.
  - Contrast worst case, signs on a white picture with the lock's veil: today light 13.0 / dark 7.5, soft 1.8 (fails), smoke 7.9 (5.0 with no veil), softer shape 14.6 / 10.7.
  - Pictures made off screen with the module of T2575: main has no kept module for its Rust, so Open Preview will compile one first.
- 2026-12-29T11:29Z The coordinator looked at the pictures: B cannot be read over a bright or a busy picture, C and D can in all four backgrounds. The way of its choice is the owner's.
  - Found on the way: the ring of the keyboard's focus is weak on the bar in every way, today's too. It is made stronger in the way that is chosen.
- 2026-12-29T11:29Z assigned: kit-coordinator
- 2026-12-30T00:54Z priority: high
