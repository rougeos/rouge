---
id: T2683
title: Compositor: the screen stays dark when the computer wakes by itself
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T06:54Z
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
- 2026-12-30T02:45Z kit/t2683-dark-wake at c3f333305b: hosted unit tests, clippy and the sleep, lock and screen steps pass on both processors (at 30854341ec; the two later commits change the new step only).
  - The card path passes on a virtual card (desktop run 52661574008, at an earlier commit).
  - The check that an app keeping the screen on does not say 'somebody' at a clock wake was seen red, then green.
  - No desktop workflow run is green on the head yet, and nothing is tried on a laptop.
- 2026-12-30T02:45Z Read by the coordinator at c3f333305b: accepted, it goes into the 79th build.
  - The screens go out before the computer sleeps, and a wake by its own clock lights nothing and says that nobody is there, also while an app keeps the screen on.
  - Tests are green on both processors (gh-52663107654, gh-52663120366); a whole desktop run comes with the build.
  - Left for a laptop: how long the panel takes from the lid opening to the locked screen, and a wake by the clock seen by a person.
- 2026-12-30T06:52Z On main with the 79th build (1aee2b5fa9). Left: seen on a laptop, with the base's half.
- 2026-12-30T06:54Z Image 32 carries it. The base's half, who woke the computer, comes in image 33 (T2671); until then every wake counts as a person's, and the screen lights up as before.
