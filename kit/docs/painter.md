# The desktop's painter

The compositor draws every window's frame (its title bar, the buttons, the title, the shadow, the
light line on its edge, the rounded corners), the cursor and the spinner over a window whose app is not answering from pieces
that a process of the shell paints for it: the
painter. The painter is a kit app with no window. It names the set of pieces it paints (a look),
and the compositor asks it for each piece it needs, by kind, state, size, scale and appearance.
The app answers with a tree; the framework renders it off screen, at exactly the size asked
([pictures.md](pictures.md)), and hands it over. The compositor keeps the pieces and puts them
together for every window; the app never sees how the pieces travel.

Linux only, and only in a process the shell started as its painter (the compositor's side, its
rules and its fallbacks are in `desktop/compositor/README.md`, "The painter"). T258, stage 2;
the painter app itself is stage 3 (`desktop/apps/shell-painter`, below).

## Use

```tsx
import { painter } from "@rouge-kit/react";

painter.serve("rouge", request => {
  switch (request.piece) {
    case "title": return <Title text={request.title} isActive={request.isActive} />;
    case "button": return <FrameButton button={request.button} look={request.look} />;
    case "shadow": return { element: <Shadow radius={request.radius} />, corner: 40, reach: 24 };
    case "cursor": return { element: <Arrow />, hotspot: { x: 4, y: 2 } };
    default: throw new Error(`no ${request.piece} in this set`);
  }
});
```

- **The request** (`PieceRequest`): `piece` (`button`, `shadow`, `title`, `cursor`, `spinner`,
  `rim`), its size in points (`width`, `height`) and in pixels (`pixelWidth`, `pixelHeight`),
  `scale`, `appearance`; then, by piece: `isActive` (titles, shadows), `button` (`close`,
  `minimize`, `zoom`) and `look` (`normal`, `hover`, `pressed`, `inactive`), `radius` in points
  (shadows, rims), `title`, `cursor` and `frame`, and the spinner's `phases` (116) and `columns`
  (11).
- **The spinner** (D202): one square sheet of its phases, `columns` cells a row, left to right
  then top to bottom, the first `phases` of them one clockwise turn starting at twelve o'clock
  (the rest are not read). The compositor asks for 32-point cells (at most 92 pixels each, so the
  sheet is at most 1012 pixels a side and under 4 MiB), always light, and copies one cell a frame
  by its clock; each cell must be exactly its pixels, nothing drawn into its neighbors. A request
  of another state, not square or not of whole cells is answered as failed here.
- **The answer**: a tree, or `{ element, ... }` with the numbers in points that two pieces have: a
  shadow's `corner` (the nine-slice corner, at most half the smaller side) and `reach` (how far it
  reaches outside the window, at most `corner`); a cursor's `hotspot`. `paint` may be async. A
  `paint` that throws is answered as failed, with its message; the compositor draws its own piece
  in its place, and does not ask for that one again while the set is the same; the rest of the set
  comes in without it.
- **Sets**: `painter.use(name)` names another set while serving (a set's name is 1 to 64 letters,
  digits, `.`, `_` or `-`). At most four names in ten seconds, the first included; a fifth throws
  here rather than reaching the compositor.
- **The accent**: the pieces are in the accent the person chose, and the compositor asks for them
  again when another is chosen, with nothing for `paint` to do. The name that reaches the
  compositor then has the accent after it (`rouge-1-2b7fff`). When several are chosen in a row, a
  new name waits until a third of those ten seconds has gone since the last; the last one chosen
  is always named.
- **Failures**: `onFailed` (option) gets each piece that was not handed over, as `{kind, detail}`:
  a picture's kinds (`needsGpu`, `busy`, `failed`, see [pictures.md](pictures.md)), and two of the
  painter's own, for a piece the compositor would refuse: `overBound` (larger than its kind may
  be) and `badNumbers` (a corner, reach or hotspot out of range). By default they are written to
  standard error, which the compositor's log shows.
- **The end of the link**: `onEnded` (option). By default the process exits with status 1, and the
  shell starts it again (three ends in 60 seconds stop it). Nothing reconnects in the process.
- **A shadow's reach from its tokens**: `painter.shadowReach(element, appearance)` is how far, in
  points, the outer shadows in a tree's styles reach outside the box that casts them, on their
  farthest side (each layer's blur and spread past the box, moved by its offset; a layer
  transparent in that appearance reaches nothing), so that a shadow piece's `reach` comes from the
  token it draws rather than a number written twice.
