# Drags that follow the pointer

An element can declare that it follows a drag (`follow`). While the drag is held, the interface
thread draws the element where the app will put it, in the frame of each pointer input. The app
still receives every `track` event and still places the element. Built in T135 as an opt-in.

**Open: D70.** D70 prefers a late frame to a frame that shows what the app has not produced. A
followed element shows, for one trip to the app and back, a place the app has not produced
yet. Whether that is acceptable under D70, and so whether components declare `follow` by
default, is the owner's decision. Until it is made, nothing declares `follow` by default but the
Materials desktop example, which has a switch to turn it off. The slider declares it only with
its `follow` prop, which is shown beside today's slider in the canvas ("Slider: follows the
pointer / today").

## The problem

A dragged element is placed by the app. The pointer event goes from the interface thread to the
app's worker. The handler sets state, React commits, the batch comes back, and the next frame
draws it (D76). Each trip costs a frame or more, and a frame's own drawing cost adds to it.
Scrolling does not have this delay: the interface thread moves the content in the frame of the
input, and the app hears of it afterwards.

Measured on Linux (CPU painter, scale 1, `tests/bench/window_drag.py`, 2026-12-18), median delay
from an input to the frame that shows it:

| Case | Through the app | Following |
| --- | --- | --- |
| Opaque window | 31.6 ms | 21.2 ms |
| Opaque window, app answering each move 40 ms late | 70.3 ms | 20.6 ms |
| Translucent window (material A) | 98.4 ms | 50.9 ms |

With the translucent window, the rest is the frame's own cost: about 42 ms to encode on that
machine.

## How it is declared

`follow` goes on the element that moves. Every field is optional.

```tsx
<view
  style={{ abs: place }}
  follow={{
    handle: "title-bar",       // the testID of the element pressed; absent: this element or a descendant
    axes: "both",              // "x" | "y" | "both"
    within: { y: [28, null] }, // "parent", or limits in the parent's points per axis (null: none)
    step: undefined,           // points between the places it may stop at
    stops: undefined,          // or a list of places along its one axis
    grab: "where-pressed",     // or "center": a press outside the element brings its centre there
    value: undefined,          // publishes the travel drawn ahead of the app under this name
  }}
  onTrack={move}               // unchanged: the app is told every input and places the element
/>
```

- **The handle.** The element whose drag moves it. Without `handle`, a drag on the element or on
  any descendant that listens to `track` moves it. With `handle`, a drag on the element with that
  `testID` (`id` on the wire) moves it, wherever that element is in the tree: a slider's knob
  follows a drag on the slider's catcher, its sibling.
- **The app's code is unchanged.** It goes on answering `onTrack` and setting the element's place
  from `dx` and `dy`. `follow` is a promise about where the app will put the element. The
  interface thread draws that promise early, and the app remains free to break it.
- **`value`.** The travel drawn ahead of the app, along the element's axis (x for `both`), is
  published as a shared value. A `bind` can then make something else follow in the same frame.
  The slider binds its fill's width (the bind target `w`) to the knob's value.
- **The Rust interface.** The type is `kit_core::props::Follow`, with the same names. The Rust
  interface for apps (`crates/kit`) is not started; it will take this type.

## How it works

Everything runs on the interface thread, in `crates/backend-rune/src/follow.rs`. The mapping
from travel to place is in `kit_core::follow::place`, with its tests in
`crates/core/tests/follow.rs`.

- **At the press.** It keeps the element's place in its parent, its size, the parent's size, and
  where the pointer pressed. That is the gesture's geometry.
