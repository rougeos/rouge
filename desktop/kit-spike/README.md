# Kit spike: Xilem and Masonry on our own Wayland host

This is a proof of concept for the desktop's UI toolkit question (specs/02-desktop-environment.md,
sections 3, 4 and 8). It tests the Linebender stack without winit:

- **Masonry 0.5** holds the widget tree.
- **Xilem 0.5** (`xilem_masonry`) adds reactive views on top.
- **Parley** shapes the text.
- **AccessKit** builds the semantic tree.
- **vello_gpu** (wgpu) renders by default, with **vello_cpu** as the fallback.
- The host is written directly on **smithay-client-toolkit**.

Everything ran on aarch64 Linux: Fedora 44 in an OrbStack machine, inside a headless sway compositor. **No real GPU was available**, so the GPU path ran on Mesa lavapipe (software Vulkan). Real-GPU performance was not measured.

**Verdict in one line:** it works, GPU-first with a working CPU fallback, but hot reload does not, and there are about a dozen upstream gaps. See [Verdict](#verdict).

## Setup and run

```sh
# Machine (any Fedora 44 aarch64/x86_64 box; on a Mac we used an OrbStack machine):
dev/setup.sh                       # packages + rustup; toolchain pinned by rust-toolchain.toml

cargo build --release              # the one build command (binaries in target/release)

# Headless test session (sway with the pixman renderer and its own D-Bus bus):
dev/session.sh start > /tmp/kit-env.sh && source /tmp/kit-env.sh
target/release/kit-demo &          # KIT_RENDERER=cpu for the fallback renderer
target/release/kit-panel &         # layer-shell panel
target/release/kitctl tree         # agent interface (see "Agent interface")
grim shot.png                      # screenshot
dev/session.sh stop
```

Environment variables:

- `KIT_RENDERER=gpu|cpu` picks the renderer. The default is `gpu`, and the app falls back to `cpu` if no adapter is found.
- `KIT_NO_ATSPI=1` turns off the AT-SPI bridge.
- `KIT_DB=path` sets the SQLite file. The default is `/tmp/kit-spike/tasks.db`.
- `KIT_TRACE=1` logs row builds and saves.
- `KIT_AGENT_NAME=name` sets the agent socket name, which is `$XDG_RUNTIME_DIR/kit-<name>.sock`.

Test scripts are in `dev/`:

- `agent-e2e.sh`: step 6, end to end.
- `db-scenario.sh`: the reactive-data scenario.
- `input.sh` and `kit-vptr`: persistent virtual keyboard and pointer, so real input events go through the compositor.
- `atspi-check.py`: reads the tree and acts through AT-SPI, as a screen reader would.
- `measure.sh`: step 7.
- `hotreload.sh`: hot reload timings.

In an OrbStack machine, keep the cargo target directory on the machine's own disk. Building onto the Mac-shared folder made each debug link take more than 9 minutes. Linking uses mold through `.cargo/config.toml`.

## Results by step

| Step | Status | Evidence |
|---|---|---|
| 1. Host: xdg-toplevel, SCTK, pointer + keyboard, fractional scale, redraw on change | **Works.** No winit. The GPU path (vello_gpu on wgpu) and the CPU path (vello_cpu into wl_shm) run from the same app code. Redraws happen only when Masonry asks: an idle window draws 0 frames/s (see measurements). | `results/step2-widgets-gpu-scale1.png`, `results/step1-fractional-scale-1.5.png` (sway output at scale 1.5, crisp text, buffer at 1920x1080 physical), `results/step2-widgets-gpu-scale2.png` |
| 2. Demo: label, counter button, scrolling list, single- and multi-line text fields; Latin, Arabic and CJK shaping | **Works, with caveats.** Real input goes through the compositor. A virtual pointer (`kit-vptr`) clicks, and a virtual keyboard (`wtype`) typed "Typed: Hello مرحبا بالعالم 你好世界 नमस्ते" into the focused field, which reads back exactly. Latin, Arabic (joined and RTL), CJK, Devanagari, Thai and emoji ZWJ sequences shape correctly. **Caveat: Korean open syllables break into jamo** (어 shows as ㅇㅓ). See "Text and i18n". | `results/step2-widgets-gpu.png`, `results/step2-widgets-cpu.png`, `results/step1-fractional-scale-1.5.png` (typed text), `results/i18n-scripts-emoji.png` |
| 3. Layer-shell panel | **Works.** The top-edge panel is drawn with the same kit and Xilem code. It has an exclusive zone (sway moved the demo window to y=44), a translucent base colour and premultiplied alpha on the GPU path. A tokio clock task ticks every second, and the panel has its own agent socket. | `results/step3-panel.png`; `kitctl --app panel tree` shows `apps-button`, `clock` (ticking), `agents-label` |
| 4. Rounded rects, large soft shadow, blurred translucent panel, 60 fps spring animation | **Works on both paths.** The CPU path first crashed on the blur with multi-threaded vello_cpu, and we fixed it by using single-threaded vello_cpu (see gaps). The spring animation runs at 55 fps on CPU at 1080p. Masonry's frame scheduling (`request_anim_frame`, `on_anim_frame(elapsed)`) was enough: the host turns it into `wl_surface.frame` callbacks, and the window idles at 0 fps once the spring settles. On both paths: rounded cards, a blurred-rect shadow (std-dev 22), a frosted panel (backdrop re-painted inside a blur filter group) and a spring-animated translucent card. The animation layer is 65 lines (`src/kit/anim.rs`). | `results/step4-effects-gpu.png`, `results/step4-effects-cpu.png` |
| 5. IME through text-input-v3 with fcitx5 | **Works, with caveats.** fcitx5 pinyin on sway (input-method-v2). Preedit is shown inline: "zhong" appears highlighted while composing. The candidate window sits right under the caret, which proves the cursor rectangle works. Committing gives 你好 in the field. **Caveats:** preedit is drawn as a selection highlight, not an underline (Masonry's styling), and delete-surrounding-text is not supported (Masonry's `Ime` event has no variant for it). | `results/step5-ime-preedit.png`, `results/step5-ime-commit.png` |
| 6. Agent interface: AccessKit tree as JSON with author ids, CLI to print and act by id | **Works.** `kitctl tree` prints the tree with an author `id` on every interactive widget. `kitctl click counter-button` three times changed "Clicked 0 times" to "Clicked 3 times". `kitctl set single-line "…"` set the field's value directly, through `edit_widget`, not through synthetic input. | `results/step6-agent-e2e.txt`, `results/step6-tree.json`, `results/step6-after-agent.png`, `dev/agent-e2e.sh` |
| 7. Measurements | **Done.** See below. The build times were taken on a heavily contended machine and are upper bounds. Frame timings were taken at a load average of 4 to 7. | `results/measurements.txt` |
| 8. Slint comparison | Skipped, as the coordinator directed (a separate spike covers it). | |
| Xilem on the custom host | **Works.** Nothing in `xilem_masonry` depends on winit. Only xilem's `MasonryDriver` and `WindowView` do, and we replaced them with a 288-line driver (`src/host/driver.rs`). | the whole demo is Xilem |
| SQLite reactive task list (spec 10) | **Works.** See "Reactive data". | `results/db-scenario.txt`, `results/db-scenario-trace.txt`, `results/db-tasks-after-scenario.png`, `results/db-10k-rows.png` |
| Accessibility through AT-SPI | **Works.** pyatspi (the library Orca uses) sees roles, names, text, bounds and focus, with our author ids as AT-SPI `accessible-id`. Clicking "Click me" through AT-SPI `doAction` incremented the counter. **Caveat:** AT-SPI `EditableText.setTextContents` is ignored (Masonry's TextArea does not handle SetValue). Orca speech was not tested. | `results/a11y-atspi-dump.txt`, `results/a11y-atspi-actions.txt` |

### GPU and CPU paths

`KIT_RENDERER=gpu|cpu` selects the renderer at start. Both run the same app code. The difference is one trait, `Backend::present(scene, width, height, surface)`, in `src/host/render.rs`. The CPU backend is about 125 lines (an SHM buffer pool, plus a premultiply and swizzle step only for translucent surfaces). The GPU backend is about 225 lines: the wgpu surface from raw Wayland handles, an intermediate texture and blit, present-mode choice, and frame pacing through `wl_surface.frame`. Everything else, about 2,000 lines, is shared.

We chose vello_gpu (formerly vello_hybrid) for the GPU path, not Vello's compute renderer (`vello`, which Masonry/Xilem use by default). `imaging_vello` returns `UnsupportedFilter` for blur, while vello_gpu supports blur, drop shadows and blurred rounded rects.

Screenshots of both paths are in `results/`. Rendered output is identical within 2% per channel on every pixel of the 1920x1080 screenshot: PSNR 74.9 dB for widgets and 60.9 dB for effects (`results/renderer-compare.txt`, `results/step4-effects-diff.png`).

## Measurements (step 7)

Setup:

- aarch64 release build: Apple Silicon host, OrbStack VM with 9 cores and 16 GB shared with other agents' builds.
- `dev/measure.sh`, run when the machine load average was 4 to 7. Raw output is in `results/measurements.txt`.
- Window: the demo's Effects screen, fullscreen in headless sway.
- "Animating" means the spring animation looping. It redraws the whole window every frame, because the host damages the full buffer and Masonry paints the whole scene.
- Frame times come from the host's own counters. CPU is utime+stime over 6 s, where 100% is one core.
- **Real-GPU performance was not measured.** No GPU is available in the VM. The GPU column is vello_gpu on Mesa lavapipe (software Vulkan), which says nothing about a real GPU.

| Case | vello_cpu (single-threaded) | vello_gpu on lavapipe |
|---|---|---|
| 1920x1080, scale 1, idle | 0 frames, 0% CPU | 0 frames, 0% CPU |
| 1920x1080, scale 1, animating | **55 fps** (compositor-paced at 60 Hz), 10.3 ms per frame (render 10.1), max 18 ms, **58% CPU** | 9.3 fps, 105 ms per frame, 175% CPU |
| 1920x1080, full redraw | 9.7 ms | 153 ms |
| 3840x2160, scale 2 (1920x1080 logical), idle | 0 frames, 0% CPU | 0 frames, 0% CPU |
| 3840x2160, scale 2, animating | **35 fps**, 28.4 ms per frame, max 42 ms, 100% CPU | 6.1 fps, 160 ms, 351% CPU |
| 3840x2160, full redraw | 29.5 ms | 124 ms |
| Memory (peak RSS), 1080p / 4K | **43 MB / 94 MB** | 342 MB / 506 MB (lavapipe and wgpu) |

Masonry's own passes (rebuild, layout, compose) cost 0.06–0.12 ms per frame here. All the time is in rasterising.

Other numbers:

| | |
|---|---|
| Binary size, `kit-demo` | 165 MB as built (line tables), **20 MB stripped**. The panel is 17 MB stripped. wgpu and naga are a large share, and a CPU-only build would be smaller (not measured). |
| Clean release build, `-j 3` | **3,933 s wall** (65 min), 5,401 s user. Measured while the shared VM was swapping, with a load average of 60 to 90 from other agents, so treat it as an upper bound. |
| Incremental release rebuild after a feature change (vello_cpu and its dependants) | 119 s |
| Incremental release rebuild after a one-file change in the library | 29 s |

Reading the numbers:

- The CPU path holds about 60 fps at 1080p on one core, including blur and shadow.
- At 4K it does not. Multi-threaded vello_cpu would help, but it panics on blur today (see gaps).
- Idle costs nothing on either path.
- Lavapipe is far slower than vello_cpu on the same CPU, so on a machine without a GPU, the CPU path must be chosen, not software Vulkan.

## Reactive data (specs/10-reactive-data.md)

The pattern is in `src/kit/db.rs` (447 lines) and the Tasks screen of `src/bin/kit-demo.rs`:

- **One synchronous connection**, in WAL mode.
- **Every write goes through `Db::write`.** It runs `BEGIN IMMEDIATE … COMMIT`, collects the touched tables through SQLite's update hook, adds declared cascades, and only then publishes. A rollback publishes nothing.
- **Live queries** are keyed by (SQL, params, tables), so equal queries share one result. Queries not read during a render are dropped at the end of it.
- **Per-table refresh with interning.** After a commit, only queries that depend on a touched table re-run, in one read transaction. Rows are interned by (table, primary key) and compared by value: an unchanged row keeps its `Arc`, and a result whose rows are all unchanged keeps its identity.
- **UI state lives in a table.** The current screen and the selected task are rows in `ui_state`, read live.
- **Typing is held locally** (`AppState::draft`) and saved after 400 ms of stillness by a `task` view. The view exists only while there are unsaved edits, so it is cancelled when the editor goes away.

The hook and one component:

```rust
// "Hook": a synchronous live read during render.
fn use_setting(db: &Db, key: &str) -> Option<String> {
    let rows = db.live(Some(Query::<UiState>::all().filter("key = ?", [key.to_string()])))?;
    rows.first().map(|r| r.value.clone())
}

// Component: rows memoized on interned row identity (Same = Arc::ptr_eq).
fn tasks_screen(state: &mut AppState) -> impl WidgetView<AppState> + use<> {
    let tasks: Rows<Tasks> = state.db.live(Some(Query::<Tasks>::all().order_by("id"))).unwrap();
    let selected: Option<i64> = use_setting(&state.db, "selected_task").and_then(|v| v.parse().ok());
    let rows: Vec<_> = tasks.iter()
        .map(|t| memoize((Same(t.clone()), Some(t.id) == selected), task_row))
        .collect();
    // ... new-task input, portal(flex_col(rows)), draft editor + debounced saver
}
```

**What happened in the scenario** (`dev/db-scenario.sh` drives the UI through the agent interface; `results/db-scenario-trace.txt` logs every row view built):

| Action | Row views rebuilt |
|---|---|
| select task 2 (writes `ui_state`) | task 2 only |
| toggle task 3 done | task 3 only |
| add a task | the new row only |
| delete task 4 | tasks 5 and 6: they shifted position, because Xilem lists have no keys |
| another process (python `sqlite3`) renames task 1 | task 1 only; it showed up live through the inotify watcher |
| type in the editor | none until the 400 ms save, then task 2 only |

After a write, the refresh for 5 tasks took 0.01–0.04 ms.

**10,000-row virtualised table** (`virtual_scroll`):

- The first read of all 10k rows, interned, took 4.5 ms during render (21.6 ms in another run).
- Updating one row and re-running the query took 14.4 ms: the whole query re-runs, and interning keeps the other 9,999 rows' identity.
- Only about 157 row widgets exist at a time.
- **Gap:** Xilem's `virtual_scroll` rebuilds every active row view on each scroll step. That was about 6,300 row-view builds for 40 wheel steps. Rows are cheap labels here, but heavier rows would need per-row memoization.
- On lavapipe under heavy machine load, frames while scrolling averaged 117 ms.

**Checklist from spec 10, "What this asks of the UI framework":**

| Ask | How it maps onto Xilem | Verdict |
|---|---|---|
| Components re-run when an external store changes, with cheap skipping on identity | The store wakes the host (`Waker::external_change`, from the write path or the inotify watcher) and the app logic re-runs. `memoize` with `Same<T>` (pointer equality on interned rows) skips unchanged subtrees. | Works. There is no per-component subscription: the whole logic function re-runs, and skipping comes from memoize. |
| Synchronous reads during render, with no stale frame | `db.live()` is a synchronous read of the current result. Results are refreshed right after commit, before the next render. | Works |
| Hooks to subscribe to a query from inside a component | Plain functions such as `use_setting(db, key)` that call `db.live(query)`. "Subscription" is implicit: a query read during this render stays alive, and one not read is dropped. | Works. This is an equivalent, not a React-style hook. |
| Stable handlers for writes, and cancellation of in-flight work on unmount | Handlers are closures over `&mut AppState` that call domain functions (`add_task`, `set_done`). Async work is a `task` view, cancelled when it leaves the tree. The debounced saver uses exactly that. | Works |
| List rendering keyed by row identity, including long virtualised lists | **Not available.** Xilem `Vec` sequences are positional, so a delete rebuilds every later row (seen above). `virtual_scroll` is index-based and rebuilds active rows per scroll step. | Gap. A keyed sequence view is needed; Masonry's `CollectionWidget::swap` makes it feasible. This would go in Xilem upstream or in our code. |

**Changes from other processes (extension).** Triggers on watched tables bump a per-table version in `_kit_changes`. An inotify thread watches the database directory and wakes the host. The host checks `PRAGMA data_version` and then the per-table versions, so only the changed tables refresh. Our own commits update the remembered versions, so they do not refresh twice. Tested with a separate python process: the rename appeared live and rebuilt one row.

## Text and i18n

| Check | Result | Where a fix belongs |
|---|---|---|
| Latin, Arabic (joining, RTL), CJK | Correct | |
| Devanagari conjuncts (क्ष, त्र, न्द, स्त्री) | Correct | |
| Thai (stacked marks: น้ำ, ก็, ที่) | Correct shaping. Line breaking of Thai, Chinese and Japanese was **off** until we enabled Parley's `complex-scripts` feature (Masonry does not; ICU4X logged "No segmentation model for complex script"). | Masonry should enable the feature; we work around it in our Cargo.toml. |
| Emoji: skin tone 👍🏽, ZWJ family 👨‍👩‍👧, 🏳️‍🌈, flags 🇫🇷, 🧑🏿‍💻 | Correct, colour (Noto Color Emoji), each a single glyph | |
| Font fallback | Works through fontconfig (system fonts). Mixed lines pick Noto Sans, Noto Naskh Arabic, Noto Sans CJK and Noto Color Emoji per run. | |
| **Korean** | **Broken:** syllables with no final consonant (어, 하) render as separate jamo (ㅇㅓ, ㅎㅏ), while 한, 국 and 녕 are fine. All the syllables are in Noto Sans CJK. Cause not diagnosed. | Most likely Parley's shaping or cluster mapping (upstream). Not our code. |
| Bidi caret | Arrow keys move the caret **visually**: from "abc " into an RTL run, Right goes to the run's visual left edge (the digits), as in most native toolkits. | |
| Bidi selection | Shift+Right across the LTR/RTL boundary draws the selection in pieces. It looked plausible but was not checked rigorously. | Needs a proper test. Parley owns selection geometry. |
| Locale checks | Not done: no locale-aware number or date formatting is in the stack. That would be ICU4X in our code. | Our code |

Screenshots: `results/i18n-scripts-emoji.png`, `results/i18n-bidi-caret-after-6-right.png` and `results/i18n-bidi-selection-12-chars.png`. In the scripts screenshot, the `\n` sequences are literal because we passed them through the CLI.

## Accessibility for people (AT-SPI)

The host runs `accesskit_unix`'s adapter, and `dev/atspi-check.py` inspects the app over AT-SPI with pyatspi. Results (`results/a11y-atspi-dump.txt`):

- **Visible over AT-SPI:**
  - Roles: button, label, entry, panel, scroll bar.
  - Names: button names come from their label children.
  - Text contents, through the Text interface, including the multi-line field.
  - Bounds and focus: clicking the field gives `entry single-line [focused]`, with the caret offset readable.
  - Our author ids, as AT-SPI `accessible-id`.
- **Actions:** `doAction(click)` on "Click me" over AT-SPI incremented the counter.
- **Gaps:**
  - `EditableText.setTextContents` is accepted but ignored, because Masonry's TextArea does not implement SetValue.
  - The window frame reports bounds of -1. Wayland gives no global coordinates, so this is expected.
  - Not tried: Orca speech and keyboard review in a real session.

## Gaps found in Masonry, Xilem, vello_cpu and friends

"Cost" is the time it took us in this spike to understand each gap and either work around it or decide to leave it.

| Gap | Cost | Worked around in our code? | Needs upstream? |
|---|---|---|---|
| vello_cpu 0.4 **multi-threaded rendering panics on any filter** ("Filter effects are not yet supported in multi-threaded rendering"). The blur crashed the CPU path. | 0.5 h | Yes: single-threaded vello_cpu by default (`cpu-mt` feature off) | Yes. Single-threaded CPU rendering is much slower at 4K. |
| `imaging_vello` (Vello compute, Masonry's default GPU renderer) does not support blur filters | 1 h | Yes: use vello_gpu (`imaging_vello_hybrid`) | No, if vello_gpu is the GPU path (Linebender's stated direction) |
| `imaging_vello_cpu` always unpremultiplies its output, but Wayland wants premultiplied | 0.5 h | Yes: re-premultiply translucent surfaces (an extra pass over the buffer) | Better upstream (an output-format option) |
| `imaging_vello_cpu` hard-codes `RenderSettings::default()` (thread count, SIMD level) | small | No | Yes (expose settings) |
| No author/test id on widgets or AccessKit nodes | 2 h | Yes: an `AgentId` view wrapper plus a registry, injected into AccessKit `author_id` | Nice upstream |
| Masonry TextArea ignores AccessKit `SetValue` | 1 h | Partly: our agent path calls `reset_text` and reports the change to the app. AT-SPI `setTextContents` still does nothing. | Yes |
| `Ime` events have no delete-surrounding-text | 0.5 h | No (logged and ignored) | Yes |
| Preedit drawn as a selection highlight, not an underline | — | No | Yes (style) |
| No animation framework (only `request_anim_frame` and `on_anim_frame`) | 1 h | Yes: a 65-line spring plus a custom widget | Wanted upstream for declarative transitions |
| No backdrop blur across widgets (no "blur what is behind me") | 1 h | Yes: the frosted panel re-paints its own backdrop inside a blur group. That only works when the widget knows its backdrop. | Yes, for real frosted glass over arbitrary content (needs layer read-back in vello) |
| Parley `complex-scripts` is not enabled by Masonry (Thai and CJK line breaking) | 0.5 h | Yes (feature unification) | Yes (one line) |
| Korean open syllables render as jamo | 0.5 h (not fixed) | No | Probably Parley |
| Xilem: no keyed list sequences | — | No | Yes, or our own view |
| Xilem: `virtual_scroll` rebuilds all active rows on every scroll step | — | No | Yes |
| Our bug: forwarding removed nodes to the AT-SPI adapter made `accesskit_consumer` panic. The adapter also needs a full tree when it activates late. | 1 h | Yes (prune first, send a full snapshot on activation) | No |
| Hot-patching (subsecond) applies patches that never take effect in a Xilem app; a struct change crashes the app | 2 h | No | Needs `HotFn` at component boundaries (ours or Xilem's) |
| Xilem's driver and window code are tied to winit | 3 h | Yes: our own driver (288 lines) on `MasonryRoot` | No (the split is already clean) |
| The host must provide clipboard, cursor shapes, drag and drop, popups and window decorations | — | **Not done in this spike** | Ours to write (SCTK has the pieces) |

## Glue code

| Part | Lines |
|---|---|
| Host core: SCTK window or layer surface, input, scale, frame scheduling, IME, AT-SPI hookup (`src/host/mod.rs`) | 1,035, of which about 150 are the agent socket |
| Renderer backends (`src/host/render.rs`) | 418 (CPU about 125, GPU about 225, shared about 70) |
| Xilem driver and author ids (`src/host/driver.rs`) | 288 |
| Key mapping (`src/host/keys.rs`) | 101 |
| **Host total** | **1,842** |
| Agent tree JSON (`src/kit/agent.rs`) | 225 |
| Reactive SQLite layer (`src/kit/db.rs`) | 447 |
| Animation spring (`src/kit/anim.rs`) | 65 |
| Effects widget (`src/kit/effects.rs`) | 193 |
| Demo app, panel and CLI (`src/bin/*`) | 519 + 73 + 58, plus a 69-line test-only virtual pointer |



## Assessment: Masonry/Xilem as the host for TypeScript (React) apps

This section is a written assessment only; nothing in it was built. The idea is that React, running in Node or Bun, drives this native tree through a custom React renderer (a `react-reconciler` host config) that talks to a native module.

**Is there a retained tree with a mutation API? Yes, and it is Masonry itself.** Xilem is one client of it, and a React reconciler would be another, sitting next to Xilem rather than on top of it. Masonry exposes `RenderRoot::edit_widget(id, |WidgetMut| ...)` to update props. Container widgets (Flex, Grid and others) implement a common `CollectionWidget` trait with `add`, `insert`, `set`, `swap`, `remove` and `clear`. Single-child containers (Portal, SizedBox) have `set_child`, and text widgets have `set_text` and similar setters. So create, update, insert and remove map one to one. A keyed reorder can be done with `swap` and no rebuild of the subtree. Each widget type has its own typed `WidgetMut` API, so the native module needs a per-widget-type table from "prop name → setter". That is roughly what React Native's view managers are. It is mechanical code, a few hundred lines for the basic widget set. This spike already does this in a small way: the agent interface sets text field values through `edit_widget` and `TextArea::reset_text`.

**Can the UI loop run on its own thread, next to a JS event loop? Yes, with one rule: one thread owns the `RenderRoot`.** Our host already proves that Masonry needs no winit and no main thread. It is a plain calloop loop that we drive, and it is woken from other threads through a channel. Xilem's async tasks and our database watcher both already wake it that way. The workable shape:

- JS runs on its own thread or process.
- React commits arrive as one batched list of mutations (create, set props, insert, remove) over the channel.
- The UI thread applies the whole batch between frames, so each commit is atomic.
- Events go back the other way as messages: widget id, event name, payload.

`RenderRoot` is not `Send`, so JS cannot touch it directly. That is the right constraint anyway.

**What stays in Rust so the UI stays smooth while JS is busy.** The following already live inside Masonry widgets and keep working with no round trip to JS:

- scrolling, including portal scroll physics and virtual scrolling of already-built rows;
- the whole text editing path: caret, selection, IME preedit, and bidi cursor movement;
- hover and pressed states;
- focus traversal;
- animation through `on_anim_frame`, as our spring card shows.

Some things are not there today and would need building:

- **Declarative animation and transitions** (opacity, transform, layout). These must run in Rust and be driven by props, like Reanimated or Core Animation. Masonry has no animation layer, so we would write one.
- **Virtual-list row creation.** This needs JS when new rows scroll into view. React Native's experience says to over-render a window of rows and to pre-measure.
- **Controlled text inputs.** These are the classic trap. Keystrokes must be applied in Rust first, with JS told afterwards, and JS should reset the text only when it really differs, as React Native does. Our `text_input` is already controlled in that way.

**How each concern crosses the boundary:**

- **Layout.** Masonry 0.5 has its own Flex and Grid widgets plus a `layout` property system, but no general CSS flexbox engine. A React developer expects flexbox on every view. Two ways to get it:
  - Map a style subset onto Masonry's Flex and SizedBox. This is cheap, but differs from CSS in many edge cases.
  - Put Taffy (Linebender-adjacent, MIT) in a custom container widget. This is the React Native/Yoga model, and is what we would recommend.
- **Styling.** Masonry 0.5 has typed properties (background, border, corner radius, padding, colours) set per widget, and they map well to a style object. There is no cascade or selectors, which suits React. Shadows, blur and gradients would be our own style props, painted by our widgets; see `src/kit/effects.rs`.
- **Events.** Masonry emits typed actions (`ButtonPress`, `TextAction`, and so on) addressed by `WidgetId`. Our host already routes them, as `App::on_action`. They would be serialised to JS as `{id, type, payload}`. Pointer and keyboard events below the widget level would need a generic "event listener" widget.
- **Accessibility.** This works with no extra effort. Every Masonry widget writes AccessKit nodes, and our host already maps author ids onto them. React's `aria-*` and `testID` props would become author ids and labels. Agents and screen readers see the same tree either way.

**What would be awkward:**

1. **No CSS-compatible layout.** We would have to add one, using Taffy.
2. **Widget-type-specific mutation APIs.** The native module would grow with every widget.
3. **Keyed reorders.** There is a `swap`, but no move, so a reconciler move becomes a sequence of swaps. This is cheap, but clumsy.
4. **Text measurement for JS-side layout decisions** would need a synchronous call into Parley across the boundary.
5. **Two reactive systems in one app** (Xilem for Rust apps, React for TS apps) means two component models to document and support.
6. **Masonry's API is still 0.x.** Each release (0.4 → 0.5 already did) changes widget APIs, and that churn reaches the native module.

None of these is a blocker. The model is close to React Native's Fabric renderer over a native view tree. The difference is that our native views are Masonry widgets, which we can change.

## Developer experience (Xilem), for someone coming from React

A component is a plain function from state to a view tree. This is the task row from the demo (`src/bin/kit-demo.rs`):

```rust
fn task_row(data: &(Same<Task>, bool)) -> impl WidgetView<AppState> + use<> {
    let (task, selected) = data;
    let id = task.id;
    flex_row((
        checkbox(task.title.clone(), task.done, move |s: &mut AppState, v| s.set_done(id, v))
            .agent_id(format!("task-{id}-done"))
            .flex(1.0),
        text_button(if *selected { "Selected" } else { "Select" }, move |s: &mut AppState| s.select(id))
            .agent_id(format!("task-{id}-select")),
        text_button("Delete", move |s: &mut AppState| s.delete_task(id)).agent_id(format!("task-{id}-delete")),
    ))
    .background_color(if *selected { Color::from_rgb8(0x1e, 0x29, 0x3b) } else { Color::TRANSPARENT })
    .padding(4.px())
}
// used as:  memoize((Same(task.clone()), Some(task.id) == selected), task_row)
```

How this compares with React:

- **What feels like React:**
  - UI is code.
  - The view is a pure function of state.
  - Event handlers are closures that mutate state.
  - The framework diffs the new view tree against the old one and patches the retained widgets.
  - `memoize` plays the role of `React.memo`.
  - `task(...)` plays the role of a `useEffect` with cleanup: it is cancelled when the view goes away.
- **What does not feel like React:**
  - **No component-local state.** There is no `useState`. State lives in one app struct, and a component reaches its slice through `lens` or `map_state`, or through closures that take `&mut AppState`. This is the Elm architecture, which the owner said is acceptable. But it means every bit of transient UI state (an open menu, a draft) needs a field in a struct somewhere. Our draft editor is an example: `AppState::draft`.
  - **No keys in lists.** A `Vec` of views is matched by position. Deleting row 3 makes rows 4 and later rebuild as "changed", and widget state (focus, caret) slides to the neighbour. We hit this: our agent ids slid between rows until we fixed the registry. Masonry's `CollectionWidget::swap` would make a keyed sequence possible. We did not write one, and Xilem does not ship one.
  - **Ceremony.** You write `impl WidgetView<State> + use<>` return types, `move` closures with `id` copied in, `.clone()` on strings, and `.boxed()` wherever two branches return different view types (`AnyWidgetView`). The equivalent JSX row is shorter and has none of this type noise.
  - **Compiler errors.** These are the biggest learning cost. Because the view tree's type is the whole tree, one mistake in a handler deep inside a `flex_col((...))` tuple gives an error about the tuple type not implementing `ViewSequence`, many lines long, pointing at the outer call. A wrong state type in a closure gives "expected `&mut AppState`, found `&mut Panel`"-style errors, which are fine. Forgetting `+ use<>` gives a lifetime capture error that no React developer can decode without help. Example: see "Compiler error sample" below.
  - **No hot reload in the box.** See "Hot reload" below for what we measured with subsecond.
- **How long until a React developer is productive?** Our estimate is two to four weeks for someone who already reads Rust, and much longer for someone who does not. Rust ownership (cloning into closures, `&mut` state) is most of the cost, more than Xilem itself. Elm-style state takes a few days to adjust to.

## Hot reload

**What exists today.** Xilem and Masonry have no hot reload. The only general option for Rust is Dioxus's **subsecond** (0.7.10), driven by `dx serve --hot-patch` (dioxus-cli 0.7.12). We wired it in behind the `hotpatch` feature:

- `dioxus_devtools::connect_subsecond()` connects the app to the dev server.
- `subsecond::register_handler` re-runs the Xilem logic when a patch lands.
- The root logic is wrapped in `subsecond::call(|| app_logic(state).boxed())`. The root view is boxed so a patch that changes the view tree's type does not change the root's type.

**What happened** (on the contended VM; the times are upper bounds):

1. dx built the app in dev profile with a "fat" binary for patching. The first build took 30 to 190 s depending on load.
2. On each save, dx compiled a patch. This took **8 to 96 s** on the contended machine (8 s, 11 s, 29 s, 32 s, 40 s and 96 s across runs). The app logged that the patch was applied ("hot patch applied", from our `register_handler` callback).
3. **The change never reached the screen.** A label text edit in `tasks_screen` (which is in the binary crate, the "tip" crate that subsecond patches) was not visible after the patch, nor after we forced a logic re-run by clicking a button. The running code stayed the old code.
4. **A change to the shape of state** (a new field in `AppState`) **crashed the app** after the patch: the process was gone at the end of the run.
5. A first scripted run was also confused by dx naming each build's binary with a hash (`kit-demo-<hash>`), which left older instances running. We fixed that, and the clean rerun gave the result in point 3.

This matches what the GPUI spike found with the same dx version. Patches build and "apply", but the code paths we use do not pick them up. Struct changes crash the app.

Our best guess at the cause, from reading subsecond's docs: a patch only takes effect when the call goes through a `subsecond::call` or `HotFn` entry whose address is in the patch's jump table. Our root logic is stored as a function pointer inside the library crate's generic `XilemApp`, so it runs the original code. Making this work would mean every component boundary goes through `HotFn`, which is what Dioxus does internally. That is a real integration project, and it was not possible in the time box.

| Edit on the Tasks screen | Hot-patch (subsecond) | Rebuild and restart (plain `dx serve`, dev profile) |
|---|---|---|
| Styling or layout (a padding or label change) | Patch compiled and "applied" in 8–96 s; **change not visible** | **26.5 s** from save to the new label on screen: a 12.0 s incremental dev build, then link, launch, GPU init and first frame. Measured on the contended VM, so an upper bound. |
| Logic inside an event handler | Patch applied; **not visible** (the old handler kept running) | same as above |
| Shape of state (a new `AppState` field) | **App crashed** | same as above |
| Component state kept? | n/a | **In-memory state is lost** (the text typed in "new task"). State in SQLite survives a restart by design: the current screen, the selected task, and drafts once saved after 400 ms. |

**What it would take to do better:**

- **Make subsecond work properly.** Route every component call through `subsecond::HotFn`. Keep app state in a layout-stable form, or serialise it across a patch. Restart automatically on struct changes.
- **Restart quickly with state restored.** Our reactive-data design already keeps most state in SQLite, so a fast restart is close to hot reload for persisted state. Linking with mold and a small binary crate keep the rebuild short. On an uncontended machine we would expect a few seconds, but that is not measured.
- **Interpret the view layer.** A declarative UI file reloaded at runtime gives sub-second edits, like Slint's live preview, but at the cost of "UI in code".
- **Use TypeScript for app code** (the owner's alternative). React Fast Refresh preserves component state on style and handler edits. Nothing in the Rust stack today matches that.

## Verdict

**The stack can carry a desktop shell and first-party apps, GPU-first with a CPU fallback. It is alpha software we would partly own. Hot reload is the weakest point.**

What this spike proved:

- Masonry and Xilem run on our own smithay-client-toolkit host with no winit, in a normal window and in a layer-shell panel.
- The same app code renders on vello_gpu or vello_cpu. The two paths' output is pixel-identical to within 2%.
- Text input works, including fcitx5 IME. Complex scripts, emoji and bidi mostly work.
- The AccessKit tree serves two readers from one source: agents, through a JSON CLI with stable ids where actions act on widgets directly, and people, through AT-SPI with roles, names, text, focus and actions.
- A spec-10 reactive SQLite layer fits Xilem's update cycle, with row-level invalidation.
- The host glue is about 1,850 lines.

**CPU fallback.** vello_cpu (single-threaded) animates at about 55 fps at 1080p on one core, with blur and shadow, using 43 MB RSS. That is good enough for a remote or agent session at 1080p. At 4K it reaches about 35 fps, until multi-threaded vello_cpu supports filters.

**Effects on one path only.** None of blur, shadows or animation is limited to one path: all three work on both. Real backdrop blur over arbitrary content is missing on both paths.

**Lavapipe.** Software Vulkan is much slower than vello_cpu, so a GPU-less machine must use the CPU path.

**Real GPU.** Performance on a real GPU was not measured.

**Main risks:**

1. **Developer experience against the React bar.** There is no component-local state, no keyed lists, and type-heavy compiler errors. Hot reload does not work today: hot-patching applied but had no effect, and state changes crashed the app. The fallback is a rebuild and restart of about 26 s on a contended machine, which loses in-memory state.
2. **Upstream maturity.** Masonry, Xilem and the imaging crates are 0.x with yearly API churn. We hit about a dozen gaps: the vello_cpu multi-threaded filter panic, SetValue being ignored, no delete-surrounding-text, Korean open syllables rendering as jamo, Parley complex-scripts being off, and no backdrop blur. Some need upstream patches.
3. **Host work still owed.** Clipboard, cursor shapes, popups, drag and drop, decorations and partial damage are all still to write.
4. **No real-GPU validation.** vello_gpu is young, and Linebender itself calls the compute renderer experimental.

None of these is a blocker for the shell. Whether to also support TypeScript app code depends mostly on the developer-experience gap, and the hot-reload result argues for it.


