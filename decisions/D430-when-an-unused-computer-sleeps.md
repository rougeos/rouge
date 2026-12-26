---
id: D430
title: A computer that nobody uses sleeps after 10 minutes on battery and 30 plugged in
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D166]
specs:
  - specs/22-sleep-and-power.md
---

# D430: When a computer that nobody uses goes to sleep

A computer that nobody uses goes to sleep by itself after 10 minutes on battery and after 30 minutes plugged in. When something wakes it and nobody then touches it, it sleeps again after 2 minutes, on battery and plugged in alike. Settings can change the times, and can switch sleep off while the computer is plugged in.

**Status:** decided on 2026-12-26 by the owner, answering task T090 with the first of three options, as recommended. Not built yet.

## Context

Until now only the person, the lid or the power button put the computer to sleep. [D166](D166-three-sleep-rules.md) had decided that a wake which nobody follows goes back to sleep, without saying after how long. On the lab desktop a USB device once woke the computer 14 minutes into a sleep with no key pressed, and it then stayed on.

A film, a call, a remote sign-in or an agent at work keeps the computer awake in every one of the options. A desktop computer counts as plugged in.

## The options

1. 10 minutes on battery, 30 plugged in, and 2 minutes after a wake that nobody follows. Chosen.
2. The same on battery and after such a wake, but never by itself when plugged in.
3. Sooner: 5 minutes on battery, 15 plugged in, 1 after such a wake.

## Why

The owner took the recommended option and added: "Also, yes we'll need settings to change this, like disabling sleep on power adapter for example."

The reason given with the recommendation: two minutes are enough to look at the screen without touching anything, and Windows waits at least as long.

## Costs and consequences accepted

- Work that runs without a person and without saying so (a long build in a terminal, for one) is stopped by the sleep after 30 minutes. What must go on has to say that it is at work.
- Every sign-in session has to tell the system when it is not in use. That is the desktop's part (T1552); the system's part waits for it.

## Links

- [D166](D166-three-sleep-rules.md), [D119](D119-sleep-and-power.md)
- [specs/22-sleep-and-power.md](../specs/22-sleep-and-power.md)
- Tasks T090 and T1552
