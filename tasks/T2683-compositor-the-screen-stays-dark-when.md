---
id: T2683
title: Compositor: the screen stays dark when the computer wakes by itself
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T01:55Z
parent: T2671
---

## Goal

Asleep on its battery, the computer wakes by itself about once a day, looks at the battery for ten seconds and sleeps again. Nobody asked for the screen then, so it stays dark until somebody touches something or opens the lid (T2671).

## Done when

- [ ] A wake by the clock lights no screen, not even for a moment: they are switched off before the sleep
- [ ] A key, the pointer, a finger or the lid's opening lights the screen, and the base is told that somebody is there, so that it does not sleep again
- [ ] A wake by a person is as fast as today
- [ ] Seen on a laptop

## Log

- 2026-12-30T01:46Z started
- 2026-12-30T01:55Z Built on kit/t2683-dark-wake: screens put out before the line on a sleep is let go, woke-by read on the login thread, a clock wake keeps them dark and says nobody; step dark_wake. Running hosted checks.
