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
  not part of it, and its shared styles are the window's (`docs/protocol.md`).
- **Not yet:** image elements in a picture (their loading belongs to the window, `docs/images.md`).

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
a bordered block and of a line of text at scales 1 and 2, `tooLarge`, `busy`, inspect's record,
and, as REPORT lines, which of the window frame's pieces the CPU painter draws
(`pictures.cpu.NAME`) and the bench (`pictures.bench`: a 2048 by 128 title and a 512 by 512
shadow, first, median and worst time, and the resident size of a process that only renders
pictures). Every picture is saved as a PNG under `tests/results/pictures`.
