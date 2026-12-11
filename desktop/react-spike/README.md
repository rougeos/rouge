# React in TypeScript on a native Rust UI: survey and proof of concept

Status: spike, December 2026. Nothing here is decided. It answers one question for Q4 in
`specs/open-questions.md`: can real React components written in TypeScript drive a native,
Rust-rendered UI on Linux, with no webview and no browser engine, with the same reactive
architecture as the Rust side and React's developer experience, hot reload above all?

The owner then narrowed the target twice:
- the app should be an ordinary Node-compatible process with the full Node API and npm, with the
  Rust UI loaded into it as a native module;
- a lighter, instant-start runtime is acceptable if Node is too heavy;
- the UI system must have state-of-the-art start-up time, memory use and runtime performance.

Both runtime options were built and measured. The full survey, with sources, is in
[survey.md](survey.md). This file has:
- the answer and the costs;
- the proof of concept and its measurements;
- the remaining work, the risks, and how this interacts with the Rust stack choice.

## The answer, in short

1. **It works.** React DOM-style components, a ~425-line `react-reconciler` renderer, and Blitz's
   DOM (CSS through Stylo, layout through Taffy, text through Parley, painting through Vello,
   AccessKit) together give a native Wayland window with no browser engine. Real pointer and
   keyboard input, a SQLite-driven task list on the 10-reactive-data.md pattern, Fast Refresh with
   state kept, and an accessibility tree with stable ids and actions by id all run on it.
2. **Hot reload works and is fast.** The median from save to the new frame on screen is
   **153 ms** over nine timed edits (84 to 831 ms). Component state survives style and handler
   edits. Adding a hook remounts that one component, which is React's documented rule. State
   held in SQLite survives everything.
3. **The cost is the JavaScript runtime, not React and not (much) the HTML/CSS engine.** Measured
   idle memory (RSS) for the demo app:

   | Runtime | RSS | Next app (private) |
   | --- | --- | --- |
   | Node | **105 MB** | 45 MB |
   | Bun | **80 MB** | 18 to 32 MB |
   | Deno | **101 MB** | 52 MB |
   | QuickJS-ng (our own host) | **46 MB** | 22 to 24 MB |

   A pure-Rust Masonry app on the same machine type peaked at 43 MB. React itself costs 3 to
   7 MB. Blitz with an empty window costs about 31 MB, roughly what Masonry's whole app costs.
4. **Recommendation:**
   - TypeScript can meet a "state of the art" memory and start-up bar only on an embedded
     engine (QuickJS-ng here) with host APIs we write ourselves. That gives up exactly the
     full Node API and npm native addons the owner wanted.
   - With Node, a TypeScript app costs about 2.3 times a Rust app in memory and about 45 MB more
     for each extra app. Twenty Node apps would be roughly 1 GB against roughly 0.45 GB.
   - Keep the shell and the always-running first-party apps in Rust.
   - Offer TypeScript in two tiers, to be decided by the owner:
     - an embedded-engine tier, for light apps that should feel native;
     - a Node tier, for apps that need npm and the Node API, where the cost is accepted.
     Develop both on Node, where hot reload and the debugger live.

## What is in an app process, and what each part costs

```
 one app process
 ┌──────────────────────────────────────────────────────────────────────────────┐
 │ JS thread (Node: libuv loop; qjs-host: our loop)  │ UI thread (winit loop)   │
 │                                                   │                          │
 │  app components (TSX, hooks, CSS classes)         │  Blitz DOM (blitz-dom)   │
 │  useLiveQuery ── useSyncExternalStore             │   Stylo  CSS cascade     │
 │  live-query store (rows kept by identity)         │   Taffy  layout          │
 │  SQLite (node:sqlite | bun:sqlite | rusqlite)     │   Parley text, IME       │
 │  React 19 + react-reconciler + our host config ───┼─▶ apply(batch): one JSON │
 │   (ops batched per commit)                        │   op list per commit     │
 │  dispatchNativeEvent ◀── thread-safe queue ───────┼── {type, chain, value}   │
 │   (bubbles through current props)                 │   only for listened types│
 │  agent socket ── request() (blocking, rare) ──────┼─▶ tree / act by id       │
 │                                                   │  AccessKit tree (+ ids)  │
 │  JS engine: V8 (Node, Deno) | JSC (Bun) |         │  Vello CPU → softbuffer  │
 │             QuickJS-ng (qjs-host)                 │  (GPU: Vello on wgpu)    │
 └───────────────────────────────────────────────────┴──────────┬───────────────┘
                                                                 │ Wayland
```

