---
id: D163
title: Continuous improvement agents that stress-test the desktop and report bugs
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/00-vision.md
---

# D163: Continuous improvement agents that stress-test the desktop and report bugs

The project will run agents continuously against the desktop environment. They use it hard, look for behaviour that is not what is expected, and open a bug report for each thing they find.

**Status:** decided on 2026-12-17 by the owner, as part of the longer-term plan. Not designed or built ([Q159](../specs/open-questions.md)).

## The decision, in the owner's words

> "Also to add to the longer term plan: setup continuous improvement agents that stress test the desktop environment and open bug reports when things don't behave as expected."

## Options considered, and why

The owner stated this as a goal for the longer-term plan and gave no reason with it. No options were compared. It fits two things already decided: the OS is meant to be driven by agents as easily as by people, and the project aims at a commercial product's reliability ([D139](D139-open-source-product-standard.md)).

## What it costs, and what is not known

The orchestrator's observations.

- **"As expected" needs a reference.** An agent can only call something a bug against a statement of what should happen: the interface guidelines the desktop follows ([D063](D063-the-classic-macos-guidelines-are-the-ux-reference.md)), the specs, the components' own documented behaviour, and plain invariants (nothing crashes, hangs, leaks, or draws a wrong frame). The better those are written down, the fewer false reports.
- **Where they run.** Against the real desktop in a VM built from `main`, and for hardware-specific behaviour on lab machines, whose time is shared and short. The agent desktops the OS will provide (pillar 7) are the natural place once they exist: an invisible desktop per agent, with a way to see and act on it.
- **Where reports go.** The project's task board is the first candidate, as tasks in the area's inbox for its coordinator to triage; public issues on the repository are the other. A flood of duplicate or wrong reports is the main risk, so reports need a reproduction, evidence (a recording, a log) and a check against what is already filed.
- **Cost.** Agents running all the time cost tokens and machine time every day. How many, how often and on what budget is the owner's to set.
- **It is a standing process, not a feature of the OS**, though it will exercise the OS's own agent interfaces before users do.

## Links

- The vision: [specs/00-vision.md](../specs/00-vision.md).
- Open design: tracker Q159; board task T072.
