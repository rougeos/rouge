# kit: the app framework

The framework that the desktop, the apps we ship and third-party apps are written in
(`specs/13-app-framework.md`). An app's interface is written in React and TSX, with Tailwind
classes compiled at build time into our own style properties; the React renderer sends each
commit as a batch of operations to a retained tree in Rust (the core); a backend draws that tree.
The only backend today draws with Rune, a Rust UI renderer pinned by commit on our own fork; it
can be replaced, so nothing a developer writes names it (D58; spec 13, section 2). A Rust
interface is designed (D64) and has started with its styling macro, `tiwi!`.

`kit` is a working name (Q79); the places that carry it are listed at the end of this page.

**Where to start.** Read spec 13 for what is decided. Then this page for the layout and the
commands; [`docs/README.md`](docs/README.md) for every document by kind; and, to look at or
adjust components, the canvas's guide for agents, [`apps/canvas/AGENTS.md`](apps/canvas/AGENTS.md).
Checks run on GitHub Actions ([`docs/ci.md`](docs/ci.md)), not on a laptop.

## Layers

```
  TSX app code                              Rust app code
  @rouge-kit/components, icons              (Rust components: not started)
  @rouge-kit/style (tiwi, classes)          kit-macros: tiwi!  (uses kit-style-resolve)
  @rouge-kit/live-query
  @rouge-kit/react (reconciler, elements)
  --------------------------------------------------------------------------------
  the protocol: batches of operations in, events out, requests (docs/protocol.md)
  --------------------------------------------------------------------------------
  kit-core: tree, props, style, motion, overlays, templates, surfaces, inspect
  --------------------------------------------------------------------------------
  kit-backend-rune (the only crate that names Rune)      kit-web <- kit-web-cef
  --------------------------------------------------------------------------------
  kit-node-host (the Node-API module)    @rouge-kit/cli (kit-react: run, dev, build)
```

Dependencies point down. A part may depend only on parts below it.

## Layout

