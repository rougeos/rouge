# kit: the app framework

The framework apps and the desktop are written in (specs/13-app-framework.md). This is its
first step: the skeleton, made from the React-on-Rune proof. An app's interface is written in
React and TSX with Tailwind classes; the classes are compiled at build time into our style
properties; the React renderer sends each commit as a batch of operations to a retained tree in
Rust (the core); a backend draws that tree. The only backend today draws with Rune, a Rust UI
renderer pinned by commit.

`kit` is a working name. The framework's real name is an open question; the places that carry
the working name are listed at the end of this page.

## Layout

| Path | What it is |
| --- | --- |
| `crates/core` | `kit-core`: the retained tree, the protocol (docs/protocol.md), props, style properties, roles, the `Backend` trait and the inspect interface. Names no renderer. |
| `crates/backend-rune` | `kit-backend-rune`: draws the core's tree with Rune; the only crate that names Rune (docs/backend.md). |
| `crates/node-host` | `kit-node-host`: the Node-API module Node loads; core plus the Rune backend. |
| `crates/kit` | The Rust interface for apps written in Rust, later. A README only. |
| `crates/kit-macros` | `tiwi!`: components declared with Tailwind classes and typed variants, resolved when a Rust app is compiled into the core's style type. |
| `crates/style-resolve` | `kit-style-resolve`: the Rust resolver of Tailwind classes behind `tiwi!`, the twin of `packages/style`'s. |
| `packages/react` | `@rouge-kit/react`: the React reconciler, the intrinsic elements, the virtual list, the runtime seam, and the Node launcher, dev mode and bundler (`node/`, command `kit-react`). |
| `packages/style` | `@rouge-kit/style`: Tiwi-style styled components (`tiwi.view\`…\``); Tailwind classes compiled at build time into our style properties, with Vite, esbuild and Bun plugins, a small run-time merge and a class-checking language server (its README). |
| `packages/live-query` | `@rouge-kit/live-query`: live SQLite queries as a React hook. |
| `packages/components` | The component library, later. A README only. |
| `apps/demo` | The proof's demo: basics, a SQLite task list, 10,000 rows, text, motion, measurements. |
| `packages/canvas` | `@rouge-kit/canvas`: what canvas entry files import (`entry`, `variants`, fake data helpers) and the command `kit-canvas` (show entries with hot reload, or render them to images headless). |
| `apps/canvas` | The canvas for reviewing components and prototypes (spec 13, section 8.1): its window, its own entries (tokens, type, motion, the demo's pieces), and `dev/open` to show it in the Linux VM. See its README; agents start with its [AGENTS.md](apps/canvas/AGENTS.md) (look at, measure and adjust any part of an entry). |
| `fonts` | `fetch.sh` downloads the interface and code fonts (Inter, Fira Code) into the gitignored `fonts/files/`; the launcher uses them when present. |
| `design` | The design language: tokens, the component inventory, the measured gaps. |
| `patches/rune` | Patches we carry on Rune, a note for each, and the script that builds against them. |
| `tests` | `conformance/` (the demo driven headless), `bench/` (measurements and hot reload), `lib/` (the session, input and the client of the inspect interface), `tools/vinput` (a virtual pointer). The core's unit tests are in `crates/core/tests`, the style compiler's in `packages/style/test`. |
| `docs` | `protocol.md` (the protocol), `backend.md` (the line between core and backend, the inspect interface). |

## Process model

One Node process per app, one JavaScript context. The drawing loop runs on the main thread
(macOS requires it) and the app's JavaScript runs on the same thread: Node's event loop is run
from inside the drawing loop, so the window never shows a state the app has not produced, and a
busy script stalls drawing until it returns (docs/threads.md). The worker model, the app in a
worker thread so a busy script never stalls a frame, is an option per app (`kit-react start
--worker`) and what dev mode uses for now. On Linux, with the native module built against the patched renderer
(`patches/rune/README.md`), the single-context variant runs the drawing loop on a thread of the
native module's own and the app on the main thread, saving the second JavaScript context
(`kit-react start --single`).

## Set-up

Builds and runs happen on Linux (Fedora 44 was used, aarch64), in a machine or container of
its own, not on a workstation. Needed:

- Rust through rustup; `rust-toolchain.toml` pins 1.99.1, Rune's toolchain.
- Node 26 (26.15.0 was used), on `PATH` or named by `KIT_NODE` for the tests.
- Build packages: `clang`, `libxkbcommon-devel`, `wayland-devel`, `fontconfig-devel`,
  `dbus-devel`, `mesa-vulkan-drivers`.
- For the tests: `sway`, `grim`, `wtype`, `at-spi2-core` (the AT-SPI bus launcher),
  `python3`, `rsync`.

When the checkout lives on another machine and the build machine sees it as a shared folder,
`tests/lib/sync.sh` copies `kit/` into the machine's own folder (`~/kit/src` by default), where
build output, `node_modules` and hot-reload edits stay. Copy lock files back by hand if a build
changes them on purpose.

## Build

```sh
crates/node-host/build-addon.sh        # the native module: target/addon/kit_node_host.node (about 6 min cold)
cargo build --release -p vinput        # the virtual pointer, for the tests
npm install                            # the JavaScript workspace
```

The renderer comes from our fork with the patches we carry (`patches/rune/README.md`), so the single-context variant works in every build.

## Run the demo

Inside a Wayland session (for a headless one: `eval "$(tests/lib/session.sh start 1)"`):

```sh
cd apps/demo
npm run build && npm start             # the production bundle: dist/app.mjs, about 180 KiB
npm run dev                            # dev mode: Vite and React Fast Refresh, edit src/*.tsx
npx kit-react start --single           # Linux, patched renderer: one JavaScript context
```

Environment: `DEMO_TAB` opens a tab (`basics`, `tasks`, `big`, `text`, `motion`, `bench`),
`DEMO_DB` names the SQLite file, `KIT_INSPECT=<path>` serves the inspect interface,
`KIT_ADDON` names the native module, `KIT_DEBUG=1` logs each commit.

## Tests

One command each, from `kit/`:

| What | Command | Needs |
| --- | --- | --- |
| The core's, the Rust resolver's and `tiwi!`'s tests | `cargo test` | nothing: no window, no display |
| The style compiler's tests | `npm run test:style` | `npm install` |
| The canvas's unit tests (entry discovery, fake data helpers) | `npm run test:canvas` | `npm install` |
| The two resolvers agree (a class list, the demo's and the design's classes; then components) | `tests/style-conformance/run.sh` (`wide`: every class Tailwind lists, as a report) | `npm install` |
| Type check | `npm run typecheck` | `npm install` |
| Conformance (the demo headless: inspect interface, accessibility tree, functional checks, screenshots in light and dark; the canvas: every entry snapshotted, a throwing entry fails) | `tests/conformance/run.sh` (`--only single` checks the single-context variant; it needs the native module built against the patched renderer, and without it fails with that reason) | the native module, vinput, the test packages |
| Benchmarks (start-up, memory, interaction, clicks, a blocked script, typing, idle, sizes) | `tests/bench/bench.sh` | as above |
| Hot reload (class, handler, new state, shared component; state kept; save to frame) | `tests/bench/hmr.sh` | as above |
| Memory of a bare Node with a worker; frame rate while blocked | `python3 tests/bench/mem_baseline.py`; `python3 tests/bench/block_control.py` (inside a session) | as above |

Results go to `tests/results/` (gitignored); screenshots are PNGs there.

## macOS

Not built or tested in this step; nothing in the build is Linux-only except behind
`cfg(target_os = "linux")`. What is known from the macOS proof (branch `spike/macos-rune`,
`desktop/macos-rune-spike/react/`), which ran this same React layer on Rune's Metal backend:

- The native module builds as `libkit_node_host.dylib`; `build-addon.sh` copies it to
  `kit_node_host.node` on Darwin. napi-build already links with `-undefined dynamic_lookup`.
- AppKit needs the drawing loop on the main thread, which both the default model and the
  worker model keep; the single-context variant is refused on macOS.
- `live-query` watches the database with `fs.watch`, which uses FSEvents on macOS; the proof
  needed no change to the React folder. (The kqueue watcher it mentions replaced inotify in a
  Rust demo, not here.)
- npm's optional `fsevents` package runs `node-gyp`, which downloads Node's headers into the
  user's cache folder and then fails harmlessly; set `npm_config_devdir` to keep that inside
  the project. The proof's `react/setup.sh` is the model for a set-up script.
- When the window is fully covered, macOS stops its display link and no frames are drawn;
  automated checks there must keep the window visible or call `snapshot` to force a frame.
- The test scripts (`tests/lib/session.sh`, vinput, grim, swaymsg, `/proc`) are Linux only; a
  macOS run would use the inspect interface alone.

Linux-only code left ungated: none in the crates or packages. The test and benchmark scripts
are Linux only by nature (they need sway and `/proc`).

## Where the working name appears

- Crate names `kit-core`, `kit-backend-rune`, `kit-node-host` (and the `kit_core` and
  `kit_backend_rune` paths in Rust code); the native module's file name `kit_node_host.node`.
- The npm scope `@rouge-kit/` in the package names, the imports, `tsconfig.json`
  (`jsxImportSource`) and the dev and build tools' `JSX_SOURCE`; the command `kit-react`.
- Environment variables `KIT_ADDON`, `KIT_INSPECT`, `KIT_DEBUG`, `KIT_DEBUG_DB`,
  `KIT_LAUNCHED_AT`, `KIT_TITLE`, `KIT_NODE`, `KIT_HOME`, `KIT_VINPUT`, `KIT_TRACE`; the default window title
  `kit`; the warning prefix `kit:`; the root node's key `kit-root`; the thread name `kit-ui`.
- The folder name `kit/` and the default machine folder `~/kit`.
