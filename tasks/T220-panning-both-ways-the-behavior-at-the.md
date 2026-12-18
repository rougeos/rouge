---
id: T220
title: Panning both ways: the behavior at the edges (stretch and return) is faulty
status: in-progress
owner: pan edges agent
area: kit
created: 2026-12-18
updated: 2026-12-18T23:38Z
parent: T134
---

## Goal

The owner, 2026-12-18, on the canvas's stage, which pans freely in both directions since T134: "For the 'panning both ways' scroll. It mostly works, but I think we need an agent to look into the behavior at the edges, it's kind of buggy. (When rubber banding and such)".

## Done when

- [ ] What goes wrong at the edges of a view that pans both ways, found and named: each fault with the gesture that shows it, from the recording of the owner's own canvas and from scripted gestures, against AppKit's two-way scroll view in the macOS test VM
- [ ] Each fault fixed (a renderer change as a proposed patch for the coordinator, the rest in the framework), held by a conformance check; a view that scrolls one way is unchanged
- [ ] Run read by the coordinator, landed on main, the owner's canvas rebuilt; the owner confirms the feel

## Log

- 2026-12-18T23:27Z started
- 2026-12-18T23:38Z Fault 1 found (renderer, free_pan): a drag never stretches past an edge in free panning. Headless (scroll_trace's two-way grid, 600x500 over 4000x4000, scripted 120 Hz gestures): a 240 pt pull past the left, top, right or a corner draws 0.0 the whole way; ours stops dead at the edge (AppKit and our locked or one-way views stretch 17 pt for that pull). Only a glide that runs into an edge stretches. Cause: free_pan_delta writes the stretched offset, but each frame's step clamps an axis at rest to its range (step_x_state, and the vertical step) because nothing marks the viewport as held, as a locked drag's TouchScroll::Dragging does. A first fix (free_pan_hold, called from step_touch_scroll) gives 17.4 pt for the same pull and the return after the lift; working on the rest of the cases.
