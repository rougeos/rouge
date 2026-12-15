# Proof: Rune as the desktop's UI framework

Time-boxed proof, 2026-12-14. Rune is the MIT-licensed Rust UI framework at github.com/anomalyco/rune. It was pinned to commit `2276b3d` on its `dev` branch (2026-12-14 23:40 UTC; it has no releases) and built from source in the shared Fedora 44 aarch64 machine. The same demo was built as in the Xilem, GPUI and Dioxus proofs, and it was measured with the `desktop/bench` method so the numbers line up.

No real GPU was available. "GPU path" below means wgpu on Mesa's software Vulkan driver (lavapipe), which says nothing about speed on real hardware. Everything else ran on Rune's own CPU painter.

## Verdict

**Rune is the most complete and the fastest candidate measured so far. It is also the riskiest to depend on.**

Almost everything its README claims held on Linux, where the other candidates broke:
- Korean renders correctly.
- Input methods place the candidate window correctly.
- Right-to-left fields align right.
- Setting a field's text over AT-SPI works.
- The layer-shell panel needs no code of our own.
- Backdrop blur renders, even on the CPU painter.
- The headless and agent tools are better than anything we planned to build.

On the CPU painter it is the cheapest framework to start (10 ms of CPU for the minimal app, 25 ms for the task list) and among the cheapest per change (5 to 17 ms for a one-row change in 1,000 rows). It costs nothing at rest.

Its memory is middling:
- 34 to 38 MB with one malloc arena, but 64 MB with the default arena settings.
- As shipped, it loads a software GPU device in the background, which adds about 100 MB on a machine with no GPU.
- The binary is 37 to 39 MB.

The risks are structural, not technical:
- The code base is about 3.1 million lines of Rust, eight weeks old, and written almost entirely by AI agents. About 7,500 pull requests have been merged, nearly all from two people and their bots.
- It does not take pull requests.
- It carries heavily patched forks of winit, wgpu-hal, Parley and AccessKit.
- The API changes daily.

Adopting it means pinning a revision and either staying on it or tracking a firehose. We could not upstream a fix; we would ask its agents and wait.

**For the owner's two questions.**
- **Driving Rune from TypeScript works.** A Node or Bun process sends a tree and receives events. In a two-hour prototype, springs and transitions kept running in Rust while JavaScript was blocked. A product-quality layer is a few weeks of our own work on top of Rune's existing embedding crate, but it would be chasing a moving target.
- **Hot reload works for edits inside functions.** They are patched into the running app in 0.65 to 1.2 s, with state kept. Adding state or editing a library crate restarts the app (8.6 to 17 s), and the state is lost unless the app implements Rune's opt-in save-and-restore hook.

## Step table

