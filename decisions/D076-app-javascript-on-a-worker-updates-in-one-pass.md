---
id: D76
title: The app's JavaScript may run on a worker, as long as an update reaches the interface in one pass
status: decided
date: 2026-12-16
decided_by: owner
supersedes: [D71]
superseded_by: []
refined_by: []
specs:
  - specs/13-app-framework.md
---

# D76: The app's JavaScript may run on a worker, as long as an update reaches the interface in one pass

In a React app built with the framework, the app's JavaScript runs on a worker thread and the renderer keeps its own thread, so a busy script does not stop scrolling. Two conditions hold: what the app's code changes reaches the interface in one pass, never in parts, and a list is not filled asynchronously.

**Status:** decided on 2026-12-16 by the owner. Supersedes D71. The first sentence's "runs on a worker" as the default is the orchestrator's application of the owner's permission; the two conditions are the owner's.

## Context

D70 prefers a late frame to a frame that does not match the app's state. D71 applied it by trial: the app's JavaScript on the interface thread, synchronous by construction. That was built and measured for built apps on Linux (spec 13 section 4). The trial showed its cost and its limits:

- A slow handler or a slow module stops everything the renderer draws: a 500 ms handler stopped a spinner for 520 ms, against 24 ms on a worker, and held scrolling momentum for the same time.
- With a real window on macOS the interface-thread model did not draw its first frame without a later wake (30.9 s in one run, none within 12 s in two more), while the worker model drew in about 100 ms every time. The cause was not yet found.
- Moving development mode and the canvas to it exposed a race in how a hot update is reported as shown.
- The worker model passed every suite throughout, and the list work had already given it what D70 needs most: the React list waits for the rows a scroll exposes, and the template list is drawn by the core without JavaScript.

## Options considered

- **Keep the trial (D71)** and fix the macOS and hot-update problems.
- **A worker, with the consistency conditions stated (chosen).** The model browsers use: a blocked script does not block scrolling.

## Why

The owner, on 2026-12-16: "It's okay if we keep the JS in a worker thread. That's technically what happens in Chrome. Blocked JS doesn't block scrolling for example. We just need to make sure the JS code updated the UI in one pass, and not do async list load or anything like that."

So what D70 asks for is kept as two conditions instead of a thread layout: an update is whole, and a list's content is there when the list is.

## Costs and accepted consequences

- Places where the interface can run ahead of the app exist in this model and each has to be found and closed or accepted: the rows a scroll exposes (closed: the list waits), a text field that shows a key before the app's state has it (measured in the accessibility tree, 11 of 47 samples during a 500 ms handler; whether a drawn frame ever shows it is still to be measured).
- "One pass" has to be true and checked: one React commit is applied to the tree as one change, between two frames, and a frame never shows part of it.
- "No asynchronous list loading" is a rule for the framework's lists and for the apps we write: a list gets its rows synchronously (the React list's wait, the template list's rows built by the core, a synchronous database read as in spec 10), not as placeholders filled in later.
- The interface-thread model stays in the code as an option per app (`thread: "interface"`), as built on Linux. Its macOS first-frame problem and its hot-update race are recorded and not being worked on.
- Code that must run with a gesture or a scroll, as worklets do (Q74), is a question again, since app code is not on the interface thread.
- D72 stands: a window whose app is not answering shows its last frame under a loader. In the worker model the framework can draw that itself.

## Supersedes and superseded by

Supersedes [D71](D071-app-javascript-on-the-interface-thread-for-now.md). Applies D70. Returns to the process layout of D59 as first built.

## Where the detail lives

[specs/13-app-framework.md](../specs/13-app-framework.md) section 4; `kit/docs/threads.md` for the measurements of both models.

## Refinement, 2026-12-16: typed keys are drawn at once by default; a field can ask for the app to answer first

The question left open by this decision (Q87): a typed key is drawn one frame before the app's own state has it, and during a long handler the field runs ahead of the app by the handler's length. The options put to the owner were to leave it, to wait for the app up to a few milliseconds, or to wait with no limit.

The owner chose none of the three as one rule for every field (T032): "Could text inputs have a controlled and non-controlled mode to choose that behavior depending on the situation? There are cases where we might want app logic to run sync so that it prevents some characters, but in the default case like a large textbox for a messaging app, we want to be as responsive as possible."

So, as the direction:

- **By default a text field is as responsive as possible**: a key is drawn at once, as today, and the app hears of it after. This is the one accepted exception to "what the app changes arrives in one pass": the text in a field belongs to the field.
- **A field can opt into the app answering first**: for that field an edit is not drawn until the app's handler has accepted, changed or refused it, with no limit, so that a refused character never appears. Typing in that field waits when the app is busy; that is the price the developer chooses.

How the two are spelled for a developer (the names, whether it follows React's `value` and `defaultValue`, and a third, cheaper way proposed by the orchestrator: rules the field applies itself with no trip to the app, such as digits only or a maximum length) is a design note to write before building (T049). Not decided by the owner beyond the two modes.