| Path | What it is | Who writes against it |
| --- | --- | --- |
| `crates/core` | `kit-core`: the retained tree, the protocol's types and wire decoding, props, style properties, roles, motion, overlays, row templates, surfaces, theme defaults, the inspect interface and its review requests, the `Backend` trait, the file operations behind `packages/fs`. Names no renderer. | internal |
| `crates/autocorrect` | `kit-autocorrect`: the rule that corrects a typed word, its word lists (under their own licences, `data/NOTICE`) and their loader; names no renderer ([crates/autocorrect/README.md](crates/autocorrect/README.md)). | internal |
| `crates/intl` | `kit-intl`: messages in the user's language for Rust programs, system services included: MessageFormat 2, plurals, numbers, dates, lists, catalogs, the serialized message (T171; [crates/intl/README.md](crates/intl/README.md)). `crates/intl/data` makes the one file its formats are read from. Needs no other crate of ours. | developers (Rust) |
| `crates/backend-rune` | `kit-backend-rune`: draws the core's tree with Rune and turns Rune's input into the core's events; scrolling physics, rows, the busy state, surfaces ([docs/backend.md](docs/backend.md)). | internal |
| `crates/node-host` | `kit-node-host`: the Node-API module the launcher loads; the core and the backend behind the protocol's calls; the thread models ([docs/threads.md](docs/threads.md)); web views behind the `web` feature. `build-addon.sh` builds it. | internal |
| `crates/kit-macros` | `tiwi!`: components declared with Tailwind classes and typed variants, resolved when a Rust app is compiled. | developers (Rust) |
| `crates/style-resolve` | `kit-style-resolve`: the Rust resolver of Tailwind classes behind `tiwi!`, the twin of `packages/style`'s (spec 13, section 7). | internal |
| `crates/web`, `crates/web-cef` | `kit-web`: what the framework asks of a web engine, naming none; `kit-web-cef`: the stand-in engine, a program of its own (D69; [docs/web-view.md](docs/web-view.md)). A prototype. | internal |
| `crates/video` | `kit-video`: plays a video file into a surface with the system's GStreamer, loaded on first use; Linux only. An app uses it through `useVideo` and `<Video>` ([docs/video.md](docs/video.md)). | internal |
| `crates/kit` | Where the Rust interface's runtime will go (D64). Not started: a README only. | |
| `packages/react` | `@rouge-kit/react`: the reconciler, the intrinsic elements and their types, `VirtualList`, `TemplateList`, the runtime seam (`platform`) and the native module's path (`addon`). Depends on no package of ours. | developers |
| `packages/cli` | `@rouge-kit/cli`: the `kit-react` command: the launcher (start), dev mode (Vite and React Fast Refresh) and production bundles; the design language's fonts (`@rouge-kit/cli/fonts`), which the canvas and the checks use too. | developers (the command) |
| `packages/style` | `@rouge-kit/style`: Tiwi (vendored, patched) and our `tiwi` entry; the build-time class compiler with Vite, esbuild and Bun plugins; the run-time merge; `kit-style-lsp`, which flags classes we cannot draw ([its README](packages/style/README.md)). | developers |
| `packages/commands` | `@rouge-kit/commands`: commands declared once, the shortcut table and the one shortcut notation (`Mod`), scopes, handlers and the window's registry, menu trees ([docs/commands.md](docs/commands.md)). Depends on `packages/react`. | developers |
| `packages/components` | `@rouge-kit/components`: the component library, each component with its canvas entries beside it ([its README](packages/components/README.md)). | developers |
| `packages/icons` | `@rouge-kit/icons`: every Lucide icon at a pinned version with our filled twins and overrides, one export each (D68). `src/index.ts` and `manifest.json` are generated by `scripts/generate.mjs` from the drawings in `design/icons`. | developers |
| `packages/live-query` | `@rouge-kit/live-query`: live SQLite queries as React hooks. | developers |
| `packages/lock-look` | `@rouge-kit/lock-look`: the look of the lock screen and of the move from it into the desktop, for the lock program, the first-start setup and the prototypes. Private to the desktop. | us |
| `packages/intl` | `@rouge-kit/intl`: text written in English where it is shown, as messages that can be translated (D95, D217; [its README](packages/intl/README.md)). | developers |
| `packages/system` | `@rouge-kit/system`: system values as typed sources (the battery, the sound, what is playing, the person's folders, the apps that run) and calls to our own services ([its README](packages/system/README.md)). | developers |
| `packages/apps` | `@rouge-kit/apps`: the apps installed beside this one: opening a file in another app, starting one, opening Settings at a page ([its README](packages/apps/README.md)). | developers |
| `packages/fs` | `@rouge-kit/fs`: what Node's own calls cannot do safely with a person's files; today a rename and a move that never replace another item (D505) and an open that takes only a regular file ([its README](packages/fs/README.md)). The operations are `kit-core`'s (`crates/core/src/fs.rs` and `fs/`). | developers |
| `packages/pictures` | `@rouge-kit/pictures`: the pixels of a picture or a PDF page the app did not make, decoded by the base's confined helper ([its README](packages/pictures/README.md)). Depends on `packages/react` and `packages/fs`. | developers |
| `packages/web` | `@rouge-kit/web`: a web page as an element, and what it shows when the page stopped ([its README](packages/web/README.md)). Built on `packages/react` and `packages/components`. | developers |
| `packages/inspect` | `@rouge-kit/inspect`: for tools and checks, the client of an app's inspect socket ([docs/backend.md](docs/backend.md)) and PNG pictures read, written and compared (`/png`, `/image`). The canvas's control API is built on it. | internal (tools and checks) |
| `packages/canvas` | `@rouge-kit/canvas`: what entry files import (`entry`, `Variants`, fake data, knobs) and the `kit-canvas` command (the canvas with hot reload, snapshots, and the agents' control interface, [docs/canvas-control.md](docs/canvas-control.md)). | developers (entries) |
| `apps/canvas` | The canvas app (spec 13, section 8.1), its own entries, its checks, and `dev/`: opening it in the Linux VM (`dev/open`) or natively on the Mac (`dev/open-mac`). | |
| `apps/prototypes` | Prototypes of whole screens on fake data, reviewed in the canvas: Files, Messages, the desktop, materials. Files and Messages also start as windows of their own, for an image without the canvas: each folder has a `package.json` with its declaration and a `main.tsx` (in the folder, what its `build` script says, `../../../../node_modules/.bin/kit-react build …` since the folder is no workspace of its own, then `kit-react start --app apps/prototypes/files` with the `start` script's options; T304). | |
| `apps/template` | The template app that `kit-react create` copies: one window, one controller, canvas entries over a fixture and over fakes, a behaviour check ([docs/making-an-app.md](docs/making-an-app.md), T244). | |
| `desktop/apps/shell` | The desktop's one program (T809, D236): its parts side by side, started by the compositor. `desktop/apps/shell-menubar` is its first part, the menu bar. | |
| `desktop/apps/shell-painter` | A process with nothing on screen that paints the pieces of every window's frame for the compositor ([docs/painter.md](docs/painter.md)). | |
| `desktop/apps/shell-background` | The desktop's first piece, a background. The compositor draws the wallpaper itself since T810; this stays as the checks' example of a piece. | |
| `apps/dev-strip` | For the dev and TEST image: a strip with one button an app, until there is a launcher. | |
| `tools/tasks` | The task board app (`specs/14-task-board.md`) over the repository's `tasks/` folder; `dev/` opens it. | |
| `apps/demo` | The proof's demo app (basics, a SQLite task list, 10,000 rows, text, motion, a measurement screen); the conformance suite drives it. | |
| `apps/web-demo` | The web view's proof: a small browser. | |
| `system` | `kit-system`, the helper process behind `packages/system`: one Rust program, its stand-ins for the checks and their checks ([desktop/system/README.md](../desktop/system/README.md)). A Cargo workspace of its own. | internal |
| `tests` | `conformance/` (the framework as a whole, driven headless), `lib/` (the session, the app runner, the inspect client, input and frames, in Python and shell; a check's verdicts in `checks.py`, what a person does in `driving.py`, what the app shows in `reading.py`, our compositor and its pictures in `compositor.py` and `pixels.py`), `bench/` (measurements), `data/` (recorded gestures for the scrolling checks), `style-conformance/` (the two resolvers compared), `ci/` (the workflow's scripts and the behaviour shards), `tools/` (`ci` and `remote` for agents, `vinput`, `web-probe`, `a11y-dump.py`, `lock-check.mjs`). | |
| `docs` | Reference, how-to, records and proposals, indexed in [docs/README.md](docs/README.md). | |
| `design` | The design language: tokens (`theme.css`, read by both resolvers and the core), components, inventory, gaps; the icons' sources and research; the cursors' research ([design/README.md](design/README.md)). | |
| `patches/rune` | A note for each patch we carry on our fork of Rune, and how the fork is moved to a newer upstream. | |
| `fonts` | Inter and Commit Mono, committed in `fonts/files/` with their licences ([fonts/README.md](fonts/README.md)); the launcher uses them. | |

The Cargo workspace (`Cargo.toml`) holds the crates above plus `tests/tools/vinput` and
`tests/tools/web-probe`; the Yarn workspace (`package.json`) holds the packages and the apps but
`apps/template`, which is copied and not run in place. `system` is a Cargo workspace of its own.

## Process model

One Node process per app. The drawing loop runs on the main thread (macOS requires it) and the
app's JavaScript in a worker thread, so a busy script never stalls a frame or a scroll; each React
commit reaches the interface in one pass (D76, [docs/threads.md](docs/threads.md)). Running the
app's JavaScript on the interface thread instead is an option per app (`kit-react start
--interface`, `KIT_THREAD=interface`) that works on Linux and does not yet draw a real macOS
window's first frame. A third model, the single-context variant (`--single`, Linux only), is kept
for comparison.

## Platforms

- **Linux** is where apps are built, run and checked: the workflow, the remote machine and the
  build machines are Fedora 44.
- **macOS**: the native module builds (the workflow compiles it on every run), and the canvas and
  the Tasks app open natively on a Mac with our own behavior in the window
  (`apps/canvas/dev/open-mac`, `tools/tasks/dev/open-mac`; spec 13, section 8.1). The framework is
  not offered for macOS apps yet: what is missing is listed in spec 13, section 10. The
  sessions and vinput are Linux only; the checks that also run on macOS, in the workflow's macOS
  job, talk to the app through the inspect interface and post their input through the system. When a window is fully covered, macOS stops its display link and nothing
  is drawn: an automated check there keeps the window visible, or asks for a `snapshot`, which
  forces a frame.

## Set-up

Builds and checks run on Linux, in a machine or container of their own, never on the owner's
Mac: the workflow for full checks, the remote build machine for quick targeted ones
([docs/remote.md](docs/remote.md)), or a local Linux build machine through the shared lock
(`build/locks/heavy`, `AGENTS.md`). A Linux machine needs what `tests/ci/setup-fedora.sh`
installs, in short:

- Rust through rustup; `rust-toolchain.toml` pins the toolchain.
- Node 26.
- Build packages: `clang`, `libxkbcommon-devel`, `wayland-devel`, `fontconfig-devel`,
  `freetype-devel`, `openssl-devel`.
- For the checks: `sway`, `grim`, `wtype`, `at-spi2-core`, `mesa-vulkan-drivers`, `python3` with
  Pillow, the fonts the setup script lists.

When the checkout lives on another machine and the build machine sees it as a shared folder,
`tests/lib/sync.sh` copies the workspace (the repository's `package.json` and lock, `kit/` and
`apps/`) into the machine's own folder, where build output, `node_modules` and hot-reload edits
stay.

## Yarn

The JavaScript workspace is installed with Yarn 4 (D567), which the repository carries in
`.yarn/releases/`: nothing is installed on the machine, and corepack is not used. `tools/yarn` at
the root runs it, from any folder; `yarn` on this page stands for that (a Yarn already on `PATH`
hands over to the vendored one too). Its cache is the checkout's `build/yarn/`.

- `tools/yarn install` after a pull; `tools/yarn add <name>` in a package's folder writes the exact
  version. No `package.json` holds a range (`tests/tools/lock-check.mjs`, in `yarn test`).
- A script sees the commands of its own package's dependencies only: a package whose script runs
  `tsc` or `kit-react` names `typescript` or `@rouge-kit/cli` itself.
- The checks install with `tests/ci/yarn-install.sh`, which fails on any warning. A missing or
  unmet peer dependency is added where it is asked for, or given in `.yarnrc.yml`'s
  `packageExtensions`; never hidden with `logFilters`.
- No package's install script runs (`.yarnrc.yml` says which would, and why none needs to).
- Yarn takes no release younger than a day (`npmMinimalAgeGate`, left at its default), so that a
  poisoned release is found out before it reaches us. An error saying so is not turned off and no
  package is exempted: wait a day, or take the version before.
- **A new worktree** may take another's packages: `cp -cR` both `node_modules` and `build/yarn`,
  then `tools/yarn install --immutable`, which checks them against the lock and downloads nothing.

**Vite+** (`vp`, D567) is a dependency of the root, and `.node-version` there names the Node of a
dev machine, as in `web/`. Where Vite+ manages the machine's Node, `node` in the checkout is that
version (it downloads it once). Elsewhere nothing here needs Vite+ on the machine: `tools/yarn`
uses whatever `node` is on `PATH`. Scripts and checks are run as before; `vp check` and `vp test`
are not set up yet (T2702, T2703). The suites in CI and the image use the Node we ship
(`tests/ci/setup-fedora.sh`), which may be a patch release behind `.node-version`.

## Build

```sh
crates/node-host/build-addon.sh        # the native module: target/addon/kit_node_host.node
cargo build --release -p vinput        # the virtual pointer, for the checks
../tools/yarn install                  # the JavaScript workspace, at the repository's root
```

The renderer comes from our fork with the patches we carry (`patches/rune/README.md`).

## Run

Inside a Wayland session (a headless one: `eval "$(tests/lib/session.sh start 1)"`):

```sh
cd apps/demo
yarn build && yarn start               # the production bundle, dist/app.mjs
yarn dev                               # dev mode: Vite and React Fast Refresh
yarn kit-canvas                        # the canvas over kit/ (from kit/)
```

`DEMO_TAB` opens a tab of the demo (`basics`, `tasks`, `big`, `template`, `text`, `motion`,
`bench`) and `DEMO_DB` names its SQLite file. The framework's own variables (`KIT_INSPECT` for
the inspect interface, `KIT_ADDON` for the native module, `KIT_DEBUG` and the rest) are listed in
[docs/environment.md](docs/environment.md).

## Checks

Every push to a `kit/<name>` branch or to `main` runs the full checks on GitHub Actions, and
agents read the result with `tests/tools/ci` ([docs/ci.md](docs/ci.md)). The same commands run
anywhere the set-up above is in place, from `kit/`:

| What | Command | In the workflow |
| --- | --- | --- |
| Type check | `yarn run typecheck` | unit |
| Unit tests of the crates (no window) | `cargo test -p kit-core -p kit-style-resolve -p kit-macros -p kit-autocorrect -p kit-intl` | unit |
| Unit tests of every package and app, and the lock file's check | `yarn test` | unit |
| The two style resolvers agree (a class list, the design tokens, components); `wide`: every class Tailwind lists, as a report | `tests/style-conformance/run.sh` | unit |
| Behaviour on drawn frames, with real input: the components, the prototypes, the lists, the caret, blur | `packages/components/test/behaviour.sh` (`--list`, `--only PART,...`) | behaviour-1 to -4 (each part's shard in its file, `packages/components/test/parts/`) |
| The Tasks app; the app's thread behind a live window | `tools/tasks/test/behaviour.sh`; `apps/canvas/test/worker.sh` | behaviour shards |
| Pictures of every entry at scales 1 and 2, and the checks on them | `packages/components/test/snapshots.sh` (in a session) | pictures |
| The canvas restarts and switches | `apps/canvas/test/restart.sh`, `switches.sh` | pictures |
| Conformance: the demo and the canvas headless (inspect, accessibility, functional checks, screens, lists, threads, motion, scrolling, the canvas) | `tests/conformance/run.sh` (`--only GROUP,...`; the groups are listed at the end of `run.py`) | conformance |
| Benchmarks (start-up, memory, interaction, typing, hot reload, lists, threads) | `tests/bench/bench.sh`, `hmr.sh`, `lists.sh`; each one is in [tests/bench/README.md](tests/bench/README.md) | not run |

A check prints one line per result: `PASS`, `FAIL`, `KNOWN` (a known failure with its task),
`FIXED`, `UNJUDGED` (a timing on a machine too loaded to judge it: not a pass) or `REPORT` (a
measurement nobody judges). Results and pictures go to the gitignored `tests/results/` today;
they are to move under the repository's `build/`.

## Where things go

So that the layout does not drift, a new piece goes here:

- **A crate** in `crates/<name>`, named `kit-<name>`, depending only on crates below it in the
  layers. Only `crates/backend-rune` names the renderer; a tool that must reach the renderer's
  types lives in that crate (`examples/`).
- **A package** in `packages/<name>`, named `@rouge-kit/<name>`, with every package it imports
  declared in its `package.json`. Another package is imported by its name and its `exports`,
  never by a relative path into its folder. What runs an app from the command line (the
  launcher, dev mode, bundling) goes in `packages/cli`; `packages/react` stays the renderer alone.
  What a tool or a check uses to read a running app (the inspect socket, pictures) goes in
  `packages/inspect`.
- **A component** in `packages/components/src/<name>.tsx` (lower camel case, one component a file:
  `docs/component-style.md`), exported from `src/index.ts` and listed in the package's README, with its canvas
  entries in `<Name>.canvas.tsx` beside it. Code that only an entry or a check uses does not go in
  `src/`.
- **An app** in `apps/<name>`; scripts that only it uses in `apps/<name>/dev`.
- **A unit test** in the package's or app's `test/*.test.mjs`, or the crate's `tests/`; `yarn test`
  and `cargo test` find them.
- **A behaviour or picture check** of one package or app in its `test/`, as a named part of that
  folder's runner, placed in a shard; its printed names start with the part's name. A part of
  the components' runner is a file of its own in `packages/components/test/parts/`, which
  declares its name and shard ([docs/ci.md](docs/ci.md), "The behaviour shards").
- **A check of the framework as a whole** (the demo, the canvas, lists, threads, scrolling) in
  `tests/conformance`, as a group of `run.py`, with its fixture app in a file beside it.
- **Code shared by checks** in `tests/lib/`, which holds no checks of its own. A check that needs our
  compositor starts it with `tests/lib/compositor.py`'s `start`, which takes the screen's size, the
  renderer and further arguments, not with a command line of its own.
- **Recorded data** that checks read in `tests/data/<check>/`.
- **A benchmark or a measurement** in `tests/bench/`; no check imports from it.
- **A tool for running checks** in `tests/tools/`.
- **A document** in `docs/`, under its kind (reference, how-to, `records/`, `proposals/`), with a
  line in `docs/README.md`. The design language goes in `design/`. A decision goes in the
  repository's `decisions/` and its spec, not here.
- **Outputs** (results, pictures, logs) under a gitignored folder, never in a tracked one.
- **Every check runs in the workflow**, or its first lines say why it does not and who runs it.

## Decisions that bind this code

D57 and D65 (styling: Tiwi with Tailwind classes, `tiwi!` in Rust), D58 (our own developer
interface over a replaceable renderer), D59 (Node runs the React side), D62 and D63 (the first
design choices; classic macOS behavior), D64 (a React-like Rust interface), D67 (renderer changes
are patches on our fork), D68 (the icon set), D69 (the web view), D70 (consistency before
responsiveness), D75 (localization), D76 (the worker, one pass), D79 (checks on GitHub Actions),
D81 (two lists), D82 (React's builds), D83 (cursors). The records are in the repository's
`decisions/`. Names a developer writes are in American spelling (spec 13, section 1), and so is
kit's prose from now on.

## Where the working name appears

- Crate names `kit-core`, `kit-backend-rune`, `kit-node-host`, `kit-macros`,
  `kit-style-resolve`, `kit-web`, `kit-web-cef` (and their `kit_*` paths in Rust code); the native
  module's file name `kit_node_host.node`.
- The package scope `@rouge-kit/` in the package names, the imports, `tsconfig.json`
  (`jsxImportSource`) and the bundlers' JSX source; the commands `kit-react`, `kit-canvas`,
  `kit-style-lsp`.
- Every `KIT_*` environment variable ([docs/environment.md](docs/environment.md)); the default
  window title `kit`; the warning prefix `kit:`; the root node's key `kit-root`; the thread name
  `kit-ui`.
- The folder name `kit/` and the build machine's default folder `~/kit`.