| # | Step | Result | Evidence |
| --- | --- | --- | --- |
| 1 | Wayland window, pointer and keyboard, scale 1.5, GPU path and CPU painter | Works | `results/live-*-cpu.png`, `live-*-vk.png`, `interact-cpu.json`, `interact-vk.json` |
| 2 | Counter, text field, derived state, async load, list | Works | `live-basics-*.png`, `interact-*.json` |
| 3 | SQLite task list with live queries, external writes, 10,000 rows | Works | `external-write-*.png`, `headless/tasks.png`, `headless/big.png`, row timings below |
| 4 | Developer experience | Good, with caveats | [section 4](#4-developer-experience) |
| 5 | Accessibility (AT-SPI) and agent tools | Works; the best of any candidate | `atspi-text-tab.txt`, `atspi-tasks-tab.txt`, `headless/tasks-tree.json` |
| 6 | Text in ten scripts, right-to-left editing, fcitx5 Chinese | Works, Korean included | `live-text-*.png`, `headless/text.png`, `ime-preedit.png`, `ime-committed.png` |
| 7 | Layer-shell panel, exclusive zone, popup | Works (one inspect-socket bug) | `panel-closed.png`, `panel-open.png` |
| 8 | Visuals and motion | Works; blur works on the CPU painter | `live-visual-*.png`, `live-spring-*.png`, `live-transition-mid-*.png`, `live-shuffle-mid-*.png` |
| 9 | Platform style | Themes as data plus a component library; no system-wide theme hook | [section 9](#9-platform-style) |
| 10 | CPU painter in a rootless container with no devices | Works: no `/dev/dri` and no GPU libraries; the default build fell back to the CPU painter by itself | `container.txt`, `container-cpu.png` |
| 11 | Hot reload | Works with caveats: edits inside functions are patched in about 1 s with state kept; new state and library edits restart the app | `hot.json`, `hot-dev.log` |
| 12 | Partial repaint and idle | Idle is free; partial repaint exists | measurements below |
| TS | Driving Rune from TypeScript (Node, Bun) | Prototype works | `ts/app.ts`, `app/tshost`, `ts-node.png`, `ts-runs.jsonl` |

## What Rune is, in plain terms

- **State and view.** An app is one state struct `S` and a function `view(&S, &mut Cx<S>) -> El` that builds a tree of elements with builder methods (`row().gap(8.0).child(...)`). There is no UI macro. Handlers are closures `|s: &mut S, tx: &mut Tx|` that mutate the state; after a handler the view runs again. `AppSpec` also takes `init`, an optional `setup(&mut S, Waker)` for background wake-ups, and `poll(&mut S, now, &mut Tx)`, which runs at the start of each frame.
- **Identity and reuse.** `.key(..)` gives an element identity, so retained state (scroll offset, focus, field selection, running animations) follows it across view runs. `memo(id, version, || El)` reuses a subtree while `version` is unchanged; that is how a 1,000-row list rebuilds one row. There are also signal-like `Tracked` reads and `Selector`s.
- **Diffing and layout.** The new element tree is diffed against the retained one by key. Layout is Taffy (flexbox and grid) through builder methods.
- **Renderer.** One instanced "uber-quad" pipeline on wgpu (Metal natively on macOS) draws rounded rectangles, borders, gradients, shadows and text. A CPU painter (`cpu-boot`) draws the same instances in software and presents through `wl_shm`.
  - On Linux the default (`CpuFirst::Auto`) paints the first frame on the CPU, creates a GPU device on a background thread, and hands the window to the GPU when it is ready.
  - If the only adapter is a software one (lavapipe, llvmpipe), the window stays on the CPU painter "until a frame needs the GPU" (layer blur, shaders, some effects).
  - `RUNE_CPU_FIRST=only` never creates a GPU device; `RUNE_CPU_FIRST=off` goes straight to the GPU.
- **Threads.** Input, `poll`, the view, layout, animation sampling and painting all run on the main thread (ARCHITECTURE.md, "Single-thread frame model"). Background work goes through `rune::task::spawn`, `Latest<T>` and service threads, which wake the UI with a `Waker`. **If app code blocks the main thread, everything stops, animations included.** The exception is opt-in retained layers presented on a separate thread. A planned two-thread design is in its PLAN.md.
- **Animation.** Animations are retained tracks keyed by element, sampled each frame without re-running the view.
  - `.motion(Spring::new(duration, bounce))` animates layout and paint changes.
  - `.transition(Transition::...)` animates insertion and removal.
  - `.matched(id)` gives shared-element transitions.
  - `.looping(LoopSpec::...)` gives renderer-owned loops.
- **Windows and overlays.** Rune vendors and patches winit for windows. Overlays are `wlr-layer-shell` surfaces on Wayland, `NSPanel` on macOS, and tool windows on Windows, each with its own state and `OverlayHandle`.
- **Agent tooling** (the `tooling` feature):
  - `--snap`, `--tree`, `--scene`, `--script` and `--video` run any app headless.
  - `--inspect-socket` opens a JSON-RPC socket with `tree`, `tree.diff`, `find`, `action`, `input`, `snap`, `wait`, a virtual `clock`, `window.resize`, recording and `quit`.

## How the evidence was gathered

- Rune sources: a tarball of commit `2276b3d` in the machine (`~/rune-spike/rune`), used through path dependencies. Rust 1.99.1, as its `rust-toolchain.toml` pins.
- Our code (`app/`):
  - `minimal` (heading and button).
  - `demo`: tabs Basics, Tasks, 10,000 rows, Text and Visual.
  - `livedb`: the spec 10 live-query layer on rusqlite.
  - `panel`: layer shell.
  - `tshost`: the TypeScript host.
  - `vinput`: a persistent virtual pointer, copied from the Dioxus proof.
  - `ts/app.ts`: the TypeScript side.
- Live tests run in a headless sway at scale 1.5 with real compositor input (`dev/session.sh`, `dev/input.sh`, `dev/interact.py`), on both the CPU painter and the lavapipe path.
- Measurements use `desktop/bench/bench.py` unchanged (`dev/bench_rune.py` adds the Rune apps; `dev/bench-all.sh` runs it). Raw data is in `results/bench-*.jsonl` and the tables in `results/summary.md`.
- Three other agents were building in machines that share the kernel and 16 GB of memory. The load average is recorded beside every timing. CPU time and minimum-of-many are preferred.

## Measurements (`desktop/bench` method)

Release builds, stripped. Three painter configurations of the same binaries:
- **CPU painter** (`RUNE_CPU_FIRST=only`): no GPU device at all.
- **As shipped** (default `Auto`): CPU frames, plus a lavapipe device created in the background that is never used for these apps. `RUNE_GPU_LOG=1` shows the adapter and no hand-over.
- **GPU path** (`RUNE_CPU_FIRST=off`): wgpu on lavapipe.

The painter in use was confirmed from `RUNE_GPU_LOG=1` (adapter lines, "the window stays on the CPU renderer until a frame needs the GPU", or "a surface draws with wgpu Vulkan on llvmpipe") and from the mapped libraries: 15 for the minimal app on the CPU painter against 49 with Mesa loaded (`results/libs.txt`).

Configurations: "default" is all 9 vCPUs; "single" is pinned to one CPU with `MALLOC_ARENA_MAX=1`, as in desktop/bench. Load average 0.7 to 5.3 during the runs.

**Headline, comparable with desktop/bench's table**

| | Rune, CPU painter | Rune as shipped (CPU-first, lavapipe loaded) | Rune, GPU path (lavapipe) | Xilem | Dioxus | GPUI (lavapipe) |
| --- | --- | --- | --- | --- | --- | --- |
| PSS task list, 800x600 (default / single) | 84 / 52 | 191 / 130 | 285 / 204 | 16 | 40 to 42 | 185 to 192 |
| PSS task list, 1920x1080 (default / single) | 66 / 58 | 207 / 143 | 303 / 218 | 24 to 37 | 56 to 92 | 236 to 355 |
| PSS minimal, 800x600 / 1920x1080 (default) | 64 / 65 | 168 / 183 | 256 / 279 | 22 / 29 | 28 / 82 | 168 / 328 |
| PSS minimal, single, 800x600 / 1920x1080 | 34 / 38 | 113 / 126 | 188 / 200 | 14 / 19 | 28 / 50 | 167 / 213 |
| Each further app, 800x600 (default / single) | 38 to 43 / 9 to 14 | 100 to 109 / 44 to 48 | 175 to 182 / 98 to 102 | 6 to 16 | 9 to 17 | 81 to 92 |
| Each further app, 1920x1080 (default / single) | 49 to 55 / 21 to 33 | 50 to 121 / 58 to 61 | 186 to 202 / 116 to 121 | 14 to 22 | 27 to 66 | 137 to 272 |
| CPU to first frame, task list (min, ms) | 25 (19 at 1080p) | 44 (35) | 141 (51) | 58 | 36 | 495 |
| CPU to first frame, minimal (min, ms) | 10 (7) | 24 (16) | 50 (78) | 31 | 24 | 454 |
| CPU per one-row change, 1,000 rows (ms) | 5.3 to 16.8 | 6.9 to 17.2 | 11.7 to 17.4 | 99 to 102 | 13 to 24 | 16 to 45 |
| Idle CPU / wake-ups per second | 0 / 2 to 4 | 0 / 2 to 4 | 0 / 2 to 4 | 0 / 2 | 0 / 2 | 0 / 2 to 4 |
| Threads, default / single | 16 to 17 / 9 to 10 | 35 to 37 / 9 to 11 | 48 / 11 to 12 | 7 / 7 | 18 / 5 | 59 / 16 |
| Ships (stripped) | 37 MB (minimal), 39 MB (demo), one binary linking only libc | same | same + Mesa | 20 MB | 35 MB | 28 MB + Mesa |

Reading it:
- **Start-up is the best measured.** 10 ms of CPU to the first frame of a minimal window, 25 ms for the task list with SQLite and 1,000 rows. The CPU painter paints frame 1 without waiting for any GPU.
- **The default build pays about 100 MB on a machine without a GPU** for a lavapipe device it never uses: the "as shipped" column against the CPU painter column. On a machine with a real GPU this cost becomes the real driver's, which we could not measure. On cloud desktops with no GPU we would set `RUNE_CPU_FIRST=only`, or Rune should skip software adapters it is not going to use.
- **Default memory is inflated by threads.** 16 to 17 threads and glibc's per-thread arenas: 64 MB against 34 MB with one arena for the minimal app. The same effect was seen in Dioxus. The pinned single-arena figures (34 to 38 MB minimal, 52 to 58 MB task list) are the fair comparison with Xilem's 14 to 24 MB and Dioxus's 28 to 50 MB. Rune is heavier than both but in the same range. Each further app costs 9 to 33 MB with one arena.
- **A one-row change is cheap.** The view re-runs over 1,000 rows, `memo` skips the 999 unchanged rows (`DEMO_TRACE` shows only `build task-row 2` after an external write), and the CPU painter repaints the changed region. 5 to 6 ms at 800x600 and 11 to 17 ms at 1920x1080, against 13 to 24 ms for Dioxus and about 100 ms for Xilem.
- **Idle is free.** 0 % CPU and 2 to 4 context switches per second, the same as the others.

**Continuous animation** (Visual tab with two loops, a spinner and three sliding blobs behind a backdrop blur; frames counted through the inspect socket):

| | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
| --- | --- | --- | --- | --- |
| CPU painter | 20.8 ms/frame, 31.7 fps | 9.9 ms, 29.1 fps | 25.5 ms, 32.1 fps | 9.8 ms, 28.4 fps |
| As shipped | 22.8 ms, 31.7 fps | 9.6 ms, 29.7 fps | 23.3 ms, 31.7 fps | 10.0 ms, 28.6 fps |
| GPU path (lavapipe) | 11.4 ms, 55.2 fps | 8.1 ms, 57.1 fps | 24.6 ms, 56.5 fps | 9.0 ms, 54.1 fps |

- The CPU painter settled at about 30 fps while using under a core. With one CPU it used 28 % of it, so it was not CPU-bound. The cap was not traced: Rune's frame pacing or sway's headless frame callbacks with `wl_shm` double buffering are the likely causes. Real-hardware frame rates are unknown.
- In the live test at scale 1.5 (2880x1620 device pixels for the full output) the CPU painter ran the same scene at 21.5 to 22.5 fps and lavapipe at 51 to 55.5 fps over two runs (`interact-*.json` holds the second).

## Steps in detail

### 1. Window, input, scale, painters

- At scale 1.5 in sway the demo maps a 1280x720 logical window (1920x1080 device pixels) with crisp text (`live-*.png`). Real pointer clicks go through a persistent virtual pointer (`vinput`, borrowed from the Dioxus proof) and typing through `wtype`.
- Three clicks on "+" gave "Count: 3"; typing "Zoë" into the name field produced the derived greeting "Hello, Zoë! (3 characters, count × length = 9)". This was identical on both painters (`interact-cpu.json`, `interact-vk.json`).
- Which painter ran:
  - `RUNE_GPU_LOG=1` with the default prints the llvmpipe adapters and "the GPU is a software one: the window stays on the CPU renderer until a frame needs the GPU", and no hand-over line, even on the Visual tab with blur.
  - With `RUNE_CPU_FIRST=off` it prints "a surface draws with wgpu Vulkan on llvmpipe".
  - With `only`, no adapter line at all, and Mesa is not mapped.
- Headless `--snap` runs use the GPU path (lavapipe) with no display.
- **Gotcha we hit:** the default text colour is white (it suits a dark theme), so a `text_input` without `.color(..)` shows no text on a light background. Our first screenshots showed empty fields, while the accessibility tree had the right contents. This is a theming issue, not a rendering bug, but it cost time.

### 2. Basics

The counter, the text field with derived state, a latest-wins async load (`Latest<T>`, landed by `poll`) and a filtered list all work (`app/demo/src/basics.rs`, 52 lines).

### 3. SQLite, live queries, 10,000 rows

- `app/livedb` (204 lines) implements spec 10's pattern:
  - Queries are keyed by table and re-run when a write touches their tables.
  - Rows are kept by identity (`Rc` reused when equal).
  - Writes from other processes are detected through `PRAGMA data_version` and an inotify watch on the database folder, which wakes Rune's `Waker`.
- The view reads the live queries directly; `poll` refreshes them.
- **External write:** another process updated task 2 in a 1,000-row database. The window changed (`external-write-before.png`, `external-write-after.png`) and only `build task-row 2` ran.
  - At start-up the 1,000 rows were built three times (three view passes before the first frame): a start-up cost worth knowing.
  - Bug found in our own code: the inotify watch silently failed on a relative database path. It is fixed in `livedb`.
- **10,000 rows:** `virtual_rows(count, estimated_height, key, build)` is a real virtualised list. It needs `.growth(GrowthSpec::default())` on the same element and a scroll viewport on a parent. Both rules are checked at run time (a panic, then a warning), not at compile time.

### 4. Developer experience

The same task row in the three Rust candidates and in React:

```rust
// Rune: builder methods; memo keyed by row identity, so unchanged rows are skipped.
memo(format!("task-{id}"), (rc_ptr(&task), selected, dark), move || {
    row().key(format!("task-{id}")).role("listitem").h(34.0).px(8.0).gap(10.0).center_y()
        .radius(8.0).fill(if selected { accent.alpha(0.18) } else { Color::TRANSPARENT }).hover_fill(t.hover)
        .on_press(move |s: &mut State| { model::select_task(&s.db, Some(id)); s.sync() })
        .child(check)
        .child(text(task.title.clone()).font(type_::BODY).grow(1.0).truncate().color(t.text))
})
```

```tsx
// React + Tailwind
const TaskRow = memo(({ task, selected }) =>
  <li className={`h-[34px] px-2 gap-2.5 flex items-center rounded-lg hover:bg-hover ${selected ? "bg-accent/20" : ""}`}
      onClick={() => selectTask(task.id)}>
    <Check task={task} /><span className="grow truncate">{task.title}</span>
  </li>);
```

- **Closest to React of the Rust candidates for writing UI.** UI is in code and is a function of data. Builder chains read like Tailwind class lists (`.px(8.0).gap(10.0).radius(8.0).hover_fill(..)`).
  - There is no macro, so rust-analyzer completes and type-checks everything (D52 below).
  - Xilem needed heavy type annotations. Dioxus's `rsx!` is closer to JSX in shape, but its macro hides errors.
- **One state struct, not components.**
  - There is no `useState`. Transient UI state lives in `S` or in retained element state that follows keys: scroll offset, focus, a field's selection, running animations.
  - Reusable pieces are plain functions returning `El`, taking `&S` or the slice they need. Handlers receive the whole `&mut S`, so a reusable component addresses its state through a closure (`on_edit(|s| &mut s.name)`) or `edit_access`.
  - This scales the way Elm and Redux scale. It is clean for an app, more ceremony for a widget library, and very unlike React's encapsulated components.
  - `rune-kit` components take explicit state objects, e.g. `SelectState`.
- **Re-render granularity is manual.** The whole view re-runs after every handler. Cheapness comes from `memo` with a version you choose, or from `Tracked` and `Selector` reads. Forgetting a `memo` is a silent performance bug, not a correctness bug.
- **Compiler errors were short and local:**
  - `Color::rgb` does not exist (it is `Color::srgb(0xRRGGBB)`).
  - `role(String)` wants `&'static str`.
  - A `Waker` is an `Arc<dyn Fn()>`, not a `.wake()` object.
  - Most API mistakes were fixed in one pass, helped by `docs/api-index.md`, a generated index of every builder method. Without that index the API surface (thousands of methods) is hard to discover.
- **Friction:**
  - Runtime-only layout rules (virtual lists).
  - The white default text colour.
  - Builds: 3 min 47 s cold for the minimal app (5.5 GB peak memory). 60 to 100 s for every release rebuild of the demo, dominated by thin LTO.
  - The documentation is large but terse and written for agents.
- **Line counts.** Demo 562 lines plus 204 for the data layer. The Dioxus proof's demo is a comparable size.

### 5. Accessibility and agents

**AT-SPI, through Rune's AccessKit fork** (`dev/atspi.py`, adapted from the Dioxus proof):
- The tree shows our accessible ids (`#tab-text`, `#rtl-field`).
- Roles are correct: page tab list, page tab [selected], entry [editable], label, status bar.
- Names and text-field contents are exposed, including Arabic, and so are actions (`click`).
- Walking 34 nodes took 26 to 173 ms.
- Acting from outside the app with no pointer:
  - AT-SPI `doAction` on `#tab-tasks` switched tabs (12 ms).
  - `EditableText.setTextContents` on `#rtl-field` set the field to "set by AT-SPI", confirmed in Rune's own tree.
  - Xilem ignored setting text, and Dioxus could not read field contents.

**Rune's own agent tools** are the strongest part of the framework for us:
- `--snap file.png`, `--tree`, `--scene name` and `--script` run any app headless (with no display) and write screenshots and a JSON tree. The tree has keys, roles, labels, text, rects, opacity, scale, loop phase and text style.
- `--inspect-socket` on a live app answers `hello` in 0.3 ms.
  - `action` by key (`{"key": "inc", "action": "click"}`) took 1.4 to 2.0 ms on the CPU painter and 2.5 to 3.9 ms on lavapipe (two runs), and reports the frame that presented the result.
  - `find` returns candidates with focus and text.
  - There are `input` (scripted events), `wait`, a virtual `clock`, `window.resize`, appearance switching, and recording.
- These would serve our agents as they are. Two gaps:
  - **Bug:** `action` on an overlay window (our panel) fails with "window not found", although `tree` with the same window key works.
  - Accessible ids are our keys, so they are only as stable as the keys we choose.

### 6. Text

**Rendering** (`headless/text.png`, `live-text-*.png`):
- Latin, Arabic, Hebrew, mixed direction with numbers, Chinese, Japanese and Thai are correct.
- **Korean is correct:** syllables are composed. Rune's Parley fork fixes the bug that breaks Xilem and Dioxus.
- Devanagari conjuncts and colour emoji (including a skin tone, a family ZWJ sequence and a flag) are correct.

**Right-to-left editing with the real keyboard:**
- Typed "مرحبا بالعالم"; Home then "«"; End, Left, Left, then "X".
- The field reads `«مرحبا بالعالمX`. The caret moves visually (Left at the logical end of right-to-left text stays at the end), and Home and End are logical.
- The field and right-to-left text in rows align right.

**fcitx5 with Pinyin** (input-method-v2 in sway, text-input-v3 in the app):
- Typing `nihao` in the field showed the candidate list directly under the field's caret (`ime-preedit.png`).
- Space committed 你好, and the field reads 你好.
- Dioxus misplaced the candidate window.
- Note: fcitx5's cloud Pinyin add-on loaded with the default profile, so the input "nihao" may have gone to its online service.

### 7. Layer-shell panel

`app/panel` (79 lines) is a windowless app with two Rune overlays:
- A top panel spanning the edge with `ExclusiveZone::Reserve(36)`.
- A popup anchored top-right under it.

Results:
- sway reports the workspace starting at y=36 and the normal window tiled at y=36 (`panel-closed.png`).
- A real pointer click on the panel's Menu button opened the popup, and a click in the popup selected an item (`panel-open.png`).
- Overlays draw on the GPU path ("a surface draws with wgpu Vulkan on llvmpipe") even with a software adapter.
- The popup's shadow is clipped by its surface size, a sizing choice on our side.
- Rune also has `ext-session-lock` and idle-inhibit modules: a lock screen is in reach.

### 8. Visuals and motion

All of the following were seen live on both painters and headless (`live-visual-*.png`, `headless/visual.png`):
- Rounded corners, a 60-point soft shadow and a linear gradient.
- A spring on a pill's width (`live-spring-mid-*.png` caught mid-flight).
- A layout animation: shuffled chips slide to their new places (`live-shuffle-mid-*.png`).
- A push transition between two screens (`live-transition-mid-*.png`).
- Continuous loops: a rotating gradient tile and three sliding blobs.
- Backdrop blur behind a translucent glass panel.

Blur:
- **Backdrop blur works on the CPU painter**, as an in-app effect over Rune's own content. It does not need a compositor blur protocol, so it works in sway.
- Blurring what is behind the window (desktop wallpaper) is a separate feature: Rune lists "Wayland blur underlays", which need a compositor protocol, and macOS `NSGlassEffectView`. Not tested.

Against SwiftUI and Core Animation:
- Springs with duration and bounce, enter/exit transitions, matched (shared-element) transitions, layout animation, renderer-owned loops, reduced-motion handling and materials are all present.
- This is the closest of any candidate to SwiftUI's model.
- Not tested: interruptible gesture-driven springs, scroll-linked effects, and 120 Hz pacing on real hardware.

### 9. Platform style

- Rune "bakes in no brand". `rune-core::theme` loads a theme as JSON: a palette, light and dark semantic tokens, and numbers. Apps resolve the tokens into their own typed struct.
- `tok::theme(dark)` gives a default token set, and `rune-kit` holds the component library: buttons, fields, selects, sliders, date pickers, menus, charts, a code editor, markdown and more. `themes/opencode` shows a whole look published as a crate.
- How we would ship our look: a `rouge-theme` crate (theme JSON plus typed tokens) and a component crate built on `rune-kit-core`, which every app depends on.
- There is no framework-level hook that makes every Rune app on the system follow a system theme by itself; apps must opt in by using our crates. Rune does read the portal's light/dark and accent settings.

### 10. CPU painter in a container with no devices

`dev/container-run.sh` runs the release demo in rootless podman:
- No devices, and no network (`--network none`).
- An image with no Vulkan, GL, EGL or Mesa libraries: Fedora minimal plus fonts and libwayland-client (`dev/container/Containerfile`).
- Only the Wayland socket and the binary are mounted.
- Rune's default renderer choice (`RUNE_CPU_FIRST` unset). The app starts on the Visual tab, with the loops and the backdrop blur.

What happened (`results/container.txt`, `container-cpu.png`):
- `/dev` held only the usual pseudo-devices; `/dev/dri` did not exist.
- Rune logged "no GPU adapter … vulkan drivers/libraries could not be loaded", then "the window stays on the CPU renderer for now (try 1 of 3): no GPU gave a device".
- It painted on the CPU painter with no setting needed.
- Two real pointer clicks through the compositor gave "Count: 2", read back over the inspect socket.
- The only other noise: xkbcommon found no Compose file in the minimal image. Dead keys and compose sequences would need the X11 Compose data for the locale in the image.

Setup cost: rootless podman needed `/etc/subuid` and `/etc/subgid` ranges for the machine's user, which we added.

### 11. Hot reload

Rune's hot reload is `scripts/rune-dev`, a wrapper around the hot patching (`subsecond`) in the Dioxus CLI. It runs `dx serve --hot-patch` with dx 0.7.10, downloaded as a prebuilt binary and checksum-verified.
- It patches function bodies into the running process.
- A guard (`tools/rune-dev-guard`) parses each edit and decides between a patch and a restart.
- Files outside the `--patch` globs always restart the app.

How it was measured:
- `dev/hot.sh` starts `rune-dev` on the demo: a debug build with the inspect socket on.
- `dev/hot_probe.py` sets state (count 3, "ap" in the name field, focus in the field), edits the source, and polls the inspect socket until the change is visible.
- Load average 0.9 to 1.7.
- Raw data: `results/hot.json`, `hot-probe-part*.log`, `hot-dev.log`.

| Edit | Seconds from save to change visible | Mechanism | App state kept |
| --- | --- | --- | --- |
| Style: a `.radius()` value in `view` | 1.24, 1.00, 1.12 | Patch (dx reports 350 to 410 ms) | Yes (count, field text) |
| Handler logic: `s.count += N` | 0.68, 0.66, 0.65 | Patch, same process | Yes |
| New state: a field on `State`, plus a text showing it | 13.3, 12.0, 9.2, 8.6 | The guard says "restart needed: declaration, state schema …"; rebuild and relaunch | No (count and text reset) |
| Library crate: a function body in `livedb` | 8.7, 17.0, 9.0 | Not in the patch globs: rebuild and relaunch | No |

Notes on the runs:
- The new-state row has four runs because the first probe run was interrupted after one and was restarted. Those later runs started from an app that had just restarted, so they measure time only; state survival on a restart was measured in the first run.
- The first `dx serve` build took 167 s. Later restarts rebuilt in 7.4 to 20 s.

What survives:
- **A patch keeps the process,** so everything Rune retains should survive.
  - We checked our app state; the process and its inspect socket stayed up.
  - **Scroll position, component-local retained state and running springs were not checked separately.** The probe's scroll lookup found nothing. The README's claim is plausible because nothing restarts, but it is unverified.
- **A restart loses state** unless the app implements `App::dev_state(save, restore)`.
  - `rune-dev` calls it before restarting, to hand a snapshot to the new process. It works in debug builds only.
  - We did not wire it up. With it, a serialisable state should survive new fields; that was not tested.
- A library-crate edit could probably be patched instead if its source were added to the `--patch` globs. We kept the default.

Privacy: `dx` has PostHog telemetry, which we turned off (see Maturity and risk). It still checked for a newer version on start.

### 12. Partial repaint and idle

- At rest Rune draws nothing: 0 frames in 3 s after animations stop (`interact-*.json`), 0 % CPU and 2 to 4 wake-ups per second over 10 s.
- The CPU painter keeps the previous frame and repaints changed regions: its paint "keep" and shift records in `runtime/paint/keep`. That is why a one-row change costs 5 to 6 ms of CPU at 800x600.
- On the GPU path every frame is a full re-render of the instance list, which is cheap on real GPUs.
- The repaint region was not instrumented further: the frame-profile build was not made in the time box.

## The owner's TypeScript question: can we drive Rune from TypeScript?

**Yes. A working prototype is in `ts/app.ts` (90 lines) and `app/tshost` (148 lines).**

**How the prototype works:**
- A Node or Bun process runs a TypeScript `view(state)` built with a small `h()` helper.
- It spawns the Rune host and writes the whole tree as one JSON line per render.
- The host keeps the last tree in its state, and Rune's `view` maps it to `El`s with keys.
- Presses and text changes come back as JSON lines.
- The script runs unchanged on Node 26 (type stripping) and Bun 1.4.

**Measured at scale 1.5, CPU painter, three runs each** (`results/ts-runs.jsonl`):

| | Node | Bun | Pure-Rust app, same machine |
| --- | --- | --- | --- |
| Spawn to the script's tree on screen (wall, min) | 64 ms | 24 ms | 12 to 21 ms first frame (minimal) |
| PSS of the script process | 79 MB | 35 MB | – |
| PSS of the Rune host (as shipped, lavapipe loaded) | 170 to 192 MB | same | 168 to 183 MB (minimal, as shipped) |
| Click on a key from outside to new count on screen | 88 to 98 ms | 89 to 95 ms | 1.4 to 2.0 ms in-process |
| Frames while JavaScript is blocked for 2 s (1.6 s window) | 32 to 35 (about 21 fps, unchanged) | 32 to 34 | – |

- **Animation keeps running while JavaScript is busy.** The spinner loop and springs live in the Rust host, so the frame counter advanced at the same rate before, during and after a 2-second busy loop in the script.
- Clicks made during the busy loop are delivered when the script's event loop returns.
- The host's memory is that of any Rune app. With `RUNE_CPU_FIRST=only` it would be about 65 MB instead of 170 to 190 MB.
- The click round trip (about 90 ms) includes our polling of the tree and a full JSON tree per render; it was not optimised.

**(a) What a TypeScript front end needs:**
- A retained tree in Rust that `view` turns into `El`s, keyed so that Rune's retained state attaches to it, and events flowing back.
- **Survive in Rust without per-frame JavaScript:**
  - springs (`.motion`) and enter/exit transitions;
  - loops, shadows, gradients and blur;
  - hover and press fills;
  - text editing, input methods and selection, inside Rune's `TextEdit`;
  - scrolling;
  - accessibility ids;
  - shared-element transitions, which are just props.
- **Need a Rust-side design:**
  - virtualised lists: the host must call back for rows by index, or the script must send windows of rows;
  - gesture-driven animation and drag;
  - custom painting;
  - anything that today is a Rust closure, such as `memo` versions or `Tracked` reads.

**(b) Three hosts compared:**

*Node or Bun with a native addon* (napi-rs, as the earlier React spike did with Blitz):
- Rune runs in the same process. Its main thread must own the window, so JavaScript runs on a second thread with a queue between them. That is the same isolation the prototype gets from two processes, without the second process.
- npm works, and Node's debugger works.
- Cost: Node's 55 to 79 MB or Bun's 27 to 35 MB on top of Rune.

*An embedded engine (QuickJS-ng)*: about 6 to 8 MB. There is no Node API; every system API is ours to write.

*Rune's own JavaScript VM, PsychoScript* (`crates/rune-psychoscript`; the VM lives in a separate MIT repository, anomalyco/psychoscript, created 2026-11-13):
- A pure-Rust, sandboxed and resumable interpreter that compiles JavaScript to bytecode.
- Rune's crate adds:
  - a zero-build JSX/TSX transform that keeps line numbers;
  - an `@rune/ui` module with `row`, `col`, `text` and `virtualList`;
  - about 80 props, including springs (`layout`, `enter`, `exit`), `matched`, `loop`, gradients and shadows;
  - `view.Memo`, signals, timers and tasks;
  - hot reload that keeps state through `saveHotState`;
  - per-call time and memory limits (250 ms, 64 MB).
- It is the richest of the three in Rune props today. It is also the furthest from "TypeScript in an ordinary Node or Bun process":
  - no npm or Node API;
  - an interpreter, not a JIT;
  - a module-level, render-function model rather than React's component hooks.
- It could host a React reconciler in principle, since React's reconciler is plain JavaScript. Nobody has done it, and running React in a bytecode interpreter would be slow.
- Rune also has `crates/rune-embed`: a node-id tree store with a patch protocol and an NDJSON stdio dispatcher, made for an external runtime. Its props cover layout, fill, borders, text and events but **no motion, shadows, gradients, transitions or virtual lists** yet, which is why the prototype used its own JSON instead.

**(d) Estimate for a product layer:**

| Piece | Estimate |
| --- | --- |
| napi-rs addon that runs Rune on the main thread and the JS engine on another, with a patch protocol (start from `rune-embed`, add the motion and paint props) | 2 to 3 weeks |
| React reconciler (react-reconciler host config emitting patches) or a Solid-style signals runtime | 1 to 2 weeks |
| Tailwind-style class strings mapped to builder props, with types | 1 to 2 weeks for a useful subset |
| TypeScript types for every element and prop, generated from Rune's builder index | 1 week |
| Hot reload (Vite or Bun's own, keeping React state, with the Rust host untouched) | 1 week |
| Virtualised lists, gestures and text-field bindings across the boundary | 2 to 3 weeks |

- About two to three months for one engineer to reach a credible beta.
- **The policy and the pace make it costlier.** Rune merged about 450 commits in the last day and a half. The prop surface we would mirror changes constantly; we could not upstream `rune-embed` changes, so we would carry them as a fork; and nothing guarantees Rune keeps `rune-embed` or PsychoScript. Pinning a revision for months at a time is the only workable mode.

## D52: builder methods, not a macro; rust-analyzer

Rune's UI is plain Rust method chains (`row().gap(8.0).child(...)`); the only macros are used inside Rune to generate builder methods.

`dev/ra_probe.py` drives rust-analyzer 1.99.1 over LSP on the demo's `basics.rs` (`results/rust-analyzer.json`):

| Check | Result |
| --- | --- |
| Ready (cache priming finished) | 26 s from start, on the second start (the first run's index was not kept; it was stopped by a bug in our probe) |
| Hover on `.font(` | 2.9 s for the first hover; it shows `pub fn font(self, s: TextStyle) -> Self` on `El`, with no docs in the hover |
| Completion after `row().` | 0.96 s; 1,126 items, including `gap`, `padding`, `fill`, `radius`, `shadow`, `motion`, `on_press`, `key` and `child` |
| Type error in the view (`.gap("eight")`) | rust-analyzer's own diagnostics did not flag it within the wait; the first diagnostics published were syntax errors from the probe's half-typed line |
| The same error, check on save | 1.1 s with a warm check build: "mismatched types, expected `f32`, found `&str`" on the line |

Other observations:
- **Memory.** rust-analyzer's resident memory reached about 6.5 GB on this workspace. The cause is the Rune source it indexes: about 3 million lines, through path dependencies. That is a real cost on a 16 GB laptop.
- **A first-time check build** of the workspace is a full debug build of Rune: minutes, not measured separately.
- **Verdict.** Builder methods give real completion, hover with signatures, and precise type errors at the call site. That is better than any macro-based candidate. The price is the size of what the editor must index.

## D53: macOS text controls (desk check from source; nothing was built for macOS)

**Rune's fields are self-drawn.**
- `text_input` is Rune's own `TextEdit` drawn by its renderer, with IME through its patched winit's `NSTextInputClient` (`platform/ime/macos.rs`, `vendor/winit/.../macos_ime.rs`).
- PLAN.md lists "hidden native fields" as the rejected alternative.

What the source claims on macOS:
- **Spell check:** through `NSSpellChecker` (`rune-spell/macos.rs`).
- **Autocorrect and text substitutions:** follows the system's settings and user replacements (`rune-spell/substitutions.rs`).
- **Dictation:** Rune adds Start Dictation to the Edit menu, and winit's patch commits `insertText:` outside `keyDown:` "for the Emoji & Symbols picker, dictation".
- **The emoji picker:** Emoji & Symbols, ⌃⌘Space (`native_menu/default_macos.rs`).
- **Password AutoFill:** `.autofill(Autofill::Username | CurrentPassword | NewPassword …)` hints. The docs describe their effect on the web; macOS AutoFill for self-drawn fields was not found.
- **Writing Tools:** listed as a "Target" in PLAN.md, not built. The input context is kept `nil` until a field is focused so Writing Tools does not start early.
- **Look Up** (`showDefinition`): not found.

**A native text control can be hosted.**
- `El::native_view` (`native_view/`) embeds an app-owned `NSView` (a Wayland subsurface on Linux) in the layout.
- Its macOS tests create an `NSTextField` and check that the field editor takes and gives back keyboard focus.
- So an `NSTextView` or `NSTextField` can sit inside a Rune window. Styling it to match, accessibility ordering, and focus traversal would be ours to verify.

**Answer for D53:** out of the box, fields are not the platform's own. A Rune app that needs dictation, Writing Tools and the rest at full fidelity on macOS would host `NSTextView` through `native_view`. That path exists and is tested inside Rune, but we did not try it.

## D54: no GTK, and speed

- **No GTK at run time.**
  - The resolved release graph of the demo (295 crates) contains no gtk, gdk, glib, gio, cairo, pango or atk crate.
  - The binary links only libc, libm and libgcc_s (`ldd`). It loads libwayland-client, libxkbcommon, fontconfig and, unless `RUNE_CPU_FIRST=only`, Vulkan, EGL and Mesa with `dlopen`.
  - Window decorations come from Rune's patched `sctk-adwaita`, which draws with tiny-skia and ab_glyph (no GTK).
  - File dialogs (`rfd`) are an opt-in feature not in the default graph; Rune's portal code speaks D-Bus through zbus.
  - Default features also pull in `x11`, media, PDF preview, web-browser hooks, hunspell and embedded fonts. A lean feature set would shrink the 37 MB binary; not measured.
- **Speed evidence:**
  - Start-up is the best measured.
  - A one-row change costs 5 to 17 ms of CPU.
  - Idle is free.
  - Continuous animation costs 10 ms of CPU per frame on one core on the CPU painter (about 30 fps, cap not traced) and 8 to 11 ms on lavapipe (about 55 fps).
  - Live, a full-output 2880x1620 scene ran at about 22 fps on the CPU painter and 51 to 55 fps on lavapipe.
- **Where CPU time goes:** not profiled. The `frame-profile` feature (`RUNE_FRAME_LOG`) was not built in the time box. Scrolling and resizing frame times were not measured.
- **No real GPU was available.** Nothing here says how Rune performs on a real GPU: frame times, 120 Hz pacing, the GPU-path memory with a real driver, or the hand-over from the CPU painter to a real GPU. Rune's own CI tests Linux on lavapipe only (`linux-windows-tests.yml`).

## D55: building our own text input, input methods, accessibility and agent access on Rune

For Linux, Rune's design is a good base for owning these layers ourselves:
- **Text input.** `TextEdit` (`rune-edit`) is a separate crate with rich marks, multiple carets, undo and IME composition. Fields bind to state with `on_edit`, and `App::on_ime` lets an app own composition for its own editor.
- **Input methods.** Wayland text-input-v3 lives in Rune's winit patch and its `platform/ime` module. This is where we would add our own protocol.
- **Accessibility.**
  - Rune builds an AccessKit tree from roles, labels and keys.
  - The Linux adapter is a renamed fork (`rune-accesskit-unix`, `rune-accesskit-atspi-common`) as a path dependency. It could be swapped for our own adapter speaking our protocol without touching the element tree.
  - `a11y/semantic.rs` is the single source for both AT-SPI and the inspect socket.
- **Agent access.** The inspect socket's semantic tree and actions are exactly the shape we would build. We could serve the same JSON-RPC over our own system bus.

What makes this harder:
- These layers are spread through a patched winit and a 3-million-line crate.
- We cannot send changes upstream.

## Maturity and risk

- **Age and pace.**
  - First commit 2026-10-22, so eight weeks old. About 10,700 stars, 509 forks, no tagged releases; apps pin `dev` revisions.
  - About 7,500 pull requests, almost all merged.
  - About 450 commits in the last 36 hours (the GitHub API's page count).
  - The CHANGELOG is 1.27 MB.
- **People.** Contributions by login: Hona 4,343; kitlangton 2,040; an `opencodejr` bot 169; thdxr 108; kommander 77; then single digits. That is the team of the opencode coding agent ("Anomaly"); who funds it was not established.
- **Machine-written.**
  - The README says "Have your agent open an issue … our agents usually turn it around fast".
  - The repository has AGENTS.md and CLAUDE.md, and commit titles read as agent output ("perf(paint): pack PaintRec/ShiftRec/Inh, 1.25x quarter-octave headroom, …").
  - About 3.1 million lines of Rust, 23,700 `#[test]` functions and 3,000 test files.
  - Quality where we touched it was high: the APIs worked as documented, errors were specific, and runtime checks named the fix.
  - The volume is beyond any human review, and the documentation is dense with internals.
- **"Issues only, no pull requests."**
  - README: "We don't take pull requests."
  - External issues are closed fast: a sample of eight from other users opened and closed within about one hour each on 2026-12-14.
  - 18 pull requests from outside the core group were closed unmerged.
  - For us: any fix in Rune is a request, not a patch. Our own changes live in a fork we rebase onto a moving target. Turnaround is fast today, but nothing obliges it.
- **Forks and drift** (`vendor/*.patch`, changed lines):

  | Fork | Changed lines |
  | --- | --- |
  | winit 0.30.13 | 11,859 across 200 files |
  | wgpu-hal 30.0.1 | 8,098 |
  | accesskit_macos | 5,666 |
  | accesskit_windows | 5,202 |
  | parley_engine 0.12 | 4,998 |
  | accesskit_atspi_common | 2,626 |
  | naga | 1,319 |
  | sctk-adwaita | 832 |
  | tiny-skia-path, usvg, resvg, wgpu, accesskit_unix | small |

  - Each patch is documented feature by feature in AGENTS.md, and some are backports of upstream pull requests.
  - The winit patch is effectively a fork, and Rune is on winit 0.30 while upstream has moved on.
- **Linux completeness.**
  - About 72,000 lines of Linux-specific code under `crates/rune/src` (Wayland, X11, layer shell, session lock, portals) against about 40,000 for macOS.
  - CI runs Linux compile checks on every change and Linux tests on lavapipe on a schedule. macOS has its own suite and a native Metal backend.
  - The project's own framing ("feel like SwiftUI … at 120 Hz on Mac") suggests macOS is the primary target. Linux worked better in this proof than in any other candidate.
- **Licences.**
  - Rune is MIT. Of 295 crates in the demo's release graph, all are MIT, Apache-2.0, BSD, ISC, Zlib, Unicode-3.0 or Unlicense, except two:
    - `spellbook` (Hunspell in Rust), MPL-2.0: file-level copyleft, behind the default `hunspell` feature, and can be turned off;
    - `rune-text`, MIT plus the OFL-1.1 for its embedded fonts.
  - The Dioxus CLI used for hot reload is a development tool and not shipped.
- **Telemetry and update checks.**
  - The Rune runtime has none. Its updater crate (`rune-update`) is opt-in and not a dependency of `rune`. Interaction timing is sent only to a loopback OTLP endpoint, and only if `OTEL_EXPORTER_OTLP_ENDPOINT` is set.
  - The Dioxus CLI (`dx`) that hot reload needs has PostHog telemetry. We disabled it with `DX_TELEMETRY_ENABLED=false` and `dx config set disable-telemetry true`.
  - `dx` still checked for a new version on start ("A new dx version is available: 0.7.12").
- **Building from source offline.** We followed Rune's documented path (`crates/rune/README.md`: `cargo vendor`, then `--offline`/`--frozen`) with `dev/offline-check.sh` (`results/offline-check.txt`):
  - `cargo vendor --locked` gathered 406 crates (517 MB) for our workspace.
  - In a network namespace with no interfaces (`unshare -rn`) and an empty `CARGO_HOME` holding only the vendoring config, `cargo check --offline --locked -p rune-min` succeeded in 49 s. Build scripts ran with no network access.
  - The Rune lockfile has 605 registry crates and one git dependency, PsychoScript, pinned by commit.
  - We ran a check, not a full release build. Fonts and the vendored forks live in the source tree, so nothing downloaded at build time was seen.
  - Not tried: building it as a BuildStream element. That needs the 1.99.1 toolchain pinned by `rust-toolchain.toml`, about 500 MB of vendored crates, and about 5.5 GB of memory for a release link.

## Reach: macOS and Windows (desk check only)

- **macOS:**
  - Native Metal backend by default.
  - `NSPanel` overlays, `NSGlassEffectView` materials, native menus, `NSSpellChecker`, NSTextInputClient IME, an AccessKit macOS fork with headings, tables and custom actions, and a dedicated test suite.
  - Self-drawn fields (see D53).
  - Appears to be the most finished platform.
- **Windows:**
  - D3D12 through wgpu with a WARP fallback, Mica and Acrylic, `ISpellChecker`, IME through winit, an AccessKit UIA fork, and MSIX bundling.
  - Compile checks and WARP tests run in CI.
  - Not exercised here.
- **Packaging:** `rune bundle` builds `.app`, `.dmg`, `.msix`, `.deb` and `.AppImage`.

## Bugs and gaps hit

| What | Where | Severity |
| --- | --- | --- |
| Default text colour is white; a field without `.color()` is invisible on light themes | Rune theming default | Gotcha |
| `virtual_rows` rules (growth, scroll parent) checked only at run time | Rune | Minor |
| Inspect socket `action` fails on overlay windows ("window not found") while `tree` works | Rune tooling | Minor bug |
| As shipped, a software GPU device is created and kept on machines with no GPU (about 100 MB) | Rune renderer choice | Significant for cloud desktops; a setting avoids it |
| CPU painter animation settles near 30 fps under sway headless (cause not traced) | Unknown | Unverified |
| 1,000 rows built three times before the first frame | Rune start-up passes | Minor |
| Popup shadow clipped by the layer surface | Our sizing | Ours |
| inotify watch failed on a relative database path | Our `livedb` | Fixed |
| `dx` version check despite telemetry off | Dioxus CLI | Privacy note |

## Verdict per requirement

| # | Requirement | Verdict |
| --- | --- | --- |
| 1 | Platform vendor, one look for every app | Meets with work: themes as data plus a component crate we publish. No system-wide enforcement. |
| 2 | Product for outside developers, cross-platform | Meets technically: macOS, Windows, Linux, web and phones from one code base. The ownership and no-PR model are the risk. |
| 3 | State of the art: motion, accessibility, agent control | Meets: the richest motion model and the best agent tooling of all candidates. AT-SPI works, including setting text. |
| 4 | React-like developer experience, hot reload that keeps state | Partly: UI as a function of data in plain Rust, no components with local state, manual `memo`. Hot reload: edits inside functions land in about 1 s with state kept. New state or a library edit restarts the app (9 to 17 s) and loses state, unless the app opts into `dev_state`. |
| 5 | TypeScript as well as Rust | Partly: PsychoScript (own sandboxed VM, JSX/TSX, no npm) exists. Node or Bun works through a host process (prototype) and would need an addon and a reconciler (2 to 3 months). |
| 6 | Native, fast start-up, memory, speed | Meets on start-up and update cost (best measured). Memory is middling: 34 to 58 MB with one arena, and +100 MB for an unused lavapipe device as shipped. |
| 7 | GPU-first with a CPU fallback | Meets, and better: the CPU painter is a first-class path that paints frame 1, and it falls back by itself. Real-GPU speed not measured. |
| 8 | Full text, i18n, input methods | Meets: every script tested including Korean, right-to-left editing, fcitx5 with the candidate window placed right. |
| 9 | Battery: draw only what changed, idle free | Meets: zero frames and zero CPU at rest; partial repaint on the CPU painter. |
| 10 | SQLite live queries drive the UI | Meets with our 204-line layer: rows by identity, one row rebuilt per change, external writes seen. |
| 11 | MIT, from source, offline, pinned | Meets for licences (one MPL crate, optional). Pinned and offline: `cargo vendor` plus an offline check with no network worked; one git dependency is pinned by commit; a full offline build and a BuildStream element were not tried. Pinning is the only sane mode given the pace. |

## Questions for the owner

1. **Can we live with a dependency that takes no pull requests?** It is 3 million agent-written lines that change hundreds of times a day. Rune would be the best framework measured, but we would pin and fork it. The alternative is to treat it as a reference design and build the parts we need on Xilem/Masonry or our own stack.
2. If Rune is adopted, TypeScript can come in three ways:
   - PsychoScript, Rune's own sandboxed VM: cheap, light, no npm.
   - Our own Node/Bun addon with a React layer: 2 to 3 months, full npm.
   - Both, in two tiers.
3. **On macOS, are hosted `NSTextView` fields acceptable** where platform text features matter? Or must every Rune field be native, which Rune does not do?

## What is left in the machine

Everything of ours was stopped: sway sessions, vinput, wtype, fcitx5, `dx`, `rune-dev`, the hot app, rust-analyzer and the podman container. Left in place, in the OrbStack machine:
- In the machine's home folder, under `rune-spike/`:
  - `rune/`: the Rune source tarball at `2276b3d`.
  - `app/`: a synced copy of `app/`.
  - `target/`: release builds, several GB.
  - `target-ra/`: rust-analyzer's check builds.
  - `run/`: hot-reload logs and databases.
  - `tools/dx/`: the dx 0.7.10 binary.
  - Bench logs.
- Other places in the machine:
  - `~/.cache/rune-dev/`: hot-reload builds, several GB.
  - `~/.config/dioxus/`: dx settings, with telemetry disabled.
  - `/tmp/bench-scratch` and `/tmp/meta.json`, from the bench.
- Toolchain: Rust 1.99.1 through rustup, with the rust-analyzer component.
- Packages, from dnf: podman, plus the Mesa Vulkan drivers, fcitx5 and the other tools installed earlier in the proof.
- The podman image `rune-spike-runtime`.
- `/etc/subuid` and `/etc/subgid` ranges for the machine's user, added for rootless podman.

Nothing was installed on the Mac.
