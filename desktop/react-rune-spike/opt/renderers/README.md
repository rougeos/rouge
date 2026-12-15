# Step 3: the React Compiler, Preact and Solid on the same patch protocol

The optimisation round's step 3. Every variant drives the same Rust host through the same patch
protocol (`packages/rune-react/PROTOCOL.md`), runs on Node 26 with the same launcher
(`dev/launch.mjs`, the app in a worker) and is measured by the same driver (`opt/dev/bench_opt.py`).

| Variant | What it is | Bundle |
| --- | --- | --- |
| `react` | The proof as it is (`opt/dev/build-opt.mjs`) | `dist-opt/app.mjs` |
| `react-rc` | The same with the React Compiler | `dist-opt/react-rc.mjs` |
| `react-nomemo` | `memo(...)` removed from the three row components at build time | `dist-opt/react-nomemo.mjs` |
| `react-rc-nomemo` | No `memo`, with the React Compiler | `dist-opt/react-rc-nomemo.mjs` |
| `preact` | The proof's app unchanged on Preact (`preact/compat`) | `dist-opt/preact.mjs` |
| `solid` | A port of part of the app to Solid's universal renderer | `dist-opt/solid.mjs` |

## Files

- `package.json`: the packages this step adds, exact versions, installed apart from the proof's
  (`npm install` here, in the machine copy).
- `build.mjs`: the bundles. Per file: [`--no-memo` text transform] → Tailwind (`className` → `tw`) →
  [Babel: React Compiler, or babel-preset-solid] → esbuild (types, JSX, bundle). Writes a size report
  (the renderer's share from esbuild's metafile) and, with `--compiler`, the compiler's log.
  `build-all.sh` builds every bundle.
- `bridge.ts`: the protocol client for renderers that mutate a node tree in place (Preact, Solid):
  a small retained tree with DOM-like links, one batch per render pass, props to wire (copied from
  `reconciler.ts`), the same `stats`, `notifyOnNextCommit`, `presented` and event dispatch.
- `preact/index.ts`: `rune-react`'s API on Preact (render, native, request, stats,
  notifyOnNextCommit, HostNode, VirtualList, log, runtimeName, heapBytes).
- `solid/`: `renderer.ts` (Solid's `createRenderer` on the bridge), `rune.ts` (the API the probe
  needs), `live.ts` (live queries as a store), `react-stub.ts`, `jsx-runtime.d.ts` and
  `tsconfig.json` (types), `main.tsx` and `app/` (the port).
- `vite-react-compiler.mjs`: the compiler as a Vite plugin for the dev pipeline; `dev/dev-worker.mjs`
  loads it when `RR_REACT_COMPILER=1`.
- `dev-worker-alt.mjs`, `launch-dev.mjs`: dev mode with hot reload for Preact (Prefresh) and Solid
  (solid-refresh). `hmr_alt.py`: `dev/hmr.py`'s measurement for all four. `dev-smoke.sh`: a debug aid.
- `check.py`: functional check of a bundle (counter, bench row, task toggle, filter, 300 tiles) read
  back from Rune's accessibility tree. `bench-all.sh`, `run-final.sh`: the measurements.
  `summarize.py`: the table below.

Results are in `opt/results/s3-*.json` (`s3-<variant>.json`, `-r2`, `-r3`: three passes),
`s3-size-*.json`, `s3-check-*.json`, `s3-hmr-*.json`, `s3-compiler-log-*.json` and
`s3-compiler-excerpt.txt`.

## Running it

Inside the machine copy (`RR_HOME=~/rr-r opt/dev/m.sh ...` syncs and runs there):

```sh
(cd opt/renderers && npm install)                       # once
opt/renderers/build-all.sh                              # every bundle + size reports
opt/dev/with-session.sh python3 opt/renderers/check.py --bundle dist-opt/solid.mjs
opt/dev/with-session.sh opt/renderers/bench-all.sh      # or: bench_opt.py --variant node-solid
opt/dev/with-session.sh python3 opt/renderers/hmr_alt.py preact opt/results/s3-hmr-preact.json
python3 opt/renderers/summarize.py
```

