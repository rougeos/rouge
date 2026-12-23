# How an app states where a dragged element may go: declared constraints

A proposal for the owner (T135), kept as the record of the choice. The owner chose on 2026-12-23
(D233), and the first constraints are built: **[drags.md](../drags.md) says what exists.** Below, the
declaration is still written as the prop `follow`; what was built is a base element, `Draggable`, with
`place`, `handle`, `grab`, `constraints`, `drives` and `onDrag`.

**What building it corrected** (T135). Where the text below says otherwise, this holds:

- **Percentages.** A slider's `step` and `stops` cannot be written in points, since the app does not
  know the control's width before the first drag. A size or a place may be a share of the room, the
  parent's size less the element's.
- **`step`'s start.** "The area's start" is not known to a `step` written before `within`. It counts
  from the parent's start edge and top, or from `from`.
- **The window (case 1).** `minVisible: 40` alone lets the title bar go above the menu bar. It takes
  two `within`, the menu bar's last.
- **The column (case 4).** A separator inside the header cell it resizes is moved twice, by the drag
  and by the cell that grows. A dragged element is placed in a parent that its drag does not move.
- **`drives`.** Publishing the drawn place is wrong in the frame that shows the app's answer. The app
  gives the value at rest (`at`), and the interface thread adds the distance ahead.
- **`e.constraints`.** Data kept by the constraint's name cannot hold two `within` in one list. Left
  out until something needs it.
- **`measure: "pointer"` (case 3).** The pointer counts as inside the parent, or the collapsed pane
  opens again once the pointer is far enough past the edge.
- **The order's warning in dev mode** is not built: case 3 puts a stop after a limit on purpose.
- **"For at most one trip"** (section 4): with an app several trips behind, the difference shows until
  it has answered the latest input.

**The question.** A dragged element can follow the pointer on the interface thread, in the frame
of each pointer input, before the app has answered (`follow`, [drags.md](../drags.md)). The
interface thread then has to know where the element may go: along one axis, inside its parent, on
a tick. So the app states that in advance. The owner asked how, and chose (2026-12-21) "Declared
constraints now, and design JS worklets now too (a proposal with costs first)", adding "Let's take
some inspiration from FloatingUI for the API. And yeah, let's look at the feasibility for
worklets."

This document is the first half: the declared constraints. The second half, code that the app
writes and the interface thread runs, is [interface-thread-code.md](interface-thread-code.md).

**How claims are marked.** **(D)** documented: read in the library's own documentation or source,
linked. **(B)** believed: our reading, not confirmed in a source. Sources were read on 2026-12-21.

## 1. In short

- **An ordered list of small named constraints**, each a plain description the interface thread
  evaluates: `[axis("x"), stops(ticks), within("parent")]`. Each one is given the place the one
  before it produced and gives back its own. The last word goes to the last one. This is Floating
  UI's middleware list, with one change: a constraint is data, never a function, so the interface
  thread can evaluate it without running app code, and Rust can describe the same thing.
- **The place the constraints gave comes back to the app** in its `onTrack` event (`e.placed`). The
  app usually commits that place, so it no longer repeats its constraints in its own code, and the
  declaration and the app can only disagree on purpose.
- **The app keeps the last word.** The element is drawn at the app's latest placement plus the
  travel the app has not answered yet, as today. When the app puts it somewhere else, the
  difference shows for at most one trip to the app and back, and the element ends where the app
  put it.
- **Fourteen cases** written with it below. Two are only partly expressible: neighbors making room
  in a reorder (a list or the dock), and a crop rectangle whose size follows two handles.
- **Today's `follow` keys map onto it one for one**: a small migration of the slider and the
  desktop example.

## 2. What it looks like

### 2.1 In TSX

