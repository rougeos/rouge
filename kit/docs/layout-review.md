# kit layout review (T123, phase 1)

Status: a review and a plan, for the kit coordinator to read. Nothing has moved yet. Written
2026-12-18 against `main` at commit `c992b22`. Every claim below was read in the code or checked
with a search; nothing was built or run. Where a statement is an inference, it says so.

This document has five parts: a map of `kit/` as it is (1), what is out of place, ranked by what
it costs (2), the developer interfaces and the changes proposed to them (3), a plan in small
stages (4), and what could not be judged, with questions (5). Section 4 ends with a proposed
standing rule for `kit/README.md`.

## Summary

The five findings that matter most:

1. **Checks that exist and never run.** The check that keeps the two style resolvers in step
   (`tests/style-conformance/run.sh`) is not in the workflow, and the Rust half of the component
   comparison (`crates/kit-macros/tests/ts_equality.rs`) silently compares nothing there. Three
   more checks run nowhere either: `packages/components/test/cap-centring.mjs` (which another
   check relies on to excuse an off-center label), `icons-vs-resvg.mjs`, and `tools/task_test.py`.
   There is no single list of checks, so nobody noticed.
2. **The entry points say wrong things.** `kit/README.md` says the component library and macOS
   are not built, lists 2 of 15 docs and leaves out 9 top-level folders. `docs/backend.md` and
   `docs/protocol.md` both say the interface thread is the default (D76 made the worker the
   default). `docs/protocol.md` calls itself "the whole boundary" and lacks two element kinds, an
   operation, two batch fields, three events and a request.
3. **The renderer leaks past its crate.** `RUNE_CPU_FIRST`, `RUNE_OPEN_INACTIVE` and
   `RUNE_FRAME_LOG` are set by the canvas package (`packages/canvas/node/snapshot.mjs`,
   `control/session.mjs`), the test library (`tests/lib/kitapp.py`), the conformance suite, the
   components' tests and the dev scripts. And `crates/node-host` calls three functions of
   `kit_backend_rune` directly, outside the `Backend` trait, so the "one line that chooses the
   backend" (`docs/backend.md`) is in fact five.
4. **Package boundaries are crossed by relative paths, and two packages depend on each other.**
   The launcher in `packages/react/node` imports `@rouge-kit/style/plugins`, while
   `packages/style/src/index.ts` imports types from `@rouge-kit/react`; neither `package.json`
   declares it. Tests and the canvas reach into other packages' internals by relative path
   (`../../react/node/fonts.mjs`, `../../canvas/node/control/session.mjs`), and `live-query` gets
   SQLite from the renderer's `platform` module without declaring the dependency.
5. **Test machinery is scattered and copied.** The same helpers (`check`, KNOWN and FIXED
   handling, key and click input, tree walking, an inspect client) exist in two to six places;
   conformance depends on fixture apps and a library that live under `tests/bench`; a conformance
   group's id and the names of the checks it prints disagree, so a failing line does not say how
   to rerun it.

The stages, in order (section 4 has the detail): (1) run the checks that never run, and stop the
workflow running for docs and unrelated tools; (2) entry points and docs that are not under a
branch in flight; (3) dead code and leftovers of decided experiments; (4) package boundaries in
TypeScript; (5) shared developer environment scripts; (6) test fixtures and shared test helpers;
(7) splitting the large files, the ones under branches in flight last; (8) the renderer boundary
(painter variable, the backend trait); (9) the interface changes that the coordinator decides to
make; (10) the docs under branches in flight.

## 1. The map

### 1.1 Layers

```
  what a developer writes
  ------------------------------------------------------------------------------------
  TSX app code                                    Rust app code
  @rouge-kit/components  (library, TSX)           (Rust components: not started;
  @rouge-kit/icons       (icon data)               crates/kit is a placeholder)
  @rouge-kit/style       (tiwi, classes)          kit-macros: tiwi!  -> kit-style-resolve
  @rouge-kit/live-query  (SQLite hooks)
  @rouge-kit/react       (reconciler, elements,
                          lists, WebView)
  ------------------------------------------------------------------------------------
  the protocol: batches of operations in, events out, synchronous requests
  (JSON across Node-API; kit-core::protocol)
  ------------------------------------------------------------------------------------
  kit-core: the retained tree, props, style, motion plan, overlays, templates, surfaces,
            theme defaults, the inspect interface and its review requests, the Backend trait
  ------------------------------------------------------------------------------------
  kit-backend-rune: draws the tree with Rune; the only crate that names Rune
  kit-web (engine interface) <- kit-web-cef (the stand-in engine)
  ------------------------------------------------------------------------------------
  hosts: kit-node-host (the Node-API module; chooses the backend and the web engine)
         packages/react/node (kit-react: launcher, dev mode, bundler)
  ------------------------------------------------------------------------------------
  tools around it: @rouge-kit/canvas (kit-canvas, entries, the agent control server),
                   tests/, apps/*/dev, fonts/fetch.sh, patches/rune
```

Dependencies point down the diagram, with these exceptions, each covered in section 2:
`packages/style` imports types from `packages/react` while `packages/react/node` imports
`packages/style/plugins` (a cycle at the package level); `kit-node-host` calls
`kit-backend-rune` outside the trait; `tests/tools/web-probe` links `kit-backend-rune` and
`kit-web-cef` directly (acceptable for a measurement tool, but it is a workspace member that the
default build skips).

### 1.2 Every part

Sizes are tracked files and lines (`git ls-files`, `wc -l`). "Public" means a developer writes
against it; "internal" means only other parts of kit do; "tooling" means it is used to build,
review or test, not shipped in an app.

