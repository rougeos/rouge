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
- **A picture from our cursor theme** is drawn as our cursor of that kind, as if the client had
  named it (D218; below, "Pictures from our theme").
- **A client's own surface cursor** is drawn as it is (D83: allowed where it is not a standard
  shape). One larger than 256 points a side, or a dead one, shows the arrow instead.
- **The spinner cursors turn.** The turning part comes from the painter's spinner sheet, the same
  drawing as a stuck window's spinner (`frames.rs`), copied one phase a frame at the display's
  rate. It has a cell of its own, so it never displaces a window's.
  - `wait` is the cell alone: 28 points, centred on the hot spot.
  - `progress` is the arrow's piece with a cell of 25 points over its disc, centred at (15, 25).
    That disc is nine tenths of the wait cursor's; its 1-point edge comes out at 0.9 points.
  - With reduced motion, the first phase is held.
- **While the painter has none to give**, ours from the theme on the image (below, "Without the
  painter").

The boxes asked are each drawing's own size in points: 24x24, 28x28 or 28x40. Each is asked at
the output's scale, rounded to whole pixels. The scene draws them at whole pixels from the
pointer.

## Without the painter

Task T2741. The painter is not there on the sign-in screen, on the first setup's and the
installer's screens, and after it has died; and a cursor not yet painted at this scale is still
being asked. The compositor then draws the same cursor from our cursor theme
([desktop/cursor-theme](../../cursor-theme/README.md), the same drawings rendered ahead), from
the folder given with `--cursor-theme` and from nowhere else (`src/theme_cursor.rs`). The code is
asked for every one of the set, so a text field on the sign-in screen has the text cursor.

- **Size.** The theme's pictures for 24, 36, 48 and 72 pixels serve scales 1, 1.5, 2 and 3 exactly.
  Between them the next size up is drawn smaller; past 3 the largest is drawn larger. The hot spot
  is the theme's, moved with the size.
- **The busy cursors** turn through the theme's 16 pictures, 960 ms a turn, as the painter's
  spinner does; with reduced motion the first is held.
- **What a painter that died had painted stays**: its pieces are kept, and the theme gives only
  what it never painted.
- **The built-in arrow** is the last way: no `--cursor-theme`, or a file that cannot be read (said
  once in the log). The bounds on a file are those of recognition, below; a fault in one gives no
  picture and ends nothing.
- **Cost.** Nothing is read at start. A cursor's file is read when that cursor is first needed
  (37 KB for most, 1.2 MB for `progress`), and only the size wanted is kept: 9 KB for the arrow at
  2x, 290 KB for `progress` at 2x with its 16 pictures. All 23 at 2x would be about 0.8 MB.

## Names and the set

The 23 cursors of the set, by their names, which are also the CSS names that ask for them:
`default`, `context-menu`, `help`, `pointer`, `progress`, `wait`, `crosshair`, `text`, `alias`,
`copy`, `not-allowed`, `grab`, `grabbing`, `ew-resize`, `ns-resize`, `nesw-resize`, `nwse-resize`,
`cell`, `vertical-text`, `move`, `zoom-in`, `zoom-out`, `dnd-ask`.

Near names that share one of ours:

| Asked (CSS name) | Shown |
|---|---|
| `e-resize`, `w-resize`, `col-resize` | `ew-resize` |
| `n-resize`, `s-resize`, `row-resize` | `ns-resize` |
| `ne-resize`, `sw-resize` | `nesw-resize` |
| `nw-resize`, `se-resize` | `nwse-resize` |
| `no-drop` | `not-allowed` |
| `all-scroll`, `all-resize` | `move` |

Every CSS name, and the two that cursor-shape version 2 adds (`dnd-ask`, `all-resize`), has one of
ours. The arrow is shown for `default` and for a name we do not know. `move` is what a client asks
for; a move of our own, by a window's title bar, keeps the arrow (above).

## Pictures from our theme

Task T106, decision D218. A program that sends its cursor as pixels instead of naming it (every
X11 program, GTK 3 for its older names and before 3.24.49, Qt before 6.6, SDL 2 before 2.32, older
Chromium and Electron) finds our cursor theme on the image, `rouge`
([desktop/cursor-theme](../../cursor-theme/README.md)), and sends one of its frames. The
compositor recognizes that frame and draws our vector cursor of that kind in its place, at the
output's scale, as if the program had named it through cursor-shape. The busy cursors turn from
our clock at the display's rate; the program's own frames, each recognized as the same kind,
change nothing.

`--cursor-theme DIR` names the theme's folder (`/usr/share/icons/rouge` on the image). At start the
compositor reads `DIR/cursors/<name>` for each cursor of our set and hashes every frame (64-bit
SipHash, keyed at random for each start). So what it recognizes is what the image ships, never a
second table that could disagree. The theme is read once, at start: on an image whose files
change only with an update, which restarts the session, that is enough.

A file is read only if it is a plain file of at most 4 MB, opened once without waiting (a FIFO or a
device in the folder is skipped, said in the log, and the start goes on), and only if its images
fit in it without sharing bytes. A picture that is a frame of two kinds, or of one kind with two
hot spots, is recognized as neither; the log says so at start. Our theme has none, and a unit test
holds it to that.

A client's cursor is recognized when all of these hold:

- it is one surface, with no subsurfaces, and its buffer is wl_shm ARGB8888, not turned or
  flipped (its buffer transform is `normal`);
- its size in pixels is the size of a frame of the theme (24x24 to 84x120); a buffer of any
  other size is never read;
- its pixels, copied once a commit, hash to a frame of that size;
- the whole buffer is shown (no viewport source, or one that is the whole buffer), at exactly the
  drawing's size in points: 24x24, 28x28 or 28x40. This takes in a GTK 3 frame (24 pixels at buffer
  scale 1, on any output), Qt's and SDL's at scale 2 (48 at buffer scale 2), and SDL's through a
  viewport (36 to 24 points at 1.5). Exact equality passed all three toolkits at 1, 1.5 and 2, so no
  tolerance is allowed on the size;
