# Drags that follow the pointer

An element can declare that it follows a drag (`follow`). While the drag is held, the interface
thread draws the element where the app will put it, in the frame of each pointer input. The app
still receives every `track` event and still places the element. Built in T135 as an opt-in.

**D206 (2026-12-21).** D70 prefers a late frame to a frame that shows what the app has not
produced. A followed element shows, for one trip to the app and back, a place the app has not
produced yet. The owner has accepted that for drags, within constraints the app declares, as an
exception of the same kind as typed keys (D206). How the constraints are declared is a proposal
for the owner ([proposals/drag-constraints.md](proposals/drag-constraints.md)), and so is code
on the interface thread ([proposals/interface-thread-code.md](proposals/interface-thread-code.md)).
Until the first is chosen and built, the form below stays: nothing declares `follow` by default
but the Materials desktop example, which has a switch to turn it off, and the slider declares it
only with its `shouldFollowPointer` prop, shown beside today's slider in the canvas ("Slider:
follows the pointer / today").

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
    grab: "where-pressed",     // or "center": a press outside the element brings its center there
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
  place is `place(travel)`: the travel along the declared axes, the center grab, the steps, then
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
`crates/core/tests/follow.rs`. The slider itself is not yet mirrored as a whole (Q86, slider.tsx).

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

**What the owner decided (D206).** Drags may follow the pointer, within declared constraints,
and the constraints API is to take inspiration from Floating UI. The two options first put
(opt-in per element, or opting in only on macOS) were overtaken by that answer; how components
opt in follows the choice on the constraints proposal.

## What follows with it

Other things in the same frame may depend on the element's place. Each must follow in the same
frame, or a frame shows them apart.

- **Part of the element.** A window's shadow and its translucent material follow with it.
- **The slider's fill.** It ends at the knob: its width is bound (`bind` with `w`) to the knob's
  `value`. Checked by `follow-slider.knob-and-fill`.
- **A split view's divider** (not built). Its first pane's width would be bound the same way.

An element whose dependents cannot follow does not declare `follow`.

## Where it is used

- **The Materials desktop example** (`apps/prototypes/materials/materialsDesktop.tsx`). Each window
  follows the drag of its title bar, kept below the menu bar. The entry's "Dragging" switch has
  two settings: follows the pointer (the default) and through the app.
- **The slider** (`packages/components/src/slider.tsx`), with `shouldFollowPointer`. The knob follows the
  catcher's drag:
  - along x within the control;
  - grabbed at its center when pressed on the track;
  - in steps, with `step` or `shouldSnapToTicks`, once the control's width is known from its first drag.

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

## The frame's own cost: keeping a blur while what is under it is unchanged

A dragged window with translucent chrome costs a frame its blurs (T115, T135 step 3). On Linux the
software painter spent 42 ms of a 50 ms frame encoding at scale 1, and 103 ms at scale 2. Most of
that is the pyramid of each blurred region, which was computed again every frame. That includes the
regions whose backdrop did not change: the still window's chrome, the menu bar and the dock.

### The software painter (carried on the fork; `kit/patches/rune/README.md`)

- **What it keeps.** Up to 8 results, 48 MiB at most, counting the sampled pixels and the results.
  They are trimmed and released with the painter's other blur buffers.
- **When it reuses one.** A record is looked up by its plan (levels, share, region, origin, pyramid
  size) and the viewport. When the window pixels it samples are byte for byte the ones it last
  blurred, the kept result is used. The pyramid is a pure function of those pixels and that plan,
  so the result is bit-identical. Nothing is approximated, and no hash can collide.
- **What it costs.**
  - A record that moves costs one comparison of its plan; its pixels are kept only once the plan
    has held for a frame.
  - A record over pixels that change pays a comparison and two copies (the sampled pixels and the
    half-resolution result).
- **Switching it off.** `RUNE_CPU_BLUR_KEEP=0` blurs every record every frame, as before.
- **Measured** (Linux, the Materials desktop's Files window dragged for 3 s, median per frame, off
  against on):
  - encode at scale 1: 41.9 against 28.8 ms;
  - encode at scale 2: 102.6 against 82.2 ms;
  - delay from a move to its frame: 50.6 against 39.0 ms at scale 1, 112.5 against 92.5 ms at
    scale 2.
- **Checked** by `blur-keep.same-pixels` and `blur-keep.cheaper` in
  `apps/prototypes/test/behaviour.py`. A fixed drag sequence runs with the keep off and on, and the
  window's screenshots must be byte-identical. With the keep on, the frames must cost at least
  10% less; that is a timing check, not judged on a busy machine.

### The GPU painter (not built: a design to start from)

The Mac draws with the GPU painter. There, each blurred region splits the render pass, copies the
backdrop and builds a packed pyramid, every frame. Whether that is the Mac's frame cost is read
first, by comparing the owner's drag with the translucent chrome and with the opaque one (the
`drags` record's `frames`: `update`, `encode` and `gpu` per frame). If it is, the GPU version is
built as follows.

**The key.** The GPU cannot compare pixels cheaply, so the key for record R comes from the scene:
what is painted under R, in painter order, inside its region G (its rect plus the blur's reach, in
device pixels):

- R's plan (levels, share, region, origin) and the target's size, format and scale;
- the clear color, when part of G is not covered by an opaque instance;
- for each instance before R whose bounds meet G, its 128 bytes (the renderer's paint instance:
  rect, radii, fill, border, params, uv, clip, fade);
- for each texture such an instance samples, an identity that changes when its content does:
  - the glyph atlas page's epoch, since a page can be reused for other glyphs at the same uv;
  - an image's content id;
  - a cached layer's id and its repaint generation;
  - a video or surface frame's number. Or nothing is kept while such an instance is under R;
- for a blurred region under R, that region's own key, recursively;
- for a blur inside a layer, the same list, scoped to that layer's target.

It is a 64-bit hash, taken while the frame's instances are walked for batching. That is a bounds
test and 128 bytes hashed per instance, well under a millisecond for a few thousand instances.

**What is kept.** R's level-0 result, copied out of the packed pyramid into a texture of its own
after the frame that computed it: one copy, made as a pass on Metal, where steady frames avoid
blits. Results are kept by key, bounded in count and bytes, and released on trim and rest like the
pyramid.

**A hit.** R leaves the batch: no pass split, no backdrop copy, no pyramid. It composites from its
kept texture. A pass splits only for the records that miss. The split is where the GPU's cost is:
it ends the render pass, and the copy and the pyramid start new ones.

**Risks.**

- Content that changes while its instance does not: the atlas, images replaced in place, surfaces,
  video, and cached layers.
- Partial damage, where the copied backdrop keeps last frame's pixels outside the damage.
- Shaders animated by a time that lives outside the instance.

Each of these needs its own term in the key, or must turn the keep off.

**The proof.** A mode that blurs every record and also composites the kept one, reads both back and
compares them. It runs in the macOS test VM on the Materials desktop drag and on the blur checks,
as `RUNE_CPU_BLUR_KEEP=0` against 1 does for the software painter.
