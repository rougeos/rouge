# A view that zooms and pans what is in it

`ZoomView` shows one thing larger than its place, or smaller: a picture, a page, a map (T1118). The
owner, 2026-12-23, about Preview: "let's animate the zoom in/out. And make sure we properly support 2
finger zoom and 2 finger pans in the zoomed image. These should be kit primitives."

The arithmetic is in `crates/core/src/zoom_view.rs`, the drawing in
`crates/backend-rune/src/zoom_view.rs`, the component in `packages/components/src/zoomView.tsx`.
`Components/Zoom view` in the canvas has a large picture, a small one and a page.

## Using it

```tsx
const view = useRef<ZoomViewHandle>(null);
const [shown, setShown] = useState<ZoomViewState>();

<ZoomView ref={view} contentSize={{ width: 1440, height: 960 }} zoom={shown?.zoom ?? "fit"} minZoom={0.1} maxZoom={3} onSettled={setShown}>
  <Image source={source} label={name} />
</ZoomView>
```

- **The content is laid out once**, at `contentSize`, whatever the zoom. It fills that size.
- **`zoom`** is `"fit"` (all of it in view), `"fit-width"` (all of its width, for a column read
  downward) or a scale, 1 being 100%. Another value is a command. Giving back what `onSettled` told
  moves nothing, so the state above is safe to keep.
- **`minZoom` and `maxZoom`** limit pinches and commands. Fit can be reached outside them.
- **`insets`** keeps room around the content at every zoom. **`startsAt="top"`** opens a page at its
  top. **`initialPlace`** opens where an earlier view was: it takes what `onSettled` told.
- **`zoomTo(zoom, { at })`** zooms about a point of the view, or its middle. **`target()`** says where
  the view is going, which is what the next step of a Zoom In key counts from while it repeats.
- **`onSettled`** comes once when all of it is at rest: the zoom, the scale, the part in view and the
  point in the middle. That is the moment to draw sharper pixels.

## A column of pages

```tsx
const view = useRef<ZoomViewHandle<"fit-width">>(null);
const [shown, setShown] = useState<ZoomViewState<"fit-width">>();

<ZoomView ref={view} contentSize={{ width, height }} parts={tops} zoom={shown?.zoom ?? "fit-width"}
  minZoom={0.25} maxZoom={4} onSettled={setShown} onMoved={visible => mark(visible.y)}>
  {pages}
</ZoomView>
view.current?.moveTo({ y: tops[page - 1]! });
```

- **`"fit-width"`** opens at the top. When the view gets another width or height (a sidebar opens),
  the width fits again and the point at the top of the view stays at the top.
- **`moveTo({ x, y })`** brings a point of the content to the top of the view at the zoom there is,
  held within the edges, on the standard Resize; `{ isAnimated: false }`, and Reduce Motion, go there
  at once. Without `x` it stays where it is sideways. With `insets` the point comes to where the
  content's start rests.
- **`onMoved`** tells the part in view while it moves, at most once a frame: what `onSettled` calls
  `visible`. Not given, nothing is sent.
- **`parts`** is where each part of the content begins, and where one after the last would. When
  `contentSize` or `parts` changes, what is at the top of the view stays at the same place in its
  part: a page above that gets its height late moves nothing, also during a glide or a pinch.