- its hot spot is within a point of the frame's. The hot spot is the one set with
  wl_pointer.set_cursor, moved by every buffer offset committed since (wl_surface.offset), as the
  protocol says (T382).

Recognized, it is drawn at **our** hot spot, not the client's. The worst case is the tolerance:
the drawing is at most one point off, on each axis, from where the client's own hot spot would
have put it.

**What a person sees when a picture is not recognized: the picture as the program sent it.**
That is the case for:

- a program in a container that brings its own copy of a theme (Adwaita, Breeze), or any theme
  but ours;
- a size we do not ship: a toolkit that asks for a size other than 24, 36, 48 or 72 pixels and
  gets a frame scaled to it (libXcursor's resize option, off by default), or a viewport sized for
  a scale whose frame we do not ship (SDL at 1.25 shows a 36-pixel frame at 29 points);
- a cursor in a dmabuf, in another format, made of several surfaces, or with its buffer turned or
  flipped;
- a theme frame with any pixel changed (a toolkit that tints or shadows it);
- GTK 4, which draws its own cursors and never reads a theme (it names its cursor through
  cursor-shape on our desktop anyway).

Until the painter has drawn our cursor of that kind, the picture is drawn as sent for that frame.

A recognized picture's surface is treated as shown: its frame callbacks come at the display's
rate and its buffer is released when the next one replaces it, as for a picture drawn as sent.
So a toolkit that drives its cursor from frame callbacks is not slowed, and a client cannot tell
from their timing whether its picture was recognized. What it can learn by sending a picture is
whether that picture is one of ours, which the theme on the image tells anyone anyway.

**Turning it off on a running image**, if a fault is found in it after it ships: start the
compositor with `ROUGE_CURSOR_RECOGNITION=off` in its environment (a drop-in for its unit, in
`/etc/systemd/user/`), and every cursor is drawn as sent. Without `--cursor-theme`, or with a folder
it cannot read, nothing is recognized either. Each case is said once in the log, and the start
goes on.

**Its log** is the target `rouge_compositor::cursor_recognize`, at `debug`
(`ROUGE_COMPOSITOR_LOG=warn,rouge_compositor=info,rouge_compositor::cursor_recognize=debug`). It
writes a line for each buffer read (recognized as a kind, or not and why), and for a picture that
matched but is shown at another size or with its hot spot elsewhere, when that changes (not each
frame).

### Seeing a miss

The cursor debug mark shows at a glance where the pointer's picture comes from: a square of 8
points just below and to the right of the hot spot, drawn by the compositor in front of the
cursor.

- **Green**: a client's picture recognized as ours.
- **Magenta**: a client's picture drawn as it sent it (not recognized, recognition off, or our
  drawing not ready yet).
- **Blue**: ours by name (a client named it through cursor-shape, or it is the compositor's own:
  over no window, a window's edge, a move or a resize).

With it on, the reason for each miss is also written at `info`, once for each distinct miss (at
most 256, then at `debug` only), so it can be read without changing the log's level. It is off
unless switched on, and it is never part of what a client sent.

On a running session with the control socket (a development build, `--control`):

    {"cmd":"cursor_debug","on":true}

At start: `ROUGE_CURSOR_DEBUG=on` in the compositor's environment. Both only in a build with `test-hooks`.

What a client can do with it is in the README's security notes: it gets our cursor of that kind,
which it could have asked for by name, and nothing else.

## The hardware cursor plane

Our pointer's elements are of kind `Cursor`. On the udev backend, the output is made by Smithay's
`DrmOutputManager`, which is given the GBM device. With both, Smithay may put the pointer on the
card's cursor plane, if the plane exists and the picture fits its size. That size is commonly
64x64 pixels, so a 24-point cursor fits at 2x and a 28x40 one does not.

Nothing here has been seen on hardware yet. What would tell is the DRM state while the pointer
stands over a still desktop: `drm_info`, or `/sys/kernel/debug/dri/0/state` as root, which lists
the cursor plane with a framebuffer on it at the pointer's place, and none there when the pointer
shows a cursor too big for the plane.
