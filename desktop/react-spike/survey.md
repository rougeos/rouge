# Survey: React and TypeScript on a native Rust UI (December 2026)

Part of the React spike; the summary and recommendation are in [README.md](README.md).
Sources are linked inline. "Unverified" marks claims not confirmed from a primary source.
Survey items 1 and 3 to 4 were researched on the web on 2026-12-10; items 2 and 5 come from
reading the Blitz, Masonry and GPUI sources and from building the proof of concept.

## 1. Existing ways to run React on a native (non-webview) UI on Linux

**Bottom line: nothing production-grade exists for Linux and Wayland.** No React-like stack with
a large backer (React Native, Lynx, Valdi) targets Linux. What exists is either GTK driven from
JS (GTKX, AGS/Gnim, node-gtk), GPUI driven from JS (GPUIX, GPUI Native), or pre-alpha React
Native hosts. Nobody drives Blitz, Masonry or Vello from JS yet; Blitz's README asks for
contributions of JS bindings ([repo](https://github.com/DioxusLabs/blitz)).

| Option | What renders | Linux / Wayland | Maturity (Dec 2026) | Licence | Maintainer |
| --- | --- | --- | --- | --- | --- |
| **React Native** (Fabric, JSI, Hermes V1, Yoga) | Platform views through a C++ Fabric core | No official Linux host | New Architecture mandatory since 0.82 ([blog](https://reactnative.dev/blog/2025/10/08/react-native-0.82)); Hermes V1 default since 0.84 ([blog](https://reactnative.dev/blog/2026/02/11/react-native-0.84)) | MIT | Meta |
| react-native-windows / -macos | WinUI / AppKit | n/a | 0.85 completed the move to the New Architecture ([MS blog](https://devblogs.microsoft.com/react-native/react-native-windows-v0-85-is-here/)). Precedent for an out-of-tree platform: a funded Microsoft team over years | MIT | Microsoft |
| react-native-tvos, -visionos | Platform views | n/a | tvOS tracks core; visionOS last release 0.79.6, Aug 2025 ([npm](https://packages.ecosyste.ms/api/v1/registries/npmjs.org/packages/@callstack%2Freact-native-visionos)) | MIT | Community, Callstack |
| react-native-linux | Skia (Ganesh) on Vulkan, straight into a Wayland surface | Wayland only | Pre-alpha, no package, no accessibility ([repo](https://github.com/react-native-linux/react-native-linux)) | MIT | Community, 1 to 10 stars |
| react-native-gtk4 (curiosity26) | Fabric + GTK 4 widgets, GSK, Pango | X11 and Wayland | Early, 1 star ([repo](https://github.com/curiosity26/react-native-gtk4)) | MIT | One person |
| react-native-gtk | GTK 4 / libadwaita | Not stated | "Early development" ([repo](https://github.com/react-native-gtk/react-native-gtk)) | MIT | Community |
| React Native Skia (renderer, not Shopify's library) | Skia on EGL/GL | Ubuntu 18, X11; Wayland not mentioned | Self-described proof of concept ([repo](https://github.com/react-native-skia/react-native-skia)) | MIT | Community, NAGRA listed |
| **Lynx** (ByteDance) | Own renderer on desktop; PrimJS engine; ReactLynx | Linux "not yet verified or guaranteed" | macOS and Windows first-class since 3.7, Apr 2026 ([blog](https://lynxjs.org/blog/lynx-3-7)) | Apache-2.0 | ByteDance |
| **Valdi** (Snap) | TSX compiled to native views (iOS, Android, macOS), Yoga | Linux as a dev host only | 1.0 ([repo](https://github.com/Snapchat/Valdi)) | MIT | Snap |
| React NodeGui | Qt via NodeGui, on a patched Node ("Qode") | X11 / Wayland via Qt | Dormant: last release 2022 ([npm](https://www.npmjs.com/package/@nodegui/react-nodegui)) | MIT (unverified) | Community |
| **GTKX** | React reconciler driving GTK 4.20 + libadwaita through a Rust (Neon) Node addon | Wayland unstated (GTK handles it) | 2.4 stable, ~1,900 commits, needs Node 26.7+ ([repo](https://github.com/gtkx-org/gtkx)) | MPL-2.0 | Small team |
| node-gtk | GObject Introspection bindings for Node | via GTK | Prebuilt for Node 22 to 26 ([readme](https://unpkg.com/node-gtk@4.1.1/README.md)) | MIT | Community |
| react-gjs | GTK 3 on GJS | via GTK | Work in progress ([repo](https://github.com/react-gjs/renderer)) | MIT | Community |
| **AGS / Astal / Gnim** | JSX mapped to GTK classes on GJS (SpiderMonkey); signal-style reactivity, not a virtual DOM | Wayland, layer shell via gtk4-layer-shell ([install](https://aylur.github.io/ags/guide/install.html)) | Widely used for desktop shells; AGS ~3.1k stars ([repo](https://github.com/Aylur/ags)) | AGS GPL-3.0, Astal LGPL-2.1, Gnim MIT ([gnim](https://github.com/aylur/gnim)) | One main author |
| **GPUIX** | Zed's GPUI from Node/Bun, React or Solid | Linux/Wayland unstated | Active ([repo](https://github.com/remorses/gpuix)) | Apache-2.0 | One main author |
| GPUI Native | React 19.2, Vue 3 or Svelte 5 on GPUI/wgpu | x64 Linux, Wayland and X11 | 0.2.x, early ([repo](https://github.com/countradooku/gpui-native)) | Apache-2.0 | One person |
| Slint Node API | Slint's own markup language, not React | Yes | Official ([blog](https://slint.dev/blog/slint-and-the-nodejs-event-loop)) | GPL / royalty-free / commercial | SixtyFPS |
| Proton Native | libui / Qt | | Abandoned (last push 2023) | MIT | |
| Deno desktop, Electrobun, Tauri | System webview or CEF | | Not native drawing ([deno](https://docs.deno.com/runtime/desktop/)) | MIT | |
| Servo (embeddable 0.1, Apr 2026) | A full browser engine | | ([blog](https://servo.org/blog/2026/04/13/servo-0.1.0-release/)) | MPL-2.0 | Linux Foundation |

**Precedents worth copying.**
- *GTKX* is the closest architectural precedent to this spike: a React reconciler in Node, a
  Rust addon, a native retained widget tree. It proves the shape works and has users. Its tree is
  GTK, so it inherits GTK's accessibility and IME, but not our renderer or our look.
- *AGS/Gnim* proves a desktop shell (bars, launchers, layer-shell surfaces) can be written in
  TS/JSX and that people like doing it. It uses fine-grained signals rather than React.
- *React Native's out-of-tree platforms* show the cost of the "real React Native" route: a C++
  Fabric host per platform, funded teams, years. It also keeps React Native's runtime (Hermes,
  no Node API), which the owner rejected.

## 2. Building it ourselves: which retained Rust tree should React drive?

A React renderer needs a host tree it can create, mutate and delete nodes in
(`createInstance`, `appendChild`, `insertBefore`, `removeChild`, `commitUpdate`,
`commitTextUpdate`). The candidates:

| | **Blitz DOM** (`blitz-dom` 0.3.0-beta.7) | **Masonry widget tree** (Xilem's lower half) | **GPUI** |
| --- | --- | --- | --- |
| Retained tree with a mutation API | **Yes, made for this.** `DocumentMutator`: `create_element`, `create_text_node`, `set_attribute`, `set_style_property`, `append_children`, `insert_nodes_before`, `remove_node`, `set_node_text`. Dioxus drives the same API. One-to-one with React's host config. | Yes, but typed: widgets are concrete Rust types (`Flex`, `Label`, `TextInput`) mutated through `WidgetMut<T>` handles. A generic reconciler needs a dynamic "any widget with props" layer plus a child-list widget per container. Xilem's own reconciler does this in Rust with static types. | **No.** GPUI rebuilds its element tree from `render()` every frame; there is no retained node to mutate. We would keep our own retained shadow tree in Rust and have GPUI's render walk it each frame (GPUIX does this). |
| What React components look like | **React DOM**: `<div className style onClick>`, `<input value onChange>`, CSS. A web React developer's code ports nearly unchanged. | React Native: `<View>`, `<Text>`, `<TextInput>`, `<ScrollView>`, flexbox styles as objects | Whatever we define; GPUIX exposes div-like elements with Tailwind-like styling |
| Styling | Full CSS cascade via Stylo (Firefox's engine): selectors, classes, variables, media queries. `box-shadow`, `border-radius` verified in the spike; transitions and backdrop blur unverified. | Per-widget properties; no cascade; we would build a theme system | Style structs per element; no cascade |
| Layout | Taffy (flex, grid, block) driven by CSS | Masonry's own layouts (Flex, Grid); Taffy via a custom widget | Taffy |
| Text and IME | Parley; `<input>` and `<textarea>` editing with IME through winit's text-input. CJK and Thai line breaking needs blitz-dom's `complex-scripts` feature (off by default; without it ICU4X logs "No segmentation model for complex script"); enabled in the spike. Arabic and Hebrew render right-to-left and shaped (screenshot). IME untested: headless sway has no input method | Parley; `TextInput` with IME | Own text system; IME via text-input-v3 |
| Accessibility | AccessKit tree built from the DOM (ARIA roles, labels) and pushed to AT-SPI; **no bounds, no author ids, and the action handler is a TODO** in blitz-shell 0.3.0-beta.7 (`ActionRequested(_req) => { // TODO }`) | AccessKit built in per widget, actions handled | AccessKit re-exported; Zed sets little |
| Rendering | Vello (GPU, wgpu) or vello_cpu (CPU) through AnyRender; the spike uses vello_cpu | Vello / vello_cpu via `imaging` | wgpu only; no CPU renderer |
| Events | DOM events with a propagation chain, hit testing, focus, hover; default actions run natively | Widget events | GPUI actions and listeners |
| Fit for a React reconciler | **Best: thinnest layer, DOM semantics React already knows.** | Workable; more glue, RN-style API | Poorest: no retained tree |

**Choice for the proof: Blitz.** The reconciler is about 400 lines because Blitz already *is* a
DOM. Masonry is the runner-up if the Rust side picks Xilem; the React layer would then speak
React Native's vocabulary instead of the web's. See "Interaction with the Rust stack choice" in
the README.

**How each concern crosses the boundary in the spike:**
- *Structure and props:* one JSON batch of ops per React commit (`resetAfterCommit`), applied on
  the UI thread with one `DocumentMutator`.
- *Styling:* `className` maps to the `class` attribute, `style={{...}}` to per-property
  `set_style_property` ops (diffed), global CSS to a `<style>` element. Nothing is resolved in JS.
- *Layout:* entirely native (Stylo + Taffy). JS never measures; reading a layout synchronously
  would be a blocking request to the UI thread (the spike's `request()` shows the mechanism).
- *Events:* the UI thread hit-tests, runs default actions (focus, caret, editing, scrolling),
  then posts `{type, chain:[target..root], value}` to JS only when a node on the chain has a
  listener for that type. JS bubbles through current props, like React DOM's synthetic events.
  `preventDefault()` cannot work because the default action already ran; a production design
  needs a per-listener "passive vs blocking" declaration (as the web has) or native-side policy.
- *Text input:* the native editor owns the text. React's controlled `value` is only sent back when
  it differs from what the editor last reported, so keystrokes typed while JS is busy are not lost.
- *Accessibility:* the native side builds the tree from the DOM; React adds `id` (stable author id),
  `role`, `aria-*`. Agents act by id over a socket; actions are delivered as DOM events.

## 3. The runtime: Node, Bun, Deno, or an instant-start engine

The owner's constraint: full Node API and npm ideally (React Native's runtime was rejected for
poor system APIs and interop), but a lighter, instant-start runtime is acceptable if Node is too
heavy. Measured numbers are in the README; this section has the qualitative comparison.

| | Node.js 26.15 LTS | Bun 1.4.5 | Deno 2.9.9 | QuickJS-ng (our `qjs-host`, rquickjs 0.15) | LLRT 0.10 beta |
| --- | --- | --- | --- | --- | --- |
| Engine | V8, JIT | JavaScriptCore, JIT | V8, JIT | QuickJS-ng, interpreter | QuickJS, interpreter |
| Node-API addons (our UI binding) | Reference implementation | Reimplemented; "most addons work"; only a subset of libuv symbols, others crash ([docs](https://bun.com/docs/runtime/node-api)); napi-rs calls Bun support best effort ([napi.rs](https://napi.rs/docs/more/support-compatibility)) | Supported (Node-API v10) with `--allow-ffi` and a `node_modules` dir ([docs](https://docs.deno.com/runtime/fundamentals/node/)) | No; our core is linked in directly through host functions | No N-API, no FFI |
| Node API coverage (fs, net, child_process, streams, crypto) | Full | Near-full | Large (node: compat layer) | None; we provide timers, console and SQLite ourselves | Partial, Lambda-oriented subset |
| Sync in-process SQLite | `node:sqlite` (release candidate, `Database`; `DatabaseSync` alias) ([docs](https://nodejs.org/download/release/v26.12.0/docs/api/sqlite.html)) | `bun:sqlite`, stable ([docs](https://bun.com/docs/runtime/sqlite)) | `node:sqlite` on rusqlite, partial ([docs](https://docs.deno.com/api/node/sqlite/)) | rusqlite behind host functions (spike) | None built in |
| TS and JSX without a build step | Type stripping only; **no `.tsx`** ([docs](https://nodejs.org/api/typescript.html)) | Native TS/TSX | Native TS/TSX | Needs a bundle | Needs a bundle |
| Hot reload | Vite module runner in-process (used in the spike) | `--hot` reloads modules, server-side `import.meta.hot` "planned" ([docs](https://bun.com/docs/runtime/hot)) | `--watch-hmr`, top-level bindings not swappable ([docs](https://docs.deno.com/runtime/run/watch_mode/)) | Would need our own HMR client | None |
| Debugger / profiler | Chrome DevTools (`--inspect`), `--cpu-prof`, heap snapshots | WebKit inspector (`--inspect`) | Chrome DevTools | None usable from QuickJS-ng today (unverified for 0.18) | None |
| Shipping | SEA (`--build-sea`, active development) or the plain `node` binary in a Flatpak runtime ([docs](https://nodejs.org/download/release/v26.14.0/docs/api/single-executable-applications.html)) | `bun build --compile` | `deno compile` | One small static binary | One binary |
| Licence | MIT | MIT (links LGPL JavaScriptCore, unverified) | MIT | MIT | Apache-2.0 |

**What Hermes and QuickJS-ng gain and lose.** They start faster and use less memory because they
are smaller and ship precompiled bytecode (Hermes) or nothing to compile at all; they lose the JIT,
the Node API, npm native addons, mature hot reload and Chrome DevTools. Hermes V1 has no Node API
and no public Rust embedding; it is what React Native uses, and what the owner rejected.

**Making Node or Bun lighter and faster.**
- *Start-up snapshots* (`node --build-snapshot`, `v8.startupSnapshot`): deserialize a heap with
  React and the app already loaded. Cuts module loading and compile time; the userland API is still
  marked experimental, async work cannot be in flight when taking it, and native addons must be
  re-initialised after restore ([commit](https://github.com/nodejs/node/commit/77faa14d99)).
- *V8 compile cache* (`module.enableCompileCache()` / `NODE_COMPILE_CACHE`): caches bytecode on
  disk; cheap, safe, modest gain.
- *Single executable* (SEA, `bun build --compile`): helps distribution, not memory.
- *A pre-warmed zygote* (one runtime process that loads React and the UI library, then `fork()`s
  per app): child processes share the parent's pages copy-on-write, so the marginal memory of an
  app drops to what it dirties. Costs: V8 and libuv are not fork-safe once threads exist (the
  zygote must fork before starting worker threads, then re-create them), all apps share one
  binary version, and the sandbox must be applied after fork (Android's Zygote and Chromium do
  exactly this). This is the largest lever and the most engineering.
- *A shared runtime process* (many apps as isolates or workers in one Node): best memory, but one
  crash or one blocked event loop takes every app with it, and Flatpak-style per-app sandboxing
  becomes impossible. Not recommended for twenty independent apps.

## 4. Hot reload

React Fast Refresh needs four things: a compiler transform that registers components and hook
signatures (`$RefreshReg$`, `$RefreshSig$`), the `react-refresh/runtime` injected into React's
DevTools hook *before* the renderer loads, a module system that can re-execute one changed module
and accept it as an HMR boundary, and a call to `performReactRefresh()` afterwards. The renderer
must register with the DevTools hook (`injectIntoDevTools`), which any react-reconciler renderer
does.

| Toolchain | Licence | Non-browser host? |
| --- | --- | --- |
| **Vite 8** (Rolldown, Oxc) | MIT | **Yes, used in the spike.** `createServerModuleRunner` runs modules inside the same Node process with HMR. `@vitejs/plugin-react` applies Fast Refresh only for `consumer === 'client'` ([source](https://github.com/vitejs/vite-plugin-react/blob/main/packages/plugin-react/src/index.ts)), and Vite's own Oxc plugin also forces `jsx.refresh` off for any `consumer: "server"` environment (which includes the module runner), so the spike runs `transformWithOxc` with refresh itself in a `pre` plugin and adds the accept boundary; `server.hmr: false` must not be set, as it disables HMR for the runner too. Measured: ~150 ms save to screen with state kept (README). |
| Metro | MIT | Its HMR client speaks a WebSocket protocol inside Metro's module system; usable only with Metro's runtime |
| Rspack / Rsbuild | MIT | Webpack-style `module.hot`; `@rspack/plugin-react-refresh` has `forceEnable`; Re.Pack proves it on React Native |
| Bun | MIT | Fast Refresh only in its browser dev server; `bun --hot` has no `import.meta.hot` on the server side |
| esbuild | MIT | No HMR |
| Turbopack | MIT (unverified) | Next.js only |

## 5. How the Rust side and the TypeScript side relate

**One widget set, one tree.** In this design a TypeScript app and a Rust app render into the same
kind of retained tree (Blitz's DOM, or Masonry's widgets), with the same renderer, text stack and
AccessKit output. Agents and screen readers cannot tell them apart, and design tokens can be one
CSS file (Blitz) or one theme crate (Masonry) shared by both.

**The API boundary, measured in the spike:**
- *Batched, asynchronous mutations:* one message per React commit, never one call per node.
- *Asynchronous events:* native to JS through a thread-safe queue (napi-rs `ThreadsafeFunction`).
- *Synchronous calls, rare:* `request()` blocks the JS thread until the UI thread answers. Used for
  the accessibility tree and actions; would serve layout reads (`getBoundingClientRect`) and text
  measurement. Fine occasionally, harmful in a render loop.
- *Shared memory:* not needed at this scale. JSON parsing of a 1,000-row commit is a small part of
  its cost (see measurements). A binary op encoding is an easy later optimisation.

**Two event loops in one process.** This is the hard part of "Node process plus Rust UI".
- The spike puts the UI (winit + Wayland + Blitz) on **its own thread** (`with_any_thread(true)`)
  and leaves Node's main thread to libuv. They meet in two queues. This keeps every frame-critical
  thing native: hit-testing, hover, focus, caret blinking, text editing and IME, scrolling, CSS
  animations, painting, and the accessibility tree. A busy JS thread delays React updates, never
  scrolling or typing.
- The alternative is one thread: poll Wayland's fd from libuv, or libuv's fd from the UI loop.
  Slint's Node API does this since 1.17 with a `uv_prepare_t` hook and `uv_backend_fd()`, and falls
  back to a 16 ms timer on Bun and Deno, which expose no libuv hooks
  ([blog](https://slint.dev/blog/slint-and-the-nodejs-event-loop)). Electron polls libuv's fd from a
  helper thread and posts into Chromium's loop ([blog](https://www.electronjs.org/blog/electron-internals-node-integration));
  NodeGui patches Node so Qt's loop drives libuv
  ([docs](https://docs.nodegui.org/docs/guides/nodegui-architecture)); node-gtk registers libuv's fd
  as a GLib source. One thread avoids cross-thread hand-offs but means any long JS task freezes
  scrolling and typing, and it is runtime-specific. React Native, the precedent with the most
  experience, uses separate JS and UI threads and lets Fabric run layout off the JS thread
  ([docs](https://reactnative.dev/docs/threading-model)).
- *What must be synchronous:* reading layout and measuring text (rare; blocking request), and
  focus changes requested by JS (sent as ops). *What must be batched:* all tree mutations.
  *What must stay native:* everything per-frame listed above.

**Custom native widgets for TypeScript.** Blitz has a `custom-widget` feature and `<canvas>`
paint sources: a Rust widget is registered under a tag name and React renders that tag like any
element, passing attributes as props. Masonry would do the same with a widget registry. This is
also how a TypeScript app would embed a Rust-written component (a map, a terminal, a video view).

**Should the shell itself be written this way?** No; keep the shell in Rust, on the same tree.
- The shell is always running and on the critical path at login; a Node process costs tens of
  megabytes and hundreds of milliseconds more than a Rust binary (measured below).
- Layer-shell surfaces, multiple outputs and compositor-private protocols are Rust-side concerns.
- Shell features that change often (widgets, launcher results, quick settings) can still be
  React components hosted by the shell later, once the binding is stable.