| Part | What it is for | Depends on | Used by | Size | Interface |
| --- | --- | --- | --- | --- | --- |
| `crates/core` (`kit-core`) | The renderer-neutral core: tree, protocol types and wire decoding, props, style type, motion plan, overlays, row templates, surfaces, theme defaults, the inspect interface and its review requests, the `Backend` trait | `serde`, `serde_json` | every other crate | 29 files, 5,658 lines (tests 1,145) | Internal; it is also the Rust interface's style type for now |
| `crates/backend-rune` (`kit-backend-rune`) | Draws the core's tree with Rune and turns Rune's input into core events; scrolling physics, rows, busy watchdog, surfaces, inspect | `kit-core`, `rune`, `rune-kit-core` | `node-host`, `web-probe` | 21 files, 4,919 lines | Internal |
| `crates/node-host` (`kit-node-host`) | The Node-API module: the protocol's calls over core and backend; the three thread models; web-view calls behind the `web` feature | `kit-core`, `kit-backend-rune`, `napi`, optional `kit-web`, `kit-web-cef` | `packages/react` (loads it by path) | 6 files, 679 lines | Internal |
| `crates/kit` | Placeholder for the Rust interface; not a workspace member | none | none | 1 file, 1 line | (Public, later) |
| `crates/kit-macros` | `tiwi!`: styled components with typed variants, resolved at compile time | `kit-core`, `kit-style-resolve`, `syn`, `quote` | nothing in the tree yet but its tests | 12 files, 822 lines | Public |
| `crates/style-resolve` (`kit-style-resolve`) | Tailwind classes to the core's style JSON, in Rust; the twin of `packages/style/src/resolve.mjs`; a small JSON binary for the comparison | `serde_json`; reads `design/theme.css`, `packages/style/utilities.css`, a vendored Tailwind theme | `kit-macros`, `tests/style-conformance` | 6 files, 2,112 lines | Internal |
| `crates/web` (`kit-web`) | The web engine interface, naming no engine | `kit-core` | `web-cef`, `node-host`, `web-probe` | 2 files, 78 lines | Internal |
| `crates/web-cef` (`kit-web-cef`) | The stand-in engine: the Chromium Embedded Framework's off-screen mode, a helper binary, a fetch script | `kit-core`, `kit-web`, `cef` | `node-host` (feature `web`), `web-probe` | 8 files, 1,071 lines | Internal |
| `packages/react` (`@rouge-kit/react`) | The reconciler, intrinsic elements and their types, `VirtualList`, `TemplateList`, `WebView`, templates, the runtime seam (`platform.ts`); and under `node/` the `kit-react` command (launcher, dev mode, bundler, fonts, addon path) | `react`, `react-reconciler`; `node/` also imports `@rouge-kit/style/plugins` (undeclared) | every app and package | 20 files, 2,852 lines | Public (`src/`); tooling (`node/`) |
| `packages/style` (`@rouge-kit/style`) | Tiwi (vendored, patched), our `tiwi` entry, the build-time class compiler and its Vite, esbuild and Bun plugins, the run-time merge, the class-checking language server | Tailwind, `oxc-parser`, `magic-string`; types from `@rouge-kit/react` (undeclared) | every app, `react/node`, `canvas` | 32 files, 4,528 lines | Public (`tiwi`, `theme.css`); tooling (plugins, `lsp`) |
| `packages/components` (`@rouge-kit/components`) | The component library: buttons, toggles, fields, menus and select, overlays, slider, toolbar, sidebar, table, list, window frame, shortcut, icon, layout | `react`, `style`, `icons`; `canvas` for its entries | apps, canvas | 81 files, 10,985 lines (about 5,800 source and entries, 5,200 tests) | Public |
| `packages/icons` (`@rouge-kit/icons`) | Every Lucide icon at a pinned version with our filled twins and overrides, one export each; generated | none at run time; `lucide-static` to generate; sources in `design/icons` | `components`, apps | 7 files, 16,784 lines (almost all generated) | Public |
| `packages/live-query` (`@rouge-kit/live-query`) | Live SQLite queries as React hooks | `@rouge-kit/react/platform` (undeclared) | apps, canvas | 2 files, 182 lines | Public |
| `packages/canvas` (`@rouge-kit/canvas`) | What entry files import (`entry`, `Variants`, fake data, knobs), the `kit-canvas` command (dev, snapshot), and the agent control server and client (`node/control`) | `react`, `style`, `live-query`; `../../react/node/fonts.mjs` by path | `apps/canvas`, every `*.canvas.tsx`, conformance, components' tests | 26 files, 3,240 lines | Public for entries; tooling for the rest |
| `apps/canvas` | The canvas app: window, stage, its own entries, the control bridge; `dev/` holds the Mac, VM and appkit-reference scripts; `test/` three checks | all packages | the owner, agents, the picture and behaviour jobs | 43 files, 6,057 lines | Tooling |
| `apps/demo` | The proof's demo: basics, SQLite tasks, 10,000 rows, text, motion, a measurement screen | `react`, `style`, `live-query` | conformance, benches | 15 files, 794 lines | Test-only |
| `apps/prototypes` | Whole-screen prototypes (Files, Messages, Desktop, Materials) on fake data, shown in the canvas | all packages | the canvas; behaviour parts `prototypes`, `prototypes-settled` | 29 files, 3,415 lines | Tooling (review) |
| `apps/tasks` | The task board app the owner uses; reads `tasks/` and writes through `tools/task` | all packages; `tools/task` | the owner; behaviour part `tasks` | 46 files, 3,952 lines | An app |
| `apps/web-demo` | The web view's proof: a small browser | `react`, `style` | nothing (not in the npm workspaces or the type check) | 4 files, 116 lines | Test-only |
| `tests/conformance` | The demo and the canvas driven headless: 24 check groups in one Python file, plus the canvas control check | `tests/lib`, `tests/bench` (fixtures and a library), `apps/demo`, `packages/canvas` | CI job `conformance` | 5 files, 2,456 lines | Test-only |
| `tests/bench` | Benchmarks, measurements of decided questions, AppKit reference programs, and (misplaced) two fixture apps and a library that conformance uses | `tests/lib` | people, conformance | 35 files, 2,646 lines | Tooling |
| `tests/lib` | The session (`session.sh`), the app runner and inspect client (`kitapp.py`), frame watching, and three whole check groups (`first_frame.py`, `scroll_bar.py`, `mac_list.py`) | sway, vinput | every Python check | 9 files, 1,973 lines | Test-only |
| `tests/ci` | The workflow's scripts: host preparation, the container, the renderer artifact, suites, shards, summary | the workflow | `.github/workflows/kit.yml`, `tests/tools/remote` | 9 files, 487 lines | Tooling |
| `tests/data` | Recorded gestures for the scrolling replay checks (single-line JSON) | none | `run.py`, `tests/lib/mac_list.py` | 24 files | Test-only |
| `tests/style-conformance` | The two resolvers compared on one class list and on components | both resolvers | people only (not CI) | 6 files, 606 lines | Test-only |
| `tests/tools` | `ci` and `remote` (agent tools), `vinput` (virtual pointer), `web-probe` (web view measurements), `a11y-dump.py`, `lock-check.mjs` | various | agents, the session, `npm test` | 10 files, 1,579 lines | Tooling |
| `docs` | Fifteen documents: references, records of measurements, how-tos, one proposal | | | 15 files, 3,991 lines | |
| `design` | The design language (tokens in `theme.css`, components, inventory, gaps), icon sources and research, cursor research and scripts | | `theme.css` is read by three resolvers; `icons/` by the icon generator | 127 files, 4,422 lines | `theme.css` is public through `@rouge-kit/style/theme.css` |
| `patches/rune` | A note per patch carried on our fork, and one proposed patch | | | 2 files, 505 lines | |
| `fonts` | `fetch.sh` for Inter and Fira Code | | launcher, CI | 1 file | |

The Cargo workspace (`kit/Cargo.toml`) holds the seven real crates plus `tests/tools/vinput`
and `tests/tools/web-probe`; its default members are `core`, `style-resolve` and `kit-macros`.
The npm workspace (`kit/package.json`) holds the six packages and four of the five apps
(`apps/web-demo` is missing). `kit/tsconfig.json` type-checks the same set minus `packages/style`
(checked by its own tests), the canvas package's `node/`, and `apps/web-demo`.

### 1.3 The public interfaces today

**Commands.** `kit-react start|dev|build` (`packages/react/node/cli.mjs`; `start` takes
`--interface`, `--worker`, `--single`), `kit-canvas dev|snapshot|start|...`
(`packages/canvas/node/cli.mjs`, `node/control/cli.mjs`), `kit-style-lsp`.

**The React renderer** (`@rouge-kit/react`). Exports: `render`, `native` (focus, scroll, show,
rect, value and stats by node), `request`, `stats`, `notifyOnNextCommit`, `HostNode`,
`addKeyListener`, `instantly`, `recordInputs`, `VirtualList`, `TemplateList`, `WebView`,
`when`, `plural`, `TemplateError`, `log`, `runtimeName`, `heapBytes`, and the types `Binding`,
`Role`, `CompiledStyle`, `Intrinsics`, `BaseProps`, `IconProps`, `Glyph`, `OverlaySpec`,
`ScrollPlace`, `PressEvent`, `KeyDownEvent`, `KeyPress`, `ZoomEvent`, `AdjustEvent`,
`TrackEvent`, `InputTiming`, `Field`, `Fields`, `FieldRef`, `WebView*`. Subpaths: `jsx-runtime`,
`jsx-dev-runtime`, `platform` (`openSqlite`, `openSqliteSync`, `watchPath`, `addonPath`,
`isBun`, `inWorker`).

