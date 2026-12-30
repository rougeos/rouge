---
id: D568
title: 32-bit programs go on through a translator of our own, and Steam is tried with it
status: decided
date: 2026-12-29
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/03-app-model.md
---

# D568: 32-bit programs go on through a translator of our own, and Steam is tried with it

The part of Linux that serves 32-bit programs stays blocked for every app. A small program of ours, inside the app's own sandbox, takes each request of a 32-bit program and asks Linux for the same thing in today's way. We carry on with it, and try Steam with it on one test computer.

**Status:** decided on 2026-12-29 by the owner, answering task T1954. The translator is built and off in every image. Whether people get it is asked again after the trial.

## Context

Steam starts every game with a small 32-bit program, and many games from before about 2015 are 32-bit themselves. Our system blocks all of them: the old part of Linux that serves them had at least 20 security holes in about ten years, and a hole there can give a hostile app the whole computer.

On 2026-12-27 the owner had said about asking the person whether to allow it: "I don't want to ask for now, let's do more research first." A trial with free programs followed. A game launcher, a free game for Linux and the same game for Windows ran with the translator, and showed their windows about as fast as without it.

## Options considered

1. **Carry on, and try Steam** on the test computer, with a new, free account made only for this. Recommended by the coordinator.
2. Carry on, without Steam for now.
3. Stop: 32-bit programs stay blocked, and Steam does not run.
4. A small virtual machine in which Steam runs. Nearly everything should work there. Months of work, less speed, more memory, fewer features on Nvidia cards. Not tried.
5. Allow the old part of Linux for chosen apps, asking the person once for each. Little work. At least two of the known holes could have given control of the computer.

## The owner's answer

> Carry on, and try Steam on the test PC with a new, free account made only for this

## Why

The owner gave no reasons beyond the choice. The reasons it was recommended for: the block stays, for every app and without a question; and it shows soonest whether Steam works.

## What it costs

- About 10,000 lines of our own code to look after for as long as we offer this, and each new Linux version to read for it.
- The processor works a quarter to a third more in a simple game's menu. What that does to a battery is not measured.
- A fault in the translator can harm the app that uses it. That it stays inside the sandbox is what two outside reviews have to show before the trial.
- While the trial account is signed in, whoever works on the test computer could use it, and Valve could block it. So it is a new account, which the owner makes, and signs in to, alone.

The work stops if a review shows that a hostile app can do more with the translator than without it and that cannot be closed, or if Steam runs for two days and no game has started. Options 4 and 5 are then open again.

## Supersedes and superseded by

Nothing.

## Where the detail lives

- [The app model](../specs/03-app-model.md)
- [The translator](../os/translate-32/README.md)
- Tasks T1954, T2408, T2700 and T2701
