# Spike: Native Shell (NSH) on Linux

A time-boxed proof of [Native Shell](https://github.com/longbridge/nsh) (NSH) 0.9.0 as the UI framework for the desktop's shell and first-party apps, and (added mid-spike) as the app framework the platform ships to outside developers. Built and measured in a Fedora 44 aarch64 OrbStack machine, in a headless sway session, with no GPU (`/dev/dri` absent). It follows the same demo and the same measurement method (`desktop/bench`) as the earlier proofs.

## Verdict

**NSH is the closest match yet to the developer experience the owner asked for, and its GTK 4 backend works on Linux today. Its weak points are its age and pace, and the platform-vendor goal (D49).**

What NSH gives:
- TSX with Tailwind classes and fine-grained signals.
- Hot updates in about 75 ms from save to screen, with top-level state kept.
- A Rust escape hatch ("nshm" crates) that took under an hour to write for SQLite.
- Declarative native animation (springs, layout animation, shared bounds), all working on Linux.
- Correct shaping for every script we tried.
- A drivable AT-SPI tree.
- A layer-shell panel worked on the first try.
- Memory sits between Dioxus and the React/Bun proof.
- Zero idle CPU.

Against it:
- **Age and pace.** The project is two months old, with about 100 commits a day, no API stability promise in force, and one company (Longbridge) driving it.
- **Look.** Each app owns its look ("the look of an app is the app's own"). There is no platform-level theme hook, and the GTK theme does not reach NSH's drawing. So our style across every app would come from a published component and token library plus our own runner or host, not from the OS.
- **Linux gaps.** No blur behind translucent panels on Linux. Test ids are not exposed over AT-SPI on the GTK backend. Packaging an app with Rust re-links a 20 MB runner for every change. The prebuilt aarch64 runner drags in WebKitGTK (148 libraries).
- **GPUI backend.** Works, but is not a contender: no packaging, Thai and RTL-input bugs, GTK 3 WebKit to start, about 4 CPUs for one spinning square on lavapipe.

Recommendation: keep NSH as a serious candidate, specifically its GTK 4 backend, if the owner accepts two things:
1. The dependency risk on a young single-vendor project.
2. Delivering our style as a design-token theme plus a component library (with our own runner applying theme overrides), rather than as a system theme.

Questions for the owner are at the end.

## Step table

| # | Step | Result | Evidence |
|---|---|---|---|
| 1 | Wayland window, real pointer and keyboard, scale 1.5, GPU and CPU renderers | **Works** | `shots/02-basics-input.png`, `08-*-scale1.5.png`, `07-visuals-scale1.5.png`. Input goes through a persistent virtual pointer and keyboard (`tools/vptr.py`). No GPU exists here: "GPU" means GTK's default renderer, which picked Vulkan on lavapipe (`GSK_DEBUG=renderer`); the CPU renderer is `GSK_RENDERER=cairo`. |
| 2 | Counter, text field, derived state, async load, list | **Works** | `app/src/basics.tsx`, `shots/02`, `13` |
| 3 | SQLite task list, live queries by table, identity, other-process writes, 10,000 rows | **Works**, via an nshm Rust crate (no built-in SQLite) | Details under [The SQLite task list](#the-sqlite-task-list) |
| 4 | Developer-experience write-up | Done | [Developer experience](#developer-experience) |
| 5 | AT-SPI tree, stable ids, act by id from outside | **Works with caveats**: the tree and actions work; `testID` is not exposed over AT-SPI on GTK | `tools/a11y.py`, `shots/14-after-atspi.png` |
| 6 | Arabic, Hebrew, mixed, CJK, Korean, Devanagari, Thai, emoji; RTL editing; IME | **Works with caveats**: all correct on GTK. Korean shows as separate jamo, which plain `pango-view` reproduces, so it is this machine's font set-up. RTL editing works. The input method was **not verified** | `shots/03-text-gtk.png`, `03b-korean-plain-pango.png`, `09-rtl-edit-scale1.5.png`, `60/61-fcitx5-*.png` |
| 7 | Layer-shell panel | **Works**: an `AppView` with a TSX bundle in our own GTK window, made a layer surface by gtk4-layer-shell, with an exclusive zone; pointer and AT-SPI work in it | `layer-panel/`, `shots/80-layer-shell-panel.png`, `81-*` |
| 8 | Our own look: corners, shadows, transitions, animation, blur | **Works with caveats**: everything except `backdrop-blur` (not drawn on Linux, as documented) | `shots/04-06`, `51-59` |
| 9 | CPU renderer in a rootless container with no devices | **Works** | `shots/70-container-cairo.png` |
| 10 | Hot reload: style, handler, new state, 3 runs each; Rust change cost | **Works** | [Hot reload](#hot-reload) |
| — | GPUI backend (`--target gpui`) | **Works with caveats** (dev host only) | `shots/20-23`, [GPUI backend](#the-gpui-backend) |
| — | Rust-only task list | **Not done** (dropped for the widened brief, as instructed) | — |

## How it works on Linux

**Engine.**
- The reactive graph, layout (Taffy-style flexbox), styles and Tailwind parsing are Rust (`nsh-core`, `nsh-engine`).
- App code runs in an embedded QuickJS-NG VM. Components run once; signals re-run only the bindings that read them, as in Solid. There is no virtual DOM.
- The engine runs on its own thread and sends one batch of mount operations per commit to the GTK main thread.

**Drawing.**
- On Linux each node is an `NshView`, a `GtkWidget` subclass that draws itself with GSK render nodes: backgrounds, borders, shadows, filters, and Pango text laid out on the engine thread.
- It is **not** built from GTK's buttons, switches or scrollbars: none are used by elements.
- Real GTK widgets are used for:
  - text inputs (`GtkText`/`GtkTextView`, with GTK's styling cleared);
  - popover menus (restyled from the app's tokens);
  - file dialogs;
  - video;
  - WebKitGTK web views;
  - window controls.
- Consequences:
  - A GTK theme does not restyle NSH apps.
  - Repaint is GTK's per-widget snapshot, so a change re-snapshots the widgets it touches.
  - GTK's renderer choice applies: cairo on CPU, Vulkan or GL on GPU.

**Animation.** Transitions, keyframes, motions, springs and layout animations run natively on the GTK frame clock (`nsh_core::transition`). Only `requestAnimationFrame`, `onScroll` and `PanResponder` call into JS each frame.

**When JS is busy.** Per the docs (not measured): native animations and scrolling continue, while event handling and state updates wait.

## The SQLite task list

- **How SQLite is reached.** NSH has no SQLite module. `app/ext/kit-sqlite` is an nshm crate: about 180 lines of Rust with rusqlite on the system SQLite, plus inotify. It is exposed to TSX as `Sql.open/query/exec/batch/dataVersion/waitChange` and declared in `nsh.json` `dependencies`.
- **Generated types.** `nsh` generates TypeScript types for it (`.nsh/types/kit-sqlite.d.ts`).
- **The live-query layer is TSX** (`app/src/db.ts`), following specs/10-reactive-data.md:
  - queries keyed and shared, re-run by table on our own writes;
  - rows kept by `table:id` identity, with an unchanged result keeping its array;
  - `transaction()` publishes once;
  - other processes are detected by `waitChange()` (an inotify read on a blocking thread) plus `PRAGMA data_version`.
- **Verified with the packaged release app:**
  - Typing a task and pressing Return, and clicking a checkbox, write to SQLite (`shots/31-tasks-after-input.png`).
  - An `UPDATE` from the `sqlite3` CLI reached the screen in at most 113 ms (screenshot polling; `shots/32-tasks-external-update.png`).
  - Only the changed row is made again. With `<Each>` over 1,000 rows, the "rows made" counter went from 1,000 to 1,004 over 5 external updates, about one per update (read through AT-SPI).
  - "+10,000" inserts in one transaction.
  - The virtualised `<List>` shows 10,000 rows (also on the Basics screen).
- **Gaps:** the identity map never forgets rows, and `waitChange` re-runs every live query on any outside commit.

## Developer experience

The code reads like React with Tailwind; `app/src/basics.tsx` is typical:

```tsx
export const count = signal(0);                 // module-level state: survives hot updates
export function Basics() {
  const local = signal(0);                       // component state
  const upper = computed(() => name().toUpperCase());
  return <View class="flex-row gap-3 rounded-2xl bg-white p-4 shadow-sm">
    <View role="button" onPress={() => count.update((c) => c + 1)} class="bg-indigo-600 px-4 rounded-lg active:opacity-70">
      <Text class="text-white">+</Text></View>
    <Text>{`double: ${count() * 2}`}</Text>
  </View>;
}
```

How it differs from React:
- Components run once; there are no re-renders, hooks rules or dependency arrays.
- Reading `count()` inside JSX makes a binding. Conditionals are function children (`{() => tab() === "a" ? <A/> : <B/>}`). Lists are `<Each>` (keyed by identity) or the virtualised `<List>`.
- `computed`, `effect` and `resource` replace `useMemo`, `useEffect` and suspense-style loading.
- The primitives are React Native's: `View`, `Text`, `Input`, `onPress`, `accessibilityLabel`. There are no DOM elements and no `className` on HTML.
- Pitfalls hit: `Each` is a global and importing it fails the build; process environment variables are invisible unless declared (below).

Tailwind:
- Tailwind v4 class names worked: flex, gap, padding, rounded, `shadow-[...]` arbitrary values, `bg-linear-to-br`, opacity suffixes, `hover:`/`active:`, `transition-all duration-500`, `scale-110`, `animate-spin`, `line-through`, `tabular-nums`.
- Unknown classes are reported at build time.
- `backdrop-blur-*` parses but is not drawn on Linux.

Types and tooling:
- `nsh` writes a `tsconfig` and `.d.ts` files (for the nshm too).
- `nsh check` runs TypeScript 7, which it downloads from npm unless `--tsc`/`NSH_TSC` is given.
- Build errors show in the terminal. In the app, the overlay window came up blank (bug below).

Friction:
- The capabilities model: environment variables need declaring, and declaring anything denies everything else; we had to add a `windows` grant to open our own window.
- Every edit of an app with an nshm costs a release-runner re-link (1 m 40 s to 2 m 7 s) when packaging.
- The desktop dev host waits for Ctrl+R or a click on the "Update ready · Reload" pill before applying an edit. This is by design, so typing in a form is not interrupted; `nsh test` sessions apply at once.

## Hot reload

Measured with `hotreload.sh`, 3 runs each, at load average 0.23 to 0.34 (`results/hotreload.jsonl`). Each run:
1. Sets state through real input: the top-level counter, a component-local counter, and text typed in a field.
2. Saves the edit.
3. Measures save → the pill appears, then the real Ctrl+R key → the edited pixels change (screenshot polling).
4. Reads the state back through `nsh test --attach`.

| Edit | Save → "Update ready" (ms) | Ctrl+R → on screen (ms) | Top-level signal | Signal / field in the edited component | New code live |
|---|---|---|---|---|---|
| Style (button colour) | 64, 50, 52 | 25, 21, 23 | kept | **reset** | yes |
| Handler logic (+1 → +10) | 51, 47, 50 | 24, 23, 21 | kept | reset | yes: the next click added 10 |
| New state in a component | 50, 52, 51 | 40, 23, 41 | kept | reset | yes: new signal shows 42 |

- **Speed.** The build itself takes 3 to 20 ms (`✓ rebuilt App.tsx`). Save to the edit on screen is under 80 ms when the reload is applied as soon as the pill shows. The docs claim about 120 ms.
- **What survives.** State in a module survives. State inside the edited component is lost, because only edited components re-run. Edits that only touch a child component keep the parent's state. This is the Solid/Vite model, a little weaker than React Fast Refresh, which keeps hook state when the hook order is unchanged.
- **Rust change cost:**
  - In the layer-shell panel crate (not LTO): an incremental release rebuild after a one-line edit took 2.7 s; a debug build 85 s first, 9.9 s incremental, giving a 772 MB debug binary.
  - In an app with an nshm, `nsh package` re-links its fat-LTO release runner on every change, TSX-only changes included: 1 m 40 s to 2 m 7 s, and 5 m 5 s the first time.
  - The docs say `nsh run` of a mixed app rebuilds its dev host on Rust edits and offers a reload that restarts the app (state lost). Not measured.

## Accessibility and agents

**Tree.** The GTK backend publishes through GtkAccessible to AT-SPI (`tools/a11y.py tree`):
- tab list and page tabs with `selected` state;
- buttons named from `accessibilityLabel` ("Increment");
- labels with their text;
- a real editable `text` node;
- checkboxes.

Each pressable has an `nsh.activate` action. From outside the app, with no pointer:
- `do_action` pressed + twice and switched tabs;
- `set_text_contents` filled the text field, and the derived "Upper: SET BY AT-SPI" updated (`shots/14-after-atspi.png`).

**Stable ids.** On GTK, `testID` becomes the GTK widget name, which AT-SPI does not carry: every `accessible-id` read empty. An agent must find controls by role and label. On the GPUI backend the same tree did carry them (`id='tab-basics'`, `id='text-Arabic'`). NSH maps `testID` to the native automation id on macOS (NSAccessibility identifier) and Windows (UIA AutomationId), so this is a Linux-backend gap, and probably a small fix (`gtk_accessible` id or an attribute).

**Its own tools for agents:**
- `nsh test` (headless or on a real host): selectors by `id:`, `role:` and text; `app.texts()`; `app.accessibility()`; screenshots; trace; fps.
- `nsh test --attach` drives a running dev session from stdin.
- `--trace` logs every commit with timings.

These are developer-session tools: a packaged app has no attach port. In production an agent reads the app through AT-SPI, which every NSH app gets with no developer work: text, pressables as buttons, inputs as text fields. A plain `View` without label or handler gets no meaningful role.

## Text

GTK backend (`shots/03-text-gtk.png`, `08-text-scale1.5.png`):
- Arabic and Hebrew are right-aligned with correct joining.
- Mixed-direction text orders correctly.
- Chinese, Japanese, Devanagari conjuncts and Thai are correct.
- Colour emoji with ZWJ sequences and flags render.
- In the RTL field, real typing, Backspace, Home and End behave (`09-rtl-edit-scale1.5.png`).
- Korean shows decomposed jamo, reproduced with plain `pango-view` (`03b`), so it is this machine's fonts, not NSH.

Input method:
- fcitx5 5.1.23 with pinyin was started in the session. It created an input context when the NSH field was focused (`fcitx5-remote` went 0 → 1 → 2 when activated), so GTK's text-input-v3 path is live.
- Keys from our virtual keyboard did not produce a preedit, though. The same harness had not been proven with a plain GTK entry either, so this is **not verified** either way. Cloud pinyin is off by default and was not enabled.

## Visuals and our own look

On GTK with cairo, all drawn as specified:
- rounded corners, large soft shadows (`shadow-[0_24px_60px_...]`), gradients;
- a `transition-all duration-500` scale and colour change (`shots/05/06`);
- a continuous `animate-spin`;
- `filter: blur()` transitions.

`backdrop-blur` is **not drawn** on Linux (`shots/04-visuals-gtk.png`: the translucent panel is not blurred). The source says GTK 4.22's copy/paste nodes could provide it, but the bindings target GTK 4.14. Blend modes are missing too.

**The richest motion built** (`app/src/motion.tsx`, `shots/51-59`), all declarative and run natively:
- staggered spring entrances (`createMotion({ enter: "fadeInUp", delay, spring })`; overshoot visible in `51`);
- `LayoutAnimation.configureNext(spring)` on add, shuffle and remove (cards gliding, `53/54`);
- a card opening into its detail with `sharedBounds` (an intermediate frame in `55`);
- an interruptible spring sheet (`57`);
- a filter-blur transition (`58`).

CPU stayed at 0 once motion settled. The spinning square on the Visuals screen at 1280x800 cost 36 % of one CPU with cairo and 23 % with Vulkan on lavapipe (packaged app, frames not counted).

## The GPUI backend

`nsh run --target gpui` with the prebuilt `nsh-gpui-host` (needs `webkit2gtk4.1`, which is GTK 3, just to start). It runs on lavapipe Vulkan (`shots/20-23`):
- input and typing work (`21`);
- shadows, gradients and the spin work (`22`); `backdrop-blur` is not drawn either;
- its AT-SPI tree carries the `testID`s.

Against it:
- Thai combining marks are misplaced.
- The RTL field shows only its first letter (`23`).
- The spinning square used about 4 CPUs (2,014 ticks in 5 s) on lavapipe.
- The dev host used 520 MB RSS.
- `nsh package` refuses the gpui target: it is for embedding in GPUI apps.

Not a path for us.

## Layer shell

`layer-panel/` is about 40 lines of Rust:
- `nsh-platform-linux` 0.9.0 (feature `js` only) plus `gtk4-layer-shell` 0.9.0;
- `AppView::new`, loading the TSX bundle from `nsh build`;
- set as the child of a `gtk::ApplicationWindow` that `init_layer_shell()` anchors top, left and right, with `auto_exclusive_zone_enable()`.

It compiled on the first try: 3 m 42 s release at 3 jobs, giving a 41 MB binary that loads 115 libraries and uses 61 MB PSS. Results:
- The demo window was pushed below it (y = 44).
- A live clock updates.
- Real clicks and an AT-SPI action both incremented its button (`shots/80/81`).

So shell surfaces can be NSH: our own GTK host owns the surface, and NSH draws inside it.

## The CPU renderer in a rootless container

The packaged app ran in rootless podman with:
- `--network=none --cap-drop=all --read-only --userns=keep-id` and no devices (`/dev` held only the defaults, no `dri`);
- host `/usr` read-only, the session's Wayland socket and session bus mounted, `GSK_RENDERER=cairo`.

It rendered correctly (`shots/70-container-cairo.png`). Without a D-Bus session bus in the container, no window appeared within 9 s (GApplication), so agent desktops need a bus per session, which spec 02 already plans.

## Measurements

The method is `desktop/bench`'s, unchanged: `bench-nsh.py` imports `bench.py` and only adds apps. The figures are PSS of the first instance, the marginal PSS of the 2nd and 3rd, medians of 10 warm start-ups, and CPU time by scheduler accounting. The load average was 0.4 to 1.4 throughout. Raw data is in `results/bench-*.jsonl`; `tools/summarise.py` prints it.

Apps, all `nsh package --target linux` release builds with `GSK_RENDERER=cairo`:
- **`nsh-min`**: the TSX template app (a label and a button) on the **prebuilt full runner**. On aarch64 a TSX-only app cannot be re-linked smaller (x86_64 only), so it is what a TSX developer ships here.
- **`nsh-tasks`**: the demo on its Tasks screen with the virtualised `<List>`, on a runner built with the nshm and only the features it uses.
- **`nsh-tasks-each`**: the same with every row rendered (`<Each>`), as the other proofs render their lists.

The window first maps at NSH's default 390x844 and is then resized by the sway rule; sway's `geometry` field keeps reporting 390x844, but the screenshots show the window at the target size (`shots/40-packaged-800x600.png`).

| | nsh-tasks (List) | nsh-tasks-each | nsh-min (full runner) |
|---|---|---|---|
| PSS, 800x600, default / single | 67 / 47 | 66 / 47 | 81 / 69 |
| PSS, 1920x1080, default / single | 82 / 61 | 80 / 61 | 95 / 82 |
| Each further app, 800x600, default / single | 34 to 36 / 15 | 34 to 35 / 14 to 16 | 34 to 37 / 19 to 21 |
| Each further app, 1920x1080, default / single | 48 to 51 / 29 to 30 | 50 / 28 to 29 | 47 to 48 / 34 to 35 |
| CPU to first frame, median (min), ms, 800x600 default / single | 82 (47) / 41 (38) | 40 (38) / 39 (38) | 73 (49) / 57 (43) |
| CPU per one-row change, 1,000 rows, ms, 800x600 / 1080p (default) | 3.1 / 6.6 | 29 / 29 | – |
| Idle CPU / wake-ups per second | 0 / 0.1 | 0 / 0 to 0.2 | 0 / 0 |
| Threads, default / single | 12 to 14 / 11 | 12 / 11 to 12 | 9 to 10 / 8 |
| Libraries loaded | 115 | 115 | 148 (WebKitGTK and more) |
| Ships | 20.3 MB runner + 18 KB bytecode (10 MB tar.gz) | same | 59.0 MB runner + 1.2 KB bytecode (24.8 MB tar.gz) |

Reading the table:
- **GTK's default renderer without a GPU** (Vulkan on lavapipe) costs **301 MB PSS** for the minimal app at 800x600 (312 MB at 1080p), with 48 to 50 threads and about 190 MB for each further app (`bench-*-gsk-default.jsonl`). Agent desktops without a GPU must force `GSK_RENDERER=cairo`; on real GPUs this does not apply.
- **The one-row change** with every row rendered costs about 29 ms: the TSX layer re-reads 1,000 rows as JSON, then `<Each>` reconciles. With the virtualised list it is 3 to 9 ms. Both include our JSON boundary, which a typed nshm would shrink.
- **Against the earlier proofs** (desktop/bench/README.md, same method and machine type): NSH's task list at 800x600 single (47 MB) sits above React on QuickJS-ng (28) and Dioxus (40), and below React on Bun (64) and Node (79). Each further app (15 MB single) matches React/QuickJS-ng (10) and Dioxus (15 to 16).
- **Against NSH's own figures** (`docs/benchmarks`: x86_64, RTX 3060 Ti, Hyprland, 480x640, scale 1.6, RSS/USS): the TSX template app is 163/66 MB with NGL and 115/44 MB with cairo. Ours with cairo at 800x600 is 94/74 MB for the full runner, and 80/60 MB for the trimmed runner of the tasks app. That is in line, given the full aarch64 runner.

## Bugs and gaps hit

1. **The hidden host window appears.** The dev host keeps an invisible host window titled "nsh". After a build error, or a full reload, it showed as a blank white window over the app and took the clicks (`shots/12-build-error.png`, `15-stray-host-window.png`). The error overlay was blank. The GPUI host showed the same window at start.
2. **No test ids on AT-SPI with the GTK backend.**
3. **`backdrop-filter` and blend modes are not drawn on Linux.**
4. **Hidden environment variables.** `process.env` hides variables unless declared under `capabilities.process.env`, and declaring any capability turns everything else off (the app's own window needed a `windows` grant).
5. **Re-link on every change.** For an app with an nshm, every package re-links the release runner (about 2 min); runner trimming for TSX-only apps works only on x86_64.
6. **WebKitGTK in every TSX app.** The prebuilt runner links WebKitGTK 6 (and the GPUI host needs WebKitGTK 4.1), so a TSX-only app on aarch64 depends on WebKitGTK being installed.
7. **GPUI backend:** Thai marks, the RTL input field, and CPU cost.
8. Input harness, not NSH: `wtype` and `wlrctl` lose the first events and make GTK select all (reproduced with a plain GTK entry), hence `tools/vptr.py`.

## The JavaScript engine and the sandbox

- **Engine.** QuickJS-NG 0.16.2, through Longbridge's `quickjs-jit` fork of rquickjs (0.14.2, 32 patches). **No JIT is enabled** on either architecture, despite the name. An open issue reports 25 to 36 ms GC pauses (#5393).
- **Standard modules, no Rust needed:** `fs/promises`, `process` (`run`, `spawn`), `net`, `websocket`, `fetch`, `crypto`, `zlib`, `buffer`, `path`, `url`, `os`, `console`, plus a 5 MB key-value `Storage`. npm packages resolve with the `browser` condition.
- **What a TSX app cannot do without Rust:**
  - SQLite or any embedded database;
  - D-Bus, portals and system services beyond those listed;
  - Node built-ins and Node or N-API addons, and npm packages that need them or the DOM;
  - raw devices, `ioctl`, inotify (we needed Rust for file watching);
  - threads (no workers seen);
  - shared memory;
  - anything CPU-heavy, which runs in an interpreter.

  Files, network, child processes and environment variables are available, the last two under the capability rules.
- **Sandbox.**
  - An app with no `capabilities` may do everything, except raw sockets and host calls, which need naming.
  - An app that declares any capability may do only what it lists.
  - A host app embedding NSH can grant less ("grants").
  - Embedded apps have limits: a 256 MB heap, 2 s per call, 200,000 nodes. Standalone apps have none.
  - Release builds disable `eval` and freeze prototypes.
  - Rust nshm code runs with the app's full trust.

  This maps well onto our plan for sandboxed apps and agents: a per-app capability list that a host narrows. But enforcement is inside the process, so for untrusted code it complements an OS sandbox and does not replace one.

## Platform vendor: one look for every app (D49)

**Theme.** Theming is a shadcn-style token set: `background`, `foreground`, `primary`, `muted`, `border`, `ring`, `radius`, fonts and charts, in light and dark.
- An app sets it in `nsh.json` `"theme"` or at run time (`setTheme`).
- An embedding host sets it with `AppView::set_theme_overrides`, which overrides the app's tokens of the same name.
- The OS cannot. The Linux backend reads only light or dark from the settings portal and the system font, and the packaged runner never applies overrides.
- Even with overrides, colours an app writes literally (`bg-indigo-600`, `#0969da`) and Tailwind's default scales are untouched.
- NSH's own design rule is "the look of an app is the app's own", and `nsh/base` is deliberately unstyled behaviour.

**Ways for us to make NSH apps look like ours:**
1. **Our GTK theme: does not work.** NSH draws its own widgets and strips GTK styling from the few GTK widgets it uses.
2. **A published design system: the realistic route.** Our token theme plus a styled component library on top of `nsh/base`, which is meant for exactly this ("a styled layer on top"). Plus our own runner or host that injects our tokens with `set_theme_overrides`, so apps that use tokens follow the system theme, including later changes. Apps that hard-code colours would not follow; a lint or `nsh check` rule could push developers to tokens. This is the same arrangement Apple has with SwiftUI's system styles, minus enforcement.
3. **A platform backend of our own.**
   - A backend implements `MountSink` (13 methods, one required), applies 44 kinds of mount item and 68 command kinds, provides a `TextEngine` (about 16 methods), and drives `EngineControl` (about 57 methods).
   - The existing backends are 61.5k lines (Linux), 97k (Windows), 109k (macOS) and 58k (GPUI). There is a "Building a platform" doc.
   - The protocol grows with every release and is not frozen.
   - So a backend is a 60k-line, permanent commitment. It would not give us a system look anyway, since looks are drawn from the same styles. Not recommended.

## Cross-platform for outside developers (D50), desk check

**Maturity.** The macOS (AppKit and Core Animation, 109k lines, 342 tests) and Windows (Win32 and Direct2D, 97k lines, 569 tests) backends are larger than Linux's (61.5k, 373 tests). Their documented gaps are smaller than Linux's, mostly mobile-only features.

**Look.** An app looks the same on every platform: it carries its own design, not the host's.
- Native pieces appear at the edges: `NSMenu` and `NSAlert` on macOS, along with `NSVisualEffectView` and "Liquid Glass" options; Win32 menus on Windows.
- Text inputs are native, and the system font is used.
- Windows draws everything itself.

For us this is a good fit: an app written for our OS in our style also runs on macOS and Windows, but there it looks like ours, not like a Mac app.

**Docs.**
- About 31k lines of guides, 20k of element reference and 10k of module reference, plus 25k lines of contributor docs and agent skills.
- Generated TypeScript types.
- A CLI covering init, run, test, check, build, package, nshm packages and signing.
- No visual inspector or editor plug-in found.

**API stability.** A strict append-only policy is written, enforced by compatibility tests. But "no release is recorded yet", "nothing is frozen", and every minor release from 0.5 to 0.9 lists breaking changes. The Rust and backend protocol is explicitly unstable.

## State of the art against macOS (D51)

**Animation.** Close to SwiftUI and Core Animation in scope, all declarative and native:
- transitions on colour, transform, opacity, radius, shadow and filter, with springs;
- keyframes and motion presets with enter and exit;
- animated values driven by gestures;
- layout animation;
- shared elements and shared bounds;
- navigation transitions and shader page transitions;
- 3D transforms and reduced-motion support.

Everything we tried works on Linux (`shots/51-59`). Missing on Linux: blur behind (`backdrop-filter`), blend modes and window backdrops. On macOS NSH reaches `NSVisualEffectView`, so a developer moving from macOS loses vibrancy here until the GTK 4.22 path is wired.

**Agent control by default.**
- Every app has an AT-SPI tree with roles, labels, states, a press action and editable text, with no developer effort.
- Stable ids need `testID` and are not on AT-SPI on GTK today.
- No in-process agent API in production; the attach and trace tools are dev-only.
- Better than GTK or Qt apps by default; short of our spec until the id gap is fixed.

**Accessibility by default.**
- Text, pressables and inputs are exposed automatically, and `nsh/base` components set proper roles.
- Gaps on Linux: no `accessible` grouping and no custom actions; live regions are emulated.
- No screen reader was tried.

## Maturity and risk

- **Age and pace.**
  - Repo created 2026-10-14, so two months old.
  - 15 releases (0.1.0 to 0.9.0, about weekly) plus nightlies.
  - About 4,500 commits, roughly 100 a day.
  - 226 contributors. The top 1, 3 and 5 contributors make 34 %, 55 % and 60 % of commits.
- **Who.** Funded by Longbridge, which builds it for its own apps. There is no governance document. The core design record is in a private repository.
- **Contributions.** CONTRIBUTING welcomes PRs written entirely by AI; about a quarter of recent commits carry agent trailers.
- **Issues.** 46 open issues and 23 open PRs (1,203 issues in total). Linux-specific open issues are few.
- **Tests.** About 10,500 Rust tests and 319 TSX test files. CI runs on Ubuntu x86_64 only, with **no aarch64 CI**.
- **Linux completeness.** Mostly finished. The gaps are listed above, plus: no window levels or positions, no share sheet, no WebView `evaluate`, no colour picker, no video rate.
- **Licences.**
  - NSH is Apache-2.0.
  - Of 929 crates, the notable exceptions are MPL-2.0 (`option-ext`, GPUI tree only), `self_cell` (Apache or GPL), `webpki-roots` (CDLA-Permissive-2.0) and `xxhash-rust` (BSL-1.0).
  - Nothing copyleft in the Linux runtime path that we found. Not a full audit.

## Building it from source offline (D18)

- **Toolchain.**
  - Rust stable, `rust-version` 1.97, not pinned by a toolchain file.
  - All dependencies come from crates.io, including Longbridge's forks (`quickjs-jit`, `lb-wry`, `gpui-*`, `zed-*`); there are no git dependencies, so `cargo vendor` works in principle.
  - No Node is needed. The bundler (rolldown and oxc) is Rust inside the `nsh` CLI.
- **Network use by the tools.**
  - The Linux runtime build has no build-time downloads.
  - `nsh check` downloads TypeScript 7 from npm, unless `--tsc`/`NSH_TSC` is given.
  - `nsh package` on x86_64 downloads an `ld.lld`-based linker component on first use, and falls back to the system `ld.lld`.
  - `nsh package` of an nshm app builds a runner from crates.io sources.
  - All of these would need pinning or vendoring.
- **System libraries.** GTK 4.14 or later, Pango, WebKitGTK 6 (optional at runtime build), GStreamer (loaded lazily), and SQLite in our case. All are in freedesktop-sdk except possibly WebKitGTK, which matters for D18.
- **Not tried.** Building NSH itself from source, which this spike did not need; only the runner and the panel were compiled from crates.io.

## Supply chain

The install script was read and not run. It does a plain curl, a SHA-256 check, and installs to `~/.nsh` with a link in `~/.local/bin`. Release archives were downloaded from GitHub inside the machine instead, and their SHA-256 sums matched GitHub's recorded digests:

| File | SHA-256 |
|---|---|
| `nsh-linux-arm64.tar.gz` (v0.9.0) | `5b9b3d87e7d710413bea63b3a50f16906da379d2f5180a9031a9e422ae5445a0` |
| `nsh-gpui-linux-arm64.tar.gz` (v0.9.0) | `442f3360525a284b877318ac83448326032f33b510306546405cfe4b460fbafd` |
| source tarball v0.9.0 | `64f3df1a489d9ac7ae9d620e6b78634f93d7c6d651d1e2a1beb42fcc82786948` |
| `install.sh` (read only) | `d039ee787c40ec38d23897b8dc6d7887bfe60736e0951619c9fd37fdde4192a2` |

The container image used for step 9 was `fedora-minimal:44`, digest `sha256:9b693c975bac1f1ed57bf39bbd06577b48109386f11412b59539379dbd006e42`.

**Telemetry.** NSH has none, and no automatic update check: `nsh upgrade` runs only on request. The hosted MCP server and docs site were not used.

## Verdict per requirement

| Requirement | Verdict |
|---|---|
| React-like DX, UI as code, Tailwind, no CSS files | **Yes.** Solid-style signals, TSX, Tailwind v4 classes checked at build time |
| Hot reload that keeps state | **Mostly.** About 75 ms; module state kept, edited component's state reset |
| TypeScript and Rust | **Yes.** TSX on QuickJS-NG, Rust nshm crates and Rust-only apps; no Node (see what TSX cannot do) |
| SQLite live queries | **Yes, through Rust** (an nshm we wrote); works across processes |
| Text, i18n, accessibility | **Mostly.** Shaping and bidi correct; AT-SPI tree drivable; IME unverified; test ids missing on AT-SPI |
| Native performance | **Good.** 38 to 50 ms CPU to first frame, 15 MB per further app pinned, 0 idle CPU; one-row change 3 to 29 ms |
| GPU-first with CPU fallback | **Yes.** GTK's renderers; cairo works in a device-less container; without a GPU GTK's default (lavapipe) costs 300 MB, so force cairo |
| Our modern look, blur | **Mostly.** All but blur behind panels on Linux |
| Draw only what changed, idle at zero | **Yes.** 0 % idle, 0 to 0.2 wake-ups per second |
| Agent-first semantic tree with stable ids | **Partly.** Tree and actions yes; ids not exposed on GTK |
| MIT project, built from source offline, pinned | **Feasible, not tried.** Apache-2.0, crates.io only; tools fetch TypeScript and a linker, to vendor |
| Platform vendor look (D49) | **Only as a design system plus our runner's theme overrides**; not via the OS |
| Cross-platform (D50) | **Strong on paper.** macOS and Windows backends larger than Linux's; app keeps its own look everywhere |
| State of the art (D51) | **Close on animation; behind on blur and on default agent ids** |

## Files

| Path | What |
|---|---|
| `app/` | The demo (TSX) and the `kit-sqlite` nshm |
| `layer-panel/` | The layer-shell panel: Rust host and TSX bundle |
| `env.sh`, `sync.sh`, `input.sh`, `tools/vptr.py` | Session, sync into the machine, and persistent virtual pointer and keyboard |
| `hotreload.sh` | Hot-reload timings |
| `bench-nsh.py`, `run-bench.sh`, `tools/summarise.py` | desktop/bench's method on the NSH packages |
| `tools/a11y.py` | AT-SPI tree dump, actions and text by name or id |
| `tools/stop.sh`, `tools/windows.py`, `tools/gtk-entry.py` | Helpers |
| `results/` | Raw JSONL, library lists, screenshots |

## Questions for the owner

1. Is a two-month-old, single-company framework with no stability promise acceptable as the base of the platform's developer story, if we pin versions and are ready to fork? A fork means about 1.35M lines of Rust.
2. For D49, is "our look as a design system and component library on top of NSH, injected by our runner" enough? Or must the OS impose the look on apps that hard-code their colours?
3. Is giving up blur behind translucent panels acceptable until NSH wires GTK 4.22's copy and paste nodes? We could contribute that fix.
4. Should we plan to contribute upstream (the AT-SPI id, blur)? CONTRIBUTING accepts agent-written PRs.

## A Linux backend without GTK

This is desk work on the v0.9.0 source, added after D54 and D55: NSH with a non-GTK backend, tuned for speed, with our own text input and accessibility. Line counts include each crate's tests. Paths are in the NSH repository.

### Answer in brief

- **The interface is small.** It is four interfaces, and only a handful of methods are required.
- **The work is large.** Each backend implements every element, style and behaviour of the protocol itself. They are 58k to 109k lines each.
- **There is no shared drawing layer.** Each backend keeps a retained tree of its own view objects and draws them with the toolkit's primitives. The self-drawn backends (Windows, GPUI) paint the whole tree themselves. That is exactly the shape of a Vello-on-Wayland backend.
- **Fork the GPUI backend, not GTK's.** The best starting point is the GPUI backend (or the Windows one it was derived from). Keep its retained tree, input, editing, AccessKit and canvas logic, and replace its painting, windowing and text with Vello, smithay-client-toolkit and a Rust text stack.
- **Size.** Expect 45k to 65k lines and two to three months for a few coding agents with review before it matches what our apps use.
- **The main risk is keeping up.** The Linux backend changed by about 14k lines in the two weeks from 0.7.0 to 0.9.0. The design record behind the core is private, and upstream will not take a new platform in-tree.

### 1. The platform interface

A backend has four jobs, each with one interface (`website/docs/platform-extensions.md`, "Building a platform"):

| Interface | Where | Size | Required |
|---|---|---|---|
| `MountSink` (engine → backend) | `crates/nsh-engine/src/lib.rs:836`, 98 lines | 13 methods | 1 (`submit(MountBatch)`). The rest have defaults: frame requests, main-thread tasks, resize notices, errors, content height, tree order. |
| `MountItem` (what a batch holds) | `crates/nsh-core/src/mount.rs`, 1,312 lines | 44 variants, from `Create`/`Insert`/`Frame`/`ViewStyle`/`Text` to `Animation`, `LayoutAnimation`, `Shader`, `GpuView`, `Gestures`, `Accessibility*` | All must be applied, but the docs say to skip "the kinds the platform does not show". |
| `TextEngine` (layout asks the backend to measure text) | `crates/nsh-core/src/text.rs:1500`, 142 lines | 15 methods | 3 without defaults: `prepare`, `measure`, `layout`. Optional: hit testing, caret and range rectangles, baselines, font registration. |
| `EngineControl` (backend → engine: input, scroll, focus, sizes) | `crates/nsh-engine/src/lib.rs:1875` | about 57 public methods | The backend calls those it needs. |

There are also 68 `Command` variants (`crates/nsh-core/src/ops.rs`, 4,669 lines) that the engine runs and that may reach the backend. And `ViewStyle`, `TextStyle` and element props: `style.rs` alone is 6,152 lines of types a backend has to draw.

**Platform-neutral:** `nsh-core` (311k lines), `nsh-engine` (64k) and `nsh-js` (77k, the QuickJS host and modules), plus `nsh-base` (266k, components). These contain:
- the reactive graph;
- layout;
- Tailwind and style resolution (`tailwind` 9.5k, `style.rs` 6.2k);
- animation timing (`animation` 10k, `transition.rs` 2.2k);
- scroll physics (`scroll*` 4.3k);
- list diffing and virtualisation (`list_diff.rs` 1.5k);
- navigation decisions;
- the editing model of a text input (`text_edit.rs`, 887 lines, "the Windows and GPUI backends draw it with their own text engines");
- cross-text selection (`selection.rs` 4.5k);
- accessibility props (`access.rs` 5k);
- the canvas display list (`canvas*` 5.2k).

**In each backend:** applying batches to views, drawing every decoration, text layout and drawing, input routing and focus, scrolling views, text inputs, accessibility mapping, popups and menus, windows, and system services.

**The GTK backend (61,529 lines) by area:**

| Area | Files | Lines | GTK glue or reusable logic |
|---|---|---|---|
| Windowing, app lifecycle, window chrome | `window.rs` 3,771, `surface.rs` 2,036, `app.rs` 1,248, `chrome.rs` 1,019, `quit_request`, `login_item`, `session`, `presenting`, `desktop_file`, `lib` | 9,370 | Mostly glue (GtkWindow, GdkSurface, xdg). The rules (window model v2, close and quit requests) are reusable as logic. |
| Batch application and view tree | `mount.rs` 590, `view.rs` 1,889 | 2,479 | Glue: one GtkWidget per node. Rewrite as a plain retained tree (Windows and GPUI already have one). |
| Drawing | `decor.rs` 1,672, `image.rs` 2,011, `canvas.rs` 3,106 (+294), `shader.rs` 1,672, `gpu.rs` 358, `decor/bench` 135 | 9,248 | Glue to GSK and cairo. The order and rules of what to draw are reusable; every call is rewritten. |
| Text and text input | `text.rs` 4,910 (Pango), `text_input.rs` 2,726 (GtkText/GtkTextView), `selectable_view.rs` 1,252 | 8,888 | Glue (Pango, GtkText, IM). A new backend writes its own `TextEngine` and editor; the GPUI backend's `text.rs` (4.8k) and `text_input.rs` (3.2k) are the model. |
| Input, keyboard, focus, scrolling, file drop | `input.rs` 4,157, `key_focus.rs` 1,988, `keyboard.rs` 1,025, `keymap.rs` 967, `scroll.rs` 832, `file_drop.rs` 1,141, `xtest.rs` 492, `synth.rs` 180 | 10,782 | Half and half: event plumbing is GTK; hit testing, gesture and focus rules are logic, but written against GTK types. |
| Accessibility and agent driving | `access.rs` 3,126, `agent.rs` 714 | 3,840 | GtkAccessible glue. Rewrite on AccessKit (the GPUI backend's `access.rs`, 2.2k, already does). |
| Animation and frame pacing | `transition.rs` 314, `animation.rs` 86, `fps.rs` 914 | 1,314 | Thin: timing is in core; the backend ticks the frame clock and applies values. |
| Navigation (stacks, tabs, sheets) | `navigation.rs` 2,207 | 2,207 | Logic with GTK hosting. |
| Lists | none of their own | 0 | Virtualisation and diffing are in core; the backend sees views. |
| Menus, popups, dialogs, system services | `system.rs` 2,320, `popup.rs` 895, `menu_style.rs` 476, `tray.rs` 931, `global_shortcut.rs` 912, `notifications.rs` 645, `links.rs` 709, `file_requests.rs` 217 | 7,105 | Glue (GtkPopover, portals through GIO). Ours would be our own popups on layer or xdg popups, plus portals through zbus. |
| Media | `gst.rs` 726, `sound.rs` 837, `audio.rs` 566, `sound_off.rs` 80 | 2,209 | Mostly reusable (GStreamer, not GTK), except video display (`gtk::Video`). |
| Web views and native components | `native.rs` 1,152, `native/web*.rs` 2,002 | 3,154 | WebKitGTK glue. Out of scope for a self-drawn backend (no web views, or a separate process). |
| Dev host and tests | `dev.rs` 783, `gtk_test.rs` 150 | 933 | Glue. |

In short: about 85 % of the GTK backend is GTK calls or logic written against GTK objects. Little of it moves as is; the logic a new backend needs is better taken from the self-drawn backends.

### 2. Is there a drawing abstraction?

No shared one. There is no display list, scene or layer tree in `nsh-core`. The only recorded drawing is the `<canvas>` element's operation list, which "platforms replay natively" (`crates/nsh-core/src/canvas.rs:1`). Each backend maps nodes onto its toolkit:
- **Linux:** one `GtkWidget` per node, whose `snapshot` emits GSK nodes (`docs/dev/linux.md:54`).
- **macOS:** one AppKit view and CALayer per node; text drawn with CoreText into the layer; shape layers for complex borders (`docs/dev/macos.md:396`).
- **Windows:** "each node is an `NshView`, a retained view the core placed at its frame. A surface's window draws the whole tree with Direct2D into a flip-model swap chain" (`crates/nsh-platform-windows/src/lib.rs:1`, `render.rs` 6,577 lines).
- **GPUI:** the same retained `NshView` tree, painted as one GPUI element "with GPUI's primitives (quads, shadows, paths, glyphs, images)" (`crates/gpui/nsh-platform-gpui/src/lib.rs:1`).

So the self-drawn pattern exists twice already: a retained tree of plain structs, a painter that walks it in a fixed order (shadows and background, content, children, border, hosted items), and the backend's own text and editor. A backend that paints into a Vello scene on wgpu, with Vello's CPU renderer or tiny-skia as the CPU path, on smithay-client-toolkit, is a natural fit. The painter is the piece that changes: Vello's paths, gradients, blurred rounded rectangles and clips cover what `render.rs`/`decor.rs` draw. Blur behind panels and filter blur would be our own work in either renderer.

### 3. The GPUI backend's problems, and whether to start from it

| Problem seen | Whose limitation | Evidence |
|---|---|---|
| Cannot be packaged | NSH's policy, by design | "The GPUI backend is for embedding… It is not a standalone desktop backend, and it does not follow AppKit, Win32 or GTK feature for feature" (`CONTRIBUTING.md`, The GPUI backend). Application, window, menu and system features are out of its scope. |
| Thai marks misplaced | Most likely GPUI's text system | NSH's GPUI backend "shapes each paragraph once… with GPUI's text system" and only places the glyphs it is given (`gpui/nsh-platform-gpui/src/text.rs:1`). Not traced to a line in GPUI. |
| RTL field shows one letter | NSH's backend: its editor is NSH's own | `text_input.rs` (3,208 lines): "an editor of nsh's own, laid out with GPUI's text system". Static RTL text in the same backend was right, so the bug is in that editor. |
| About 4 CPUs for one spinning square | GPUI plus software Vulkan | GPUI has no CPU renderer, so on lavapipe every frame is rasterised in software by the GPU driver emulation. The backend repaints the surface element while something animates. It would cost little on a real GPU; it shows why a CPU path must be a renderer of its own. |
| Other documented gaps | GPUI's primitives | Opacity per colour, not per group; text and borders not cut by rounded clips; no `filter: blur()`, `backdropFilter` or `mixBlendMode`; text stays upright under rotation (`website/docs/gpui.md`, Differences). |

The GPUI backend is actively developed: 124 commits touched it from 2026-11-14 to 2026-12-14. For comparison: Linux 256, Windows 316, macOS 408 (GitHub commit counts by path). It grew from 55,048 to 58,363 lines between 0.7.0 and 0.9.0. But upstream treats it as an embedding target only: new features need not reach it, and porting features to it "is not a contribution in itself".

**As a starting point it is the better one.** It already has:
- a retained tree and a whole-tree painter;
- its own `TextEngine` with bidi reordering (`unicode-bidi`);
- its own editor on core's `text_edit.rs`;
- AccessKit (`access.rs` 2,208);
- canvas replay (4,491);
- input, scrolling, transition and navigation logic. Its `lib.rs` says this is "the Windows backend's"; `input.rs` shares 1,633 identical lines with Windows' and `navigation.rs` 832.

What is GPUI-specific and would be replaced:
- painting: `render.rs` 998, `decor.rs` 746, parts of `image.rs`/`canvas.rs`;
- windowing and the app loop: `window.rs` 2,626, `app.rs` 1,368, `surface.rs` 1,215;
- the text system calls in `text.rs`.

What it lacks, by scope, and we would port from the GTK backend's logic or write: window chrome and the app, menus and popups, system services, file drop, the dev host.

### 4. Size, effort and risk of a self-drawn Wayland backend

| Part | Basis | Estimate (lines) |
|---|---|---|
| Retained tree, batch application, input, focus, scrolling, navigation, transitions | Fork of the GPUI or Windows logic | 15k to 20k (mostly kept) |
| Painter on Vello (wgpu) with a CPU path (vello_cpu or tiny-skia), images, canvas replay, shaders and GPU views | Rewrite of `render`/`decor`/`image`/`canvas` | 10k to 14k |
| Text engine (Parley or HarfRust with swash, fontconfig) and our own editor with text-input-v3 IME | GPUI `text.rs` and `text_input.rs` as models, core's `text_edit.rs` | 8k to 10k |
| Windowing on smithay-client-toolkit (xdg, layer shell, popups, fractional scale, cursor, clipboard, DnD) and the app loop | New | 6k to 9k |
| Accessibility on AccessKit (its Unix adapter speaks AT-SPI) | GPUI `access.rs` | 2k to 3k |
| Popups and menus, alerts, portals (file chooser, notifications), global shortcuts | Partly new | 4k to 6k |
| Dev host, test hooks, agent driving | From the GPUI and GTK backends | 2k to 3k |
| **Total, with tests** | | **about 45k to 65k** |

**Effort.** Two to three months for three or four coding agents under an orchestrator with review, to reach what our apps use: everything the demo did, plus popups, IME and AccessKit. That assumes a working Vello and SCTK base and leaves out web views and video. Parity with the GTK backend's full feature list would take longer. Ongoing upkeep is a permanent share of one agent, because of the churn below.

**Risks:**
- **Protocol churn.** The named traits are stable:
  - `MountSink` did not change between 0.7.0 (2026-11-25) and 0.9.0 (2026-12-09);
  - `TextEngine` changed by 20 lines;
  - `MountItem` gained one variant (43 → 44, `GpuView`);
  - `Command` went from 69 to 68.

  But what flows through them moves fast:
  - `ops.rs` changed by 461 lines;
  - `nsh-core/src/text.rs` by 678;
  - `nsh-engine/src/lib.rs` (which holds `EngineControl`) by 2,548;
  - `nsh-core` grew from 250k to 311k lines.

  The backends absorb it: the Linux backend grew from 47,222 to 61,529 lines, with 13,897 changed diff lines in 43 files; Windows from 71,937 to 97,251. An outside backend must follow at that pace or pin NSH and fall behind. The docs say so: "the mount items, the text engine and the events are NSH's protocol and grow with each release. Pin the NSH version… and release the platform again for each NSH release."
- **Private design notes.** "The design behind NSH's core mechanisms lives in the private repository `longbridge/nsh-docs`: key algorithms, inner data structures and protocols… tuning, thresholds" (`AGENTS.md`, Core design record). Contributors without access write "Maintainers" in the PR's design-record field. We would work from the public `docs/dev` (25k lines) and the code.
- **Upstream acceptance.** Out of tree is the supported route: "A platform built outside NSH lives in a repository of its own, on the API NSH's own backends use", shipped as an `nsh-platform-<name>` program the CLI calls for unknown `--target`s. The worked example is a WeChat Mini Program platform by the lead maintainer. In tree is unlikely: CONTRIBUTING says a feature "that would need a new section or page of its own… opens a new direction… needs a maintainer's agreement on an issue first, and it is rarely accepted". A new platform would also add to their rule that features work "the same on every platform NSH supports". Expect to carry it ourselves.
- **Fidelity work Vello does not give.** Backdrop blur, filter blur, blend modes and 3D transforms of text need our own passes. These are the visuals the owner wants and the GTK backend also lacks.

### 5. macOS text inputs (D53)

Yes: real AppKit controls. `crates/nsh-platform-macos/src/text_input.rs` opens with "Text inputs: an `NSTextField` (single line; `NSSecureTextField` for `secureTextEntry`) or an `NSTextView` in an `NSScrollView` (`multiline`) at the content box the core laid out". The fields are subclassed only to hear delegate callbacks, and NSH draws only the decoration around them. Input methods use AppKit's marked text. `docs/dev/macos.md:408` says the same. Static text is CoreText drawn into the view's layer, not `NSTextField` labels.