A view's first frame has the content where it opens. A picture is in that frame when it is given as
[decoded pixels](images.md#decoded-pixels); a file or its bytes are decoded meanwhile, and come after it.

The app does nothing while anything moves. Its menu items and shortcuts (Zoom In, Zoom Out, Actual
Size, Zoom to Fit) are its own commands, and call `zoomTo`.

## What moves how

- **Two fingers that spread or close** zoom about the point under them, which stays under them in every
  frame: also when the content becomes smaller than the view, and when that shows a gap at an edge. A
  pinch that begins beside the content is about its middle. At a limit of the zoom it stops, and turns
  around with the fingers at once. The Mac's Preview does the same.
- **When they lift**, the content goes to its place, centered or back to the edge, in about a quarter of
  a second; with Reduce Motion it is there at once. A pinch, a pan or a command takes over on the way,
  where it is drawn.
- **Control with the wheel** zooms a step at a time, about the pointer.
- **Two fingers that move** pan in any direction, with the glide, the stretch at an edge and the bars of
  any scroll area ([scrolling.md](scrolling.md)). The bars follow what is drawn. A side whose content is
  all in view has no bar: not under a pinch, not on the way back, and one that shows goes when it comes to
  fit.
- **A command** takes the standard Resize ([motion.md](motion.md)); with Reduce Motion it is there at
  once. Fingers take over a command, a glide or a return where it is drawn.
- **A side that fits is centered** and does not pan. A larger one leaves no gap inside an edge. Both
  hold at rest and on every way there, not while fingers pinch.

## Each frame is within the edges

The rule holds for every drawn frame, not only at the end of a movement: nothing shows past an edge but
what fingers pinch or stretch there, what a glide stretches there, and what is left of that on its way
back. Three things in the code are there for it.

- **A way to another zoom is stepped here**, a frame at a time, and held within the edges of that
  frame's scale (`View::drawn`). Two springs, one for the scale and one for the place, leave them
  between two places that are both right.
- **The box that scrolls is laid out for where the content goes**, and the scrolling jumps to where the
  content is drawn. Each movement of the offset is told apart: the person's moves the content, a
  layout's does not (`Scrolled`). In one frame the box may get smaller and the fingers move on; the old
  end is then not taken for a stretch past the new one.
- **Fingers go on from such a jump.** That is a repair of the renderer
  ([patches/rune/README.md](../patches/rune/README.md), "Fingers that pan both ways go on from where an
  app scrolled"). Without it the next movement took the view back to where they first touched it.

## The check

`packages/components/test/zoom_jump.py` (part `zoom-jump`) sends pinches, pans, flings, commands and
changes of size under our compositor, and reads from `KIT_SCROLL_RECORD` where every drawn frame has the
content. No frame may have it out of the view, off center where it fits, or further from the frame
before than the fingers, the glide and the zoom explain, and a view's first frame has it where it opens.
The file's head says each rule.

`packages/components/test/zoom_pages.py` (part `zoom-pages`) moves a column of pages of mixed
shapes about at `"fit-width"`: moves, a sidebar, a page that gets its height late.

It reads rectangles, which the renderer reports. `packages/components/test/zoom_pixels.py` (part
`zoom-pixels`) reads the picture from the screen, at scales 1, 1.5 and 2: it is painted where the view
says, the pinched point stays under the pointer, and at rest the content is in its place. The content's
own element takes every part of its place for the sake of the first of these
([patches/rune/README.md](../patches/rune/README.md), "Something scaled in a box that is off by a part
of a pixel keeps its width").

It runs named cases, then random sequences from a fixed seed: 40 of them by default. Before a change to
the view or to scrolling lands, run more, with another seed too:

```sh
ZOOM_SEQUENCES=200 python3 packages/components/test/zoom_jump.py
ZOOM_SEQUENCES=250 ZOOM_SEED=7 python3 packages/components/test/zoom_jump.py
```

`ZOOM_ONLY=59` runs one sequence again. The timing of a run is never quite the same, so a red one may
need a few tries.

## The paint fault that shows only on macOS

After a pinch, a picture could be painted to the right of where the view said it was, by half of what the
scale took off (64 points at 91 %, 200 at 72 %), at the lift of one pinch and in the next one out. It takes
a box around the content that is drawn off its place by a part of a pixel, which the view no longer has:
the content's own element takes every part of its place.

No check on Linux and no headless test is red without that repair, so `zoom-pixels` does not guard it. A
change to how `zoom_view.rs` places the content, or a new renderer pin, is tried on a Mac, by hand or with
posted pinches and the frames read back. That run on a Mac is the proof of the repair: the last one, on a
macOS test machine at 766072a32, had the point under posted pinches within 1 point in every frame, and the
picture painted within 1 point of where the view told. By hand:

1. Open `Components/Zoom view` in the canvas, the large picture, on a Mac with a trackpad.
2. Pinch in with the pointer near the top left corner, and lift. Do it two or three times.
3. Pinch out past Fit, lift, and pinch in again.

The point under the pointer stays there while fingers pinch, the picture does not move sideways at a
lift, and when it is smaller than the view it comes to rest in the middle.

## Known

- With the pointer over a scroll bar that shows, Control with the wheel scrolls and does not zoom.
- A second command while one is under way starts again from no speed.