- **At each input.** Inputs are numbered (`track`'s `input`, protocol.md, "Drag delay"). The
  place is `place(travel)`: the travel along the declared axes, the centre grab, the steps, then
  the limits, then the stops. The element is drawn at the app's layout plus
  `place(travel now) - place(travel of the input the app last answered)`.
- **When a batch is applied.** Each batch names the input it answers (`Batch.input`). The answered
  place becomes that input's place, in the same frame that applies the batch's layout. The app's
  part and the interface thread's part change together, so the element never moves twice and
  never moves back.
- **When the handler commits nothing.** The client sends a batch of no ops naming the input
  (`packages/react/src/reconciler.ts`). Otherwise the offset would wait for the next commit.
- **When the app answers the release.** The offset goes to zero. The element is then exactly where
  the app put it, whatever the declaration said.
- **On cancel.** Escape, or the window losing the gesture. The element is drawn at its place at the
  press. The app's `up` with `canceled` puts it there too.

**Where the app disagrees.** It may clamp somewhere else, snap to other windows, or refuse the
move. The drawn place is still the app's placement plus the travel it has not yet answered. So
the difference shows for at most one trip, and it ends where the app put it. No frame shows the
element going back (the check `materials.follow-app-decides`).

Nothing runs app code on the interface thread.

## Right to left

The axes are physical: `track`'s travel, x toward the right. In a parent that reads right to
left:

- `within`'s x limits are measured from the right edge;
- `stops` are measured from the right edge;
- steps count from the right edge.

The tests are `right_to_left_limits_steps_and_stops_count_from_the_right` in
`crates/core/tests/follow.rs`. The slider itself is not yet mirrored as a whole (Q86, Slider.tsx).

## How it stands with D70 and D76

**D70.** A followed drag shows, for one trip, a place the app has not produced. This is the same
kind of exception D76's refinement accepted for typed keys (Q87, 2026-12-16): drawn at once by
default, with a field able to ask for the app to answer first. Here the exception is opt-in per
element, and it is bounded:

- it is never more than the travel the app has not answered;
- it is never left standing after the gesture;
- it is constrained by what the app itself declared.

**D76.** The app's commits still land whole, in one frame. The offset is recomputed in that same
frame from the input the commit names. So no frame shows the app's new place with the old
offset.

**What the owner decides (open).** Two options:

- **(A) Opt-in per element.** The desktop's windows, the slider's knob and later the split
  view's divider declare it. The recommendation.
- **(B) As (A), with the components opting in only on macOS.** Our compositor would move whole
  windows itself on our OS, as the window server does on macOS. The cost is a second path to
  keep.

## What follows with it

Other things in the same frame may depend on the element's place. Each must follow in the same
frame, or a frame shows them apart.

- **Part of the element.** A window's shadow and its translucent material follow with it.
- **The slider's fill.** It ends at the knob: its width is bound (`bind` with `w`) to the knob's
  `value`. Checked by `follow-slider.knob-and-fill`.
- **A split view's divider** (not built). Its first pane's width would be bound the same way.

An element whose dependents cannot follow does not declare `follow`.

## Where it is used

- **The Materials desktop example** (`apps/prototypes/materials/desktop.tsx`). Each window
  follows the drag of its title bar, kept below the menu bar. The entry's "Dragging" switch has
  two settings: follows the pointer (the default) and through the app.
- **The slider** (`packages/components/src/Slider.tsx`), with `follow`. The knob follows the
  catcher's drag:
  - along x within the control;
  - grabbed at its centre when pressed on the track;
  - in steps, with `step` or `ticksOnly`, once the control's width is known from its first drag.

  The fill's width follows the knob's value. Not the component's default (D70 above).
- **Not yet:** the split view, drag and drop, reordering.

## What the inspect interface shows

- **`drawn`.** A followed element has `following`: `offset` (drawn now, in points), `latest` (the
  latest input), `answered` (the input the app last answered) and `held`.
- **`drags`.** Each input that moved a followed element has `followed`: the first frame drawn
  after the interface thread placed it. The stage `input-followed` gives its spread. The trip to
  the app's own frame stays measured (`presented`), so both delays can be read side by side.

## Checks

In `apps/prototypes/test/behaviour.py` (part `prototypes`), with the app answering each move
40 ms late:

- **`materials.follow-first-frame`.** In every frame, the window is at least where every move
  handled before the frame began puts it. Timed on the window's own clock.
- **`materials.follow-recorded`.** The record agrees.
- **`materials.follow-lands`.** The window lands where the pointer took it.
- **`materials.follow-app-decides`.** The declaration leaves out the menu bar limit that the app
  keeps. The window ends where the app put it, with no frame going back.

In `packages/components/test/behaviour.py` (part `desktop`), on a slider that follows, with the
same 40 ms answers:

- `follow-slider.first-frame`;
- `follow-slider.knob-and-fill`;
- `follow-slider.release` (the value, the end, and no frame going back);
- `follow-slider.cancel`.

**Without `follow`.** Every existing check and picture is unchanged, and the bench's
`--through-app` gives the numbers of before. The first-frame checks fail when `follow` is taken
away, as they should.

## What it does not cover

- **Placements computed from more than the travel.** Snapping to other windows, guides,
  magnetism, a list's neighbours making room: these show one trip late, as before.
- **Drags that reflow content** beyond a bound width or height.
- **Momentum** after release, multi-touch, and hover during a drag.
- **Moving a whole system window.** That is the compositor's job on our OS, and the window
  server's on macOS.

## What others do

**AppKit.** A view tracked with `mouseDragged:` is moved by the app's own code on the main
thread, which also draws, so there is no trip. A window dragged by its title bar is moved by the
window server.

**The web.** Browsers scroll on the compositor thread, but a drag runs script on the main
thread. No declarative drag exists.

## Precedent here

The `drag` binding (protocol.md, "Bindings on the drawing thread") already makes an element
follow the pointer on the interface thread, and spring back on release. `follow` differs in three
ways:

- the app answers it instead of a spring;
- the declaration constrains it;
- it is tied to the numbered inputs.
