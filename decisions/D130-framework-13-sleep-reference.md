---
id: D130
title: The Framework 13 is the reference machine for sleep, for now; the board is the Intel Core Ultra X7 358H
status: decided
date: 2026-12-11
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/22-sleep-and-power.md
---

# D130: The Framework 13 is the reference machine for sleep, for now; the board is the Intel Core Ultra X7 358H

Sleep and power work is measured and qualified first on the Framework Laptop 13, with the Intel Core Ultra X7 358H board. Sleep on the MacBook Air M5 is looked into by a separate agent and is not part of the orchestrator's work for now.

**Status:** decided on 2026-12-11 by the owner. It answers questions 5 and 6 of the sleep plan ([22-sleep-and-power.md](../specs/22-sleep-and-power.md) section 9) and names the board left open by [D117](D117-first-hardware.md).

## Context

[D119](D119-sleep-and-power.md) makes sleep and power management on laptops the one thing not to compromise on. [D117](D117-first-hardware.md) names the first machines: a MacBook Air M5 and a Mac mini M6, a Framework 13 and probably an Alienware desktop. The sleep plan found that these two decisions conflict on the Macs: under Linux today, by the Asahi project's own reports, sleep does not work on M3 machines and M4 and M5 machines are not supported (section 4.3, not verified by us). The MacBook Air M5 therefore cannot meet D119 soon through anything we control.

The plan also asked which Framework 13 board to use, and leaned towards the AMD Ryzen AI 300 because AMD's kernel engineers maintain the sleep debugging guide and tools; it named the Intel Core Ultra Series 3 board as the newer alternative, certified by Ubuntu but with fewer months of user reports.

## The decision, in the owner's words

"We'll have an agent look into sleep on M5, so that's not your responsibility for now. But yes, we can consider Framework the reference for now. The board will be the Ultra X7 358H."

## Options considered

- **Reference machine:** the MacBook Air M5; or the Framework 13, with the Macs marked "sleep unreliable" until upstream changes (the orchestrator's recommendation). The owner chose the Framework 13 "for now" and assigned Mac sleep to separate work, so the Macs are not marked either way by this decision.
- **Board:** AMD Ryzen AI 300 (the plan's leaning); Intel Core Ultra Series 3. The owner named the Intel Core Ultra X7 358H. No reason was recorded.

## Why

For the reference machine, the owner accepted the recommendation, with "for now". For the board, the owner stated the choice without a reason; the record does not supply one.

## Costs and accepted consequences

- The sleep targets (P1 to P10 in the plan) are first measured on one machine. What holds there says nothing about the Macs.
- On an Intel board the diagnosis tools are Intel's: the `pmc_core` counters, `sleepgraph` and the S0ix self-test (section 6.2). The AMD guide and tools the plan leaned on do not apply.
- This board is recent, so there are fewer reports from other users to compare against (section 4.1). Our own measurements carry more of the weight.
- The outcome of the separate work on M5 sleep will have to be brought back into the plan; until then the plan's statement about the Macs stands as an unverified reading of upstream reports.

## Supersedes and superseded by

Supersedes nothing. It refines [D117](D117-first-hardware.md) (the Framework 13's board) and applies [D119](D119-sleep-and-power.md).

## Where the detail lives

- [22-sleep-and-power.md](../specs/22-sleep-and-power.md) section 4 (what is known per machine), section 6 (how we measure, and the rig) and section 9 (the questions).
