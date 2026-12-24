---
id: D70
title: A synchronous design that sometimes slows down, over an asynchronous one that can be inconsistent
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D206]
specs:
  - specs/13-app-framework.md
  - specs/10-reactive-data.md
---

# D70: A synchronous design that sometimes slows down, over an asynchronous one that can be inconsistent

Where the framework must choose between showing a frame late and showing a frame that does not match the app's state, it shows the frame late. The interface never presents something the app has not produced yet or no longer holds.

**Status:** decided on 2026-12-15 by the owner, as a principle for the app framework. Where exactly it applies beyond lists is being worked out (Q85).

**Application to SQLite, 2026-12-21.** The owner confirmed that a successful local commit must be visible synchronously in the next render. Identical live requests share work automatically. A list and its count should change together on the first update after a click (T391, T396).

> The sync part is really important, as it gives UI apps a much better feel when everything updates in a single cycle after a click.

## Context

The React side of the framework runs the app's JavaScript on a worker thread while the renderer draws on the main thread (D59, spec 13 section 4). That keeps drawing and animation going while JavaScript is busy, and it also means the two can disagree for a moment. The owner met the first visible case in the canvas: scrolling a list of 10,000 rows showed blank spaces that filled in afterwards, because scrolling did not wait for the rows React had yet to render. Told that the fix could be an asynchronous list made as good as possible, or a design in which the frame waits, the owner chose.

## The decision, in the owner's words

> "I prefer a synchronous design that sometimes slowdows, than an async design where the UI is responsive but can be inconsistent."

And the reason, from experience with the reference app (spec 10), which reads its SQLite database synchronously from its interface code:

> "That's why having sync SQLite in Electron was such a big changer for the design"

And the precedent the owner points to: "That's what Apple does for their apps too." On Apple's platforms the interface is built on the main thread and a list's cells are produced inside the frame that shows them, so a slow cell makes scrolling hitch and never shows an empty row.

## Options considered

- **Asynchronous, kept responsive:** the interface thread never waits for app code; gaps are hidden as well as possible (rendering ahead, placeholders). Always smooth, sometimes wrong for a frame or more. Rejected.
- **Synchronous where consistency is at stake (chosen):** the frame waits for what it needs. Always right, sometimes late.

## Why

The owner's preference, grounded in the experience quoted above: synchronous reads removed a class of intermediate states (loading, stale, partially updated) from that app's design, and made the database able to drive the interface directly (D42). No further reason was given.

## Costs and accepted consequences

- Frames can be dropped when app code is slow; a stuck script can stall what waits on it. What the interface does then (how long it waits, what it shows) needs a policy, which is open.
- It puts a premium on making the synchronous path fast: rows and other repeated content that the core can build itself from a template and data held on the Rust side (spec 13 section 4), and reads that are synchronous on the interface side (spec 10).
- It reopens how the React side is threaded. Running the app's JavaScript on the interface thread (the single-context variant that already exists on Linux) is synchronous by construction; the two-thread model needs explicit waits. Which is the default is Q85.
- Motion that the renderer runs by itself (springs, scrolling momentum, transitions) is not affected: it shows no state the app does not hold.

## Supersedes and superseded by

Nothing. Refines how D59 and D41 are carried out.

## Where the detail lives

- [specs/13-app-framework.md](../specs/13-app-framework.md), sections 1 and 4
- [specs/10-reactive-data.md](../specs/10-reactive-data.md)
