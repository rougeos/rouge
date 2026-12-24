---
id: D209
title: An app's logic lives in controller hooks that the canvas can replace with fakes, keeping all of the interface's logic
status: decided
date: 2026-12-21
decided_by: owner (the direction); the desktop's coordinator, accepting the implementing agent's design (the mechanism)
supersedes: []
superseded_by: []
refined_by: [D228]
specs:
  - specs/13-app-framework.md
---

# D209: An app's logic lives in controller hooks that the canvas can replace with fakes, keeping all of the interface's logic

An app's work with the world outside its window (reading data, live queries, writing files,
running commands, the state of a request) lives in controller hooks, apart from its components,
which keep all of the interface's logic. A canvas entry shows a whole screen of a real app over
fake data by replacing those hooks, and nothing else, with fakes.

**Status:** decided on 2026-12-21. The direction is the owner's. The mechanism (section "What was
built") is the design of the agent that implemented it, accepted by the desktop's coordinator: it
was not put to the owner. Built and checked in task T287; the Tasks app is converted.

## Context

The canvas (D61) shows components and screens with fixed props and fake data, and is where the
owner reviews the look. A single control is easy to show that way; a whole app screen is not,
because its components read live queries and call writers directly, so a screen can only be shown
over a fixture database, and states that a fixture cannot reach (an empty board, an answer in
flight, a write that failed) cannot be shown at all.

D94 (2026-12-18) set one structure for every component, taken from how the owner writes components
in a reference app of theirs. On 2026-12-21, answering task T161 about that structure, the owner
added the same app's way of separating logic from interface:

> In general, let's also keep the idea of having the business logic in hooks that can be mocked,
> like in [the reference app]. This makes it possible to easily show even complex apps on canvas
> with fake data by just mocking the controller hooks but keeping 100% of the UI logic. Feel free
> to look at [the reference app] for inspiration.

## What was decided

By the owner:

- the business logic is in hooks that can be mocked;
- the canvas shows complex apps over fake data by mocking those hooks, while 100% of the
  interface's logic is the app's own.

## What was built

The implementing agent's design, accepted by the coordinator:

- `controller(function useName(…) { … })` from `@rouge-kit/react` declares a hook as a controller,
  one to a file, `useName.ts` beside the component that uses it. A controller returns data, state
  and functions, never words to show.
- `<Fakes fakes={[fake(useName, () => …)]}>` around a screen makes every call of that controller
  inside it run the fake; `realOf(useName)` gives the real hook to a fake that changes only part of
  what it returns.
- Each controller call reads one React context and runs the fake it finds there, or else the real
  hook.
- When the set of faked controllers changes, `<Fakes>` remounts the screen below it, so that no
  component runs the hooks of a real controller on one render and of a fake on the next; a fake
  whose values change keeps the screen's state.
- A check in the Tasks app draws the window with its real controllers over the fixture, records
  what each returned, draws it again over an empty database with fakes replaying those values,
  and requires the two trees to be identical. The structure check verifies how each controller is
  declared and named.

## Options considered for the mechanism

1. **Swap the hook's module for each entry,** as the reference app's canvas does. Not possible
   here: the canvas builds all entries into one bundle with hot reload, so one module cannot be one
   thing for one entry and another for the next.
2. **Pass controllers to components as props.** Works without any machinery, but changes every
   component's interface and carries the app's wiring through its whole tree of components.
3. **Fake the services underneath** (the database, the writers) instead of the hooks. Keeps the
   hooks' code in the picture, but cannot hold a request in a state such as "sending" or "failed"
   without tricks of timing, which are the states worth showing.
4. **A context read in each controller call.** Chosen: a developer can say in two sentences how it
   works, a reviewer can see it in an entry, and it needs nothing of the renderer or the window
   system.

## Why

The owner's reason is in the quote: to show even complex apps on the canvas over fake data, with
the interface itself unchanged. The coordinator's reasons for the mechanism are those under option
4, and that the check comparing the real and the faked trees can prove, for each screen converted,
that a fake changes only the data.

## Costs and consequences accepted

- One context read per controller call in a shipped app.
- A remount of the screen when the set of faked controllers changes, which a canvas entry does
  not do while it is shown.
- Writers and other services are still handed in from the app's root, so a controller that writes
  takes them as arguments.
- Apps written before this rule read live queries from their components until they are converted
  (the demo, the files and messages prototypes, the notes example in the canvas).
- One more rule in the structure check, and in the review checklist.

## Links

- [D94](D094-one-structure-for-every-component.md), the component structure this extends; D61,
  the canvas.
- `kit/docs/app-structure.md`: the rule, the template, how fakes are supplied, the Tasks app as the
  worked example, and the same idea in Rust.
- `kit/docs/review-checklist.md`: the rules a reviewer walks down.
- [specs/13-app-framework.md](../specs/13-app-framework.md), section 4; task T287.
