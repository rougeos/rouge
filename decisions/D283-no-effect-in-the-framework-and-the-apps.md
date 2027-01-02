---
id: D283
title: The framework and our apps do not use Effect
status: decided
date: 2027-01-01
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/13-app-framework.md
---

# D283: The framework and our apps do not use Effect

Kit and the first-party apps stay without Effect, the TypeScript library for typed errors, cancellation and services. Two small helpers of our own take the place of code that was written by hand again and again: trying again after a growing pause, and doing at most so many things at once.

**Status:** decided on 2027-01-01 by the owner, on task T3101. The helpers are not built yet (T3119).

## Context

The owner asked how much we would gain from Effect against the complexity it adds, as another large desktop app, studied as a reference, uses it heavily. Its strengths are errors that the types name, work that is canceled and cleaned up as a whole, retries, and services that a test can replace.

The question was put to our own faults of the weeks before, and to one app, Software, in which one controller was written anew with Effect 4.2.3.

## What was found

- **Faults.** Of 26 real faults, Effect would have made one impossible and a few easier to see. About 20 would have been the same: a step that nobody had thought of, or a screen that moved under a press.
- **Price.** 48 KB more in the app's bundle (9%), 4 to 5 ms later to the first picture, about half a megabyte of memory. That is little, and not the reason for the decision.
- **Where it helps the other app.** That one does in TypeScript what we have in Rust services: processes, sync, a local backend.
- **Tests**, which the owner asked about with the answer. Of 28 checks that failed by chance or were repaired for timing since 2026-12-15, Effect would have prevented none. Its clock and its replaceable services cover only code that is itself written in Effect; the chance was in the screen, in other processes and in the machine's load. In two cases its clock could have made the repair, which mocked timers and a clock of our own made.

## Options

1. **Stay without Effect, and write two small helpers (chosen).** The coordinators of Kit and of the apps recommended it.
2. **Effect inside some controllers, never visible in Kit.** Two ways to write the same thing, and each app that uses it pays the price.
3. **Effect everywhere.** It would write anew what Rust services and typed results do already.

## What it costs

- Canceling and cleaning up stays handwritten: 77 places made a signal to cancel by, and 284 asked whether one had fired, on the day of the count. A leak that nobody noticed is in no list of faults.
- The helpers are ours to keep and to test. Effect's are tested by many.
- With Effect a test's own clock is the rule. With ours an author has to remember to hand one in.

## When to look again

If an app comes to run many long jobs in TypeScript itself, such as processes, agents or sync.

## Links

- [13-app-framework.md](../specs/13-app-framework.md). Tasks T3101 (the research), T3119 (the helpers and the question about tests), T3120 (a pass over the code for what would gain from being put in order, asked for with the same answer).