Intrinsic elements (`elements.ts`): `view`, `text`, `input`, `scroll`, `vlist`, `tlist`, `icon`,
`surface` (the core also has `raw`, React's text instance). `BaseProps` carries about fifty props:
accessibility (`role`, `aria-*`, `testID`), states (`inactive`, `reveal`, `highlighted`,
`forceState`), keyboard (`focusGroup`, `focusFollows`, `defaultAction`, `cancelAction`, `keys`),
motion (`spring`, `layout`, `matched`, `bind`, `drag`), `measure`, `overlay`, `range`, and the
handlers. Handlers and the protocol events they map to:

| Prop | Event | Payload to the handler |
| --- | --- | --- |
| `onPress` | `press` | `PressEvent` (modifiers, `count`) |
| `onDoublePress` | `dpress` | untyped |
| `onChangeText`, `onChange` | `input` | a string; a DOM-like event object |
| `onSubmit` | `submit` | a string |
| `onFocus`, `onBlur` | `focus` | untyped |
| `onHoverChange`, `onHoverIn`, `onHoverOut` | `hover` | a boolean; nothing |
| `onScroll` | `scroll` | `{x, y}` |
| `onZoom` | `zoom` | `ZoomEvent` |
| `onKeyDown` (with `keys`) | `keydown` | `KeyDownEvent` |
| `addKeyListener` (window) | `key` | `KeyPress` (same shape as `KeyDownEvent`) |
| `onDismiss` | `dismiss` | nothing |
| `onContextMenu` | `context` | `{x, y}` |
| `onAdjust` | `adjust` | `AdjustEvent` |
| `onTrack` | `track` | `TrackEvent` |
| `onPointerMove` | `pointer` | `{x, y}` |
| `onRange`, `onRows` (lists) | `range`, `rows` | `(first, last)` |
| `onRowAction` (template list) | `row` | `(key, action, mods)` |

**The component library** (`@rouge-kit/components`), in outline: `Row`, `Column`, `Text`
(tiwi components with `$`-prefixed variant props); `Icon`, `IconContext`; `Button`,
`IconButton`, `ButtonGroup`, `ToolbarGroup`, `pressable`; `Switch`, `Checkbox`, `RadioGroup`,
`SegmentedControl`; `TextInput`, `TextArea`, `SearchField`; `Menu`, `ContextMenu`, `Select`;
`Tooltip`, `Popover`, `Dialog`; `Slider`; `Toolbar`, `ToolbarTitle`, `ToolbarSpace`; `Sidebar`;
`Table`; `List`; `WindowFrame`, `WindowContent` and the window hooks; `Shortcut`,
`formatShortcut`, `shortcutKeys`, `currentPlatform`; `Preview`, `useForced`; the scale
(`SCALE`, `CANDIDATES`, `CONTROL_SIZES`, `useMetrics`, `ScaleContext`); `strings`; several
constants (`DEFAULT_MENU_ROW`, `TOOLTIP_DELAY_MS`, `SIDEBAR_ROW_HEIGHT`). Their properties are
compared in section 3.

**The styling interface.** TypeScript: `tiwi.view`, `tiwi.text`, `tiwi.input`, `tiwi.scroll`,
`tiwi.icon`, `tiwi(Base)`, `$defaultVariants`, `cn`-style merge at run time; the classes are
Tailwind's plus ours (`packages/style/utilities.css`), with tokens from `design/theme.css`.
Rust: `tiwi! { pub Name = view "classes" { variant: ..., group: { a: ..., b: ... },
defaults: { ... } } }` for `view`, `text`, `input`, `scroll`; each component is a `Copy` struct
with a method per variant and `style()` returning `kit_core::style::Style`.

**The Rust interface.** Only `tiwi!`. `crates/kit` is empty; the core's modules are all `pub`,
but nothing in them is meant for an app yet.

**The protocol** (`crates/core/src/protocol.rs`). Operations: `c` create, `u` patch, `t` text,
`v` value with acknowledgment, `a` insert, `d` remove, `f` focus, `b` blur, `s` scroll to,
`sh` show a place, `rd` records splice, and the sharing definitions `st` (style) and `gl`
(glyph). A batch has `seq`, `notify`, `animate`, `ops`, `answers`, `trace`. Kinds: `view`,
`text`, `input`, `scroll`, `vlist`, `tlist`, `raw`, `surface`, `icon`. Events: `press`, `dpress`,
`input`, `submit`, `focus`, `hover`, `scroll`, `zoom`, `range`, `rows`, `row`, `presented`,
`error`, `ping`, `key`, `keydown`, `closed`, `dismiss`, `context`, `adjust`, `track`,
`pointer`. Listen bits: one per event a node asks for, plus `MEASURE`. Requests (synchronous,
from the app): `stats`, `rect`, `scroll`, `value`, `appearance`, `marks`, `launch`.

**The inspect interface** (`crates/core/src/inspect.rs`, `review.rs`; a Unix socket, one JSON
line each way). Base: `tree`, `act` (press or focus by id), `snapshot` (whole window, an area,
or an id), `wait_idle`, `frames`, `appearance`, `drawn`, `lists`, `busy`, `scroll`,
`unsettled`. Review: `layout`, `node`, `nodes`, `force`, `override`, `overrides`, `clear`,
`resize`. Above it, the canvas's control server adds its own operations (pictures, measuring,
comparing, adjusting, entries, health, motion sampling; `docs/canvas-control.md`).

### 1.4 Generated and vendored files

