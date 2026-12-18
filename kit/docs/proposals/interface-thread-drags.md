# Drags that follow the pointer on the interface thread: a proposal

This is the design for step 2 of T135. It proposes; it decides nothing, and nothing in it is built.
It is written for a reader who has not seen the conversations behind it.

## The problem

A dragged element is placed by the app today. The pointer event goes from the interface thread
to the app's worker, then the handler sets state, React commits, the batch comes back, and the
next frame draws it (D76). Each pass costs a frame or more, and the material's frame cost adds
to it. Measured on Linux with the CPU painter (T115, T119, `tests/bench/window_drag.py`):

- an opaque window trails the pointer by about 30 ms, 1.8 frames;
- a translucent window trails by about 100 ms, 6 frames;
- with an app that takes 40 ms to answer each move, the trail is about 70 ms once the moves are
  merged (T119), against 660 ms before.

The owner felt the delay in the desktop example on their Mac. Scrolling does not have this
delay, because the interface thread moves the content in the frame of the input and the app
hears of it afterwards.

## The proposal in short

An element can declare that it follows a drag: which gesture moves it, along which axes, within
which bounds, and to which steps it snaps.

- **While the drag is held.** The interface thread draws the element where the app will put it,
  in the frame of each pointer input. It computes that place from the declaration and from the
  app's latest placement.
- **What the app receives.** It still gets every `track` event, as today (merged when it is
  behind, T119).
- **Who decides.** The app still places the element, as today.
- **The rule that keeps the two consistent.** The interface thread draws the app's latest
  placement plus only the part of the travel the app has not yet answered. Step 1 numbers each
  input, and each batch names the input it answers.
- **Each answer is exact.** When the app answers, the drawn place becomes the app's place in
  that same frame. When the gesture ends, the element is where the app put it, wherever that is.

## How it is declared

By meaning. Nothing in it names the renderer.

### TSX

The prop goes on the element that moves. The handle is the element whose drag moves it: the
element itself by default, or a descendant named by `handle`.

```tsx
<View
  style={{ abs: [x, y] }}
  follow={{
    handle: "bar",          // the testID or key of the element that is pressed; default: itself
    axes: "both",           // "x" | "y" | "both" (x is the reading direction's start to end)
    within: "parent",       // "parent" | { x: [min, max], y: [min, max] } in the parent's points
    step: undefined,        // points between the places it may stop at, per axis; or
    stops: undefined,       // a list of places along the one axis (a slider's ticks)
    grab: "where-pressed",  // "where-pressed" | "center": a press on the track jumps the knob
  }}
  onTrack={move}            // unchanged: the app is told every input and places the element
/>
```

The app's code does not change. It goes on answering `onTrack` and setting the element's place
from `dx`, `dy`, as the desktop example and the slider do now. `follow` is a promise about
where the app will put the element. The interface thread draws that promise early, and the app
remains free to break it.

### Rust interface

The Rust interface gets the same declaration with the same names: `El::follow(Follow { handle,
axes, within, step, stops, grab })`, and `on_track` is unchanged.

### What the app receives

- **While the drag moves:** the `track` events as today. Each move carries `input`, and the
  merging of T119 applies.
- **At the end:** the `up` event with `canceled` when the gesture was taken away. Nothing is
  new.

## How it works

Take one element that follows a drag. On the interface thread:

- **At the press:** keep `start`, the element's layout place, and `answered = 0` (the travel
  the app's placement reflects).
- **At each input:** the travel is `t`. The drawn offset is `f(t) - f(answered)`, where `f` is
  the declaration's mapping:
  - the travel along the declared axes, clamped to `within`, snapped to `step` or `stops`;
  - with `grab: "center"`, the knob's centre goes to the pointer.
- **When a batch is applied:** a batch that names input `n` sets `answered` to the travel of
  input `n`, in the same frame that applies its layout. That frame draws the app's new place
  plus `f(t) - f(answered)`. The two parts of the move change together, so the element never
  moves twice and never moves back.
- **When the app answers the release:** a batch that names the `up` input sets the offset to
  zero. So does a ping the app reaches after it (`pong`), when the release changed nothing. The
  element is then exactly where the app put it.
- **On cancel:** Escape, or the window losing the gesture. The offset becomes `f(0) - f(answered)`
  in the frame of the cancel, which is where the element was at the press. The app's `up` with
  `canceled` then puts it back, which is the same place, and the offset goes to zero.

**Where the app disagrees.** It may clamp somewhere else, snap to other windows' edges, or
refuse the move. Its placement is then not `f(t)`.
- The drawn place is still the app's placement plus the travel it has not yet answered, so the
  difference shows for at most one trip, and is gone the moment it answers.
- After the release the element always ends where the app put it.
- With an animated placement (`animate` batches), the app's place springs as today and the
  offset does not.

Nothing runs app code on the interface thread.

## How it stands with D70 and D76

**D70** prefers a late frame to a frame that shows what the app has not produced. A followed
drag shows, for one trip, a place the app has not produced yet. This is the same exception
D76's refinement accepted for typed keys (Q87, 2026-12-16): "drawn at once by default; a field
can opt into the app answering first". Here the exception is opt-in per element (`follow`), and
it is bounded:
- it is never more than the travel the app has not answered;
- it is never left standing after the gesture;
- it is constrained to what the app itself declared.