Costs, measured by starting each layer on its own (`app/layers/`, `tools/measure-all.sh`):
- **L0:** the bare runtime.
- **L1:** plus React, react-reconciler and our renderer on a no-op native side.
- **L2:** the runtime plus the Rust addon showing one window with one text node, and no React.
- **hello:** one button.
- **demo:** four screens, SQLite, live queries and CSS.

RSS in MiB is idle, 2 s after the first frame; PSS is within 2 MiB of it for a single instance.
Each value is the median of 7 runs. Idle CPU was 0 % everywhere, except Bun at 0.3 %.

| | L0 runtime | L1 + React | L2 runtime + Blitz window | hello | demo app | Binary on disk |
| --- | --- | --- | --- | --- | --- | --- |
| Node 26.15 | 59 | 63 | 96 | 100 | **105** | node 146 MiB + addon 20.5 MiB |
| Bun 1.4.5 | 27 | 34 | 69 | 71 | **80** | bun 102 MiB + addon 20.5 MiB |
| Deno 2.9.9 | 55 | 61 | 95 | 98 | **101** | deno 84 MiB + addon 20.5 MiB |
| QuickJS-ng (qjs-host) | 8 | 11 | 39 | 42 | **46** | qjs-host 24.5 MiB, all-in |
| LLRT 0.10 beta (no UI possible) | 6 | 9 | n/a | n/a | n/a | llrt 10.8 MiB |

The JS bundle is 166 KiB for the demo and 149 KiB for hello (mostly React and react-reconciler,
minified). What each part contributes:

| Part | Memory | Start-up | Binary |
| --- | --- | --- | --- |
| JS runtime | 6 to 8 MB (QuickJS, LLRT), 27 MB (Bun), 55 to 59 MB (Deno, Node) | 2 to 5 ms (LLRT, QuickJS), ~10 ms (Bun), ~30 ms (Node) to start the bare runtime | 11 to 25 MiB embedded; 84 to 146 MiB for Deno, Bun, Node |
| React + reconciler + renderer | +3 to +7 MB | +15 to +50 ms to first commit (parse and run 140 KiB of JS) | 140 KiB JS |
| Blitz window (Stylo, Taffy, Parley, Vello CPU, winit, fonts) | **+31 to +42 MB** | +15 to +30 ms to the first painted frame | addon 20.5 MiB stripped (includes napi glue) |
| A real screen (demo) | +4 to +9 MB | +0 to +40 ms | |

**Second and third app (marginal cost).** This is the private memory (USS) of instances 2 and 3,
whose shared, file-backed pages (the binary, the addon, fonts) are already counted for
instance 1:

| Runtime | Demo, 2nd app | Demo, 3rd app | 3 demo apps, total PSS |
| --- | --- | --- | --- |
| Node | 46 MB | 44 MB | 196 MB |
| Bun | 32 MB | 18 MB | 130 MB |
| Deno | 52 MB | 52 MB | 206 MB |
| QuickJS-ng | 24 MB | 22 MB | 93 MB |

**Cold start to first frame.** Medians, measured from just before `exec` to the first painted
frame. File caches were warm, so this is a warm start. The OrbStack kernel is shared with other
agents' machines and its load average moved between 1 and 19 during the runs; each runtime's
figure comes from its lowest-load run, with that load given. Raw samples are in
`results/measurements*.jsonl`.

| Runtime | L0 | L1 | L2 | hello | demo | Load average |
| --- | --- | --- | --- | --- | --- | --- |
| Node | 31 ms | 49 ms | 57 ms | 43 ms | **85 ms** | ~1 |
| Bun | 10 ms | 63 ms | 48 ms | 92 ms | **114 ms** | 1 to 5 |
| Deno | 270 ms | 230 ms | 336 ms | 197 ms | **186 ms** | 9 to 16 (noisy) |
| QuickJS-ng | 5 ms | 23 ms | 33 ms | 44 ms | **43 ms** | ~2.5 |
| LLRT | 2 ms | 18 ms | | | | ~1.3 |