Generated, and not a problem by size: `packages/icons/src/index.ts` and
`packages/icons/manifest.json` (both written by `packages/icons/scripts/generate.mjs`; the
script's own comment at line 17 calls the manifest a source of truth, which is wrong);
`packages/react/test/template.expected.json` (a golden file); `Cargo.lock`, `package-lock.json`.
Vendored: `packages/style/vendor/tiwi/` (Tiwi 4.0.0 with our patch as a file),
`crates/style-resolve/assets/tailwind-theme.css` (Tailwind 4.3.5's theme). Recorded data:
`tests/data/`.

## 2. What is out of place, ranked by what it costs

The ranking weighs how often the cost is paid (every agent, every run, every review) against how
much each time. Items 1 to 4 cost correctness or every newcomer's time; items 5 to 9 cost
maintenance; items 10 to 13 are tidiness.

### 2.1 Checks that never run, and no list of checks (high)

- `tests/style-conformance/run.sh` is the only thing that keeps the TypeScript and Rust
  resolvers giving the same style, and nothing in `.github/workflows/kit.yml` or
  `tests/ci/suite.sh` runs it. In the `unit` job, `cargo test -p kit-macros` runs
  `tests/ts_equality.rs` without `KIT_TS_COMPONENTS`, and the test then only checks that the
  cases compile (`ts_equality.rs`, header). A divergence between the resolvers would land green.
- `packages/components/test/checks.mjs` excuses a label sitting off center because
  `cap-centring.mjs` checks it (lines 20, 36, 403); `cap-centring.mjs` runs nowhere.
- `icons-vs-resvg.mjs` runs only when `snapshots.sh` is given a resvg binary, and the workflow
  gives none.
- `tools/task_test.py` tests the tool the Tasks app depends on; the workflow is triggered by
  `tools/**` but never runs it.
- `packages/components/test/perf.sh` passes `9` as the session's scale (`session.sh start
  ${PERF_DISPLAY:-9}`; the first argument was once a display number).
- Where checks are declared: the behaviour parts in `behaviour.sh`, the standalone parts
  `tasks` and `worker` in three places (`shards.py`, `suite.sh`, the shard file's comment), the
  conformance groups in a dictionary at the end of `run.py`, the picture checks hard-coded in
  `snapshots.sh`, the unit tests by glob. There is no list a person or an agent can read.
- Conformance group ids and the check names they print disagree: group `sidebar` prints
  `canvas.sidebar-scroll`, `scroll-record` prints `canvas.scroll-record`, `fixture-switch`
  prints `canvas.fixture-switch-one-frame`, `screens` prints `appearance-switch`,
  `functional` prints names with no prefix, `scroll-bar` uses a hyphen where the others use a
  dot, `motion` also prints `lists.*`. The usage line of `run.sh` lists 7 of 24 groups.

### 2.2 Entry points and references that are wrong (high)

- `kit/README.md` is the page a new agent reads first. It says "the skeleton", the component
  library is "a README only", macOS is "not built or tested", `patches/rune` holds "the script
  that builds against them" (there is none), and `docs` holds two documents. Its layout table
  leaves out `packages/icons`, `apps/prototypes`, `apps/tasks`, `apps/web-demo`, `crates/web`,
  `crates/web-cef`, `tests/ci`, `tests/data`, `design/icons` and `design/cursors`. It does not
  mention the workflow, the remote machine or the shared build lock, which are how checks are
  actually run. Its list of environment variables has 10 of about 75.
- `docs/backend.md` lines 303 to 306 and `docs/protocol.md` line 19 say the app's JavaScript
  runs on the interface thread by default. Since D76 it runs on a worker by default
  (`launch.mjs`, `docs/threads.md`). `crates/node-host/src/lib.rs`'s module comment says the same
  wrong thing.
- `docs/protocol.md` lacks the `tlist` and `surface` kinds, the `rd` operation, the `answers`
  and `trace` batch fields, the `rows`, `row` and `key` events (the window-level `key` event is
  documented nowhere), the `launch` request, and the `reveal`, `no_scroll_bar`, `source`,
  `template` and `key` props. Some of these are in `lists.md` or `web-view.md`.
- `docs/backend.md`'s inspect table omits `appearance`, `lists`, `busy` and `scroll`; it calls
  `launch` an inspect request (it is a host request); its list of crates and core modules is a
  year-old snapshot (eight core modules and four crates missing).
- `packages/components/README.md` lists six of the eighteen component files.
- Smaller: `patches/rune/README.md` says seven pin lines (there are nine); `apps/canvas/README.md`
  says continuous corners and per-side borders are not supported (both are); `design/cursors.md`
  and `design/icons/README.md` say nothing is decided (D83 and D68 decided them);
  `design/README.md`'s "What is unresolved" lists decided items; `docs/localization-proposal.md`
  sections 2 and 15 describe code that has since changed (it stays a proposal: Q86 is open);
  `docs/macos-scrolling-values.md` compares with physics that were removed.
- Spec 13, section 11 (the coordinator's to change) lacks `crates/style-resolve`, `crates/web`,
  `crates/web-cef`, `packages/canvas`, three apps, `fonts`, `tests/ci` and the agent tools; and
  spec 13 section 4 names an `image` element that does not exist.

### 2.3 The renderer outside its crate (high, by the standing rule)

The rule (spec 13, section 2; D58) is that nothing of the renderer appears outside
`crates/backend-rune`. What does:

| Where | What | Proposed |
| --- | --- | --- |
| `packages/canvas/node/snapshot.mjs:181,183`, `node/control/session.mjs:151` | Sets `RUNE_CPU_FIRST` to choose the CPU painter | A framework variable, `KIT_PAINTER=cpu\|gpu\|auto`, read by `backend-rune` and mapped to the renderer's setting there |
| `tests/lib/kitapp.py:47-48` (`PAINTER_ENV`, "the one place the tests name a backend detail"), `apps/canvas/test/*.py`, `packages/components/test/perf.sh`, `tests/conformance/run.py` (`RUNE_OPEN_INACTIVE`, `RUNE_FRAME_LOG`) | Renderer variables | The same: `KIT_PAINTER`, `KIT_OPEN_INACTIVE`, `KIT_FRAME_LOG`, mapped in the backend |
| `apps/canvas/dev/open-mac`, `guest-canvas.sh`, `build-mac`, `apps/tasks/dev/open-mac` | `RUNE_CPU_FIRST`, `RUNE_GPU_BACKEND`, `RUNE_OPEN_INACTIVE`, `KIT_RUNE_PATCH` | The same variables; `KIT_RUNE_PATCH` is a build switch for the fork and may keep its name (it is about building the backend) |
| `crates/node-host/src/here.rs:138,141,304,341` | Calls `kit_backend_rune::js_enter`, `js_leave`, `set_js_on_interface_thread` outside the `Backend` trait | Three trait methods with default no-ops (for example `script_enter`, `script_leave`, `script_on_ui_thread`), so `fn backend()` is the one line again |
| `tests/tools/web-probe` | Links `kit-backend-rune` and reads `RuneSurface` and IOSurface counters | Acceptable for a measurement tool of the backend; say so in its header, and keep it out of the rule's scope by placing it under the backend (`crates/backend-rune/examples/` or a `tools/` folder beside it) |
| `crates/core/src/backend.rs` `ScrollPhysics::Renderer` ("the renderer's own defaults") | A core enum value defined by what the renderer does | Leave it for now: it is a comparison switch under T080 (`kit/t080b` is in that file); retire it when T080 closes |
| `apps/demo/src/db.ts:14` | Fixture text "Run it on Rune" | Harmless; change the string when the demo is next touched (it appears in pictures, so changing it changes a picture) |

### 2.4 Package boundaries crossed (high for every new package, medium today)

- **A cycle.** `packages/react/node/dev-worker.mjs` and `build.mjs` import
  `@rouge-kit/style/plugins`; `packages/style/src/index.ts` imports `HostNode` and `Intrinsics`
  from `@rouge-kit/react`. Neither declares the dependency. The cause is that the launcher,
  dev mode and bundler (tooling that needs both) live inside the renderer package.
- **Reaching into internals by path.** `packages/canvas/node/snapshot.mjs` and `cli.mjs` import
  `../../react/node/fonts.mjs`; `packages/components/test/{cap-centring,blur-scroll}.mjs` import
  `../../react/node/fonts.mjs` and `../../canvas/node/control/session.mjs`;
  `tests/conformance/canvas-control.mjs` and `tests/bench/blur_frames.mjs` import the canvas's
  `client`, `session`, `png` and `inspect-client` by path. `packages/react/node/addon.mjs` and
  `fonts.mjs` find `target/addon` and `fonts/files` by climbing three folders.
- **Undeclared dependencies.** `live-query` imports `@rouge-kit/react/platform`;
  `apps/web-demo` calls `../../packages/react/node/cli.mjs` by path; `apps/web-demo` is not an
  npm workspace, so its dependencies resolve only by accident of the parent's `node_modules`
  (inferred) and nothing type-checks it, while it is the only user of `WebView`.
- **SQLite lives in the renderer's runtime seam.** `packages/react/src/platform.ts` opens
  SQLite and watches files, and `live-query` reaches it there. The seam is meant to isolate the
  JavaScript runtime (D59), so this is defensible; the cost is that `live-query` cannot be
  understood without reading the renderer package.
- **The canvas control server reaches the app through a global**
  (`globalThis.__kitCanvasApp`, set in `apps/canvas/src/control.ts`), so its protocol spans a
  package and an app.

### 2.5 Test machinery scattered and copied (medium-high)

- **Copies.** `check()` exists in `run.py`, in `components/test/behaviour.py`, and once in each of
  five picture scripts. The KNOWN and FIXED handling exists in `run.py` and in two
  `settled.py` files that are identical apart from a scrolling flow. `key`, `typed` and `click`
  exist in `behaviour.py` and in `tests/lib/frames.py` with different waits; `double_click`
  twice in the prototypes alone. Tree walking exists in `behaviour.py`, `kitapp.py` and
  `apps/canvas/test/worker.py`. Clients of the inspect socket exist in `kitapp.py`,
  `tests/tools/a11y-dump.py`, `tests/bench/switch.py`, `apps/canvas/dev/open-appkit-ref`,
  `apps/canvas/dev/guest-display.py`, and in JavaScript in `packages/canvas/node/control`.
- **Imports by `sys.path`.** Every Python check inserts hand-written relative paths. Four files
  import `components/test/behaviour.py` as a library; conformance imports
  `tests/bench/lists.py`; `tests/bench/switch_load.py` imports `tests/conformance/run.py`.
- **Fixtures in the wrong place.** `tests/bench/threads/` and `tests/bench/onepass/` are the
  fixture apps of conformance groups `busy`, `no-async-load`, `one-pass` and `list-place` and of
  `apps/canvas/test/worker.py`, not benchmarks. `packages/canvas/test/*.canvas.txt` are used
  only by conformance, not by the canvas package's tests. `run.py` holds three more fixture apps
  as inline strings. `tests/lib` holds three whole check groups (`first_frame.py`,
  `scroll_bar.py`, `mac_list.py`) that `run.py` delegates to.
- **Disagreeing defaults.** `kitapp.SESSION` and `tests/lib/input.sh` default the session state
  to one folder, `session.sh` to another; it works because every runner evaluates the exported
  `SESS_STATE`.
- **Output in three places.** `tests/results/`, `tests/run/`, and `build/style-conformance`
  under `kit/` (`tests/style-conformance/run.sh`), against the project rule that outputs go to
  the repository's `build/`.

### 2.6 One environment, set up three times (medium)

| Concern | Mac (`apps/canvas/dev/mac-env.sh`, `build-mac`) | Linux VM (`apps/canvas/dev/guest-build.sh`, `lib.sh`) | Build machines (`tests/lib`) | CI and the remote machine (`tests/ci`) |
| --- | --- | --- | --- | --- |
| npm | `npm ci` when the lock's hash changes | the same logic, written again | by hand | `npm ci` every job |
| fonts | `fetch.sh` when missing | written again | by hand | every job |
| native module | `build-addon.sh`, or its own copy for `KIT_RUNE_PATCH` | `build-addon.sh`, 6 jobs | by hand | `build-addon.sh` |
| `CARGO_BUILD_JOBS` | 4 | 6 | 3 | 4 |
| state and logs | under the repository's `build/` | under `build/` on the host, a home folder in the guest | `kit/tests/{run,results}` | `build/ci-logs` |

The Mac environment (`mac-env.sh`, `build-mac`) is generic for any kit app but lives in the
canvas's `dev/`: `apps/tasks/dev/open-mac` and `tests/bench/lists_mac.sh` source it from there.
`apps/tasks/dev/{open,open-mac,stop,stop-mac}` are a generic "open a built bundle with an inspect
socket" launcher. `apps/canvas/dev/open-appkit-ref` is a scrolling reference tool, not part of
the canvas. `apps/canvas/dev/lib.sh` sources a script outside `kit/` (the VM's, under
`desktop/`). The shared build lock named in `AGENTS.md` is used by no script in `kit/`; it is a
convention only.

### 2.7 Files too large to hold in one's head (medium)

Each already has internal sections; a split follows them and changes nothing else.

| File | Lines | Split by responsibility | Under a branch in flight |
| --- | --- | --- | --- |
| `tests/conformance/run.py` | 1,898 | `report.py` (output helpers, into `tests/lib`); one module per area: demo (inspect, accessibility, functional, screens, single), canvas (canvas, clean-install, canvas-control, switch, assistive, redraw, fixture-switch, sidebar, scroll-record), motion, lists and threads (lists, busy, no-async-load, one-pass, list-place), scrolling (scroll-replay and the delegates), first frame; inline fixture apps into files; a registry that carries each group's check prefix | `kit/t080b` |
| `crates/style-resolve/src/lib.rs` | 1,133 | `utility()` alone is 440 lines and `resolve()` 240: modules for variants, spacing and sizing, color, typography, borders and radii, shadows, motion (bezier to spring), and the resolver | no |
| `packages/components/test/behaviour.py` | 1,068 | The shared library (input, tree, assertions) into `tests/lib`; then the parts `main`, `menus24`, `desktop`, `tables` into one file each | adjacent to `kit/t119` (the prototypes' file imports it) |
| `packages/style/src/resolve.mjs` | 1,001 | variants, CSS values, color, motion, the property table (`PROPS`, 270 lines), the resolver; and `tiwi-transform.mjs`'s AST helpers shared with `transform.mjs` | no |
| `packages/canvas/node/control/server.mjs` | 992 | hot updates and build errors; the stage and sway control; pictures; measuring; comparing; adjusting and source maps; entries and health; motion sampling; and a thin server with the operation table | no |
| `crates/core/src/style.rs` | 794 | value types (`Color`, `Length`, `Edge`, `Insets`, `Shadow`, the enums), `Style` and its merge, inheritance (`Env`, `Inherited`, `TextStyle`) | no |
| `crates/backend-rune/src/view.rs` | 770 | `build_inner` is one 460-line function over element kinds: one module per kind (view, text, input, scroll and lists, surface, icon) plus the shared parts (motion keys, roles, keys) | event path, `kit/t119` |
| `apps/prototypes/test/behaviour.py`, `apps/tasks/test/behaviour.py` | 730, 682 | Per app area, after the shared library exists | `kit/t119` touches the first |
| `packages/react/src/reconciler.ts` | 668 | `wire.ts` (props to wire, sharing, diff), `events.ts` (one table of prop, bit and event, and `dispatch`), `trace.ts`, `host-config.ts`, and the public API | `kit/t119` |
| `packages/components/src/menus.tsx` | 535 | the shared menu list (typeahead, submenu timing and the pointer triangle), `Menu`, `ContextMenu`, `Select` | no |
| `packages/icons/src/index.ts` | 2,582 | Generated: leave it | |

### 2.8 The same thing done twice (medium)

- **Two style resolvers, by design.** Spec 13 section 7 and D57 and D65: TypeScript asks
  Tailwind's own engine for each class's CSS and maps it with a table; Rust cannot run that engine
  in a procedural macro, so it maps the utility families itself. What keeps them in step: the
  shared theme (`design/theme.css`) and utilities (`packages/style/utilities.css`), which the
  Rust crate includes at compile time; and `tests/style-conformance`, which is not in CI (2.1).
  A third reader of `design/theme.css` exists: `crates/core/src/theme.rs` has its own small
  parser for the caret and scroll-bar tokens. That is reasonable (the core cannot depend on the
  resolver), but the same file also hard-codes the window background, the default text color and
  the border color, which are not in `design/theme.css` and whose comment says the design tokens
  "will replace them". Changing those would change pictures; leave them and record the question.
- **Formatting helpers in the apps.** A clock and month names in
  `apps/prototypes/files/format.ts`, `apps/prototypes/messages/format.ts`,
  `apps/tasks/src/format.ts` and `packages/components/src/Table.canvas.tsx`; days-ago arithmetic
  twice; `containsPattern` (escaping SQL `LIKE`) in Files and Tasks, and Messages imports Files'
  copy. They belong in one place; where depends on the localization design (Q86), so the cheap
  step is a shared module in `live-query` for the SQL helper and a note for the rest.
- **Typeahead three times** in `menus.tsx`, `Sidebar.tsx` and `selectable.ts`/`selection.ts`;
  **the controlled-value hook** in `toggles.tsx`, used by toggles and the slider, while
  `fields.tsx`, `menus.tsx` and `selectable.ts` each write their own.
- **A layout set in the demo.** `apps/demo/src/ui.tsx` re-implements `Row`, `Column`, `Button`
  and a field with older tokens. It is the demo's own "outside developer" code and drives
  conformance pictures; leave it.
- **The task-file format** is parsed in Python (`tools/task`) and in TypeScript
  (`apps/tasks/src/parse.ts`, `choice.ts`). Two languages need two parsers; what is missing is a
  shared fixture both are tested on (the Tasks app's tests do run the Python tool).
- **The inspect client** in Python (`tests/lib/kitapp.py`) and JavaScript
  (`packages/canvas/node/control/inspect-client.mjs`): two languages, acceptable; the five other
  inline Python clients are not.

### 2.9 Dead code and leftovers of decided experiments (medium-low)

| Item | Where | State | Proposed |
| --- | --- | --- | --- |
| `cn.ts` | `apps/demo/src/cn.ts` | Imported by nothing; the only reason for the root `clsx` dependency | Delete; drop `clsx` (changes the lock file) |
| Thread model `single` | `launch.mjs`, `cli.mjs --single`, `node-host` `run_on_thread`, a patch carried on the fork, `--only single` | "Kept for comparison" since D76 | Coordinator's call: retiring it also retires a patch on the fork |
| Thread model `interface` | same files, `here.rs` | A decided per-app option (D76) | Keep |
| `KIT_VLIST_AHEAD=fixed` | `packages/react/src/VirtualList.tsx:28` | "The proof's fixed overscan, kept for comparison" | Remove, if the coordinator agrees |
| `GlideLaunch` and the `launch` request | `crates/core/src/backend.rs`, `protocol.rs` | T080 is choosing; `kit/t080b` changes the default | Leave to T080 |
| Scale candidates A and C | `packages/components/src/scale.ts`, the canvas comparison | B chosen 2026-12-16; A and C kept "while the choice may still change" | Owner's call |
| `icon-fit.ts`, `icon-fit-cases.ts` | `packages/components/src` | "Nothing here is in use by a control" (T041) | Move beside the entry that uses them, out of the library's source |
| Measurement entries | `Perf`, `Contrast`, `Shadows`, `Scale`, `IconsAt1x` `.canvas.tsx` in `packages/components/src` | Review aids, not components | Leave in place (moving an entry file renames its pictures; 4.3) |
| Benches of decided questions | `tests/bench/{lists_smoke,lists_shots,typing_frames,switch_load,mem_baseline,block_control}.py`, `switch_load.sh`, `scrollref/`, `appkit/{symbols.swift,gestures.py,gplay.swift}` | Two say "development aid"; the rest answer closed questions and are named only in docs | Delete, keeping their numbers in the docs that cite them (git keeps the code); `window_drag.py` waits for T115 |
| Unused exports | `onDoublePress`, `onHoverIn`, `onHoverOut`, hidden aliases `onSubmitEditing` and `accessibilityLabel`, untyped `checked`, `expanded`, `selected`, `invalid` on host elements; component constants used only in their own file | | Section 3 |
| `apps/web-demo` | not an npm workspace, not type-checked, not run | the web view's only user | Add it to the workspaces and the type check |
| `crates/kit` | a one-line README, not a crate | | Leave; it marks where the Rust interface goes |
| `fixture-module.mjs:4` | names a test that does not exist | | Fix the comment |

### 2.10 Names that disagree (medium-low)

Across Rust, the protocol, TSX and the docs (section 3 proposes changes):

| Idea | Names in use |
| --- | --- |
| The list whose rows React renders | "virtual list", "virtualised list", "React list" (D81), `vlist`, `Kind::VList`, `VirtualList` |
| A double press | `dpress`, `Event::DoublePress`, `onDoublePress`, and `count: 2` on `press` and `row` |
| `range` | the slider's value prop, and the list's visible-rows event (`onRange`); the slider's event is `adjust` |
| Keys | `key` (window) and `keydown` (node) events; `KeyPress` and `KeyDownEvent`, the same shape |
| A row's estimated height | `estimate` (element, core), `rowHeight` (components) |
| Forced states | `forceState` (React), `force` (wire), `Forced` and `ForcedStates` (core; one has `hover`, the TypeScript type has `open`) |
| The scroll bar off | `scrollBar={false}` (React), `no_scroll_bar` (wire) |
| `scroll` | a host request that reads an offset, and an inspect operation that moves it |
| Spelling | code is American as the rule asks, but a canvas entry exports `SliderBehaviour`; check files are `behaviour.*` (not developer-facing) |

### 2.11 Docs: records, proposals and references mixed (low-medium)

The fifteen documents in `docs/` mix four kinds: references of current code (`protocol.md`,
`backend.md`, `lists.md`, `overlays.md`, `threads.md`, `web-view.md`, `canvas-control.md`), how-tos
(`ci.md`, `remote.md`), dated records of measurements (`macos-scrolling-values.md`, `caret.md`,
`icons-at-1x.md`, `accessibility-cost.md`, and the history halves of `scrolling.md` and
`threads.md`), and a proposal (`localization-proposal.md`). The scrolling formulas are written in
five places (`scrolling.md`, `backend.md`, `macos-scrolling-values.md`, the patch notes,
`design/README.md`); the inspect operations in six (`backend.md`, `lists.md`, `protocol.md`,
`review.rs`'s own table, `canvas-control.md`, the canvas README and AGENTS); the list protocol is
split between `protocol.md` and `lists.md`. There is no index.

### 2.12 The workflow runs when nothing it checks changed (low per run, paid often)

`.github/workflows/kit.yml` triggers on `kit/**`, `tools/**` and itself. A docs-only commit under
`kit/` starts 16 jobs unless the author remembers `[skip ci]`, and so does any change to
`tools/proof/` (OS work). Only `tools/task` concerns kit (the Tasks app runs it). Exclusions must
spare test fixtures written in Markdown (`apps/tasks/fixture/*.md`).

### 2.13 Small placements (low)

- `ToolbarGroup` is defined in `Button.tsx` and exported beside `Toolbar` from `Toolbar.tsx`.
- `currentPlatform` and the `Platform` type are exported from `Shortcut.tsx`; platform detection
  is the runtime seam's business.
- `fonts.mjs` in `packages/react/node` mixes the launcher's default fonts with test helpers
  (`requireFonts`, `describeFonts`).
- `apps/demo/src/probe.ts` is a measurement socket for the benches inside app source.
- `design/cursors/` has scripts and, on `kit/t101`, its own npm package (`tools/package.json`)
  outside the workspace; leave it until that branch lands.

## 3. Interfaces

Each proposal says what it would break and which record or spec it touches. None is made without
the coordinator's decision; those marked "owner" touch a decision or a look.

| # | Proposal | Why | What it breaks | Records and specs |
| --- | --- | --- | --- | --- |
| I1 | **One double press.** Drop the `dpress` event, the `DOUBLE_PRESS` bit and `onDoublePress`; a double press is `onPress` with `count === 2` (already sent on `press` and `row`) | Two ways to say one thing; nothing outside the renderer uses `onDoublePress` | The backend's emission, the reconciler's dispatch, any check that counts `dpress` (to search before deciding), `protocol.md` | Spec 13 section 8 lists "a press's place in a run of quick presses" as the primitive; no record names `dpress`. Event path: after `kit/t119` |
| I2 | **No untyped aliases.** Remove `accessibilityLabel`, `onSubmitEditing`, and the untyped `checked`, `expanded`, `selected`, `invalid` handling on host elements, or type them | Accepted but invisible to TypeScript; none is used | Nothing found in the tree | None |
| I3 | **One event per hover and per text change.** Keep `onHoverChange(bool)` and `onChangeText(string)`; drop `onHoverIn`, `onHoverOut` and the DOM-like `onChange(event)` on `input` | Three and two props per event in two styles (React Native, DOM) | Search shows no use of `onHoverIn` or `onHoverOut`; `onChange` on `input` needs a search of components and apps | Spec 13 section 4 lists "React DOM-like event semantics where developers expect them" as a gap: the owner may prefer the DOM form. Owner or coordinator |
| I4 | **`range` means one thing.** Rename the list event to `visible` (`onVisibleRange`), keeping `range` for range controls | The slider's value and the list's visible rows share a name | The reconciler, `VirtualList`, the backend's event name, `protocol.md`, `lists.md` | D81 names the lists, not the event |
| I5 | **One key event type.** `KeyPress` and `KeyDownEvent` become one `KeyEvent`; the protocol's `key` becomes `windowkey` or stays with a doc line | Same shape, two names | Type names only; the protocol rename touches the event path | None |
| I6 | **Lists' names.** Docs say "virtual list" and "template list" everywhere; `estimate` becomes `rowHeight` on the elements to match the components; the `vlist` and `tlist` tags stay but are documented as internal to `VirtualList` and `TemplateList` | Three names for the first list; two for one prop | `estimate` on the wire and in the core if renamed there too; docs | D81 calls the first "the React list"; the docs would follow D81 or the coordinator records the name |
| I7 | **Component value conventions.** Single value: `value`, `defaultValue`, `onChange(value)` (already so for toggles as `checked`, select, radio, segmented, slider, text). Collections: `selected`, `defaultSelected`, `onSelectionChange(keys)`; the sidebar's `onSelect(id)` becomes `onSelectionChange` with one key. One `useControlled` hook in a `hooks.ts`, used by every component | Six names for "changed"; four components write their own controlled logic | Prototypes (Files uses the sidebar), the Tasks app, canvas entries, `packages/components/README.md`. Behaviour checks drive by `testID` and input, so they should not change (to confirm per component) | None; D63 governs behavior, not prop names |
| I8 | **Open state.** `open`, `defaultOpen`, `onOpenChange` on `Menu`, `Select`, `Tooltip`, `Popover`, `Dialog`; previews set `open` through `forceState` inside `<Preview>` rather than a `defaultOpen` that also works outside previews | No component can be opened by the app today; preview props have seven spellings (`forceState`, `forceOptionState`, `defaultOpen`, `defaultSubmenu`, `defaultAt`, `showGlyphs`, `revealChevrons`, `chromePreview`) | Canvas entries that use `defaultOpen` (their pictures must not change), components' tests, the prototypes | D70 (a frame never shows a state the app does not have) argues for a controlled `open`. Coordinator |
| I9 | **One word for danger.** `destructive` (the macOS term) for `Menu` entries, `Dialog`, `IconButton` (today `danger`) and `Text`'s tone | Three words | Prototypes, entries | D63 (macOS vocabulary) |
| I10 | **Item shapes.** Options that are values: `{value, label}` (radio, segmented, select, menu entries); records that are rows: `{id, label}`, so `List`'s `title` becomes `label`; `Table` keeps `rowKey()` and gains `isDisabled` as `disabled(row)` or keeps it, documented | `title` and `label`, `id` and `value` mixed | The Files and Messages prototypes, the Tasks app | None |
| I11 | **Sizes follow the toolbar everywhere.** `Switch`, `Checkbox`, `RadioGroup`, `TextArea` and `Slider` take their default size from `useControlSize` like the others | Inside a toolbar some controls shrink and some do not | Possibly pictures of toolbars that hold these controls (to check: if none does, no picture changes) | D62 (the look) if a picture changes: owner |
| I12 | **Diagnostics apart from the app interface.** Move `stats`, `notifyOnNextCommit`, `recordInputs`, `InputTiming`, `heapBytes`, `runtimeName` and the raw `request` to `@rouge-kit/react/diagnostics`; keep `native` (focus, scroll, show) as the app's escape hatch, perhaps renamed `imperative` | An app developer sees measurement hooks next to `render` | The canvas, the demo's bench screen, `components/test/perf`, benches | None |
| I13 | **No wire names in public types.** `Binding` (`p`, `src`, `i`, `o`), `Glyph` (`v`, `o`, `f`) and the raw style keys components pass in `style` (`pl`, `pr`, `ml`, `abs`) get names by meaning; the reconciler maps them | The public types show the wire format, and `pl`/`pr` are physical sides | Components using `style={{pl: ...}}` (`fields.tsx`, `Slider.tsx`) | D75 and Q86 (start and end, not left and right): the side names should follow Q86's answer |
| I14 | **The Rust interface matches the TypeScript one.** `tiwi!` accepts `icon` like `tiwi.icon`; its `defaults:` is fine as Rust's form of `$defaultVariants` but the README should say so; on the wire `no_scroll_bar` becomes `scroll_bar: false`, `autofocus` becomes `auto_focus`, and `key` (the template list's key field) is declared in `Props` instead of read raw | Spec 13 section 5: "the same names as the React interface" | `kit-macros` tests; the wire names touch the core and the backend | D64, D65 |
| I15 | **The inspect interface, one list and no clashes.** One document (`docs/inspect.md`) for every operation (base, review, and a link to the canvas layer); `review.rs` points to it instead of keeping a table; the host `scroll` request (read) and the inspect `scroll` (move) get different names; `act` stops accepting `click` as a synonym of `press` once no tool sends it; `launch` goes when T080 ends | Six partial lists; one name for two operations | Test tools and the canvas client if names change | Spec 13 section 2 ("an inspect protocol of ours") |
| I16 | **A framework variable for the painter** (`KIT_PAINTER`, with `KIT_OPEN_INACTIVE` and `KIT_FRAME_LOG`), mapped in the backend (2.3) | The standing rule | Every script that sets `RUNE_*`; the owner's habits if they set it by hand (the dev scripts do it for them) | Spec 13 section 2 |
| I17 | **The backend trait carries the script hooks** (2.3) | `node-host` names the backend in one place, as `docs/backend.md` says | None outside `node-host` and `backend-rune` | Event path: after `kit/t119` |

Not proposed: renaming crates, the npm scope or the `kit-*` commands. The framework's name is
open (Q79); every place that carries the working name changes once, with the rename.

## 4. The plan, in stages

### 4.1 How every stage is proven

Each stage is a branch `kit/t123-<n>` that runs the full workflow. It is accepted when, against
`main`'s last green run: the pictures are the same (`kit/tests/tools/ci pictures`, compared file
by file, names included); the counts of PASS lines per job are the same, and any check added,
removed or renamed is listed in the stage's log with its reason; the macOS job compiles. Moves
are `git mv` in a commit of their own, and the edits that follow a move (paths, imports) are a
second commit. A stage that touches no code (docs only) carries `[skip ci]` until stage 1's path
filter makes that unnecessary.

Two traps to remember:

- **Canvas entries are grouped by their folder** (`packages/canvas/node/discover.mjs`), and a
  picture's file name is its group and title (`snapshot.mjs`). Moving a `*.canvas.tsx` file
  renames its pictures unless the entry sets `group` explicitly. The plan moves no entry file.
- **`tests/tools/remote` reads `kit/tests/ci/setup-fedora.sh` at the branch's own commit**
  (`git show "$sha:..."`), so moving `tests/ci` breaks `remote suite` for every branch made
  before the move. The plan does not move `tests/ci`.

### 4.2 The stages

Ordered so that the cheapest and most valuable land first, and anything under `kit/t080b`
(scrolling, `core/backend.rs`, `core/protocol.rs`, `backend-rune/platform.rs`, `run.py`,
`tests/lib/mac_list.py`, `scrolling.md`, `backend.md`, `macos-scrolling-values.md`, the canvas
README), `kit/t119` (`reconciler.ts`, `protocol.md`, `apps/prototypes/test/behaviour.py`) or
`kit/t101` (`design/cursors`) comes after those branches land.

**Stage 1. Run what is never run; run nothing for docs.** (Workflow and CI scripts.)
- Add `tests/style-conformance/run.sh` (with `KIT_TS_COMPONENTS` set) to the `unit` job,
  `cap-centring.mjs` and (if a resvg binary is cheap to fetch) `icons-vs-resvg.mjs` to
  `pictures`, and `python3 tools/task_test.py` to `unit`.
- Fix `perf.sh`'s scale argument, `run.sh`'s usage line, `docs/remote.md`'s invalid example
  (`behaviour.sh menu`), and the comment in `apps/tasks/test/fixture-module.mjs`.
- Narrow the trigger to `kit/**`, `tools/task*` and the workflow, with exclusions for
  `kit/docs/**`, `kit/design/**/*.md`, `kit/**/README.md` and `kit/apps/canvas/AGENTS.md`
  (never `kit/apps/tasks/fixture/**`).
- Outside `kit/`: `.github/workflows/kit.yml`; `kit/docs/ci.md` describes the new stages.
- Proof: the run shows the new checks passing, by name; every existing count unchanged; a
  follow-up docs-only push starts no run. Risk: low; the new checks may fail on first run (then
  that is a finding, reported, and the stage waits for the coordinator).

**Stage 2. Entry points and docs not under a branch in flight.** (Docs only.)
- Rewrite `kit/README.md` as an entry point: what kit is, the layer diagram, the layout table as
  in 1.2, how checks run (the workflow, the remote machine, the build machines under the lock),
  the threading default, platform status, the decisions that bind the code, and the standing rule
  (4.4).
- Add `kit/docs/README.md`, an index under four headings: reference, how-to, records, proposals.
- `git mv` the records and the proposal into `kit/docs/records/` and `kit/docs/proposals/`:
  `caret.md`, `icons-at-1x.md`, `accessibility-cost.md`, `localization-proposal.md` (not
  `macos-scrolling-values.md` or `scrolling.md` yet: `kit/t080b` edits them). Fix links to them.
- Fix `packages/components/README.md` (all components, all tests), `patches/rune/README.md`
  (nine lines; list `proposed/`), `design/README.md` ("unresolved" items now decided;
  `icons/`), `design/icons/README.md` (D68), `design/inventory.md` (a "built" column).
  Leave `design/cursors.md` to `kit/t101`.
- Add `kit/docs/environment.md`: every `KIT_*` variable by group (app, platform, debug, test,
  canvas, CI).
- Outside `kit/`: links from `specs/13-app-framework.md`, `AGENTS.md` and `decisions/` to moved
  docs (the docs being moved are linked from specs? to check with a search at the time; specs are
  the coordinator's, so a stage proposes those link edits and the coordinator makes them).
- Proof: docs only; a link check by search. Risk: low.

**Stage 3. Dead code and decided leftovers.**
- Delete `apps/demo/src/cn.ts` and the root `clsx` dependency (lock file changes; `npm ci` in
  every job proves it).
- Delete the benches of decided questions listed in 2.9, after the coordinator confirms the list;
  edit the docs that name them to keep the numbers and drop the command.
- Move `icon-fit.ts` and `icon-fit-cases.ts` out of `packages/components/src` (to
  `packages/components/test/` beside `icons-at-1x.ts`, which already tests them); the
  `IconsAt1x` entry imports them from there.
- Add `apps/web-demo` to the npm workspaces and `tsconfig.json`; its scripts use `kit-react`.
  The type check may surface errors there; fixing them is part of the stage.
- Remove `KIT_VLIST_AHEAD=fixed`, the scale candidates and the `single` thread model only if the
  coordinator (or the owner, for the scale) decides so; each is its own commit.
- Proof: workflow; pictures unchanged (no entry moves; `IconsAt1x` keeps its file). Risk: low.

**Stage 4. Package boundaries in TypeScript.**
- New package `packages/cli` (`@rouge-kit/cli`): `git mv packages/react/node/*` there, keeping
  the command name `kit-react` (apps' scripts do not change). It depends on `react` and `style`;
  `react` then depends on no package of ours, and the cycle is gone. `fonts.mjs` is split: the
  launcher's default fonts stay; `requireFonts` and `describeFonts` are exported from a subpath
  (`@rouge-kit/cli/fonts`) that the canvas and the tests import by name.
- New package `packages/inspect` (`@rouge-kit/inspect`): the inspect client, `png.mjs`,
  `image.mjs` and the headless `session.mjs` from `packages/canvas/node/control`; the canvas,
  conformance, the benches and the components' tests import it by name.
- Declare what is used: `live-query` depends on `@rouge-kit/react`; `style`'s type import of
  `react` becomes a declared dependency (types only).
- Outside `kit/`: `tsconfig.json`, `package.json` workspaces, `package-lock.json`;
  `docs/canvas-control.md` and the canvas README name the new paths; spec 13 section 11
  (proposed to the coordinator).
- Proof: workflow (the clean-install check in conformance is the one that would catch a missing
  dependency); pictures unchanged. Risk: medium (module resolution); the launcher is on every
  app's start path, so every job exercises it.

**Stage 5. One developer environment.**
- `git mv apps/canvas/dev/{mac-env.sh,build-mac}` to `kit/dev/mac/` and the generic launcher of
  `apps/tasks/dev/{open,open-mac,stop,stop-mac}` to `kit/dev/` (`open-app`, `stop-app`, with
  the Mac variants), leaving thin `apps/canvas/dev/open*` and `apps/tasks/dev/open*` that call
  them, so the commands the owner types do not change.
- One `kit/dev/prepare` (npm when the lock changed, fonts when missing, the native module when
  stale) used by `build-mac`, `guest-build.sh` and the CI `setup` stage.
- `open-appkit-ref` and `tests/bench/appkit/akref.swift` move together later, with the scrolling
  stage.
- Outside `kit/`: the workflow's comment on `build-mac`; `docs/ci.md`; the canvas README; the
  record that mentions `build-mac` (`decisions/` are history; leave them).
- Proof: workflow (the CI `setup` stage runs the new `prepare`); a Mac run of the canvas by the
  coordinator (the Mac path is not exercised in CI beyond the compile). Risk: medium for the Mac
  path.

**Stage 6. Test fixtures and shared test helpers (not under branches in flight).**
- `packages/canvas/test/{control,broken}.canvas.txt` to `tests/conformance/fixtures/`.
- `tests/lib/report.py`: `check`, KNOWN, FIXED, UNJUDGED, REPORT, used by the components'
  `behaviour.py`, both `settled.py` (merged into one `tests/lib/settled.py`), and later `run.py`.
- A shared `check()` in `packages/components/test/picture.mjs` for the five picture scripts.
- One `SESS_STATE` default in `kitapp.py`, `input.sh` and `session.sh`.
- Results of `tests/style-conformance` under `tests/results/` like the others (or all of them
  under the repository's `build/`, if the coordinator prefers the project rule).
- Proof: workflow; same counts and names. Risk: low to medium (Python import paths).

**Stage 7. Split the large files not under branches in flight.**
In this order, one file per commit, each a pure move of code into modules with no edit inside a
function: `crates/style-resolve/src/lib.rs`, `crates/core/src/style.rs`,
`packages/style/src/resolve.mjs` and `tiwi-transform.mjs`, `packages/canvas/node/control/server.mjs`,
`packages/components/src/menus.tsx` (with the typeahead and `useControlled` shared, which is an
edit: separate commit).
- Proof: workflow; `cargo test` and `npm test` counts; pictures. Risk: low (mechanical), medium
  for `menus.tsx` (behavior lives there; the `menus24` behaviour part covers it).

**Stage 8. After `kit/t080b` lands: scrolling and conformance.**
- Split `tests/conformance/run.py` by area; move `tests/lib/{first_frame,scroll_bar,mac_list}.py`
  into `tests/conformance/`; move the shared lists code out of `tests/bench/lists.py` into
  `tests/lib/lists.py`; move `tests/bench/{threads,onepass}/` into
  `tests/conformance/fixtures/` and the inline fixture apps into files.
- Align check names with group ids (a rename of check names: listed one by one in the log, since
  `docs/ci.md` names `canvas.sidebar-scroll`).
- Move `scroll_fixture.py`, `scroll_native_flicks.py`, `scroll_analyze.py` next to the data they
  make (`tests/data/scroll/`) and `open-appkit-ref` with `akref.swift` into
  `kit/dev/scroll-ref/`.
- Move `macos-scrolling-values.md` to `docs/records/`; make `scrolling.md` the one home of the
  formulas and link to it from `backend.md`, `design/README.md` and the patch notes.
- `KIT_PAINTER` and its siblings (I16), if decided.
- Proof: workflow; conformance counts per group equal, with the renamed names mapped. Risk:
  medium (the largest test file).

**Stage 9. After `kit/t119` lands: the event path.**
- Split `packages/react/src/reconciler.ts`; one table of prop, bit and event.
- Split `crates/backend-rune/src/view.rs` by element kind.
- Move the shared input and tree helpers out of the components' `behaviour.py` into `tests/lib`,
  and split the three large `behaviour.py` files by area.
- The backend trait's script hooks (I17).
- Fix `docs/protocol.md` (complete, as listed in 2.2) and `docs/backend.md` (threading default,
  the inspect table moved to a new `docs/inspect.md`), and `node-host`'s module comment.
- Proof: workflow; behaviour and conformance counts equal. Risk: medium (every event goes through
  these files).

**Stage 10. Interface changes, one per stage, as decided.**
Each decided item of section 3 is its own branch, with its spec edit made by the coordinator.
Order by what it breaks least: I2, I5, I12, I15, I14, I6, I4, I1, I3, I9, I10, I7, I8, I11, I13.

Optional, after stage 8: a check registry (`tests/checks.toml`) from which the behaviour parts,
the standalone parts, the shard guard and the workflow matrix are read, with each part's command,
needs and check prefix. It ends the "three places" problem of 2.1 but touches the shard table
that other CI work edits; worth it only if checks keep being added at today's pace.

### 4.3 What to leave alone, and why

- **`tests/ci`, `tests/tools/ci`, `tests/tools/remote`.** Named in `AGENTS.md`, the workflow,
  `docs/ci.md` and `docs/remote.md`, used by every agent daily, and `remote` reads
  `tests/ci/setup-fedora.sh` at each branch's own commit. Moving them would break every open
  branch's remote runs for a cosmetic gain. The rule (4.4) makes `tests/tools` "tools for running
  checks", which is what they are.
- **The owner's commands**: `apps/canvas/dev/open`, `open-mac`, `stop`, `stop-mac` and
  `apps/tasks/dev/open*` stay at their paths (stage 5 makes them thin).
- **Canvas entry files.** Their folder is their picture's name.
- **Crate names, the npm scope, `kit-*` commands, `KIT_*` variables, the `kit/` folder.** One
  rename, when Q79 is answered.
- **The two resolvers.** By design (D57, D65); what was missing is the check in CI.
- **Generated and vendored files** (1.4).
- **`design/cursors`** until `kit/t101` lands; then fold its npm tooling into the workspace or
  document why it stays apart.
- **The demo's own layout set** (`apps/demo/src/ui.tsx`): the demo stands for an outside
  developer's app and its pictures are conformance pictures.
- **The core's hard-coded default colors** (`crates/core/src/theme.rs`): replacing them with tokens
  changes pictures; it is a design question for the coordinator, not a move.
- **Python for the checks.** No rewrite into another language.
- **`apps/tasks` inside `kit/apps`.** It is the first real app on the framework and its checks run
  in the behaviour shards.
- **The interface-thread model.** D76 keeps it as an option.

### 4.4 The standing rule, for `kit/README.md`

> **Where things go**
>
> - **A crate** goes in `crates/<name>`, named `kit-<name>`. It depends only downward: the
>   interfaces a developer writes against, then the protocol and core (`kit-core`), then a
>   backend, then a host. Only `crates/backend-rune` names the renderer; a tool that must reach
>   the renderer lives under that crate (`examples/`).
> - **A package** goes in `packages/<name>`, named `@rouge-kit/<name>`, with every package it
>   imports declared in its `package.json`. Another package's internals are imported by name
>   through its `exports`, never by a relative path. Command-line tooling goes in `packages/cli`
>   (apps' commands) or the package whose command it is.
> - **A component** goes in `packages/components/src/<Name>.tsx` (or a file named for a family:
>   `menus.tsx`), exported from `src/index.ts` and listed in the package's README, with its
>   canvas entries in `<Name>.canvas.tsx` beside it. Shared hooks go in `src/hooks.ts`. Code that
>   only a canvas entry or a test uses does not go in `src/`.
> - **An app** goes in `apps/<name>`. Its own scripts go in `apps/<name>/dev`, and only if no
>   other app uses them; shared ones go in `kit/dev`.
> - **A unit test** goes in `<package or app>/test/*.test.mjs` (or the crate's `tests/`), run by
>   `npm test` or `cargo test`.
> - **A behaviour or picture check** of one package or app goes in its `test/`, as a named part
>   of that folder's runner, and in a CI shard (`tests/ci/behaviour-shards`). Its printed names
>   start with the part's name.
> - **A check of the framework as a whole** (the demo, the canvas, scrolling, threads) goes in
>   `tests/conformance/<area>.py`, with fixture apps in `tests/conformance/fixtures/`. Its printed
>   names start with the group's id.
> - **Shared test code** goes in `tests/lib/`; it holds no checks.
> - **Recorded data** read by checks goes in `tests/data/<check>/`, with the script that recorded
>   it beside it.
> - **A benchmark or a measurement** goes in `tests/bench/`; no check imports it. When its question
>   is decided, the numbers go in the doc or record that cites them and the bench is deleted.
> - **A tool for running checks** goes in `tests/tools/`; **a developer environment script**
>   (Mac, VM, build machines) goes in `kit/dev/`.
> - **A doc** goes in `docs/`: a reference of current code at the top, how-tos beside them,
>   dated records of measurements in `docs/records/`, proposals still open in `docs/proposals/`;
>   each is listed in `docs/README.md`. The design language goes in `design/`. A decision goes in
>   the repository's `decisions/` and its spec, not in kit.
> - **Outputs** (results, pictures, logs) go under the gitignored `build/`, never in a tracked
>   folder.
> - **Every check runs in the workflow**, or its file says in its first lines why it does not and
>   who runs it.

## 5. What I could not judge, and questions

What I could not verify, because nothing was built or run:

- Whether `tests/style-conformance/run.sh` passes on `main` today. The spec records 542 of 542
  lines agreeing on 2026-12-15; since then both resolvers changed. Stage 1 will tell.
- Whether `apps/web-demo` type-checks against today's `WebView` and style package.
- Whether removing `clsx` breaks anything outside what a search finds (the dev worker lists it as
  external; inferred harmless).
- Which pictures, if any, show a toggle or slider inside a toolbar (I11).
- Whether any check counts `dpress` events (I1).
- The cost in CI minutes of the docs-only runs that stage 1 removes (it would take a count of
  past runs through the API, which I did not spend).

Questions for the coordinator:

1. Stage 1 adds checks to the workflow, so the count of checks goes up. Is that in scope for
   T123, or a separate task?
2. Which decided experiments may go: the `single` thread model (and with it a patch on the fork),
   `KIT_VLIST_AHEAD=fixed`, the scale candidates A and C (owner), and the benches listed in 2.9?
3. Two new packages (`@rouge-kit/cli`, `@rouge-kit/inspect`) and a new top-level `kit/dev/`: yes,
   or a smaller fix (declared dependencies and package `exports` only)?
4. Which interface proposals (section 3) to take, and which go to the owner (I3, I8, I9, I11,
   I13 seem the owner's or touch D-records)?
5. The docs are written in British spelling in prose and American in names; the brief asked for
   American spelling in this document. Should new and rewritten docs in kit follow American
   spelling throughout?
6. Spec 13 section 11 and section 4 (the `image` element) need updating; I propose text in
   stage 2's report, and you change the spec.
7. Outputs: `tests/results` under `kit/` (as today, gitignored) or the repository's `build/` (as
   the owner's rule for the machine says)?
8. The core's default colors (2.8): keep, or record a question to replace them with tokens?