```tsx
import { axis, stops, within } from "@rouge-kit/react";

<Knob
  style={{ abs: [place, 0] }}
  follow={{
    handle: catcher,                 // a ref: the element whose drag moves this one
    grab: "center",                  // where the pointer holds it
    constraints: [
      axis("x"),                     // 1. where it may move
      stops(tickPlaces),             // 2. where it likes to rest
      within("parent"),              // 3. where it must stay
    ],
    drives: [{ name: valueName, axis: "x", range: [0, 1] }],
  }}
  onTrack={e => setPlace(e.placed[0])}
/>
```

Each constraint is made by a small function (`axis`, `stops`, `within`) that returns a plain
object, for example `{ kind: "within", area: "parent" }`. The functions are there for completion
and type checking. The objects cross to the interface thread with the element's other props, in
the same batch.

### 2.2 In Rust (not built; the same shape)

```rust
use kit::drag::{Area, Axis, Follow, Grab, axis, stops, within};

Knob::new()
    .style(Place::abs(place, 0.0))
    .follow(
        Follow::by(&catcher)
            .grab(Grab::Center)
            .constraints([axis(Axis::X), stops(&tick_places), within(Area::Parent)])
            .drives("volume", Axis::X, 0.0..=1.0),
    )
    .on_track(move |e| set_place(e.placed[0]))
```

The names are the same on both sides, so a port from TSX is close to mechanical (spec 13,
section 5). `kit_core::props::Follow` already holds today's form; it would gain the list.

### 2.3 The order, said plainly

1. The pointer gives a place: the element's place at the press plus the pointer's travel, or, with
   `grab: "center"` and a press outside the element, its center under the pointer.
2. Each constraint, in the order written, is given that place and gives back a place. A constraint
   may also leave data for the ones after it and for the app (which stop it chose, which edge it
   snapped to).
3. The last place is the one drawn, sent to the app as `e.placed`, and published through `drives`.

So **what comes last wins**. A limit written before a snap can be undone by the snap; a snap
written before a limit can be undone by the limit. The order that suits nearly every case:

1. **Where it may move**: `axis`, `keepRatio`.
2. **Where it likes to rest**: `step`, `stops`, `snapToEdges`.
3. **Where it must stay**: `within`, or `resist` for a soft edge.

In dev mode the framework warns when a list puts a snap after a limit that the snap can leave
(the warning costs nothing at run time; it is a check of the list when it changes). Floating UI
needs several such rules in its documentation, and forbids one pair outright (`flip` with
`autoPlacement`) **(D)**: order is the known trap of this design, so it is checked, not only
documented.

## 3. The constraints

Every place is the element's start edge and top, in its parent's points. Areas are `"parent"`,
`"window"`, `"screen"` (where the platform says what that is; a window inside the canvas has
none), a ref to an element, or a rectangle in the parent's points. Padding and insets use `start`,
`end`, `top` and `bottom`, never left and right, as styles do.

