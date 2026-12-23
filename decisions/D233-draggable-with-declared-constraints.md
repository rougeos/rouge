---
id: D233
title: An element is made draggable by starting from Draggable, with an ordered list of declared constraints
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D206]
specs:
  - kit/docs/proposals/drag-constraints.md
  - kit/docs/drags.md
---

# D233: Draggable, with declared constraints

An element that the user drags starts from a base element, `Draggable`. Where it may go is an ordered list of small named constraints. The app places it, from the position the constraints gave. Only declared constraints run on the interface thread for now, no code of the app's.

**Status:** decided on 2026-12-23 by the owner, in two answers on task T135. It is not built yet; today's opt-in `follow` stays until it is.

## Context

D206 allows the interface thread to draw a dragged element at the pointer before the app has answered, within constraints the app declared in advance. It left open how an app writes those constraints, and whether an app may run its own code there.

The first proposal put everything in one prop of the dragged element. The owner asked: "What shape is the API going to take? Is that a hook that generates properties? Or a new Drag element that can wrap children? Give me an example." The same slider knob was then written in three ways.

```tsx
const Knob = tiwi(Draggable)`
  size-[18px]
  rounded-full
`;

<Knob
  place={[place, 0]}
  handle={track}
  grab="center"
  constraints={[axis("x"), stops(ticks), within("parent")]}
  onDrag={e => setPlace(e.placed[0])}
/>
```

## Options considered

- **The shape:** a base element that the dragged element starts from; one prop on any element; a hook.
- **How constraints are written:** an ordered list of named constraints, the last one winning where two disagree; a builder chain; flat props, which cannot say an order.
- **How another element is named:** by ref, plus the words "parent" and "siblings"; by its test id; both.
- **Who places the element:** the app, from the position the constraints gave; the app, from the raw travel of the pointer; the interface thread alone, the app being told where it ended.
- **App code on the interface thread:** none for now; JavaScript functions right after the constraints; a second, embedded engine; a restricted subset compiled to an expression tree.

## Decision and reasons

The owner chose the base element, then the first of each of the four other choices, which were the coordinator's picks: "a a a a: all four as picked; build it".

The owner gave no further reason. The coordinator's reasons for its picks: a list can say an order, which flat props cannot; the app never has to repeat its limits, since it is given the position they allow; and D206's rule stays whole, the app keeps the last word.

## What it costs

- A case that no declared constraint expresses follows the pointer through the app, a frame or more behind, as today. Reordering a list or the dock is likely the first such case. Code on the interface thread is built when a case needs it; it was measured as feasible on Linux on aarch64 only.
- `follow`, used by the slider and one prototype, is replaced, and each component that drags moves over with its own checks.

## Links

- Task T135 (the measurements, the questions and the answers).
- `kit/docs/proposals/drag-constraints.md`: the design, with fourteen cases written in it.
- `kit/docs/proposals/interface-thread-code.md`: what app code on the interface thread would take.
