# Elements the user drags

An element that the user drags starts from `Draggable`: a slider's knob, a window inside a canvas, a
divider. It declares where it may go, as an ordered list of constraints. The interface thread draws
it there in the frame of each pointer input, and tells the app the place; the app puts it there, and
keeps the last word.

Decided in D206 (drags may be drawn ahead of the app, within declared constraints) and D233 (the
form). Built in T135.

## How it is written

```tsx
import { Draggable } from "@rouge-kit/components";
import { axis, within } from "@rouge-kit/react";

const Knob = tiwi(Draggable)`
  size-4.5
  rounded-full
  bg-knob
`;

<Knob
  place={place}                                 // where it is in its parent
  handle={track}                                // a ref: the element whose press drags it
  grab="center"                                 // where the pointer holds it
  constraints={[axis("x"), within("parent")]}   // where it may go
  onDrag={(e) => setPlace(e.placed)}            // the place the constraints gave
/>
```

- **`place`** is from the parent's start edge, then from its top, in points or as a share of the
  parent's size (`"50%"`).
- **`handle`** names by ref the element that is pressed: a window's title bar, a slider's track. It
  can be anywhere in the window, and drags one element only. Without `handle`, the element is its
  own. While the ref is empty, nothing drags it.
- **`grab`** is `where-pressed` by default: the element moves by the pointer's travel. With
  `center`, a press beside it brings its center to the pointer, and a press on it holds it where it
  was taken. Beside it means along the axes it moves on: a press above a slider's knob is on it.
- **`onDrag`** hears the press, each move and the release (`e.phase`). An app that always takes
  `e.placed` is right in every case: when the drag is taken away (Escape, `e.isCanceled`), `placed`
  is the place at the press. `e.room` is how far the element can go, its parent's size less its
  own, so `e.placed[0] / e.room[0]` is a slider's value.
- **`range`** and **`onAdjust`** are for one that the keyboard and assistive technology move too.

## The constraints

Each is given the place the one before it gave, and gives back its own. **Where two disagree, the
last one wins.** Write where it may move first, where it likes to rest next, and where it must stay
last.

