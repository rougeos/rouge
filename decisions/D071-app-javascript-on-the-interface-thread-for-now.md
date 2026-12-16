---
id: D71
title: The app's JavaScript runs on the interface thread, for now
status: superseded
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: [D76]
refined_by: []
specs:
  - specs/13-app-framework.md
---

# D71: The app's JavaScript runs on the interface thread, for now

In a React app built with the framework, the app's JavaScript runs on the same thread as the renderer by default, so the interface cannot show something the app has not produced. It is a trial: "Let's try on the UI thread for now."

**Status:** superseded on 2026-12-16 by [D76](D076-app-javascript-on-a-worker-updates-in-one-pass.md): the trial was built and measured, and the owner then allowed the worker model again under two conditions. Decided on 2026-12-15 by the owner, as a trial. Answered the threading part of Q85.

## Context

D70 says a late frame is preferred to a frame that does not match the app's state. The React side had been built the other way round: the renderer on the process's main thread and the app's JavaScript on a worker, so that drawing continues while JavaScript is busy (D59, spec 13 section 4). In that model every place where consistency matters needs an explicit wait; the first one, rows that scrolling exposes, was built for lists. Q85 asked which model is the default.

## Options considered

- **A worker, with explicit waits where consistency is at stake.** Drawing and renderer-run motion continue while a script is slow. Every place where the interface could run ahead of the app has to be found and given a wait, and a missed one is a visible inconsistency.
- **The interface thread (chosen, as a trial).** Synchronous by construction: a frame is drawn after the app's code for it has run. A slow handler stalls drawing, scrolling momentum and every animation the renderer runs until it returns.

## Why

The owner's choice, given as a trial and without a further reason: "Let's try on the UI thread for now." It follows from D70, and it is how the reference app (spec 10) and Apple's own frameworks work, which the owner cited for D70. The orchestrator's lean was the same, before measurements of the two models were complete.

## Costs and accepted consequences

- A slow script freezes the window, motion included. What the window shows then is D72.
- Code that must not block (long computations, large reads) has to be moved off the thread by the developer, as on other platforms. A worker stays available as an explicit choice for an app.
- It has to be built on macOS: on Linux a single-context variant exists behind our renderer patch; on macOS Node's event loop has to be driven from the renderer's run loop on the main thread. Until that exists the worker model remains what runs there.
- The measurements of both models (frame work, waits, what stalls under a 50 ms and a 500 ms handler) are recorded when done, as what the trial starts from. The decision may be revisited on them.
- Q74 (code that runs with gestures and scrolling, as worklets do) becomes simpler in this model, since app code is already on the interface thread.

## Supersedes and superseded by

Supersedes nothing. Superseded by [D76](D076-app-javascript-on-a-worker-updates-in-one-pass.md) on 2026-12-16. Changed how D59 is carried out (the process layout, not the runtime). Applied D70.

## Where the detail lives

[specs/13-app-framework.md](../specs/13-app-framework.md) section 4.