**D76** wants one pass per update, with the app on a worker. The app's commits still land
whole, in one frame. The offset is recomputed in that same frame, from the input that commit
names. So no frame shows the app's new place with the old offset, and no frame shows part of a
commit.

**What the owner decides.** D70 is the owner's principle, so whether a followed drag is
acceptable under it is the owner's call. Two options:

- **(A) Opt-in per element, as above.**
  - The desktop's windows, the slider's knob and the split view's divider opt in.
  - An element that does not declare `follow` behaves as today.
- **(B) As (A), with the components opted in only on macOS.**
  - Our compositor would move whole windows itself on our OS, as the window server does on
    macOS.
  - The cost is a second path to keep.

The recommendation is A.

## What follows with it

**Things drawn from the same value.** Other things in the same frame may depend on the dragged
element's place:
- the slider's accent fill ends at the knob;
- a divider's panes take their widths from it;
- a window's shadow and its translucent material sample the backdrop under its new place.

Each must follow in the same frame, or D70 is broken inside one frame.
- The shadow and the material are part of the element, so they follow.
- The slider's fill needs a binding to the same value: a new bind target, the size along an
  axis. The existing `bind` maps a shared value onto `x`, `y`, `opacity`, `scale`, `rotate` and
  `blur`, but not onto a size.
- The split view needs a live size for its first pane. This is layout recomputed in the frame on
  the interface thread, which the renderer already does for scrolling. It is not an offset.

An element whose dependents cannot follow does not declare `follow`.

## Right to left

The axes are named by reading direction, as `track`'s `x` and `dx` already are (D75). In a
right-to-left layout:
- `x` runs from the right edge;
- `within` limits are measured from the start edge;
- a slider's stops are mirrored.

The interface thread mirrors once, where it computes `f`, exactly as `track` does.

## What the existing users become

**The desktop example's windows.**
- `follow={{ handle: "bar", axes: "both", within: { y: [28, …] } }}` goes on each window's frame.
- The app's `track` handler is unchanged: `from + dx`, top at least 28.
- Bringing a window to the front stays the app's, on the press. It costs one trip, at the press
  only.

**The slider's knob.**
- `follow={{ handle: <the catcher>, axes: "x", within: <the track>, stops: <the steps or ticks>, grab: "center" }}`.
- The press on the knob grabs it where it was taken, as now: the catcher tells which by where
  the press landed.
- The fill binds to the knob's value. `onChange` and `onChangeEnd` are unchanged.

**The split view's divider.**
- When it is built: `follow` on the divider along `x` within the panes' minimum sizes, and the
  first pane's size live from the same value.
- No split view uses `track` today.

**Drag and drop, later.**
- The dragged item, or its image, follows with no bounds. The app decides where it lands.
- A refused drop is a placement back at the start, which the app answers on release. The
  existing `drag` binding's return spring can carry it.

**Reordering, later.**
- The dragged row follows along `y` within the list.
- The other rows move when the app answers, a trip later, as they do now. They animate anyway.

## What the inspect interface shows

- **`drawn`:** for a followed element, it adds `following`:
  - the offset drawn now;
  - the latest input;
  - the input the app last answered.
- **`bounds`** stays what is drawn, and `target` stays the app's layout.
- **`drags`** (step 1) adds a stage, `followed`: the frame that drew the input by the interface
  thread. The trip to the app's own frame stays measured as now (`presented`), so both delays
  can be read side by side from a running app.

## What it does not cover

- **Placements the app computes from more than the travel:** snapping to other windows' edges,
  guides, magnetism, a list's reordering of its neighbours. These show one trip late, as today,
  and are corrected on the app's answer.
- **Drags that reflow content beyond a declared live size:** resizing a window's content, for
  example.
- **Momentum after release** (a flick), multi-touch, and hover effects during a drag.
- **Moving a whole system window:** that is the compositor's on our OS, and the window server's
  on macOS.
- **An app that answers slower than one trip.** The prediction holds meanwhile, but what the app
  decides still waits for it.

## What others do

**AppKit.** A view tracked with `mouseDragged:` is moved by the app's own code on the main
thread, the thread that also draws, so there is no trip. A whole window dragged by its title bar
is moved by the window server, without the app.

**The web.** Browsers scroll on the compositor thread without the page's script, but a drag runs
script on the main thread: `pointermove`, then a style change, then the next frame. No
declarative drag exists. The nearest analogues are compositor-run scroll snapping and
scroll-driven animations.

## Precedent here

The `drag` binding (`docs/protocol.md`, "Bindings on the drawing thread") already makes an
element follow the pointer on the interface thread and spring back on release. `follow` is that
binding with three changes:
- it is answered by the app instead of springing back;
- it is constrained by the declaration;
- it is tied to the numbered inputs of step 1.

## Cost and size

- **Core:**
  - the `follow` prop and its decoding;
  - a bind target for size;
  - `following` in `drawn`.
- **Backend:**
  - a live offset per followed element;
  - `answered` updated where a batch is applied, which step 1 already finds;
  - the mapping `f`.
- **React:** the prop's type, nothing at run time.
- **Components:** the window chrome, the slider and later the split view declare it.
- **Checks:**
  - a dragged window at the pointer's place in the first frame after each input, with the app
    answering 40 ms late;
  - press, release, cancel and the final position as today;
  - a disagreeing app, one that clamps elsewhere, ends where it put the element;
  - the slider's fill and knob in the same frame;
  - right to left.