The variants are in `opt/dev/variants.py` (`node-react-rc`, `node-react-rc-nomemo`,
`node-react-nomemo`, `node-preact`, `node-solid`); `--bundle` also works with the plain `node` variant.

## The React Compiler

`babel-plugin-react-compiler` 1.0.0 (target 19) runs as a Babel pass after the Tailwind transform,
TSX in and TSX out (Babel parses the types, esbuild strips them). In dev the same pass runs in Vite
between the Tailwind and Fast Refresh transforms.

**What it compiled.** All 25 components, after one change to how the measurement hooks are written.
As written, four components were rejected whole ("This value cannot be modified") because they
write a global during render: the row counters (`g.__benchRowRenders = ... + 1` in `BenchRow` and
`TaskRow`) and the probe's setters (`g.__setFilter = setQ`, `g.__setMode = setMode`). The compiler
skips such a component silently (`panicThreshold` default), so the rows we measure would have run
uncompiled. With `--compiler` the build rewrites those statements into calls of module functions
(`__rrBump("__benchRowRenders")`), which the compiler accepts; the effect is the same. This is a
real point for app developers: a side effect in render does not fail the build, it quietly turns
the compiler off for that component (the ESLint plugin is how one finds out).

**What the compiled rows do** (`opt/results/s3-compiler-excerpt.txt`): `BenchRow` caches each JSX
element in memo slots keyed by its inputs (`row.id`, `row.label`, `String(row.value)`), and `Bench`
re-runs `rows.map(...)` only when the query result changes. But when one row changes the result
array is new, so all 1,000 `<BenchRow>` elements are created again and all 1,000 `BenchRow` bodies
run; each returns its cached element, so React skips the subtrees and the patch is still one op. The
compiler memoises inside a component, not at the component boundary: it does not replace `memo` on
list rows. Measured: no-memo with the compiler runs 1,000 components for a one-row change (as
no-memo without it), against 1 with `memo`.

**Costs.** Bundle +11 KiB (194 against 183 KiB: memo slots and the code to check them); build time
from about 0.1 s to 0.4 to 0.7 s for this app; dev start-up to first frame from about 335 to 856 ms
(Babel in the pipeline), hot reload from 13 to 23 ms to 37 to 77 ms.

## Preact

The proof's app runs unchanged: the build aliases `react` and `react-dom` to `preact/compat`,
`rune-react` to `preact/index.ts` and `rune-react/jsx-runtime` to Preact's. Preact renders into DOM
nodes, so it gets a fake `document` whose nodes are the bridge's (`createElementNS`,
`createTextNode`, `insertBefore`, `remove`, `data`, `nextSibling`, `childNodes`). Props skip
Preact's DOM property code: a vnode hook (`options.vnode`, public API) moves a host element's props
into one object that the node takes whole, as React's `commitUpdate` does, so style objects, number
values (Preact would append `px`) and handlers that take a string or two numbers reach the bridge as
they are. Effects run on the next turn instead of after a 35 ms timer (Preact's fallback when there
is no `requestAnimationFrame`). Adapter size: `preact/index.ts` 55 lines plus the shared bridge.

Every check passes, and every interaction sends exactly the ops React sends (18,122 ops over the
check script, the same count as React).

## Solid

Solid's universal renderer (`solid-js/universal`, `createRenderer`) on the bridge, compiled by
`babel-preset-solid` in universal mode after the Tailwind transform.

**Ported** (same testIDs, same probe, same counters): the tab bar (all six tabs; three show a
placeholder), Basics (the counter, the text field with derived text, and the async list, so the
start-up screen is the same), Tasks (live query, filter tabs, toggle, add, select, edit panel),
the 1,000-row Bench screen, and both screens of `opt/app/Heavy.tsx`, plus `OptApp`'s modes.
`opt/app/probe.ts` and `marks.ts` run as they are. **Not ported**: the 10,000-row virtual list, the
Text screen and the Motion screen.

