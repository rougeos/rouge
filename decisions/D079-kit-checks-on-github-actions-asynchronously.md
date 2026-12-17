---
id: D79
title: The framework's full checks run on GitHub Actions, on standard runners, and nobody waits for them
status: decided
date: 2026-12-16
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/13-app-framework.md
---

# D79: The framework's full checks run on GitHub Actions, on standard runners, and nobody waits for them

The full suites of the app framework (build, unit tests, behaviour on drawn frames, pictures, conformance) run on GitHub Actions for every work branch and for `main`, on GitHub's standard hosted runners. They run asynchronously: work goes on while they run, and their result comes back to the agent and the coordinator when it is ready.

## Status

Decided on 2026-12-16 by the owner. The workflow is being built (T060); until it works, the suites still run on the owner's Mac.

## Context

On 2026-12-16 the framework work slowed to a few landings in an evening, and the owner asked what the bottleneck was. Measured the same day:

- Every agent's builds and tests, and the coordinator's own checks before each landing, ran in one Linux virtual machine of 20 GB on the owner's Mac (32 GB, shared with the owner's own work).
- One compile of the renderer's main crate takes about 14 GB of memory. Two at once put the machine deep into swap (the Mac's swap was 14.2 of 15.4 GB full), builds took several times longer, and frame-timing checks failed for lack of drawing time: a full check of one batch failed nine checks that passed, unchanged, on a quiet machine.
- The coordinator ran a full check of about 40 minutes before each landing, one at a time, and had stacked several changes into one batch, so one failure held all of them.

## Options considered

- **Stay on the Mac with fewer builds at once.** Done the same day as a stopgap (the renderer's main crate compiles one at a time across all agents; changes of TSX and styling only get a short check). It removes the thrashing; it does not add capacity.
- **GitHub Actions on standard runners (chosen).** Free for a public repository; each branch gets its own machine, so checks run side by side and off the owner's Mac. A standard runner has 16 GB, close to the compile's 14 GB, and a turnaround of 15 to 30 minutes.
- **GitHub's larger runners.** More memory, billed by the minute. Not now: the owner, "Let's try standard runners first."
- **A dedicated build machine.** The owner will arrange one, "but in a little bit." It would serve the agents' own edit-build-test loop, which Actions does not.

## Why

The owner's words: "Yes. And there are ways to free up A LOT of space on github runners. Look at our Davinci Resolve flatpak for inspiration." "Let's try standard runners first. The most important is that we ran the checks async so that we're never blocked on them."

## Costs and accepted consequences

- A result arrives 15 to 30 minutes after a push, when the agent has moved on. A red result is then fixed forward or the change is taken back; this is accepted as the price of not waiting.
- Checks that measure frames may be less steady on shared runners than on a quiet machine. To be measured when the workflow first runs; a check that cannot be made steady there is reported, not loosened.
- Whether a 16 GB runner can compile the renderer's main crate is not yet known (swap on the runner's freed disk is the first thing to try).
- What the orchestrator set, not the owner: how "never blocked" is applied to landing. An agent pushes its work branch and goes on to its next task; the coordinator lands a change when its run is green, after a short local check of what the change touches, without a second full run of its own; `main` is checked by the same workflow after each landing. The rule that the coordinator looks at the running thing before telling the owner it is ready to look at is unchanged.
- Checks that need macOS (the canvas natively, the macOS test VM) stay where they are.

## Supersedes and superseded by

Nothing. It changes the practice written in `AGENTS.md` on 2026-12-16 (the shared build lock on the owner's Mac), which stays for local builds.

## Where the detail lives

- `specs/13-app-framework.md`, section 9.
- `.github/workflows/kit.yml` and `kit/docs/ci.md`, once T060 lands.
