# Off-screen pictures

A tree rendered at a size, a scale and an appearance into pixels, with no window (T258; the
proposal is `docs/proposals/offscreen-pictures.md`). The compositor's painter is built on it: the
window frame's pieces are pictures of our own components (`desktop/compositor/docs/window-frames.md`).

```tsx
import { renderPicture, PictureError } from "@rouge-kit/react";

const p = await renderPicture(<Title text="Documents" />, { width: 1024, height: 64, scale: 2, appearance: "dark" });
p.width;  // 2048: points times the scale, each side rounded up
p.pixels; // Uint8Array: B, G, R, A in memory, premultiplied, row 0 at the top
```

A picture is in the accent the person chose; one with an `accent` of its own (`"#2b7fff"`) shows that one, as a
choice of accents does.

- **No window needed.** A process that never calls `render` can render pictures. The picture's
  text uses the window app's fonts when there is one, the renderer's otherwise.
- **One at a time.** Pictures render on one thread of the backend, in the order they are asked
  for. 64 may wait; one more is refused at once as `busy`.
- **Failures** are a `PictureError` with a `kind` and a `detail`: `tooLarge` (over 8192 pixels on
  a side), `needsGpu` (the tree uses something only a GPU draws; `detail` names it), `busy`,
  `failed` (a bad spec, a module without pictures).