At high load, the same QuickJS demo took a 204 ms median, so the spread between runtimes at
equal load is what matters. Rendering is Vello's CPU renderer throughout. The software-Vulkan
(lavapipe) GPU path was **not** measured: the `gpu` feature is wired but was not run.

**Runtime performance: a 1,000-row live list.** `BENCH=1`, five runs each, load about 19. The
list is a live SQLite query rendered as 1,000 memoised rows with no virtualisation:

| Runtime | 1,000 rows appear | One row updated | Row components re-rendered on update |
| --- | --- | --- | --- |
| Node | 462 ms | 89 ms | 1 |
| Bun | 593 ms | 63 ms | 1 |
| QuickJS-ng | 993 ms | 184 ms | 1 |

- Identity keeping works: exactly one row component re-renders.
- A one-row update is still slow. Each one re-runs the query, compares 1,000 rows in JS, and
  reconciles 1,000 memoised children. Blitz then restyles the tree and the CPU renderer
  repaints the whole 460x620 window (the last paint took 20 to 90 ms).
- Fixes are known but not built: list virtualisation, damage-region repaint, and keyed
  incremental query results instead of a full re-run.
- QuickJS, an interpreter, is about 2 times slower than V8 here. JS-heavy apps would feel that
  more.

### How far is this from a pure-Rust app?

> **Orchestrator's note on review:** the comparison below is not like for like. The Masonry
> reference was measured with a 1920x1080 window (it reached 94 MB at 4K), and the figures here
> are for a 460x620 window. Memory grows with window size, so the real gap to a Rust app is
> probably wider than this table shows. The uniform benchmark (Q67 in the open questions) will
> measure both at the same size.

The reference is a pure-Rust Masonry app on vello_cpu, measured by the Xilem spike on the same
machine type: 43 MB peak, a 20 MB stripped binary, zero idle CPU.

| | Peak RSS | Binary | Idle CPU |
| --- | --- | --- | --- |
| Rust + Masonry (reference) | 43 MB | 20 MB | 0 |
| TS on QuickJS-ng + Blitz (demo) | 47 MB | 24.5 MB | 0 |
| TS on Bun + Blitz | 81 MB | 102 MiB runtime + 20.5 MiB | 0.3 % |
| TS on Node + Blitz | 107 MB | 146 MiB runtime + 20.5 MiB | 0 |

- An embedded engine puts a TypeScript app within about 10 % of a Rust app.
- Node and Deno cost about 2.4 times as much, and Bun about 1.9 times.
- The runtime binary is shared on disk, but each process pays the runtime's own heap and isolate,
  which is the 18 to 52 MB of private memory per extra app above.

### The floor for each runtime, and what each trick costs

Estimates are marked; nothing in this section was built.

- **V8 start-up snapshot** (`node --build-snapshot` with React and the app preloaded):
  - Gain: cuts the 15 to 50 ms of JS parsing and running; memory unchanged (estimate).
  - Cost: Node's userland snapshot API is experimental, the addon must re-initialise after
    restore, and every app needs its own build step.
  - Bun has a bytecode cache (`bun build --bytecode`); QuickJS can serialise bytecode
    (`JS_WriteObject`). Both are smaller gains, and simpler.