**Live queries.** `live.ts` reuses live-query's `LiveDb` (writes, re-run rules, row identity) and
keeps each result in a store reconciled by `id`: a changed row keeps its proxy and only its changed
field is set, so `<For>` keeps the row components and only the binding that reads `value` runs (0
component executions for a one-row change). This is idiomatic Solid; feeding the plain result array
to `<For>` would instead remount a changed row (live-query gives a changed row a new object).

**A protocol detail the port found.** Solid's array reconciliation removes a node and inserts it
again when moving it, which the DOM allows. The first bridge deleted a node on the host as soon as
it was removed, and the next insert failed ("insert: unknown child"). The bridge now deletes at the
end of the pass only the nodes still detached, and re-creates a subtree inserted again in a later
pass. The protocol has no "detach" op; this keeps it that way.

Solid's ops match React's except on the widen filter (4,646 against 4,375: when rows come back,
Solid also moves some kept rows, one "a" op each) and the 300-component mount (813 against 811:
Solid's empty text markers for empty dynamic children).

## Results

Node 26, CPU painter, 800x600, `--repeat 7`, three passes (each cell: pass 1 ; pass 2 ; pass 3; the third ran at a load average above 5). All
passes use the probe after the parent's change that reads the JS heap only on `gc`. The machine was
shared with other work; the load average before each pass is under the table. The CPU numbers of a
single interaction move by a factor of two between passes; the JS-thread CPU and the counts (ops,
bytes, component executions) are the stable columns.

| | react | react-rc | react-nomemo | react-rc-nomemo | preact | solid |
|---|---|---|---|---|---|---|
| Bundle (KiB) | 183 | 194 | 182 | 194 | 57 | 52 |
| Renderer share (KiB) | 147 | 148 | 147 | 148 | 26 | 27 |
| JS heap after GC (MB) | 6.6 ; 6.6 ; 6.61 | 6.64 ; 6.62 ; 6.64 | 6.61 ; 6.61 ; 6.6 | 6.59 ; 6.6 ; 6.64 | 5.98 ; 5.98 ; 6.02 | 5.9 ; 5.88 ; 5.86 |
| PSS, one app (MB) | 119.8 ; 141.2 ; 114.7 | 119.7 ; 138.7 ; 110.3 | 140.3 ; 140.6 ; 99.5 | 142.2 ; 141.2 ; 110.6 | 140.2 ; 117.6 ; 108.4 | 139.5 ; 117.8 ; 138.6 |
| PSS, each further app (MB) | 76.2 ; 73.6 ; 44 | 76.7 ; 73.6 ; 84.3 | 72.2 ; 72.8 ; 61.6 | 73.2 ; 71.6 ; 82.8 | 70.6 ; 76.6 ; 81.1 | 71.1 ; 79.6 ; 64.7 |
| CPU to first frame, min (ms) | 86 ; 93 ; 53 | 60 ; 106 ; 66 | 89 ; 58 ; 83 | 92 ; 82 ; 57 | 72 ; 46 ; 48 | 86 ; 62 ; 91 |
| CPU to first frame, median (ms) | 90 ; 111 ; 61 | 71 ; 110 ; 72 | 89 ; 92 ; 118 | 107 ; 96 ; 61 | 77 ; 50 ; 53 | 91 ; 67 ; 96 |
| Wall to first frame, median (ms) | 61 ; 77 ; 37 | 44 ; 74 ; 44 | 59 ; 58 ; 81 | 69 ; 61 ; 38 | 46 ; 28 ; 30 | 57 ; 38 ; 57 |
| One-row change in 1,000: CPU, all threads (ms) | 10.4 ; 8.7 ; 5.6 | 10.5 ; 19.4 ; 7.2 | 13.8 ; 21.9 ; 11.2 | 10.5 ; 23.4 ; 9.2 | 13.4 ; 9.9 ; 8.1 | 12.3 ; 8 ; 13.2 |
|   JS thread CPU (ms) | 2.2 ; 2 ; 1.4 | 2.5 ; 5.5 ; 1.9 | 4.9 ; 9.5 ; 4.3 | 2.7 ; 6.9 ; 2.5 | 3.2 ; 2.1 ; 1.9 | 4.5 ; 2.8 ; 4.5 |
|   component executions | 1 ; 1 ; 1 | 1 ; 1 ; 1 | 1000 ; 1000 ; 1000 | 1000 ; 1000 ; 1000 | 1 ; 1 ; 1 | 0 ; 0 ; 0 |
|   ops / bytes | 1 / 54 ; 1 / 55 ; 1 / 55 | 1 / 54 ; 1 / 55 ; 1 / 55 | 1 / 55 ; 1 / 55 ; 1 / 55 | 1 / 54 ; 1 / 55 ; 1 / 55 | 1 / 55 ; 1 / 55 ; 1 / 55 | 1 / 55 ; 1 / 55 ; 1 / 55 |
| Task toggle: CPU (ms) | 3 ; 2.4 ; 2.5 | 2.7 ; 6.4 ; 2.1 | 2.7 ; 6.6 ; 2.9 | 2.8 ; 6.2 ; 2.2 | 3.3 ; 2.1 ; 2.4 | 2.5 ; 2.4 ; 4 |
|   component executions | 1 ; 1 ; 1 | 1 ; 1 ; 1 | 5 ; 5 ; 5 | 5 ; 5 ; 5 | 1 ; 1 ; 1 | 0 ; 0 ; 0 |
|   ops / bytes | 4 / 438 ; 4 / 438 ; 4 / 438 | 4 / 438 ; 4 / 438 ; 4 / 438 | 4 / 438 ; 4 / 438 ; 4 / 438 | 4 / 438 ; 4 / 438 ; 4 / 438 | 4 / 438 ; 4 / 438 ; 4 / 438 | 4 / 438 ; 4 / 438 ; 4 / 438 |
| Filter 1,000 -> 271: CPU (ms) | 38.4 ; 25.9 ; 24.5 | 31.1 ; 35.8 ; 24.7 | 32.9 ; 45.1 ; 15.8 | 29.2 ; 37.5 ; 23.9 | 35.6 ; 16.9 ; 18.6 | 41 ; 26.5 ; 51.1 |
|   JS thread CPU (ms) | 2.5 ; 1.7 ; 1.6 | 2.2 ; 3.6 ; 1.5 | 2.8 ; 3.8 ; 1.4 | 2.3 ; 3.9 ; 1.9 | 4.6 ; 1.4 ; 1.6 | 4.9 ; 3.1 ; 6.9 |
|   component executions, ops | 1, 730 ; 1, 730 ; 1, 730 | 1, 730 ; 1, 730 ; 1, 730 | 272, 730 ; 272, 730 ; 272, 730 | 272, 730 ; 272, 730 ; 272, 730 | 1, 730 ; 1, 730 ; 1, 730 | 0, 730 ; 0, 730 ; 0, 730 |
| Filter 271 -> 1,000: CPU (ms) | 76.4 ; 54 ; 38.2 | 57.7 ; 60.9 ; 49.9 | 50.1 ; 54.2 ; 26.4 | 49.6 ; 75.9 ; 44.6 | 89 ; 38.9 ; 40.5 | 82.3 ; 52.5 ; 77.5 |
|   JS thread CPU (ms) | 12.4 ; 9.5 ; 7.5 | 11.3 ; 24.6 ; 10.5 | 11.3 ; 20.1 ; 5.3 | 11.9 ; 27.2 ; 9.8 | 23.1 ; 6.7 ; 7.1 | 17.3 ; 10.9 ; 26.2 |
|   component executions, ops | 730, 4375 ; 730, 4375 ; 730, 4375 | 730, 4375 ; 730, 4375 ; 730, 4375 | 1001, 4375 ; 1001, 4375 ; 1001, 4375 | 1001, 4375 ; 1001, 4375 ; 1001, 4375 | 730, 4375 ; 730, 4375 ; 730, 4375 | 729, 4646 ; 729, 4646 ; 729, 4646 |
| 300-component mount: CPU (ms) | 25.6 ; 20.3 ; 16 | 22 ; 39.9 ; 18.8 | 21.3 ; 36.7 ; 10.7 | 12.2 ; 37.4 ; 15.7 | 33.2 ; 12 ; 12.2 | 26.4 ; 13.2 ; 35.4 |
|   JS thread CPU (ms) | 3.1 ; 3 ; 2.2 | 3.5 ; 8 ; 2.6 | 3 ; 6.4 ; 1.6 | 2 ; 7 ; 2.5 | 6.1 ; 1.7 ; 1.7 | 3.4 ; 1.5 ; 5.1 |
|   component executions, ops | 300, 811 ; 300, 811 ; 300, 811 | 300, 811 ; 300, 811 ; 300, 811 | 300, 811 ; 300, 811 ; 300, 811 | 300, 811 ; 300, 811 ; 300, 811 | 300, 811 ; 300, 811 ; 300, 811 | 300, 813 ; 300, 813 ; 300, 813 |
| Idle wake-ups per s | 4.4 ; 2.4 ; 4.4 | 4 ; 2.2 ; 4.2 | 2.5 ; 4.4 ; 4.5 | 4 ; 2.1 ; 2.1 | 2.1 ; 2.1 ; 4.2 | 2.2 ; 2.2 ; 4.2 |
| Idle CPU (%) | 0 ; 0.01 ; 0 | 0.01 ; 0.01 ; 0 | 0 ; 0.01 ; 0 | 0.01 ; 0.01 ; 0 | 0.01 ; 0 ; 0.01 | 0 ; 0 ; 0.02 |

Load average (1 min) before each run: react 1.32, 3.08, 5.73; react-rc 1.99, 2.98, 5.22; react-nomemo 3.00, 1.26, 6.11; react-rc-nomemo 2.62, 1.67, 5.74; preact 4.00, 0.87, 5.83; solid 2.54, 3.71, 5.51

Bundle composition (`s3-size-*.json`): React's 147 KiB renderer share is react, react-reconciler and
scheduler; Preact's 26 KiB is preact with hooks and compat (17.5 KiB) plus the bridge (6.5 KiB);
Solid's 27 KiB is solid-js, its store and universal renderer plus the bridge. The rest (about 30 KiB)
is the app, the Tailwind constants, live-query and the platform module.

Readings:

- **Memory.** Preact and Solid save about 0.6 to 0.7 MB of JS heap (6.6 → 5.9 to 6.0 MB) and 125 to
  130 KiB of bundle. In PSS that is lost in the noise of a 100 to 140 MB process (PSS of one app
  is bimodal across launches for every variant): the runtime dominates, as the proof predicted.
- **Start-up.** Preact reaches the first frame with the least CPU (median 50 to 77 ms against 61 to
  111 for React); Solid is not consistently below React (67 to 96 ms). Less code to parse and
  evaluate is Preact's gain; Solid builds its templates and reactive graph at mount.
- **Interactions.** With `memo`, React, Preact and Solid send the same ops and bytes for the same
  change (1 op of 55 bytes for a one-row change, 4 ops of 438 bytes for a toggle). JS-thread cost of
  a one-row change: React 1.4 to 2.2 ms, Preact 1.9 to 3.2, Solid 2.8 to 4.5. Solid runs no
  component, but reconciling the 1,000-row store costs more than React's diff of one memo row.
  Without `memo` React runs 1,000 row components (JS thread 4.3 to 9.5 ms), with or without the
  compiler. On the filter Solid's JS thread is the slowest (narrow 3 to 7 ms, widen 11 to 26 ms,
  against React's 1.6 to 2.5 and 7.5 to 12.4): filtering a store reads every row through its proxy.
  Preact is level with React except one noisy pass. All-thread CPU is mostly Rune's main thread and
  moves with load.
- **The compiler** changes nothing measurable at run time here with `memo` kept (same executions,
  same ops, JS-thread numbers within the noise) and does not rescue the no-memo case.
- **Idle.** About 2 to 4 wake-ups per second and no CPU, the same for all: it is the host's.

## Hot reload

`hmr_alt.py`, `dev/hmr.py`'s edits, three runs each, save to presented frame (ms):

| Edit | React (Fast Refresh) | React + compiler | Preact (Prefresh) | Solid (solid-refresh) |
| --- | --- | --- | --- | --- |
| A class in `Counter` | 21, 13, 15, state kept | 61, 60, 56, kept | 31, 30, 24, kept | 28, 45, 45, **state lost** |
| Handler logic in `Counter` | 23, 20, 17, kept | 51, 54, 57, kept | 26, 29, 18, kept | 43, 76, 54, **lost** |
| A new state hook in `Counter` | 14, 42, 19, lost (by design) | 49, 67, 77, lost | 36, 26, 32, lost | 57, 60, 50, lost |
| A shared component (`ui.tsx`) | 23, 16, 16, kept | 40, 37, 41, kept | 30, 28, 31, kept | 38, 39, 35, kept |
| Dev start to first frame | 335 ms | 856 ms | 302 ms | 359 ms |

The host process and window never restart. Prefresh works on Preact 11 in Vite's module runner
(`@prefresh/core` uses Preact's mangled internals; it worked with this version). solid-refresh
re-creates the edited component, so its signals restart: an edit to `Counter` resets the count,
while an edit to a child component (`Button` in `ui.tsx`) keeps the parent's state. solid-refresh
needs Solid's development build.

## TypeScript and editor support

- `tsc -p tsconfig.json` (the proof) passes, as before.
- Preact: `tsc -p opt/renderers/preact/tsconfig.json` passes. The app keeps React's types
  (`@types/react` through `rune-react/jsx-runtime`): the editor shows React's API and the code runs
  on compat. Where compat differs from React (event priorities, concurrent features, `use`, the
  React DevTools) the types do not say so.
- Solid: `tsc -p opt/renderers/solid/tsconfig.json` passes. Solid's own JSX types describe HTML and
  SVG, and its `text` and `input` clash with ours, so the port has its own JSX namespace
  (`jsxImportSource: "rune-solid"` mapped to `solid/jsx-runtime.d.ts`): Solid's `JSX.Element` with
  Rune's intrinsic elements and the same prop types as `elements.ts`. Component props are typed as
  usual; the editor gets completion and errors for `<view>`, `<text>` and the rest.

## What a React developer would have to unlearn for Solid

- Components run once. The body is set-up code, not a render function: no re-running to recompute;
  derived values are functions (`const greeting = () => ...`) or `createMemo`.
- Props are read as `props.x` where they are used; destructuring them in the signature breaks
  reactivity silently.
- State is `createSignal`, read by calling it (`count()`); a forgotten call is a function, not a value.
- No dependency arrays, `useCallback`, `memo` or the rules of hooks; but also no early returns of
  different trees: control flow is `<Show>`, `<For>`, `<Switch>`, and `key` does not exist (`<Show
  keyed>` replaces `key={...}` to remount).
- Lists: `<For each>` keys by item identity; data from outside should go through a store
  (`reconcile`) to keep identity, as `live.ts` does.
- Hot reload resets the edited component's state.

Preact asks for no unlearning in this app: the code is unchanged.

## Licences, telemetry

All packages added are MIT: `@babel/core` 7.29.19, `babel-plugin-react-compiler` 1.0.0, `preact`
11.3.0, `@prefresh/core` 1.5.11, `@prefresh/utils` 1.2.1, `@prefresh/babel-plugin` 0.5.4, `solid-js`
1.9.21, `babel-preset-solid` 1.9.19, `solid-refresh` 0.7.8. Their dependencies: MIT except
`caniuse-lite` (CC-BY-4.0, data), `baseline-browser-mapping` (Apache-2.0), `entities` (BSD-2-Clause)
and `lru-cache`, `semver`, `yallist`, `picocolors`, `electron-to-chromium` (ISC). Nothing copyleft;
no code was copied from them. Solid 2.0 is the current `solid-js` release, but its Babel preset is
still a release candidate, so this uses the 1.9 line, where preset, refresh and runtime match.

None of these has telemetry. Browserslist (pulled in by Babel) can print an "old data" warning; it
makes no network request. npm's update notifier was already off.

## Not verified

- Bun and the `single` configuration were not measured for these variants.
- Typing into fields (the input fence with Preact and Solid) was not driven; the code path is the
  reconciler's, unchanged, and the counter and toggles were.
- Solid's 10,000-row virtual list, Text and Motion screens are not ported.