| Constraint | What it does | Data it leaves |
| --- | --- | --- |
| `axis("x" \| "y", { untilPulled })` | Moves along that axis only; the other stays where it was at the press. With `untilPulled`, once the pointer has gone that many points away across the axis, the axis no longer holds for the rest of the gesture (an icon dragged out of the dock). | whether it was pulled free |
| `keepRatio(ratio, { from })` | Moves only along the line through `from` (a corner) at that ratio of width to height: a handle that keeps a crop's proportions. | |
| `step(size, { from })` | Rounds the place to a grid of `size` points (or `[x, y]`), counted from `from` (default: the area's start, or 0). | the grid cell |
| `stops(places, { distance, measure })` | Along its one axis, goes to the nearest of `places`. With `distance`, only when one is that near; otherwise it keeps the place it was given. `measure: "pointer"` measures the distance from where the pointer asks the element to be, rather than from the place the constraints before it gave (a split view's collapse, case 3). | the stop's index, or none |
| `snapToEdges(targets, { distance, edges })` | When one of its edges (start, end, top, bottom, centers) is within `distance` of an edge of a target, it goes there. Targets are refs, or `"siblings"`. | the target, both edges, the guide's place |
| `within(area, { padding, minVisible })` | Stays inside the area less its padding. With `minVisible`, only that many points of it must stay inside (a window that may hang off the screen's side). | which sides held it |
| `resist(area, { padding, stretch })` | Inside the area it moves freely; past an edge it moves less and less, with the stretch of scrolling past an end (`stretch: "scroll"`, the default) or a factor. It returns inside at release. | how far past, by side |
| `within` limits | `within({ y: [28, undefined] })`: limits per axis in the parent's points, either end open, as `follow.within` is today. | |

And three fields beside the list, because they are not steps in it:

- **`grab`**: `"where-pressed"` (default) or `"center"`, how the pointer gives the first place.
- **`drives`**: values published for `bind`, each `{ name, axis, range }`. The value is the drawn
  place along that axis, mapped from the area's limits to `range` (default: the place in points).
  A bound element follows in the same frame. Today `value` publishes only the offset drawn ahead of
  the app; publishing the place itself is simpler to bind to (section 6).
- **`release`**: what the interface thread does when the pointer lets go, before the app has
  answered the release. Default: nothing, the element stays where it was drawn. `settle(places,
  { isProjected, spring })` glides it to the nearest of `places`, or to the nearest from where its
  speed would carry it with `isProjected` (a sheet flicked upward goes to the tall height). A
  `resist` always returns inside. The app answers the release as it answers every input, and the
  element ends where the app puts it.

**What a constraint sees.** The proposed place; the element's size and its place at the press;
the pointer's place, its travel and its speed; the rectangles of the areas and targets it names.
Those rectangles are read at the press, and again in the frame that applies each of the app's
batches, so a target the app moves during the drag is used where it now is, a trip later. This is
what Floating UI's `autoUpdate` does on the web by observing scrolls and resizes **(D)**; here the
interface thread already knows when layout changed, so nothing is observed.

**What it costs.** A few comparisons per constraint per pointer input, in Rust, on the interface
thread; `snapToEdges` compares each of the element's edges with each target's (200 targets, a
few microseconds **(B)**). No allocation per input and no app code, so it cannot make a frame late.

## 4. The app keeps the last word

The model is unchanged from today's `follow` ([drags.md](../drags.md), "How it works"). Inputs
are numbered; each of the app's batches names the input it answers.

- **Drawn**: the app's latest placement plus `placed(now) − placed(the input the app last
  answered)`. The app's part and the interface thread's part change in the same frame, so the
  element never moves twice and never moves back.
- **`e.placed`**: each `track` event carries the place the constraints gave for that input, and
  `e.constraints`, the data they left (`e.constraints.stops.index`). An app that agrees commits
  `e.placed` and writes no limits of its own.
- **When the app puts it elsewhere** (it refuses a place the constraints allowed, or allows one they
  refused): the element is drawn at the app's place plus the travel the app has not answered yet.
  The difference shows for at most one trip to the app and back. Once the app has answered the
  release, the offset is zero and the element is exactly where the app put it, whatever the
  constraints said. No frame shows it going back (today's check `materials.follow-app-decides`).
- **On cancel** (Escape, or the gesture taken away): drawn at its place at the press; the app's
  `up` with `canceled` puts it there too.

## 5. The cases, written with it

Only the lines that concern the drag are shown; the rest of each component is as the component
rules have it ([component-style.md](../component-style.md)).

**1. A window's title bar (the desktop prototype).** Below the menu bar, at least 40 points on
screen, snapping to the screen's edges and the other windows' edges within 8 points.

```tsx
follow={{
  handle: titleBar,
  constraints: [
    snapToEdges(["siblings", "parent"], { distance: 8 }),
    within("parent", { padding: { top: menuBarHeight }, minVisible: 40 }),
  ],
}}
onTrack={e => setPlace(id, e.placed)}
```

On our OS a real window is moved by the compositor (D202); this is for windows inside an app or a
canvas, and the rule a compositor would apply is the same list.

**2. A slider.** As in section 2.1; continuous: `[axis("x"), within("parent")]`; with a step:
`[axis("x"), step(stepPoints), within("parent")]`. The fill binds its width to the value it
drives.

**3. A split view's divider.** Each pane keeps its minimum; past half of the first pane's minimum
it collapses, as AppKit's split view does.

```tsx
follow={{
  constraints: [
    axis("x"),
    within("parent", { padding: { start: firstMin, end: secondMin } }),
    stops([0], { distance: firstMin / 2, measure: "pointer" }),
  ],
  drives: [{ name: paneWidth, axis: "x" }],
}}
```

Order matters here. The collapse stop at 0 lies outside the padded area, so a `within` written
after it would undo it: the stop comes last. And the stop is measured from where the pointer asks
the divider to be (`measure: "pointer"`), not from the place `within` held it at: the divider
stays at the first pane's minimum until the pointer comes within `firstMin / 2` of the start, and
then goes to 0. Written the other way round, the split view could never collapse. This is the
case the dev-mode warning is for. The first pane binds its width to `paneWidth`.

**4. A table's column resize.** The separator moves along x between the column's minimum and its
maximum; every cell of the column binds its width to the value, as `table.tsx` already does with
`native.setValue`, but now in the frame of the input.

```tsx
follow={{
  constraints: [axis("x"), within({ x: [columnStart + minWidth, columnStart + maxWidth] })],
  drives: [{ name: `${table}:${column}`, axis: "x" }],
}}
```

**5. A table's column reorder.** The header follows along x inside the header row:
`[axis("x"), within("parent")]`. The other headers and the cells making room is not a constraint
of the dragged header; it is in section 5.1.

**6. A sheet that snaps to heights.** It follows the pointer along y, resists past the tallest
height, and on release glides to the nearest height, flicks included.

```tsx
follow={{
  constraints: [axis("y"), resist({ y: [tallTop, undefined] })],
  release: settle(heights.map(h => parentHeight - h), { isProjected: true }),
}}
```

**7. A list reorder along one axis.** The row follows along y inside the list: `[axis("y"),
within("parent")]`. The other rows making room: section 5.1.

**8. A palette or popover that the user drags, kept on screen.** `[within("window", { padding: 8
})]`. When the window shrinks while nothing is dragged, the palette is placed by the app, as
everything at rest is (section 7, last point).

**9. A color picker's 2D pad.** The knob follows in both axes inside the pad, grabbed at its
center, and drives two values.

```tsx
follow={{
  handle: pad,
  grab: "center",
  constraints: [within("parent")],
  drives: [
    { name: saturation, axis: "x", range: [0, 1] },
    { name: brightness, axis: "y", range: [1, 0] },
  ],
}}
```

**10. A crop rectangle with handles.** Each corner handle stays in the image and keeps a minimum
size against the opposite corner; with a fixed ratio it moves along the diagonal.

```tsx
follow={{
  constraints: [
    keepRatio(ratio, { from: opposite }),
    within(image),
    within({ x: [opposite[0] + minSize, undefined], y: [opposite[1] + minSize, undefined] }),
  ],
  drives: [{ name: cropEnd, axis: "both" }],
}}
```

The handle itself is fully expressed. The crop rectangle between the handles is partly: its width
is the dragged handle's place less the opposite corner's, and a `bind` maps one value linearly, so
the rectangle binds to the dragged handle's value with the opposite corner as the offset, set by
the app in each commit (as the slider's fill does today). A bind with two sources would make this
plain; it is not proposed now.

**11. Past an edge, with the scroll's own stretch.** `[axis("y"), resist("parent")]`: a card pulled
past its parent's edge moves less and less, as a list does past its end, and returns at release.

**12. Snapping to guides made of other elements' edges.** `[snapToEdges([header, sidebar,
"siblings"], { distance: 6, edges: ["start", "center", "end", "top", "middle", "bottom"] })]`. The
guide line the app shows is drawn by the app from `e.constraints.snapToEdges`, a trip later; a
guide that must appear in the same frame binds its opacity and its place to values the snap drives
(`drives` may name `snapToEdges.guide`).

**13. A dock icon reorder.** The icon follows along x inside the dock, and leaves the axis once
pulled 40 points away, to be dragged out: `[axis("x", { untilPulled: 40 }), within("parent")]`.
Neighbors making room: section 5.1.

**14. A window resized from its corner.** The corner handle drives width and height:
`[within({ x: [left + minW, undefined], y: [top + minH, undefined] })]`, with `drives` for both.
Whether the content's layout follows in the same frame is the layout's business, not the drag's
([drags.md](../drags.md), "What it does not cover").

### 5.1 What it cannot express

- **Neighbors making room** (cases 5, 7, 13). When a dragged row crosses another, the other moves
  by the dragged one's size. That moves elements other than the dragged one, by a rule over the
  whole list; no constraint of the dragged element can say it. Until something exists, the
  neighbors move a trip later, when the app reorders. The likely answer is a reorder behavior of
  the list itself (a list that knows its rows can open the gap on the interface thread), designed
  with the lists, not here.
- **Two-source sizes** (case 10's rectangle): above.
- **A mapping that is not linear** between the drag and a value (a volume slider in decibels):
  `drives` maps linearly. A named curve could be added (`curve: "log"`) when a component needs one.
- **Rules that depend on the app's data and not on geometry**: "not over a locked item", "only into
  a folder that accepts it". These stay with the app, one trip late, or are code (the second
  proposal).
- **More than one pointer** (pinch, rotate), and momentum with physics of its own beyond `settle`.

## 6. From today's `follow`

`follow` is used by the slider (`shouldFollowPointer`) and the Materials desktop example. Each
key maps onto the new form; the change to both is a few lines, made in one step with the core.

| Today | Proposed |
| --- | --- |
| `handle: "slider-track"` (a testID) | `handle: catcher` (a ref; option A2 below) |
| `axes: "x"` / `"y"` / `"both"` | `axis("x")` / `axis("y")` / nothing |
| `within: "parent"` | `within("parent")` |
| `within: { y: [28, null] }` | `within({ y: [28, undefined] })` |
| `step: 12` | `step(12)` |
| `stops: [0, 50, 100]` | `stops([0, 50, 100])` |
| `grab: "center"` | `grab: "center"` (unchanged) |
| `value: "knob-ahead"` (the offset drawn ahead of the app) | `drives: [{ name, axis: "x" }]` (the place drawn) |

Today's fixed order is grab, axes, step, limits, stops (`kit_core::follow::place`). The slider's
knob becomes `[axis("x"), step(s), within("parent")]`, which gives the same places. The fill's
bind changes from "the app's width plus the offset" to "the knob's place", which no longer needs
the control's width learned from the first drag.

The `drag` binding (an element that follows the pointer with no app involved and springs back,
protocol.md) is the same thing with `release: settle([start])` and no `onTrack`. Folding it into
`follow` would leave one way to declare a drag; it is proposed as a later clean-up, not a choice.

## 7. What others do, and what we take

**Floating UI** places a floating element (a popover, a tooltip) next to another.
`computePosition(reference, floating, { placement, middleware })` runs an ordered list of
middleware; each is `{ name, options, fn(state) }`, sees the coordinates the previous one produced,
and returns `x`, `y`, `data` and possibly `reset`, which starts the list again (silently capped at
50) **(D)**: [middleware](https://floating-ui.com/docs/middleware),
[computePosition](https://floating-ui.com/docs/computePosition), source
`packages/core/src/computePosition.ts`. The measuring is behind a `platform` object
(`getElementRects`, `getClippingRect`, `getDimensions`), so the core is pure and the same
computation runs on the DOM and elsewhere **(D)**: [platform](https://floating-ui.com/docs/platform).
Options may be values or functions of the state ("derivable") **(D)**. `autoUpdate` recomputes on
ancestor scroll and resize, element resize and layout shift; "Updates typically take only ~1ms",
and many at once "can cause severe performance degradation" **(D)**:
[autoUpdate](https://floating-ui.com/docs/autoUpdate).
- *Right for us:* a flat, ordered list of small named steps; data passed forward and returned
  (`middlewareData`); the pure computation kept apart from the measuring; plain values for most
  options.
- *Wrong for us:* every step is an arbitrary JavaScript function, so nothing can run on the
  interface thread or be said in Rust without running app code; the whole pipeline is asynchronous;
  order mistakes are left to the user.
- *Taken:* the list, its order, the data, the separation of measuring (our interface thread
  already holds every rectangle). *Changed:* steps are data; no `reset` (a constraint list runs once
  per input); order is checked.

**Motion (Framer Motion).** `drag="x"`, `dragConstraints` as a rectangle or a ref to an element,
`dragElastic` per side, `dragSnapToOrigin`, `dragDirectionLock`, and snapping at release through
`dragTransition.modifyTarget`, a function **(D)**: [drag](https://motion.dev/docs/react-drag),
[transitions](https://motion.dev/docs/react-transitions). Its resistance is a linear blend
past the edge, not documented, found in its source **(D, source)**; it runs on the main thread
**(B)**.
- *Right:* constraints as plain data on the element; an element ref as the bounds; release as a
  separate seam.
- *Wrong:* flat props, so nothing composes and order is fixed; the release snap is a function; no
  step, stops or ratio.

**dnd-kit modifiers.** `restrictToVerticalAxis`, `restrictToParentElement`,
`restrictToWindowEdges`, `createSnapModifier(grid)`, passed as an array and applied left to right,
each a function from the transform and a set of rectangles to a transform **(D)**:
[modifiers](https://dndkit.com/api-documentation/modifiers); the order is in its source, not its
documentation.
- *Right:* the closest shape to ours: pure steps in an array, with named rectangles.
- *Wrong:* opaque functions, built-ins included; no data back; no resistance or stops.

**Gesture handlers with shared values (React Native).** A pan gesture's callbacks run as
worklets on the UI thread; its activation offsets may be numbers or shared values; constraints
during the drag are code (`clamp` is the one helper), and `withDecay` has `clamp`,
`rubberBandEffect` and `rubberBandFactor` as data for the release **(D)**:
[pan gesture](https://docs.swmansion.com/react-native-gesture-handler/docs/gestures/use-pan-gesture/),
[withDecay](https://docs.swmansion.com/react-native-reanimated/docs/animations/withDecay/).
- *Right:* proof that running the drag on another thread than the app's works; the release's
  physics as data.
- *Wrong:* the drag's own rules are code, which needs a compiler for JavaScript and does not carry
  over to Rust (the second proposal weighs it).

**SwiftUI.** A `DragGesture`'s rules are code in its closures; its value includes
`predictedEndTranslation` **(D)**:
[DragGesture.Value](https://developer.apple.com/documentation/swiftui/draggesture/value). Scroll
snapping is declarative (`.paging`, `.viewAligned`) with a narrow escape hatch, a
`ScrollTargetBehavior` that only changes the proposed end, given velocity and sizes **(D)**:
[ScrollTargetBehavior](https://developer.apple.com/documentation/swiftui/scrolltargetbehavior).
Sheet heights are values (`.medium`, `.fraction(0.25)`, `.height(200)`) or a custom detent that
computes a height from a context **(D)**:
[PresentationDetent](https://developer.apple.com/documentation/swiftui/presentationdetent).
- *Right:* common cases as values, a predicted end as a first-class input, escape hatches that
  only change a target.
- *Wrong:* in-drag rules are free code on the main thread; nothing composes.

**CSS scroll snap.** `scroll-snap-type` (mandatory or proximity), `scroll-snap-align` on the
children, `scroll-padding` and `scroll-margin` **(D)**:
[MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/scroll-snap-type). In Chromium the snap
data is computed by layout, stored with the scroll node, and the compositor thread snaps at the
end of a gesture and tells the main thread afterwards **(D)**: Chromium's
[cc/input README](https://chromium.googlesource.com/chromium/src/+/HEAD/cc/input/README.md); other
engines **(B)**.
- *Right:* exactly our arrangement: data resolved by layout, evaluated on another thread at input
  time, the app told afterwards; snap places declared on the targets.
- *Wrong:* only the end of a scroll; no rules during it; no escape hatch.

**AppKit's split view** asks its delegate for the divider's limits once, "before the split view
begins tracking the cursor", and the delegate may only narrow them **(D)**:
[constrainMinCoordinate](https://developer.apple.com/documentation/appkit/nssplitviewdelegate/splitview(_:constrainmincoordinate:ofsubviewat:)).
Limits resolved at the press and only narrowed is the shape of our `within` with values the app
computes in its render.

**Other notes from these:**

- A release that only changes a target (Motion, SwiftUI) is a seam worth keeping apart from the
  drag's rules: hence `release` beside the list.
- A live value in place of a function (activation offsets as shared values) covers much of what
  functions are used for: our constraints may take a value's name where they take a number
  (`within({ x: [0, "maxWidth"] })`). Not proposed for the first version; listed as an extension.
- What happens at rest is not the drag's business. Floating UI's `autoUpdate` keeps a popover
  placed when its anchor moves. Here, an element at rest is placed by the app, and a window that
  shrinks is laid out from the last tree until the app answers (threads.md, "Where the interface
  runs ahead"). Keeping a palette inside a shrinking window on the interface thread would be a new
  exception to D70, not part of this one; not proposed.

## 8. Options for the owner

**A1. How the constraints are written.**
1. *An ordered list of small constraint objects* (`constraints: [axis("x"), within("parent")]`),
   the same list in Rust. Composable; order is visible and checked; each constraint is a value that
   can be stored, shared, tested alone. Costs a dev-mode check of the order. **Recommended (the
   agent's).**
2. *A builder chain* (`constrain().axis("x").within("parent")`). The same data and order;
   reads well in Rust, less so in TSX, where a chain in a prop is unusual; harder to build
   conditionally (Floating UI's list drops `false` entries, which a chain cannot).
3. *Flat props on the element* (`dragAxis="x" dragWithin="parent"`), as Motion does. Shortest for
   one constraint; no composition, a fixed order chosen by the framework, every new constraint a
   new prop. Today's `follow` is this form.

**A2. How a constraint names another element** (a handle, an area, a snap target).
1. *By ref* (a React ref to the element, a handle in Rust), resolved to the element at commit;
   `"siblings"` and `"parent"` for the common groups. Checked by the type checker; no names to keep
   unique. **Recommended (the agent's).**
2. *By id* (its `testID`), as `handle` is today. No ref to thread through components; ids must be
   unique and are test ids, which would gain a second purpose.
3. *Both.* Most flexible; two ways to say one thing.

**A3. Who places the element.**
1. *The app, reading the constrained place from the event* (`e.placed`): the app commits it, or
   something else. One source for the rules, the app's last word kept. **Recommended (the
   agent's).**
2. *The app, from the raw travel*, as today: it repeats its constraints in its own code, and the
   two can drift apart without anyone meaning it (the desktop example already writes its menu bar
   limit twice).
3. *The interface thread alone*, the app told where it ended (as scrolling works). Fewest lines in
   the app; the element's place is no longer the app's state, which is a larger exception to D70
   than this decision makes.

**A4. Whether a constraint may be a function.** That is the second proposal,
[interface-thread-code.md](interface-thread-code.md). Whatever is chosen there, the list keeps a
place for one (`custom`), so that a function and a declared constraint have the same inputs and
outputs and nothing changes shape when functions arrive.

**What it costs to build** (the agent's estimate, for one agent, after the choices): the
evaluator in the core with its tests, the backend's use of it, the TSX and Rust types, the
dev-mode order check, `e.placed` and `e.constraints` on `track`, `drives` and `release` with
`settle`, the migration of the slider and the desktop example, and checks on drawn frames for
each constraint: about two weeks. Then each component adopts it with its own checks (split view,
column resize, sheet), a few days each.
