---
id: D206
title: A dragged element may follow the pointer on the interface thread, within constraints the app declares; code on that thread to be studied first
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D233]
refines: [D70]
specs:
  - specs/13-app-framework.md
  - kit/docs/drags.md
  - kit/docs/proposals/drag-constraints.md
  - kit/docs/proposals/interface-thread-code.md
---

# D206: A dragged element may follow the pointer on the interface thread, within constraints the app declares; code on that thread to be studied first

**Decision.** An element that the user drags (a window in an app, a slider's knob, a divider) may
be drawn at the pointer by the interface thread, in the frame of each pointer input, before the
app has answered, within constraints the app has declared in advance. The app is told every input
as before and keeps the last word: the element always ends where the app puts it. This is accepted
as an exception to D70, of the same kind as typed keys. The way an app declares its constraints
is to take inspiration from Floating UI. Whether the app may also run code of its own on the
interface thread (worklets in JavaScript, functions in Rust) is to be studied first, with its
costs, before it is decided.

**Status:** decided on 2026-12-21 by the owner, answering the desktop coordinator's question on
task T135. The owner chose among the coordinator's options, not the one it recommended. The form
of the constraints and whether code runs on the interface thread are not decided: each is a
proposal put to the owner.

## Context

A dragged element is placed by the app. The pointer event goes from the interface thread to the
app's JavaScript worker; the handler sets state, React commits, the batch comes back, and the next
frame draws it. Each trip costs a frame or more. On the owner's Mac, dragging a window in the
desktop prototype, the delay from the pointer input to the frame that showed it was 48.7 ms at the
median, about three frames, of which the app's own part was about 7 ms (T135, read from the owner's
canvas on 2026-12-18). On Linux, with the app answering each move 40 ms late, a window trailed the
pointer by 70 ms. Scrolling has no such delay: the interface thread moves the content in the frame
of the input and tells the app afterwards.

D70 says that where the framework must choose between a late frame and a frame that does not match
the app's state, the frame is late. A drag drawn at the pointer before the app has answered shows,
for one trip, a place the app has not produced. The owner had already accepted one exception of
this kind: a typed key is drawn at once, before the app's state has it, and a field can opt into
the app answering first (D76's refinement, Q87).

An opt-in way to follow the pointer was built under T135 (`follow`, `kit/docs/drags.md`): the
element declares a handle, its axes, an area it stays within, a step or stops, and a value it
drives that other elements can bind to in the same frame. The interface thread draws it at the
app's latest placement plus the part of the pointer's travel the app has not answered yet, so it
never moves twice, never moves back, and ends where the app put it. The slider uses it. On Linux it
took the opaque window from 31.6 ms behind the pointer to 21.2 ms, and from 70.3 ms to 20.6 ms with
the app answering late.

That left the question of how an app states its constraints, if the interface thread moves the
element before the app answers. The owner put it this way:

> "Either we provide a library like Floating UI, that runs on the UI thread and lets apps declare
> contraints that will be enforced on the UI thread, OR we let apps run code on the UI thread.
> Through worklets for JS, and just native Rust code for rust. What do you think? We might need
> this escape hatch regardless at some point."

## Options considered

The coordinator's proposal was both, in order: declared constraints first, which cover what the
first components and apps need, cost nothing per frame and read the same in TSX and in Rust; code
on the interface thread later as the escape hatch, in Rust first, where it is natural once the Rust
interface exists; no JavaScript worklets for now, because they need a second JavaScript engine on
the interface thread, a build step that lifts a function and what it captures out of a component,
and a garbage collector that can pause the one thread whose purpose is never to be late. The
options put to the owner:

1. As proposed: declared constraints now, and our components opt in; Rust code on the interface
   thread later as the escape hatch; no JavaScript worklets for now (the coordinator's
   recommendation).
2. Declared constraints now, and design JavaScript worklets now too (a proposal with costs first).
3. Feel the switch in the canvas first, then decide.
4. Something else.

## The decision, in the owner's words

Owner, 2026-12-21, answering task T135:

> "Declared constraints now, and design JS worklets now too (a proposal with costs first); Let's
> take some inspiration from FloatingUI for the API. And yeah, let's look at the feasibility for
> worklets."

## How it is read (the coordinator's reading, to be corrected by the owner if wrong)

- **Drags may follow the pointer**, as an accepted exception to D70. The question asked on
  2026-12-18, whether an element may be drawn one step ahead of the app, is answered by choosing
  declared constraints "now".
- **Our components use it** where a drag is felt (window chrome in the framework's prototypes, the
  slider, the split view's divider), with constraints declared. On our own desktop a real window is
  moved by the compositor (D202), not by this.
- **The constraints API** is designed after Floating UI and put to the owner as a proposal before
  it is built: `kit/docs/proposals/drag-constraints.md`.
- **Code on the interface thread** is studied for feasibility and cost, JavaScript worklets
  included, and put to the owner as a proposal before anything is decided:
  `kit/docs/proposals/interface-thread-code.md`.

## Why

The owner gave no reason beyond the words above, and, in the question, that the escape hatch of
code "might" be needed "regardless at some point". The reasons for drawing a drag ahead of the app
are the coordinator's, from its proposal, not the owner's: the measured delay is mostly the trip
and the frames, not the app's work; scrolling already runs this way; and the exception is bounded.
It is never more than the travel the app has not answered, never left standing after the gesture,
and limited by what the app itself declared.

## Costs and accepted consequences

- For one trip to the app and back, a followed element is drawn where the app is expected to put
  it, not where it has put it. When the app puts it somewhere else, the difference shows for at
  most that trip, and the element then goes where the app put it.
- The constraints are a second statement of where the element may go, beside the app's own code.
  Keeping the two in step is the developer's work unless the app takes the place the constraints
  gave (the proposal's `e.placed`).
- What the constraints cannot express (neighbors making room in a reorder, rules that depend on the
  app's data) stays one trip late, or needs code.
- Designing worklets now is research beside the bricks of the desktop's plan; building anything
  waits for the owner's choice on the two proposals.

## Supersedes and superseded by

Nothing. It refines D70 with a bounded exception for drags, as D76's refinement did for typed keys.

## Where the detail lives

- [specs/13-app-framework.md](../specs/13-app-framework.md), section 1 (D70).
- `kit/docs/drags.md`: what is built.
- `kit/docs/proposals/drag-constraints.md`: the constraints API, for the owner's choice.
- `kit/docs/proposals/interface-thread-code.md`: code on the interface thread, feasibility and
  costs, for the owner's choice.
- Task T135.
