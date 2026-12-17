---
id: D119
title: Sleep and power management on laptops are paramount
status: decided
date: 2026-12-11
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D166]
specs:
  - specs/00-vision.md
  - specs/04-state-model.md
  - specs/05-agent-runtime.md
---

# D119: Sleep and power management on laptops are paramount

Proper sleep support on laptops is a requirement that is not traded away for anything else. A laptop sleeps when its lid closes, loses little battery while asleep, and wakes at once with everything working.

**Status:** decided on 2026-12-11 by the owner. It is a requirement, like [D37](D037-safe-agent-work.md) (agent work is safe) and [D102](D102-os-integrity-guarantee.md) (the OS is exactly what was shipped). Nothing is designed yet; the workstream is open question Q115.

## Context

Until this point the specs had treated sleep in passing: the state model drops hibernation (saving memory to disk and powering off) in the first version, and agents are frozen while the machine sleeps. The first real hardware includes laptops ([D117](D117-first-hardware.md)).

## Options considered

No options were put to the owner. The owner stated the requirement.

## Why

The owner: "One thing to make clear in the plan: proper sleep support on laptops is paramount. It's one of the primary reasons why people hate Windows laptops. If there's one thing we can't compromise on it's power management and sleep support."

## Costs and accepted consequences

- Every later decision is checked against this requirement.
- Some things already written may conflict with it and must be re-examined (Q115):
  - The state model drops hibernation in the first version, but moving from sleep to hibernation after a while is the usual way to stop a sleeping laptop draining its battery. Kernel lockdown under Secure Boot may forbid hibernation (not verified for our configuration).
  - Whether a user's folder key stays in memory during sleep, which bears on [D120](D120-tpm-bound-user-folders.md).
  - Agents are frozen by sleep, which may not be wanted on a laptop on mains power.
  - Nvidia drivers and Apple Silicon each have their own sleep problems.
- Meeting it on each first machine means measuring sleep states and overnight drain, and testing sleep and wake cycles on real hardware for every release. None of this is started.

## Supersedes and superseded by

Supersedes nothing.

## Where the detail lives

- [00-vision.md](../specs/00-vision.md): the requirement.
- [04-state-model.md](../specs/04-state-model.md) sections 1.4 and 5: suspend and hibernation, marked for re-examination.
- [05-agent-runtime.md](../specs/05-agent-runtime.md): agents and sleep.
