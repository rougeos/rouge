---
id: T220
title: Panning both ways: the behavior at the edges (stretch and return) is faulty
status: in-progress
owner: pan edges agent
area: kit
created: 2026-12-18
updated: 2026-12-18T23:49Z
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
- 2026-12-18T23:49Z Faults found, before fixing (headless replay through scroll_trace's two-way grid with free panning; AppKit's NSScrollView with usesPredominantAxisScrolling off measured in the macOS test VM with the same scripted gestures). F1 (renderer, the one the owner would feel): a drag that reaches an edge stops dead there instead of stretching. Pulling 240 pt past the left edge with the other axis in range: AppKit stretches x to 17 pt while y follows the fingers exactly, then returns after the lift; ours draws x 0.0 the whole way (y does follow). A pull past a corner: AppKit 17 and 17; ours nothing moves at all. Worse, the pull is kept as hidden travel: fingers that go 200 pt out and turn back move nothing until they have come all the way back (a 200 pt dead zone), then the content jumps into motion; AppKit's stretch shrinks as soon as they turn. A small entry that fits the stage both ways does not move under the fingers at all. A glide into an edge does stretch and return, which is why it 'mostly works'. The owner's own gestures (rec-56, the 21 s session of diagonal swirls at 10350 s) replayed against a 900x650 stage over a 1400x1000 entry: 68 frames where the content did not follow the fingers, by up to 74 pt; with the fix, 9 frames, all at a lift (the glide starting). Cause: free_pan_delta writes the stretched offset, but the frame step then clamps any axis that is not coasting back into range (step_x_state's clamp, and the vertical step), because nothing tells it fingers hold the viewport, as TouchScroll::Dragging does for a locked drag. Measured and matching AppKit once fixed: catching a return (fingers down at -4.7 hold it, lift returns it), a change of direction while stretched, a new flick during a return, sliding along an edge. F2 (a question, not changed): an axis whose content fits (the stage with a small entry) stretches in free panning on both axes once F1 is fixed (AppKit with elasticity allowed does the same). AppKit's default (automatic) stretches vertically always and horizontally only when the content is wider; our one-way lists stretch on neither unless bounce-always is set. Differences noted, not adopted: with scripted momentum AppKit does not stretch x in a glide into the left edge (it sits at the edge) while y stretches; ours stretches either axis; and a content or window size change while stretched: AppKit holds the stale offset and jumps to the new edge on the lift, ours springs there. Next: fix F1 as a proposed renderer patch, hold it with conformance checks.