- **The tree** is a full React tree, rendered and committed once, synchronously, then unmounted:
  state, layout effects and their cleanups run; the picture is the tree as its first commit left
  it. Nothing moves in a picture (presence is off, springs land). The window's pending commits are
  not part of it, and its shared styles are the window's (`docs/protocol.md`). Asked from inside
  another tree's render or commit (an effect), the picture's tree is rendered once that has
  finished, a microtask later: React does not render a second tree in the middle of a commit, and
  the picture came out blank before (T258, found with the canvas's window frame pieces).
- **The scale.** `useDisplayScale` in the tree gives the picture's `scale`, not the window's.
- **Who has to know that they are all there** (the canvas's snapshots) reads `picturesAsked()` of
  `@rouge-kit/react/pictures-asked`: how many are due, until who asked has done what they do with them (T2523).
- **Not yet:** image elements in a picture (their loading belongs to the window, `docs/images.md`), and
  the words in a field, which comes out empty (seen in T1530).

## How it is drawn

The core takes the tree's operations in one batch with the spec (`kit_core::picture`,
`Backend::render_picture`). The Rune backend (`crates/backend-rune/src/picture.rs`) applies them
to a fresh state, builds a windowless runtime of the renderer switched to its CPU painter before
the first frame, and paints the frame into a buffer with `Runtime::paint_on_cpu`
(`patches/rune/README.md`, "a view tree painted off screen on the CPU"). No window, surface or GPU
device is made. A frame with anything only the GPU draws is refused with `needsGpu`, never drawn
without it: a picture is what was asked for, or nothing.

## Inspect

`{"op": "pictures"}` answers `rendering` (the picture being rendered, as an element of kind
`picture` with its spec, or null), `waiting`, and `recent`: the last 16, oldest first, each with
its spec, the milliseconds from its start to its pixels, its bytes, and its failure if any. With
`"path"`, the last picture rendered is also written there as a PNG.

## Checks

The behaviour part `pictures` (`packages/components/test/pictures.py`, second shard): the pixels of
a bordered block and of a line of text at scales 1 and 2, the block once more asked from the
window's own effect, `tooLarge`, `busy`, inspect's record,
and, as REPORT lines, which of the window frame's pieces the CPU painter draws
(`pictures.cpu.NAME`) and the bench (`pictures.bench`, `packages/components/test/app/picturesBench.tsx`:
a node process that opens no window and only renders pictures; a 2048 by 128 title and a 512 by
512 shadow, first, median and worst time; the resident size before the first picture, after it,
and every 100 pictures over 1,000 more, each after a full garbage collection, with
`kbPerPictureLastHalf` over the last 500; and `pictures.first-steps`, the first picture's steps from
`KIT_PICTURE_TRACE`). Every picture is saved as a PNG under `tests/results/pictures`.

## Memory

The pictures thread keeps one windowless runtime and one CPU painter, made with the first picture:
each picture gives the runtime its tree, size, scale and appearance, and the tree is dropped once
painted. A picture whose rendering panics fails as `failed`, and both are dropped with it, so the
next picture starts from a fresh runtime (checked with `KIT_PICTURE_PANIC_AT`). A runtime and a painter made per picture cost a pool of threads each time that was never
given back, about 76 KB a picture (T258's bench).

Measured on 2026-12-21 (arm64 Linux, the bench, each figure after a full garbage collection with
the native buffers given back):

- **Before the first picture**: 65 MB (Node, React, the bundle).
- **After it**: 99 MB. The 34 MB: 9 MB before the backend sees the picture (the native module
  loaded on the first call, React rendering the tree), 6 MB making the runtime (its text system
  and font families), under 1 MB the painter, 16 MB building the frames (fonts read and shaped,
  the glyph atlas), 2 MB painting (the picture's buffer, the painter's tiles); about 9 ms.
- **Over 1,000 more**: no growth of ours. The resident size rises in steps to about 152 MB and
  stays there from the 700th picture on: glibc keeps the arena that the pictures' freed 1 MB
  buffers came from (they are made on the pictures thread and freed on the JavaScript thread).
  With `MALLOC_MMAP_THRESHOLD_=131072`, which makes glibc map and unmap each such buffer, the same
  run stays between 101 and 109 MB. Past that step, over the last 500 pictures, the slope is
  within the noise (-2.8 and +1.1 KB a picture in two runs; the second gave every picture's
  elements the same numbers, to rule out the renderer keeping state by element).

## A movement: `kit-canvas film`

A movement (a glide, a fade, a press) as pictures at exact times, with no window, no Dock icon and no
change of focus (T2924). A canvas entry, or an app's built bundle, is started on the renderer's
off-screen host, and the tool then moves the window's animation clock itself
(inspect's `clock`, [backend.md](backend.md)): every frame is exactly at its time however slow the
machine, and two runs give the same pictures. On a Mac, `kit/apps/canvas/dev/film-mac`; on Linux
`node kit/packages/canvas/node/cli.mjs film`, with no compositor (it draws on Vulkan; lavapipe where
there is no GPU). Both take the same options.

```sh
# A press: 37 frames over 600 ms, with the rectangle of the block in each.
kit/apps/canvas/dev/film-mac kit/packages/canvas/test/film --only Film/Pressed --press track \
  --every 16.7ms --for 600ms --measure block --out build/films/glide
# What an entry does as it appears, at chosen times, dark and with Reduce Motion.
kit/apps/canvas/dev/film-mac kit/packages/canvas/test/film --only Film/Appearing --at 0,100,200,400 \
  --appearance dark --reduce-motion --out build/films/appearing
# An app: the pointer onto an element of its bundle (from the app's folder, after `kit-react build`).
kit/apps/canvas/dev/film-mac --bundle dist/app.mjs --size 800x600 --hover sidebar-toggle \
  --every 33ms --for 300ms --out build/films/hover
```

It writes `strip.png` (every frame under its time, to read at one look), `frame-000.png` and on, and
`film.json`: the times, and for each `--measure ID` the element's rectangle in that frame (`bounds`, in
points from the entry's corner; `target` where it is going; `opacity`, `scale`, `fill`). Measure from
the JSON, not from the pictures. `--only` must name one entry.

- The appearance and Reduce Motion are the command's (light and off unless said), not the machine's.
- **What starts it**, at time 0: `--press`, `--hover`, `--down`, `--up ID` (by test id) or `--key NAME`.
  A key goes where the keyboard's focus is: an entry that wants one takes focus itself.
  With none, the entry appearing. A bundle with none starts when the tool reaches it, which may be a
  little after its first frame.
- **What the tool's clock moves** is what the renderer animates: transitions, springs, entrances and
  exits, the looks of hover and press. The app's own timers go by real time: what a `setTimeout`, an
  interval or a script's own animation does lands at whatever frame comes after it.
- A popup drawn in a surface of its own, and a shell surface, are not in the pictures.
- Nothing is left running: not after an error, a kill, or the death of the program that started it
  (`packages/canvas/node/reaper.mjs`). The check is `packages/canvas/test/film.check.mjs`.
- It needs a native module that has inspect's `clock` (`film-mac --build`, or `kit/tests/tools/ci module`).