| Constraint | What it does |
| --- | --- |
| `axis("x")`, `axis("y")` | Moves along that axis only. The other stays where it was at the press, whatever the constraints after it say. |
| `step(size, { from })` | Moves by whole steps, counted from `from` (default: the parent's start edge and top). |
| `stops(places, { distance, measure })` | Goes to the nearest of `places`, along the axis it moves on (x, when on both). With `distance`, only to one at most that many points away. With `measure: "pointer"`, that distance is from the place the pointer asks for, not from the place the constraints before it gave. |
| `within("parent", { padding })`, `within({ x: [min, max], y: [min, max] }, { padding })` | Stays inside its parent, or between limits of its place in points; `undefined` leaves an end open. `padding` is one number, or `start`, `end`, `top` and `bottom`. Where the area is smaller than the element, its start edge and top win. |

A size or a place is in points, or a share of **the room**: the parent's size less the element's
own. A slider of ten steps is `step("10%")` whatever its width.

They are plain data, never functions: no app code runs on the interface thread. In Rust they are the
functions of the same names in `kit_core::drag`:

```rust
use kit_core::drag::{Area, Axis, Length, axis, step, within};

let constraints = [axis(Axis::X), step(Length::Percent(10.0)), within(Area::Parent)];
```

The Rust interface for apps (`crates/kit`) is not started, so there is no Rust `Draggable` yet;
`kit_core::drag::Draggable` is the declaration it will take.

**When the order matters.** A pane that keeps its smallest width, and collapses once the pointer is
well past it: the stop at 0 is outside the limit, so it comes after it, and it is measured from the
pointer, which goes on where the limit holds the divider back. A stop after a limit is deliberate
here, so nothing warns about the order of a list.

```tsx
constraints={[
  axis("x"),
  within("parent", { padding: { start: smallest } }),
  stops([0], { distance: smallest / 2, measure: "pointer" }),
]}
```

For that measure the pointer counts as inside the parent, so the pane stays collapsed when the
pointer goes on past the edge.

Not built, and added when a drag asks for them: snapping to other elements' edges, `"siblings"`, a
part that must stay visible, resistance past an edge, gliding to a place at release
([the proposal](proposals/drag-constraints.md) has their form).

## What moves with it

What is inside the element moves with it. What is beside it and depends on its place (a slider's
fill, the cells of a column) must be drawn with it in the same frame, or a frame shows them apart.
For that the element drives a shared value, which the other binds:

`name` is the shared value's name, and `at` is its value at rest, where the app has the element now;
the interface thread adds the distance the element is drawn ahead of the app, along the axis it
moves on.

```tsx
<Divider place={[width, 0]} constraints={[axis("x")]} drives={{ name: "pane", at: width }} onDrag={(e) => setWidth(e.placed[0])} />
<Pane style={{ w: width }} bind={[{ p: "w", src: "pane", i: [0, 1], o: [0, 1], extend: true }]} />
```

The value is set in the frame that shows the app's new place, so the pane is `width` wide at rest
and never counts a move twice. The slider gives `at: 0` and binds the distance alone, because its
fill at rest is a share of a width it does not know.

## How it works

Everything runs on the interface thread, in `crates/backend-rune/src/draggable.rs`. The constraints
and the arithmetic below are pure code, in `crates/core/src/drag.rs`, with their tests in
`crates/core/tests/drag.rs`.

- **At the press** it keeps the element's place and size, its parent's size, and where the pointer
  is.
- **At each input** the constraints give a place. Inputs are numbered (protocol.md, "Drag delay").
  The element is drawn at the app's placement plus `the place given for this input - the place given
  for the input the app last answered`.
- **When the app's batch is applied**, it names the input it answers. The app's part and the
  interface thread's part change in that one frame, by the same amount: the element never moves
  twice and never moves back. A handler that changes nothing is answered for with an empty batch.
- **When the app has answered the last input**, the second part is exactly zero. The element is
  where the app put it, whatever the constraints said.
- **On cancel** (Escape, or the window losing the gesture) it is drawn at its place at the press.
- **A second press before the release is answered** starts from where the element is drawn, not from
  where the app still has it. A window rarely sees one: it holds a press until the app has answered
  what came before it (T444).

**Where the app disagrees**, by putting the element somewhere other than `e.placed`: it is drawn at
the app's place plus the travel not answered yet. The difference shows until the app has answered
the last input, and it ends where the app put it. No frame shows it going back.

**The handle.** A ref is filled only when React has committed, so the client sends which element a
handle drags (`handle_of`) in the batch of that same commit (`syncHandles`,
`packages/react/src/reconciler.ts`).

**Right to left.** Every place, limit, stop and step counts from the start edge: the right one, in a
parent that reads right to left. The slider itself is not yet mirrored as a whole (Q86).

## How it stands with D70 and D76

**D70** prefers a late frame to one that shows what the app has not produced. A dragged element shows,
until the app answers, a place the app has not produced. The owner accepted that for drags (D206), as
for typed keys. It is bounded: never more than the travel not answered yet, never left standing after
the gesture, and inside what the app itself declared.

**D76**: the app's commits still land whole, in one frame. No frame shows the app's new place with
the old distance.

## What it is worth

A drag that goes through the app waits for its thread, for React and for the batch before a frame
shows it. Measured on Linux (CPU painter, scale 1, `tests/bench/window_drag.py`, 2026-12-18, with the
form before this one, whose drawing was the same), median delay from an input to the frame that shows
it:

| Case | Through the app | Drawn ahead |
| --- | --- | --- |
| Opaque window | 31.6 ms | 21.2 ms |
| Opaque window, app answering each move 40 ms late | 70.3 ms | 20.6 ms |
| Translucent window (material A) | 98.4 ms | 50.9 ms |

With the translucent window, the rest is the frame's own cost: about 42 ms to encode on that machine.

## Where it is used

- **The slider** (`packages/components/src/slider.tsx`). The knob's handle is the catcher over the
  whole control; its constraints are the axis, the step if it has one, and the parent.
- **The Materials desktop example** (`apps/prototypes/materials/materialsDesktop.tsx`). A window's
  handle is its title bar, which the window frame gives by ref (`WindowChromeContext`'s `barRef`); it
  stays below the menu bar.
- **The table's column resizing** (`packages/components/src/table.tsx`). What is dragged draws nothing:
  its place along the header is the column's width, its handle is the separator's grab zone, and it
  drives the value every cell of the column binds its width to. The separator is not dragged itself,
  since the column that grows moves it already.
- **The split view's dividers** (`packages/components/src/splitView.tsx`). As the table's: a mark that
  draws nothing drives the width of the pane it changes. For a pane after the one that takes the rest
  the value goes down as the mark goes right, so its width is bound with `o: [0, -1]`. A pane that can
  be hidden has a stop at a width of 0, measured by the pointer.

## What the inspect interface shows

- **`drawn`.** A draggable element has `dragging`: `offset`, how far from the app's placement it is
  drawn now, in points, and `held`.
- **`drags`.** Each input that moved one has `followed`: the first frame drawn after the interface
  thread placed it. The stage `input-followed` gives its spread. The trip to the app's own frame stays
  measured (`presented`), so both can be read side by side.

## Checks

- **`crates/core/tests/drag.rs`:** each constraint, their order, right to left, and an app that is 0
  to 8 frames late, disagrees, is canceled or is pressed again.
- **`packages/react/test/draggable.test.mjs`:** the handles, and an answer to every input.
- **`apps/prototypes/test/behaviour.py`** (part `prototypes`), the app answering each move 40 ms late:
  - `materials.follow-first-frame`: in every frame, the window is at least where every move handled
    before the frame began puts it, timed on the window's own clock; `materials.follow-recorded`
    says the record agrees;
  - `materials.follow-lands`: it lands where the pointer took it;
  - `materials.follow-press-again`: released and pressed again at once, it goes on from where it is,
    with no frame behind the pointer's handled moves or going back;
  - `materials.follow-app-decides`: the declaration leaves out the menu bar's limit, which the app
    keeps; it ends where the app put it, with no frame going back;
  - `materials.slow-cancel-restores`.
- **`packages/components/test/behaviour.py`** (part `desktop`), a slider with the same late answers:
  `follow-slider.first-frame`, `knob-and-fill`, `release`, `cancel`, and `press-on-track` (a press
  beside the knob has the knob and the fill at the pointer before the app has answered).
- **`packages/components/test/table_columns.py`** (part `table-columns`):
  `table.resize.at-the-pointer-with-a-late-app` (header and rows together, no frame behind or going
  back) and `table.resize.escape-restores`.

## Rows in another order

A template list's rows are dragged into another order (`TemplateList`'s `reorder`; `Sidebar`'s
`onReorder` and `isMovable`; T2060). It is not a `draggable`: rows are recycled while the list
scrolls, so the gesture is on what holds the rows and takes the press from a row once it has
travelled 4 pt in any direction (two boxes, one for each axis the renderer claims by), after which the row is not pressed and the selection stays.

All that is seen is drawn on the interface thread: the row's copy raised under the pointer, following
up and down only; the rows under it closed; and the other rows moved aside, so that the room is where
it would go (the spring of a place that changes in a layout, at once with Reduce Motion). The list scrolls while the row is held near its top or bottom, with the renderer's own edge
scrolling. The app hears once, at the release (`onReorder(key, before)`), and gives its items in the
new order; the room and the copy stay until that batch. Nothing is asked on Escape, on a release more
than 40 pt beside the list, or on the row's own place.

A row moves with the rows under it (a sidebar row's children) and only among the movable rows of its
group (a sidebar's section). Where it would go is `kit_core::reorder`, which knows nothing of a
sidebar. The rows are of one height.

Without a pointer, a `Sidebar` moves the keyboard's row by Option-Up and Option-Down (Alt): a movable
first-level row, one place among its section's movable rows, through the same `onReorder`, and nothing
at the ends. The selection and the keyboard stay with their rows, the row is brought into view and a
screen reader is told its place. The app puts nothing in the row's menu for this, and nothing shows the
keys. A screen reader is not told of them either: the framework has no way to name an element's
shortcut. `TemplateList` has no such keys of its own; a list built on it gives its own way.

## Out of the window

A drag that another app can take (T1627, T2888) is not a `draggable`: the system runs it, from the
press's travel on, with a picture of the element under the pointer.

```tsx
// The one that drags.
<Table rows={files} rowKey={(f) => f.name} columns={columns} selected={selected} onSelectionChange={setSelected}
  offer={(f) => ({ files: [f.path] })} />
<IconGrid items={files} itemKey={(f) => f.name} title={(f) => f.name} icon={iconOf} selected={selected}
  onSelectionChange={setSelected} offer={(f) => ({ files: [f.path] })} />
<List items={files.map((f) => ({ id: f.path, title: f.name, offer: { files: [f.path] } }))} />
<View offer={{ text: note.body }} />

// The one that takes.
<Tile takesPointer takes={["files"]} onDrop={(dropped) => move(dropped.files)} onDragOver={setIsOver} />
```

### What is offered

- An offer is `files` (absolute paths), a `text`, or both.
- It is set before the press: the app's code is not asked as the drag starts, so it offers what it
  knew when it drew.
- A drag that begins on a selected row of a `Table` or a `List`, or a selected item of an
  `IconGrid`, carries every selected one's offer, in their order on the screen: the files in one
  list, the texts joined by line breaks. Rows that are not built are in it. It is read from the
  rows' records as the drag starts.
- A drag that begins on one that is not selected carries that one alone, and the selection stays.
- In a `Table` where several rows can be chosen, a row that is not selected is dragged by its icon
  and name; a press on the rest of it, or below the rows, sweeps the rows (T3181). A row that offers
  nothing is swept from anywhere. In an `IconGrid` a sweep begins on the empty ground alone.
- A press that does not travel is a press. A column's resize, a press on the grid's empty ground,
  scrolling and the field of a rename are as before. A row whose name is being edited offers nothing.
- A disabled row offers nothing and is left out of a selection's.
- A list of an app's own, built on the template list, gets the same when its rows carry `offer`
  and `aria-selected`.

### A large folder

`offer` is read for every row, so keep it the same function (`useCallback`, or one outside the
component). One written inline is a new function at every render and is read for every row again.

Measured with 10,000 files (`tests/bench/large_offer.py`, a hosted Linux arm64 runner, medians of
five rounds, none against offered by a kept function):

| | table | grid |
| --- | --- | --- |
| first draw | 111 → 125 ms | 95 → 112 ms |
| selection moved by an arrow key | 12.9 → 13.0 ms | 11.3 → 10.9 ms |
| Select All | 56.5 → 60.1 ms | 41.1 → 47.8 ms |
| start of a drag of all of them | 12.5 ms | 12.5 ms |

Written inline, an arrow key takes 17 ms in either. The first draw's extra is the 10,000 offers
being made and sent.

The drag carries every file or none. A Rouge window reads at most 1 MiB of file addresses from a
drag (about 100 bytes a file in a long folder's name, so some 8,000 files; about 30,000 under a
short one). Over that it takes none of them: it does not light up for the drag, and nothing is
dropped. Neither does a window that takes text: the text offered beside the files is no way around
the limit (T3172). Raising the limit is a change on the renderer's fork.

A drag begun on a selected row that offers nothing starts nothing, even if other selected rows offer
files.

A text field takes none of a drag's files, and the text offered beside them does not go into it.
Where the field is inside an element that takes files, the drop is that element's; elsewhere nothing
happens. A drag of a text alone is put into the field.

### The picture, and the end

- The picture under the pointer is the row or item that was pressed. It shows no count of the
  others: the renderer takes the element's picture itself, inside the drag's start, and gives no way
  to draw on it (below, "Not built").
- Copy only. Escape ends the drag; let go over nothing that takes it, nothing happens. A drop on the
  window the drag came from is not taken.
- An app in a sandbox does not yet read a file it is given.
- A program in a sandbox is given nothing of another program's drag before the person lets go over
  its window, and is told of the drop after it has read what it asked for (T3147, T3212;
  `desktop/compositor/README.md`, "Dragging into a sandboxed app"). A Wayland program that accepts
  only after it has read what is dragged (GTK 3 on Wayland) is not served.

### What takes a drop

- `takes` names the forms, `onDrop` is told once, at the drop, with absolute paths.
- `onDragOver(isOver)` says that something of a kind the element takes has come over it, and that it
  has left: it moved off, was dropped, was ended by Escape, or ended elsewhere. Nothing else is told
  before the drop: no names, no paths, no count. Of a kind it does not take, it hears nothing. It
  needs `takes` and `onDrop`.
- The element that takes is the innermost one under the pointer that takes that kind.
- On a surface of the desktop's own (a panel, the dock) that takes the pointer by `regions`, a drag
  reaches it only over an element with `takesPointer`, as a press does; elsewhere it goes to what is
  under the surface.

### Not built

- A count on the picture. It needs the renderer to let the framework draw on the element's picture
  before the drag starts (`DragItem::image` replaces the picture, and `on_image` only shows it).
- Moving instead of copying, a drop on the window the drag came from, a given file read inside a
  sandbox.

### Which drag it was

A receiver learns paths and nothing about whose drag they came by. The program that offers hears of
its own drags instead, and nobody else does (T2903):

```tsx
<Table rows={files} rowKey={(f) => f.name} columns={columns} offer={offerOf}
  onOfferStart={(offer, drag) => began(drag, offer.files)}
  onOfferEnd={(isDropped, drag) => ended(drag, isDropped)} />
```

`View`, `List`, `Table` and `IconGrid` take both.

- `onOfferStart` gives exactly what the drag carries: the whole selection's, or the one item's that
  was not selected. It is told before the system is asked for the drag, so before any receiver can
  have the paths.
- `onOfferEnd` says of the same `drag` number whether a receiver took it. Everything else is
  canceled: Escape, let go over nothing, refused, the dragged row removed, or its list or window
  closed. A canceled drag is never told as dropped.
- A computer has one drag at a time. The numbers keep two that follow each other apart, also when
  the program was busy and hears of both late. A drag from another program is not told.
- A program that dies takes what it knew with it.
- One end is not told today: a row that is far out of the list's view when the drag ends (the
  list's content moved under the drag) is no longer built, and the renderer drops its end. It is
  told as canceled when the next drag begins. A patch for the fork is proposed
  (`patches/rune/proposed/drag-out-ends-with-its-element-gone.patch`).

A receiver that hands the paths back to the program by another road (the dock to Files) races with
the end. **Both orders happen:** under our compositor the two were within 2 ms of each other, the end
first as a rule and the request first when the offering program was stopped for a moment
(`test/drag_own.py`). So the program takes a request for a drag that has begun and is not canceled:
while it has not ended, or for a short time after it was dropped. Once, and only when the paths are
those of exactly one such drag. A receiver that is slow in its own code sends its request late by
that much, after the end. 2 s after `dropped` is the time: a request later than that moves nothing,
and the files stay where they are, so the person drags again.

The end cannot be made to wait for the request. A Rouge window tells the system it is done as soon
as it has read the paths, before its app hears of the drop.

On macOS the same two are told. The system ends the drag (`draggingSession:endedAtPoint:operation:`)
when the receiver's `performDragOperation:` has returned, with no operation for a canceled one; the
request can come before or after it there too. This is from the system's interface, not measured.

### A receiver that must know it is the same file

The drop gives paths, and between the drawing and the drop a path may come to name something else.
The drag carries no identity of a file for that: it is agreed with Apps that Files acts only on
files which it itself offered in that drag. The dock hands Files the paths, and Files, which knows
what it drew, compares them there.

## What it does not cover

- **Neighbors making room** (reordering a list, a tab strip, the dock): they move when the app
  reorders, a trip later.
- **Drags that lay out content again** beyond a bound width or height.
- **Momentum** after release, more than one pointer, and hover during a drag.
- **Moving a whole system window.** That is the compositor's job on our OS, and the window server's on
  macOS.

The `drag` binding (protocol.md, "Bindings on the drawing thread") also has an element follow the
pointer on the interface thread, with no app involved, and spring back on release.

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
