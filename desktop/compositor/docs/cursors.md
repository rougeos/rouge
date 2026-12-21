# The pointer's cursors

Task T312, decision D83. Our compositor draws our own cursor set, `kit/design/cursors/ours`. The
painter draws each cursor at the output's scale, asked by name as a piece of kind `cursor`
(`protocols/rouge-painter-v1.xml`). The compositor places it by the hot spot that comes with the
picture. The code is in `src/cursor.rs`.

## What is shown

- **A grab of ours** names the cursor while it lasts. A resize shows its edge's shape, wherever
  the pointer is. A move shows the arrow, as on macOS (D63).
- **Over no client's surface** (a frame, a backdrop, nothing), ours: over a frame's edge or corner
  where a press would resize, that edge's resize shape; elsewhere the arrow.
- **Over a client's surface, the shape the client names** with cursor-shape-v1, or with
  `wl_pointer.set_cursor` and no surface. The table below maps each name to one of ours.
- **A client's own surface cursor** is drawn as it is (D83: allowed where it is not a standard
  shape). One larger than 256 points a side, or a dead one, shows the arrow instead. Recognizing
  a standard cursor among the pictures that programs send is a later stage.
- **The spinner cursors turn.** The turning part comes from the painter's spinner sheet, the same
  drawing as a stuck window's spinner (`frames.rs`), copied one phase a frame at the display's
  rate. It has a cell of its own, so it never displaces a window's.
  - `wait` is the cell alone: 28 points, centred on the hot spot.
  - `progress` is the arrow's piece with a cell of 25 points over its disc, centred at (15, 25).
    That disc is nine tenths of the wait cursor's; its 1-point edge comes out at 0.9 points.
  - With reduced motion, the first phase is held.
- **Without a painter**, or while a piece is being asked, the built-in arrow is drawn (`arrow`). A
  session whose painter is dead still has a pointer.

The boxes asked are each drawing's own size in points: 24x24, 28x28 or 28x40. Each is asked at
the output's scale, rounded to whole pixels. The scene draws them at whole pixels from the
pointer.

## Names and the set

The 17 cursors of the set, by their names, which are also the CSS names that ask for them:
`default`, `context-menu`, `help`, `pointer`, `progress`, `wait`, `crosshair`, `text`, `alias`,
`copy`, `not-allowed`, `grab`, `grabbing`, `ew-resize`, `ns-resize`, `nesw-resize`, `nwse-resize`.

Near names that share one of ours:

| Asked (CSS name) | Shown |
|---|---|
| `e-resize`, `w-resize`, `col-resize` | `ew-resize` |
| `n-resize`, `s-resize`, `row-resize` | `ns-resize` |
| `ne-resize`, `sw-resize` | `nesw-resize` |
| `nw-resize`, `se-resize` | `nwse-resize` |
| `no-drop` | `not-allowed` |

The gaps in the set show the arrow. Each one is a drawing to make (T160):

| Asked | Shown until drawn |
|---|---|
| `cell` | `default` |
| `vertical-text` | `default` |
| `move` | `default` |
| `all-scroll` | `default` |
| `zoom-in`, `zoom-out` | `default` |
| `dnd-ask`, `all-resize` (cursor-shape version 2) | `default` |

## The hardware cursor plane

Our pointer's elements are of kind `Cursor`. On the udev backend, the output is made by Smithay's
`DrmOutputManager`, which is given the GBM device. With both, Smithay may put the pointer on the
card's cursor plane, if the plane exists and the picture fits its size. That size is commonly
64x64 pixels, so a 24-point cursor fits at 2x and a 28x40 one does not.

Nothing here has been seen on hardware yet. What would tell is the DRM state while the pointer
stands over a still desktop: `drm_info`, or `/sys/kernel/debug/dri/0/state` as root, which lists
the cursor plane with a framebuffer on it at the pointer's place, and none there when the pointer
shows a cursor too big for the plane.