- **Starting it**: a painter is an app whose declaration (its package.json's `kit` section) has
  `"hasWindow": false, "hasSurfaces": false`: `kit-react start` then runs its script with no
  drawing loop, so the connection the shell hands it is the painter's own
  ([shell-surfaces.md](shell-surfaces.md) for the shell's declaration of a piece).

## The desktop's painter app

`desktop/apps/shell-painter` (`com.rougeos.Painter`, set `rouge-1`) paints the frame of the window frame
our apps draw for themselves (`packages/components/src/windowFrame.tsx`), from the same parts: the
controls are `WindowControl` and the title `WindowTitle` (both taken out of the window frame,
which uses them), the shadow is the window's own token (`shadow-window`, `shadow-window-inactive`)
cast by a box with the window's continuous corners, and the rim is the frame's ring on that box (the
light line just inside the edge: one line around the whole window, laid over the app's content by
the compositor; T828). What the bar is behind them is no piece: it is the material of our own
windows, which the compositor draws for both by the same code
(`desktop/compositor/docs/window-frames.md`). The app paints at whatever size it is asked: the geometry is the
compositor's, held to the window frame's short title bar (`titleBarSize`) by a plain test.
`src/paint.tsx` answers each request; the app serves it, and the canvas entries under
"Desktop/Window frame" (light and dark, 1x and 2x) show it, each piece beside the frame assembled
from them as the compositor assembles it, with a long title and a right-to-left one.

Where it and the compositor on `main` still differ (2026-12-21; the compositor's follow-up changes
them):

- **Shadow reach**: the compositor asks each window's shadow with room for a reach of 59 points, the
  design's largest, in a piece of at most 512 pixels a side (the protocol's bound). The token's
  reach, from `painter.shadowReach`: 59 points active and 24 inactive, in light and in dark (T155;
  light's was 104 and 22 before), so every one is accepted. The square has room for the corners'
  whole curve too, 23 points with radius 18 (a continuous corner runs 1.25 times its radius, and the
  line outside the window a little more; with less room the corner is squashed, T622): at scale 2 it
  is 2 × (59 + 23) × 2 + 1 = 329 pixels. Every radius up to 32 points, the most a window may
  declare, fits at that scale; at scale 3, up to 20. The active window's shadow is blurred 41
  points, so widely that a box this small casts it at half to two thirds of the design's strength:
  its square holds 60 points of the window inside each corner instead, and 8 more outside (T832),
  2 × (67 + 60) × 2 + 1 = 509 pixels at scale 2, or what fits in the bound above that. The 8 are for
  the blur's end: at the token's reach 2% of the shadow is left, and it ended there in a faint
  straight line below the window. The painter takes them where the picture has room (67 points
  active, 32 inactive). It gives the reach out to a whole pixel, and the compositor places the
  picture by the pixel from the window's edge, so that the line beside it is sharp at a fractional
  scale too. When there is no piece (none yet, no painter, a piece refused, over the bound) the
  compositor makes a plain shadow in code, 16 points out, so a window is never left without one
  (T329). Until then its limit was 48 points and the active light shadow was refused.
- **Hover**: the window frame shows the three glyphs while the pointer is over the group; the
  compositor asks for hover per button. The painter paints each as asked.
- **Appearance**: none any more. The compositor asks for a window's pieces in the appearance the
  window says it is drawn in, light when it says nothing (T812).

Cursors are T106's: the app answers them as failed, and the compositor keeps its own.

To declare it as a piece of the shell, as the background is ([shell-surfaces.md](shell-surfaces.md)):

```
cd ../desktop/apps/shell-painter
kit-react shell-piece --name painter --installed /usr/lib/rouge/apps/painter --order 5 \
  --out "$DESTDIR/usr/share/rouge/shell.d/painter.shell"
```

## Rules kept on our side

A piece the compositor would take as a protocol error ends the painter, so the framework never
sends one: every piece is rendered at exactly the size asked; one over its kind's bound is refused
as `overBound`; a corner, reach or hotspot out of range as `badNumbers`; both are answered as failed
with the reason, and the painter goes on. A set's name is checked before it is sent. The
compositor allows four names in ten seconds; we count eleven, because it times a name when it reads
it, which may be later than we sent it. An answer to a question that a new set's name has closed is
dropped.

## Where it lives

- `crates/core/src/painter.rs`: the request, the answer and the events, in the interface's words.
- `crates/backend-rune/src/painter.rs`: the client of the compositor's painter protocol
  (`desktop/compositor/protocols/rouge-painter-v1.xml`, generated at build time), its thread, the
  shared-memory buffers, and the rules above. Nothing else in kit names the protocol.
- `crates/backend-rune/src/picture.rs`: the pictures thread, which renders the pieces.
- `crates/node-host/src/lib.rs`: `painterServe`, `painterSet`, `painterAnswer`.
- `packages/react/src/painter.ts`: `painter.serve`, `painter.use` and `painter.shadowReach`.
- `desktop/apps/shell-painter`: the desktop's painter app.

The Rust interface for apps (`crates/kit`) is not started; until it is, the backend's
`painter_serve`, `painter_set` and `painter_answer` (`kit_core::backend::Backend`) are what Rust
code calls.

## Check

The behaviour part `painter` (`packages/components/test/painter.py`, second shard) starts our
compositor headless with the test painter (`test/app/painter.tsx`) as its shell process, at scale
1 and 2, shows pieces with the control socket's test input and reads them back from its picture:
the set named; a band with a 1 point edge, one pixel deep at scale 1 and two at scale 2, and its
dark appearance; each button's color; a title's ink; a cursor; a refused shadow
(`badNumbers`) and a piece whose `paint` throws, answered failed with the painter still running and
no protocol error; a second set; five names at once, the fifth refused here. It needs the
compositor's binary (`KIT_COMPOSITOR`, or `target/compositor/rouge-compositor`), which the
workflow's `compositor (arm64)` job builds on runs that touch the painter ([ci.md](ci.md)); without
it the part prints an UNJUDGED line (in the run's summary, never a pass), except on `main`,
where a missing binary is a FAIL.

The same part then starts the desktop's painter app as the shell starts it (`kit-react start
--app`), at scale 1 and 2, and reads its pieces back: its set named; the rim on every side and
corner and nowhere else; the controls in the accent, each a step darker, grey when inactive; a
title's ink; the active shadow refused (`badNumbers`) and the inactive
one painted, at the compositor's size on `main`; the active one painted when asked large enough;
a cursor refused; the spinner's sheet, phase 0 and a quarter turn read on the track's circle
(the accent arc where it should be, the grey track elsewhere); a sheet at the bound of 1012 pixels
painted, and one a cell larger never asked. It reports the app's resident size (`painter.app.scale-N.painter-rss-kb`) with
the C library's defaults, and once more with `MALLOC_MMAP_THRESHOLD_=65536`.
