# The canvas's control API

How a tool talks to a running canvas to look at an entry, measure it and try changes. The
agent's guide is [apps/canvas/AGENTS.md](../apps/canvas/AGENTS.md); this is the protocol under it.
Code: `packages/canvas/node/control/` (server, client, command line, headless sessions),
`apps/canvas/src/control.ts` and `agentCanvas.tsx` (the app's side), the core's review requests
([backend.md](backend.md)), and `packages/inspect` (`@rouge-kit/inspect`: the client of the inspect
socket and the picture operations the server uses).

## Sessions

A canvas serves the control API on a Unix socket when it runs in development mode:

- **Agent canvas** (`kit-canvas start [folders]`): a headless canvas with its own headless
  compositor (sway with the headless backend, pixman, nothing on any screen), showing only the
  stage, fitted to the entry. It keeps running with hot reload until `kit-canvas stop`. Linux.
- **Live canvas** (`kit-canvas dev [folders]`): the one the owner looks at. It serves the same
  API, but any request that changes what it shows (opening an entry, the stage, knobs, states,
  overrides) is refused unless the request carries `"live": true` (`--live`). Looking (shots,
  measures, the tree) never changes it. It cannot change the device scale (the screen's).

Each canvas writes a record `<run>/<name>.json` (`name`, `mode`, `pid`, `folders`, `control`,
`inspect`, …) and listens on `<run>/<name>.sock`, where `<run>` is `$KIT_CANVAS_RUN`, else
`$XDG_RUNTIME_DIR/kit-canvas`, else `/tmp/kit-canvas-<uid>`, and `<name>` is `agent-<hash>` or
`live-<hash>`, the hash of the folders shown. A client finds the canvas for its folders (default
`kit/`) without being told a path; `--session <name>` (or `KIT_CANVAS_SESSION`) picks one by name.
Stale records (dead process) are removed when listed. `kit-canvas dev` sets `KIT_INSPECT` and
`KIT_CANVAS_CONTROL` itself unless they are set; `KIT_CANVAS_CONTROL=off` serves no control API.

## Requests

One JSON object per line, `{"op": …, …}`; one answer per line, in order:
`{"ok": <result>, "sync": {"updated": [files], "ms": n}, "entryError": null | "message", "ms": n}`
or `{"error": "message", "kind": "build" | null}`. Requests are handled one at a time.

Either answer also has `"waits": [{"name", "ms", "why"}]` when a wait on the way ran out and the
server went on: the watcher that did not report a save, an update that did not reach the app,
commits that did not stop, a window that was not at rest. What the answer says may then be of a
stage still moving. The client prints each as `WAIT <name> <ms> ms: <why>` on stderr
([ci.md](ci.md), "A wait that runs out says so"). A request that starts a motion of more than 3 s
says how long it may take, in seconds, with `"rest"`: any request takes it.

Before answering, every request **syncs**: it finds the files saved since the last request
(the watcher's events and, for saves it missed, the modification times of every module in the
graph and of the entry files), waits for their hot update to reach React, waits for commits to
stop and for the frame to be idle, and only then does its work. A saved file that does not
compile makes the request fail with `kind: "build"` and the compiler's message (file, line,
column, code frame), and it keeps failing until the file compiles. A hot update clears every
override and forced state. `entryError` is set when the shown entry threw.

| `op` | Arguments | Result |
| --- | --- | --- |
| `status` | | `name`, `mode`, `folders`, `current`, `settings`, `frameSize`, `scale`, `window`, `overrides`, `stats` |
| `health` | | `loading` (true until the first entry list has arrived: answered at once, and 0 entries then is not a result), `ok`, `entries` (how many are listed), `files` (entry files found), `failed` (`file`, `message`: each entry file that failed to load), `unlisted` (entry files found on disk that the list does not hold; `ok` is false while there is one). `assistive`: whether an assistive client (a screen reader, an automation or window tool) is reading the window's accessibility tree; the window then keeps that tree up to date in every frame, which is part of what a frame costs. `build` when a saved file does not compile. `kit-canvas health` exits 1 when one failed, 2 while still loading; `--wait S` asks again until loading has finished (up to S seconds); each new failure is also written to the canvas's log as `{"event":"entry-error","file":…,"message":…}`. `dev/open` and `dev/open-mac` ask for it after the first frame. |
| `sync` | | (just the sync) |
| `drags` | | The window's record of the recent drags: the delay from each pointer input to the frame that showed it, with its stages, and the frame intervals meanwhile (docs/protocol.md, "Drag delay"). Read only, answered at once (no sync). `kit-canvas drags` prints the last gesture's spread and the median of each stage. |
| `entries` | | `entries` (`id`, `title`, `group`, `size`, `background`, `moving`, `hidden`, `current`), `fileErrors`. Hidden entries (fixtures for checks) are listed and opened like the others; only the sidebar leaves them out. |
| `open` | `entry` (id, `Group/Title`, title or a part of it), `stage` | `entry`, `frameSize`, `error` |
| `stage` | `appearance` (`light`, `dark`), `size` (`WxH`, a preset, `entry`), `background`, `zoom` (0.25 to 8, about the stage's centre), `scale` (1, 2, 3) | `settings`, `frameSize`, `scale` |
| `knobs` | `set` (values) | `schema`, `values` |
| `state` | `target`, `states` (`["press"]` or `{"press": true}`) | `id`, `states` |
| `drawn` | `target`; `for` (ms) and `during` (a request, such as `{"op": "knobs", "set": {…}}`) to sample | now: `bounds`, `target` (where layout puts it), `opacity`, `scale`, `fill`, `moving`, `exiting`; sampled: `samples` (each with `t`), `end`, `changed` |
| `override` | `target`, `classes` or `style`, `replace` | `id`, `style` (compiled) |
| `overrides`, `reset` | `reset`: `target` (optional) | the overrides in effect |
| `find` | `target` | `id`, `matches`, `points`, `device`, `onPixelGrid`, `all` |
| `node`, `tree` | `node`: `target` | the core's description (backend.md, `node`, `nodes`) |
| `shot` | `target`, `pad`, `scale`, `appearance` (`light`, `dark`, `both`), `magnify`, `grid`, `overlays`, `label`, `out` | `path`, `size`, `scale`, `magnify`, `appearance`, `target` (bounds) |
| `measure` | `target`, `scale`, `ink`, `threshold` | below |
| `relate` | `a`, `b`, `inkCenters` | `gap`, `edges`, `centers`, `baselines`, each in `points` and `device` |
| `sample` | `at` (`[x, y]` stage points) or `target`; `against` (a point, target or `#hex`) | `color`, `against`, `contrast` |
| `contrast` | `target` | `ink`, `background`, `contrast` |
| `diff` | `a`, `b` (PNG paths), or `target` and `baseline` (a name) | `same`, `pixels`, `box`, `maxDifference`, `sizes`, `path` (the highlighted difference) |
| `baseline` | `name`, `target`, shot options | as `shot`, plus `name` |
| `sheet` | `target` (default: every variants cell), `pad`, `magnify`, `appearance`, `inner` | `path`, `size`, `rows`, `columns`, `appearances` |
| `source` | `target` | `element` and `component` (`usedAt`, `declaredAt`): `file`, `line`, `column`, `code` |

`scale` on `shot` and `measure` holds for that request only; `stage` sets it until changed.
`status` also gives the reconciler's counters (`stats`: commits, batch bytes and ops, commit time).

**Motion.** What the control API changes lands at once: stage settings are applied inside the
reconciler's `instantly()`, and overrides and forced states are applied in the core outside any
animated batch. A change the entry's own code makes (a knob) animates as it would in the app,
which is what `drawn --for … --during` samples, on a connection of its own so the samples are not
held up. A forced press paints the press part's colours (fill, border, text) and leaves out its
scale and offset: a pressed control stays put.
Changing the appearance for `both` or a sheet is put back after the request.

### Targets

`stage` (the frame), `entry` (what the entry drew), `#id` or `id=`, `role=`, `name=` (accessible
name, or the text inside), `label=`, `text=` (contains), `kind=` (view, text, input, …),
`cell=Row/Column` (a variants cell; `cell=Row` its first), `src=file:line` (the element written
there, or what a component used there drew), `rect=x,y,w,h` (stage points). Terms in one part
must all hold; `A >> B` is B inside A; `nth=N` picks the N-th match from 0 (`text=Save nth=2`, or
`… >> nth=2`). Values with spaces are quoted: `text="New task"`.

### Units and the numbers of `measure`

Points are the stage's (origin at the frame's top left); device pixels are points × scale.
`bounds`: `points`, `device`, `onPixelGrid` (each edge on a device pixel boundary, to 1/100 px).
`style`: the resolved style with readable names (`padding` and `borderWidth` as
`[top, right, bottom, left]`, `radius`, `cornerCurve`, `fill`, `color`, `shadows`, …). `font`:
`size`, `weight`, `lineHeight`, `letterSpacing`, `mono`, `italic`. `text`: for each text element
at or under the target, `baseline` (points; and `baselineDevice`, `baselineOnPixelGrid`), `capTop`
and `xTop` (the baseline minus the font's cap height and x-height, read from the font file). `ink`:
from the pixels, everything that differs from the target's background (the most common colour
on its edge) by more than `threshold` (24, as the sum of the three channels' differences): `box`, `offsets` (from each edge of
the target to the ink, device pixels), `offCenter` (the ink box's centre minus the target's
centre, device pixels, to 0.1), `massOffCenter` (the same for the ink's weighted centre). `src`,
`path` (the element's place in the tree) and `states` come from the core.

## From a JS test

```js
import { canvas } from "@rouge-kit/canvas/control";
const c = await canvas({ start: true });          // the agent canvas for kit/, started if needed
await c.open("Lab/Fixtures/Demo button");
const m = await c.measure("cell=Primary/Rest >> role=button", { scale: 2 });
assert.ok(Math.abs(m.ink.offCenter.y) <= 0.25);
c.close();
```

A check that starts and stops its own headless canvas also takes `startHeadless`, `stopHeadless`
and `runDir` (where each session keeps its log) from `@rouge-kit/canvas/control`; the inspect
socket's client and the PNG tools come from `@rouge-kit/inspect` (`inspectClient`), `/png`
(`readPng`, `writePng`, `Img`) and `/image`.

The client's methods are the ops above (`try` for `override`, `compare` for a diff against a
baseline). A request that fails rejects with the message (`err.kind === "build"` for a save that
does not compile); `c.last` holds the sync information of the last answer, and its `waits`.

## Source positions

In development builds `@rouge-kit/react`'s `jsxDEV` records where each element was written: for a
host element its own position, for a component the position it was used at and its name. The
reconciler sends them as the `src` prop ([protocol.md](protocol.md)), with paths relative to the
workspace when the control server runs. A production build defines `NODE_ENV`, so none of this is
in its bundle (the demo's production bundle is the same size with and without it). In dev mode
it adds about 35 to 60% to the bytes of a batch that mounts elements (a 1280×800 screen: 7.5 to
10 KB) and nothing measurable to commit time. The JSX compiler sees code
the style compiler has already rewritten, so the server maps positions back through the style
compiler's source map (`control/srcmap.mjs`), and finds a Tiwi component's declaration
(`const Name = tiwi.view…`) in the file or the file it is imported from.