- **A zygote that forks per app**: a pre-started runtime with React and the UI library loaded,
  `fork()`ed for each app.
  - Gain: start-up drops to the fork plus the first render, about 10 to 20 ms (estimate). Pages
    stay shared until written, so Node's marginal cost might fall from 45 MB to roughly
    15 to 25 MB (estimate: V8's heap is written by GC, so much of it turns private quickly).
  - Cost for Node and Deno: V8 and libuv are not fork-safe once their platform threads run. Node
    starts them at boot, so this needs a patched or embedded Node (high complexity), apps must
    share one runtime version, and the sandbox has to be applied after fork.
  - Cost for QuickJS: it is single-threaded until we start the UI thread, so a zygote is easy.
    Its gain is small because there is little to share.
  - Bun (JavaScriptCore): not supported.
- **Sharing read-only engine memory between processes**: already happens for file-backed code
  pages (binary, addon, fonts); that is why PSS is below RSS. Sharing V8's read-only heap across
  processes would need V8 changes; not available.
- **One shared runtime process with an isolate or context per app**:
  - Gain: per-app cost would drop to the isolate plus app heap, roughly 5 to 15 MB on V8 and
    2 to 5 MB on QuickJS (estimate), plus about 25 to 30 MB of native window state per app.
  - Cost: no crash isolation (one native fault kills every app), no per-app sandbox or
    Flatpak-style permissions, one blocked loop stalls all apps on Node. It also needs a
    multi-window addon.
  - Not recommended for twenty independent apps. It could suit the shell's own widgets.
- **Lazy loading** (code-split screens): small for apps this size; matters for large apps.

Floors that follow (estimates):
- **Node:** about 60 MB for the first app; about 15 to 25 MB per extra app only with a forking
  zygote, which upstream Node does not support.
- **Bun:** about 70 MB for the first app; about 20 to 30 MB per extra app; no tricks available
  beyond bytecode caching.
- **QuickJS-ng:** about 40 to 45 MB for the first app; about 20 MB per extra app. That is
  already at the native UI floor: most of what remains is Blitz's per-window cost, which a
  Rust app also pays.

### The alternative host: Masonry instead of Blitz

The Xilem spike rated Masonry a good host for a React renderer. It has a retained widget tree
with add, insert, set, swap and remove, it runs on its own thread, and it has no CSS-style
flexbox. Compared plainly:

| | Blitz (built here) | Masonry (estimated) |
| --- | --- | --- |
| What React components look like | Web React: `<div className style>`, `<input>`, CSS files, selectors, media queries, CSS variables | React Native: `<View>`, `<Text>`, `<TextInput>`, `<ScrollView>`, style objects, no cascade |
| Layout | CSS flex, grid and block via Taffy, driven by CSS | Masonry's own `Flex`/`Grid` widgets; CSS-style flexbox would need a Taffy-backed container widget we write |
| Renderer work | ~425 lines of TS plus ~600 lines of Rust; about a week. Blitz is already a DOM, so host config ops map one-to-one | A dynamic widget registry (tag to widget type), a per-widget prop setter in Rust, a Taffy container widget, a style system (themes and tokens instead of a cascade), event mapping, child-list management through `WidgetMut`. Estimate: 3 to 6 weeks for a React Native-sized core set |
| Memory | L2 (runtime plus an empty Blitz window) costs about 31 MB over the bare runtime | **Estimate:** saves 0 to 10 MB. Masonry's whole app peaks at 43 MB, and our QuickJS L2 sits at 39 MB, so most of the window cost is shared parts (winit, Vello CPU, Parley, fonts, AccessKit), not Stylo |
| Start-up | L2 adds 15 to 30 ms | **Estimate:** saves 5 to 15 ms (Stylo's user-agent stylesheet and first restyle) |
| Binary | addon 20.5 MiB | **Estimate:** saves 3 to 8 MiB (Stylo, selectors, html5ever, cssparser). A Masonry app is 20 MB |
| Gains | | Typed widgets, Masonry's mature accessibility and action handling, one widget set with Xilem Rust apps |
| Losses | | CSS familiarity, selectors, existing web styling knowledge, ports of web React code |

Conclusion:
- Switching to Masonry would not change the verdict on memory or start-up. The runtime
  dominates those.
- The choice between Blitz and Masonry is about API style (web or React Native) and which widget
  set Rust apps use.
- A measured "runtime + React + empty native window without Stylo" was not possible in the time
  available; the addon is built on Blitz. The figures above are estimates.

## Proof of concept

### Setup

- Built and run in an OrbStack Fedora 44 arm64 machine (`rouge-de-ts`), against headless sway
  (`WLR_BACKENDS=headless`, pixman).
- **No GPU:** rendering is Vello's CPU renderer (`anyrender_vello_cpu`, multithreaded) presented
  with softbuffer.
- Input is real Wayland input:
  - pointer: a persistent `zwlr_virtual_pointer_v1` client (`native/vpointer`, a test helper);
  - keyboard: `wtype`, a virtual keyboard.
- Controls are found by stable id in the app's own accessibility tree, then clicked by
  coordinates.

### Why Blitz and Node

- **Blitz:** it already *is* a retained DOM with a mutation API (`DocumentMutator`), so the host
  config is a thin one-to-one mapping, and components look like web React, which is what the
  owner's existing app is.
- **Masonry:** the runner-up (see above).
- **GPUI:** has no retained tree to mutate (survey section 2).
- **Node first:** it is the only runtime where everything works: the N-API addon, a sync SQLite
  binding (`node:sqlite`), Vite's in-process module runner for Fast Refresh, Chrome DevTools,
  and npm native addons.
- **QuickJS-ng second:** added as the lightest credible target, using the same Rust core linked
  directly.

### Steps

| # | Step | Status | Evidence |
| --- | --- | --- | --- |
| 1 | TSX `useState` counter button, native window, no browser engine | **Works** | `results/step1-counter-initial.png`, `step1-counter-after-3-clicks.png` (three real pointer clicks, "Clicked 3 times") |
| 2 | Text field and scrolling list; events native→React, state back | **Works with caveats** | `step2-list-filtered-an.png` (typed "an" filters to 4), `step2-list-picked.png`, `step2-list-scrolled.png` (wheel scroll; Arabic and Hebrew right-to-left, CJK), `step2-list-picked-cjk.png`. Caveats below |
| 3 | SQLite task list on the 10-reactive-data.md pattern | **Works** | `step3-tasks-*.png`: add (Enter), toggle, filter (stored in a `ui_state` table), rename (autofocused editor, debounced save), delete, all by real input. The `r1`/`r2` badges count renders: only the touched row re-renders |
| 4 | Hot reload keeping state | **Works** | `results/hmr.json`, `step4-hmr-1..3.png`, `step4-hmr-handler-effect.png`. Numbers below |
| 5 | Accessibility tree as JSON with stable ids; action by id | **Works with caveats** | `results/step5-a11y-tree.json`; `step5-before-act.png` → `step5-after-act.png`: an agent set `task-new` by id, clicked `task-add`, toggled `task-2` (21 to 64 ms per round trip) |
| 6 | Release measurements, aarch64 | **Done** | Tables above; raw `results/measurements.jsonl`, `measurements-quiet.jsonl`, `bench.jsonl` |
| + | Same addon and bundle under Bun and Deno | **Works** | `results/runtime-bun-tasks.png`, `runtime-deno-tasks.png` (real clicks; `bun:sqlite`, `node:sqlite` under `deno run -A`) |
| + | QuickJS-ng host with the same Rust core | **Works with caveats** | Demo runs and paints (measured above). No agent socket (no `node:net`), no hot reload, no debugger |

**Caveats found** (most are Blitz 0.3.0-beta.7 issues):
- **Hit testing ignores the scroll container's clip.** After scrolling a list, a click on the
  text field *above* the list landed on a row scrolled up underneath it (event chain logged).
  This is a correctness bug that real users would hit.
- Wheel-scrolling back up barely moved the list after scrolling down; the cause was not
  investigated.
- `placeholder` text is not drawn.
- CJK and Thai line breaking needs Blitz's `complex-scripts` feature, which is off by default.
  It is enabled here, and the ICU4X warning is gone.
- IME is untested: headless sway has no input method.
- Blitz's own AccessKit tree has no bounds, no author ids, and no action handling (a `TODO` in
  blitz-shell). The spike adds all three in its addon, but nothing was verified over AT-SPI.
- App-level accessibility gaps the tree exposes:
  - the round toggle buttons have no accessible name;
  - container names run text together;
  - tabs have no selected state.
- `preventDefault()` cannot work, because events reach JS after the native default action has
  already run (see survey section 2).
- The first real keyboard input needs a pause: wtype's virtual keyboard has to be bound before
  keys arrive. This is a test-harness detail.

### How close is this to web React?

- Components are plain React DOM code:
  - `<div className="card">`, `<input value onChange>`, `<button onClick>`, `style={{...}}`;
  - CSS in a stylesheet with variables, `box-shadow` and `border-radius`;
  - `useState`, `memo`, `useEffect`, `useSyncExternalStore`;
  - see `app/Tasks.tsx`.
- Differences a web developer would notice:
  - `e.target.value` is a plain value, not a DOM node;
  - there is no `ref` to a DOM node with methods;
  - there is no `preventDefault`;
  - no web APIs (`fetch` comes from the runtime, not a window);
  - a subset of CSS: what Stylo parses and Blitz implements.
- The data layer is the 10-reactive-data.md pattern, unchanged:
  - a synchronous `db.read` and `useLiveQuery(query)` built on `useSyncExternalStore`;
  - a write wrapper (`db.transaction`, `insert`, `update`, `delete`) that publishes the changed
    tables after commit;
  - rows kept by identity, so unchanged rows keep their object and memoised rows skip
    rendering;
  - UI state such as the selected tab and the filter in a table.

### Hot reload, measured

How it works:
- `tools/dev.mjs` runs the app inside one Node process through Vite 8's module runner. There is
  no browser and no WebSocket.
- Two fixes were needed.
  - Vite skips all HMR handling when `server.hmr` is `false`; we use `ws: false` instead.
  - Vite's built-in Oxc plugin disables the Fast Refresh transform for any "server" environment,
    which includes the module runner. We run Oxc's refresh transform ourselves in a `pre` plugin
    (`transformWithOxc`) and add the accept boundary.
- `react-refresh/runtime` is injected before React loads, and `performReactRefresh()` runs after
  each update.

Results: three runs of three edits on the database-driven task screen (`tools/hmr-measure.mjs`).
The state checked is text typed into the "New task" field, which is `useState` in `Tasks`.

| Edit | Save to frame on screen (3 runs) | Component state |
| --- | --- | --- |
| Style or layout (`<h2>` colour and letter spacing) | 84, 151, 153 ms | **Kept** |
| Logic in an event handler (`addTask(title.toUpperCase())`) | 165, 146, 831 ms | **Kept**; the new handler ran (`step4-hmr-handler-effect.png`) |
| Shape of state (a new `useState` hook) | 98, 183, 278 ms | **Reset for `Tasks` only**: Fast Refresh remounts a component whose hook signature changed. Tasks, filter and tab, held in SQLite, survived |

What remains:
- Hot reload exists only on Node. Bun's `--hot` has no server-side `import.meta.hot`; Deno's HMR
  cannot swap top-level bindings; QuickJS would need our own module loader and HMR client.
- A "develop on Node, ship on QuickJS" split is possible, but it means two runtimes with
  different APIs.
- Rust-side changes (the addon) need a process restart.

## Runtime comparison and the measured gap

| | Node | Bun | Deno | QuickJS-ng (qjs-host) | LLRT |
| --- | --- | --- | --- | --- | --- |
| Demo RSS, next app | 105 MB, 45 MB | 80 MB, 18 to 32 MB | 101 MB, 52 MB | 46 MB, 22 to 24 MB | no UI binding |
| Demo first frame | 85 ms | 114 ms | ~190 to 370 ms | 43 ms | |
| Our N-API addon | Yes | Yes (unchanged `.node`) | Yes (`-A`) | Linked directly | No N-API or FFI |
| Node API (fs, net, child_process, streams, crypto) | Full | Near-full | Large | None: we write each host API | Partial, Lambda-oriented; `fs` lacks `existsSync` |
| npm with native addons | Yes | Mostly | Mostly | No | No |
| Sync SQLite | `node:sqlite` | `bun:sqlite` | `node:sqlite` | rusqlite via host functions | No |
| TS/JSX | Through Vite in dev; bundle for release | Native | Native | Bundle | Bundle |
| Fast Refresh | **Yes, measured** | No server-side HMR | Limited | No | No |
| Debugger and profiler | Chrome DevTools | WebKit inspector | Chrome DevTools | None usable | None |
| JS speed (1,000-row list) | 462 ms | 593 ms | not run | 993 ms | |

Portability of the binding:
- The `.node` addon is Node-API, so one binary served Node, Bun and Deno unchanged.
- The Rust core (`native/src/core.rs`) is runtime-agnostic; the Node-API layer is 62 lines and
  the QuickJS host about 250. Hermes or another embedded engine would need a similar small host.

### Building the runtime from source on freedesktop-sdk

The base OS is now built from source on freedesktop-sdk, which ships no JS runtime. Whichever
runtime we choose becomes a component we build and maintain.

- **Node:**
  - One source tarball with V8, libuv, ICU and its other dependencies vendored. It builds with
    Python `configure` plus gyp and ninja, and can use system OpenSSL, zlib and ICU.
  - A pinned, offline build from one tarball is routine (distributions do it), but heavy:
    about an hour or more on 8 cores (estimate) and a ~100 to 150 MiB binary.
  - V8 security updates arrive through Node releases.
- **Bun:**
  - Needs a pinned Zig toolchain, CMake, a pinned LLVM, and Bun's own fork of WebKit
    (JavaScriptCore), which its build normally clones or downloads, plus more fetched
    dependencies ([contributing docs](https://bun.com/docs/project/contributing)).
  - An offline, from-source build means pre-fetching and building that WebKit fork ourselves.
    That is the hardest of the four, and Bun's release cadence is fast.
- **Deno:**
  - A cargo build, but `rusty_v8` downloads a prebuilt V8 static library by default.
  - Building V8 from source (`V8_FROM_SOURCE=1`) needs gn, ninja, Python and Chromium's pinned
    clang ([v8 crate docs](https://docs.rs/crate/v8/latest)).
  - Offline is possible with a mirror (`RUSTY_V8_MIRROR`), but it is a Chromium-style build.
    Hard.
- **QuickJS-ng (embedded):**
  - Plain C, about a megabyte of source, compiled by the `rquickjs` crate through `cc`.
  - `cargo vendor` makes the whole host, including Blitz and SQLite, an ordinary offline Rust
    build. Easiest by far; it fits the Rust toolchain we need anyway.
- **LLRT:** Rust plus QuickJS; similar to the above, but aimed at AWS Lambda and without a UI
  binding.

## Running it

```sh
# On the Mac, once: create the Linux machine (installs nothing on the Mac).
orb create fedora:44 rouge-de-ts          # arm64 on Apple Silicon
dev/in-vm.sh dev/setup.sh                 # packages, rustup, pinned Node/Bun/Deno/LLRT
dev/in-vm.sh npm ci

# Build (pass -j to cargo to limit parallel jobs on a shared machine)
dev/in-vm.sh npm run build:native         # release addon -> native/react_blitz.node
dev/in-vm.sh 'cd native && cargo build --release -p vpointer -p qjs-host'
dev/in-vm.sh node tools/build.mjs         # dist/ (Node, Bun, Deno) incl. measurement layers
dev/in-vm.sh node tools/build.mjs qjs     # dist-qjs/ (QuickJS-ng host, LLRT)

# Run in the headless compositor (started if needed) and drive it with real input
dev/in-vm.sh tools/run-app.sh dev         # Vite module runner + Fast Refresh (Node)
dev/in-vm.sh tools/run-app.sh node        # or bun | deno | qjs (release bundles)
dev/in-vm.sh node tools/drive.mjs script tools/steps/3-tasks.txt   # screenshots -> results/
dev/in-vm.sh node tools/agent.mjs tree    # accessibility tree as JSON
dev/in-vm.sh node tools/agent.mjs act task-add click
dev/in-vm.sh node tools/hmr-measure.mjs   # three timed edits (needs `run-app.sh dev`)
dev/in-vm.sh tools/measure.sh node dist/app.mjs 3                  # start-up and memory
dev/in-vm.sh tools/measure-all.sh                                  # the full matrix
dev/in-vm.sh 'BENCH=1 BENCH_EXIT=1 node dist/app.mjs'              # 1,000-row list
```

Every driver step has a timeout, so a stuck step fails with a message instead of hanging.

Layout:
- `src/renderer/`: the reconciler.
- `src/db/`: live queries over sync SQLite.
- `src/agent/`: the agent socket.
- `app/`: the demo app; `app/layers/` holds the cost-breakdown entry points.
- `native/`: the Rust core, the napi binding, the QuickJS host and the test pointer.
- `tools/`: dev server, build, drivers and measurements.
- `dev/`: machine setup.
- `results/`: screenshots and JSON.

## What is missing before twenty apps can be built on this

Sizes are rough, for one experienced engineer.

| Work item | Size |
| --- | --- |
| Decide the runtime tier(s); if QuickJS: host APIs (fs, timers, fetch, sockets, process, crypto subset) with a permission model | 1 to 3 months |
| Hot reload for the QuickJS tier, or a supported "develop on Node, ship on QuickJS" split | 2 to 4 weeks |
| Fix or upstream Blitz issues: hit-test clipping, scrolling, placeholder, AccessKit bounds, ids and actions, AT-SPI verification | 1 to 2 months, partly upstream |
| Event model: passive versus blocking listeners so `preventDefault` works for keys and forms; controlled inputs under load | 2 to 3 weeks |
| Performance: damage-region repaint, list virtualisation, binary op encoding, incremental live-query results | 1 to 2 months |
| GPU path (Vello on wgpu) measured, with fallback to CPU | 1 to 2 weeks |
| IME and complex text verified with real input methods (fcitx5, IBus) | 2 weeks |
| Component library and design tokens shared with the Rust apps (one CSS theme, or a Masonry theme) | 1 to 2 months |
| Custom native widgets exposed as tags (Blitz `custom-widget`, canvas) | 2 to 3 weeks |
| Packaging: the runtime built from source in our base, app bundles, sandbox permissions | 1 month |
| Debugging story (source maps, React DevTools over a socket, profiler) | 2 to 4 weeks |
| Multi-window, dialogs, menus, clipboard, drag and drop, layer-shell surfaces for TS apps | 1 to 2 months |

## Risks

- **Runtime weight.** With Node, Bun or Deno, twenty TypeScript apps cost 0.4 to 1 GB more than
  twenty Rust apps. The tricks that close the gap (a forking zygote, a shared runtime) are deep
  engineering, or give up isolation.
- **Blitz maturity.** It is a 0.3 beta, with correctness bugs found in an afternoon (hit testing,
  scrolling, placeholder) and accessibility actions unimplemented upstream. We would be
  co-maintaining it.
- **Two event loops.** Correct today because the UI runs on its own thread. A long JS task delays
  React updates, never scrolling or typing. A single-threaded design would be faster to hand
  off, but freezes on busy JS.
- **QuickJS speed.** Interpreter speed (about 2 times slower on our list) is fine for UI glue and
  poor for heavy client-side computation.
- **Maintaining a JS runtime from source** (Node or Bun especially) in a from-source OS: build
  time, security updates and pinning.
- **API surface for an embedded engine.** Every Node API an app expects has to be written and kept
  safe by us.
- **Measurement noise.** The machine was shared, with load averages between 1 and 19. Memory
  figures are stable to about 1 MB; start-up figures are indicative only.

## Interaction with the choice among the three Rust stacks

- **Dioxus Native (Blitz):** the React layer here *is* that stack. TS apps and Dioxus apps share
  one DOM, one CSS theme, one renderer and one accessibility tree. Choosing Dioxus for Rust makes
  this design nearly free to adopt.
- **Xilem/Masonry:** the same reconciler can drive Masonry, with React Native-style components,
  3 to 6 weeks of renderer work (estimate) and little memory saving. TS and Rust apps would then
  share Masonry's widgets and its mature accessibility.
- **GPUI:** no retained tree, wgpu only (no CPU renderer). We would have to keep our own shadow
  tree. Poorest fit.
- In every case the JS runtime dominates cost, so the Rust stack choice should not be driven by
  the TS layer. Pick the Rust stack on its merits; the TS layer can follow it.

## Questions for the owner

1. Is the "full Node API and npm" requirement worth about 60 MB per app and about 45 MB per
   extra app? Or should TypeScript apps run on an embedded engine with a host API we define,
   costing about the same as a Rust app but without npm native addons?
2. Should TypeScript be allowed for always-running components (the shell, background
   services), or only for apps the user opens?
3. Web React style (Blitz, CSS) or React Native style (Masonry, style objects) for TypeScript
   components? This should follow the Rust stack decision.
4. If Node is kept: build and maintain Node from source in the base, or ship it as an app
   runtime outside the base (Flatpak-style)?
