# The desktop's painter

The compositor draws every window's frame (its title bar, the buttons, the title, the shadow, the
rounded corners) and the cursor from pieces that a process of the shell paints for it: the
painter. The painter is a kit app with no window. It names the set of pieces it paints (a look),
and the compositor asks it for each piece it needs, by kind, state, size, scale and appearance.
The app answers with a tree; the framework renders it off screen, at exactly the size asked
([pictures.md](pictures.md)), and hands it over. The compositor keeps the pieces and puts them
together for every window; the app never sees how the pieces travel.

Linux only, and only in a process the shell started as its painter (the compositor's side, its
rules and its fallbacks are in `desktop/compositor/README.md`, "The painter"). T258, stage 2;
the painter app itself is stage 3 (`kit/apps/shell-painter`).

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

- **The request** (`PieceRequest`): `piece` (`barStart`, `barMiddle`, `barEnd`, `button`,
  `shadow`, `cornerMask`, `title`, `cursor`), its size in points (`width`, `height`) and in pixels
  (`pixelWidth`, `pixelHeight`), `scale`, `appearance`; then, by piece: `isActive` (bars, titles,
  shadows), `button` (`close`, `minimize`, `zoom`) and `look` (`normal`, `hover`, `pressed`,
  `inactive`), `radius` in points (shadows, corner masks), `title`, `cursor` and `frame`.
- **The answer**: a tree, or `{ element, ... }` with the numbers in points that two pieces have: a
  shadow's `corner` (the nine-slice corner, at most half the smaller side) and `reach` (how far it
  reaches outside the window, at most `corner`); a cursor's `hotspot`. `paint` may be async. A
  `paint` that throws is answered as failed, with its message; the compositor draws its own piece
  in its place.
- **Sets**: `painter.use(name)` names another set while serving (a set's name is 1 to 64 letters,
  digits, `.`, `_` or `-`). At most four names in ten seconds, the first included; a fifth throws
  here rather than reaching the compositor.
- **Failures**: `onFailed` (option) gets each piece that was not handed over, as `{kind, detail}`:
  a picture's kinds (`needsGpu`, `busy`, `failed`, see [pictures.md](pictures.md)), and two of the
  painter's own, for a piece the compositor would refuse: `overBound` (larger than its kind may
  be) and `badNumbers` (a corner, reach or hotspot out of range). By default they are written to
  standard error, which the compositor's log shows.
- **The end of the link**: `onEnded` (option). By default the process exits with status 1, and the
  shell starts it again (three ends in 60 seconds stop it). Nothing reconnects in the process.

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
- `packages/react/src/painter.ts`: `painter.serve` and `painter.use`.

The Rust interface for apps (`crates/kit`) is not started; until it is, the backend's
`painter_serve`, `painter_set` and `painter_answer` (`kit_core::backend::Backend`) are what Rust
code calls.

## Check

The behaviour part `painter` (`packages/components/test/painter.py`, second shard) starts our
compositor headless with the test painter (`test/app/painter.tsx`) as its shell process, at scale
1 and 2, shows pieces with the control socket's test input and reads them back from its picture:
the set named; a bar's middle with its 1 point edge one pixel deep at scale 1 and two at scale 2,
and its dark appearance; each button's color; a title's ink; a cursor; a refused shadow
(`badNumbers`) and a piece whose `paint` throws, answered failed with the painter still running and
no protocol error; a second set; five names at once, the fifth refused here. It needs the
compositor's binary (`KIT_COMPOSITOR`, or `target/compositor/rouge-compositor`), which the
workflow's `compositor (arm64)` job builds on runs that touch the painter ([ci.md](ci.md)); without
it the part prints an UNJUDGED line (in the run's summary, never a pass), except on `main`,
where a missing binary is a FAIL.
