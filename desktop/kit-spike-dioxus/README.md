# Dioxus Native spike

One of three UI-framework candidates built against the same demo (see `specs/02-desktop-environment.md`). This one is **Dioxus with its native renderer**: Dioxus 0.8 components rendered by Blitz (Stylo for CSS, Taffy for layout, Parley for text, Vello or vello_cpu for painting, AccessKit for accessibility), in a normal Wayland window. No webview anywhere.

Everything was built and run on aarch64 (an OrbStack Fedora 44 machine on Apple Silicon) with **no GPU**: the GPU renderer ran on Mesa's software Vulkan (lavapipe), the CPU renderer natively. **Real-GPU performance could not be measured.** The machine was shared with other agents' builds (load average 30 to 95 on 9 cores for most of the day, about 3 during the final measurements), so every build time here is an upper bound.

## Contents

- [Verdict](#verdict)
- [Step results](#step-results)
- [Setup and running](#setup-and-running)
- [What is in this directory](#what-is-in-this-directory)
- [Step notes](#step-notes)
- [Reactive SQLite (spec 10)](#reactive-sqlite-spec-10)
- [Developer experience](#developer-experience)
- [Hot reload](#hot-reload)
- [Measurements](#measurements)
- [Is this a web renderer, and what does that cost](#is-this-a-web-renderer-and-what-does-that-cost)
- [Bugs and gaps hit](#bugs-and-gaps-hit)
- [Upstream: activity, staffing, licence](#upstream-activity-staffing-licence)
- [Blitz as the host for React in TypeScript](#blitz-as-the-host-for-react-in-typescript)
- [Verdict per requirement](#verdict-per-requirement)

## Verdict

The programming model is the best fit of the three for "React, in Rust". You write components, hooks, keyed lists and signals in `rsx!`, the layout and styling are real CSS, and a SQLite database drove the UI with no state layer and row-level re-render precision. The engine underneath is younger than the model on top.

Everything in the demo worked in the end. On the way it took **eight fixes or workarounds in Blitz**:

- a crash in the AT-SPI path;
- IME cursor rectangles never sent;
- no frame pacing on the CPU path;
- a textarea that ignores its first value;
- AT-SPI actions not wired up;
- run-time renderer selection;
- a host for the layer shell;
- a debugging harness.

**Gaps that remain:**

- `backdrop-filter` blur does not render at all;
- Korean syllables render as decomposed jamo;
- 1.5x scale drops border edges;
- AT-SPI does not expose text-field contents;
- the IME candidate window is placed about 190 px too low;
- there is no damage tracking (every frame is a full repaint);
- winit has no layer-shell support.

None of these looks structural; each is a bounded fix in Blitz, Parley or winit. Several fixes are already written in `vendor/`.

**Hot reload is the best of the three candidates:**
- markup and inline-style edits show up in about 0.1 s;
- Rust logic edits, including in a library crate, are hot-patched in 1 to 5 s, reliably over 35 patches;
- but hot-patching resets component-local state.

**It is not a web renderer: there is no JavaScript, no webview and no network.** It does use Firefox's CSS engine over a DOM, and that costs:
- about 1 ms of style and layout per animated frame;
- 4 to 6 MB of binary;
- an estimated 10 to 15 MB of memory per process over a widget tree.

**Memory today** is 83 to 98 MB per process at 1080p. Of that, about 30 MB is glibc malloc arenas from the renderer's 17 threads, which is removable; with the arenas capped, the demo peaks at 64 to 67 MB.

The real risks are organisational:

- Blitz is effectively one maintainer (about 2,150 of its commits are his; no one else has more than about 60).
- It is beta, and Dioxus 0.8 is alpha, so we would vendor and patch for a while.
- It depends on Stylo, which is **MPL-2.0**, outside the permissive-only rule.

**If we adopt it**, we adopt it as co-maintainers of Blitz, not as consumers.

## Step results

| # | Step | Status | Evidence |
|---|---|---|---|
| 1 | Wayland window, pointer and keyboard, fractional scale; GPU and CPU renderers from the same code | Works with caveats: at 1.5x the right and bottom border edges are dropped; full repaint each frame | `results/step1-cpu.png`, `step1-gpu.png`, `step1-cpu-input.png`, `step1-*-scale1.5.png`, `step1-scale1.5-border-zoom*.png` |
| 2 | Label, counter, scrolling list, single- and multi-line text fields | Works (textarea needed a one-line workaround; no scrollbars drawn) | `step2-basics.png`, `step2-basics-loading.png` |
| 3 | SQLite task list, view as a function of queries, external writes, 10,000-row virtualised list | Works | `step3-tasks-*.png`, `step3-big-top.png`, `step3-big-scrolled.png` |
| 4 | Developer experience write-up | Done | [below](#developer-experience) |
| 5a | Semantic tree as JSON with author ids; CLI to print it and act by id | Works | `step5-tree.json`, `step5-agent-session.txt` |
| 5b | AT-SPI: roles, names, focus, text contents | Works with caveats: needed a crash fix; text-field contents not exposed | `step5-atspi-tree.txt` |
| 6 | Scripts, bidi editing, emoji, fallback, IME | Works with caveats: Korean broken, RTL input alignment, IME candidates misplaced | `step6-text.png`, `step6-korean-zoom.png`, `step6-bidi-*.png`, `step6-bidi-edit.txt`, `step6-ime-*.png` |
| 7 | Layer-shell panel | Works with caveats: custom host (no keyboard, IME, accessibility or GPU in it) | `step7-panel.png`, `step7-panel-strip.png` |
| 8 | Rounded corners, large soft shadow, blur, 60 fps animation | Works with caveats: **`backdrop-filter` does nothing** | `step8-visual-cpu.png`, `step8-visual-gpu.png`, `step8-glass-gpu-vs-cpu.png`, `step8-transition.png` |
| 9 | CPU renderer in a rootless container, no devices | Works | `step9-container-cpu.png`, `step9-container.txt` |
| 10 | Measurements | Done (software GPU only) | `step10-measurements.md`, [below](#measurements) |

## Setup and running

On a Fedora 44 machine (aarch64 or x86_64; no GPU needed):

```sh
dev/setup.sh                    # packages, rootless podman ids, the step 9 image, rustup
cargo build --release -p demo -p panel -p minimal   # the one build command; toolchain pinned by rust-toolchain.toml
```

The build honours `CARGO_TARGET_DIR`; the scripts use `~/target/kit-spike-dioxus`. On a shared machine add `-j 3`.

**Running inside a headless session:**

```sh
dev/session.sh start [scale]     # sway headless 1920x1080, private D-Bus, AT-SPI bus, virtual pointer and keyboard
PROFILE=release dev/run.sh cpu   # or gpu; --tab basics|tasks|big|text|visual
dev/shot.sh NAME                 # screenshot to results/NAME.png
dev/input.sh click-id counter-button   # real pointer click on an element (via the compositor)
tools/dxa tree                   # the semantic tree; dxa click ID, dxa set ID VALUE, dxa focus ID, dxa json
dev/panel.sh                     # the layer-shell panel
dev/session.sh stop
```

**On a normal desktop**, run `rouge-dx-demo [--renderer gpu|cpu] [--db PATH] [--tab NAME]`. `ROUGE_RENDERER=cpu|gpu` works as well.

**Other scripts:**
- `dev/external-write.sh`: changes the database from another process.
- `dev/big-list-check.sh`: scrolls the 10,000-row list and bumps rows.
- `dev/bidi-edit.sh`: caret and selection test in mixed text.
- `dev/ime.sh`: fcitx5 with Pinyin.
- `dev/container-run.sh`: step 9.
- `dev/measure.sh`: step 10.
- `dev/cost.py` and `dev/size-by-crate.py`: the cost of the web model.
- `dev/hot-reload-test.py`, run under `dx serve`, and `dev/hot-reload-collect.sh`: hot reload.

## What is in this directory

| Path | What |
|---|---|
| `crates/demo` | The demo app: `basics.rs` (step 2), `tasks.rs` (step 3, including the 10,000-row list), `text.rs` (step 6), `visual.rs` (step 8), `model.rs` (schema and domain writes), `style.css` |
| `crates/livedb` | The reactive SQLite layer (spec 10), about 950 lines |
| `crates/panel` | The layer-shell panel: Blitz on a smithay-client-toolkit host, 408 lines |
| `crates/vinput` | Test helper: a persistent virtual pointer for the headless compositor |
| `crates/minimal` | The smallest Dioxus Native app (one `div`), for the fixed cost of the stack |
| `vendor/dioxus-native` | Upstream `dioxus-native` at the pinned Blitz revision, patched (see below) |
| `vendor/blitz-shell` | Upstream `blitz-shell`, patched |
| `tools/dxa` | The agent CLI (tree, click, set, focus) |
| `tools/atspi-dump.py` | AT-SPI inspection (pyatspi) |
| `dev/` | Setup, session, input, screenshot, test and measurement scripts; `dev/container/` is the step 9 image |
| `results/` | Screenshots and logs |

**Pinned versions:**
- Rust 1.100.1.
- Blitz git revision `0b16c296` (crates 0.3.0-beta.7).
- `dioxus` 0.8.0-alpha.4.
- winit 0.31.0-beta.5, accesskit 0.25, parley 0.14.
- anyrender_vello_gpu 0.13, anyrender_vello_cpu 0.20.
- rusqlite 0.43 (bundled SQLite), smithay-client-toolkit 0.21.

Everything is locked in `Cargo.lock`.

**Why two crates are vendored.** Upstream picks the renderer at compile time with a cargo feature, and several fixes below had to go somewhere. `dev/vendor-diff.sh` prints the size of each change:
- `dioxus_renderer.rs`: a renderer enum chosen at run time.
- `agent.rs`: the agent socket.
- `accessibility.rs`: the action handler and the TextRun fix.
- `lib.rs`: the IME capabilities.
- `window.rs`: the frame log and frame pacing.

The vendored changes total about 600 lines, about 400 of them new code.

## Step notes

### 1. Window, input, scale, renderers

**Renderers.**
- GPU: `anyrender_vello_gpu` (wgpu). On this machine it lands on lavapipe; `libvulkan_lvp.so` was confirmed loaded.
- CPU: `anyrender_vello_cpu` presented through softbuffer (wl_shm).
- The same binary picks one at start.

**Input.**
- Pointer clicks, hover, keyboard typing, shift-selection and wheel scrolling all work.
- At scale 1.5 text is crisp and hit-testing is right on both renderers. Border right and bottom edges disappear on some elements (`step1-scale1.5-border-zoom.png`), on both renderers, so the bug is in blitz-paint's rounding, not a backend.

**Redraws.**
- Idle redraws only on change: 0 frames in 5 s idle; a click produces 1 to 3 frames; a hover transition a few more.
- Every frame repaints the whole window; there is no damage tracking. Cheap on vello_cpu at 1080p (about 5 ms in release, below), but it is wasted work for a shell where one clock digit changes.

**Frame pacing.** The CPU path was not paced: during an animation it rendered as fast as it could, 433 fps and 4 cores busy. Blitz never calls winit's `pre_present_notify()`, so winit does not wait for Wayland frame callbacks. Our fix, gated to the softbuffer path, brought it to 57 fps at 123% CPU. See [measurements](#measurements).

### 2. Basic demo

**Built-in elements used as they are:**
- `button`, `input type=text`, `input type=checkbox`, `textarea`, `label for`;
- overflow scrolling (wheel), `:hover`, `:focus`, `disabled`.

Nothing had to be written by hand.

**Problems:**
- A `textarea` takes its first value from its text content and ignores the `value` attribute until the next update. The workaround is a text child (one line, commented in `basics.rs`); the upstream fix is one line in blitz-dom's `create_text_editor`.
- Scrollbars are not drawn. Blitz has a scrollbar feature, but it is off in dioxus-native's default set.

### 3. Data-driven screen

See [Reactive SQLite](#reactive-sqlite-spec-10) for the design. Observed, with `DX_TRACE_RENDERS=1` logging component renders:

- **Add a task** (type and Enter): one transaction inserts the task and selects it. Only `TaskRow 7` and `TaskDetail 7` rendered; the existing rows kept their identity and were skipped.
- **Toggle a checkbox:** only `TaskRow 2` rendered.
- **Edit the title in the detail pane:**
  - the typed text is local state, and the database was unchanged right after typing;
  - the save landed 400 ms after the last key;
  - then only that row re-rendered.
- **Delete the selected task:** `ui_state.selected_task` is set to NULL by the foreign key, and the delete marks `ui_state` as changed because the table declares `cascades_to`. The detail pane showed "Select a task".
- **External writes:**
  - `sqlite3` from another process updated one row and inserted another;
  - the UI showed both 52 ms later (an upper bound: it includes the test's polling);
  - only `TaskRow 3` and `TaskRow 8` re-rendered.
- **Filters** are a row in `ui_state` too, read live.
- **10,000 rows** (`BigList`):
  - only the visible window, plus 6 rows of overscan, is queried and rendered;
  - 20 wheel steps produced 43 frames, average 27 ms in the debug build on the CPU renderer;
  - each `ItemRow` rendered once, when it entered the window;
  - bumping a visible row re-rendered exactly that row (`ItemRow 376`);
  - bumping an off-screen row re-ran the two `items` queries in about 70 to 100 µs and rendered nothing.
- **Seen once, never reproduced:**
  - kept rows were laid out at their min-content width and overlapped (`step3-tasks-external.png`, `step3-tasks-filter-open.png`), after a debounced title edit, an external write and filter changes;
  - four scripted replays did not reproduce it (`dev/repro-layout.sh`, `step3-layout-bug-replay-not-reproduced.png`);
  - most likely a stale Taffy cache entry in Blitz after a text change. It is recorded as a risk, not a known bug.

### 5. Accessibility

**For agents.** Set `ROUGE_AGENT_SOCKET` and the app serves its tree over a Unix socket (`vendor/dioxus-native/src/agent.rs`); `tools/dxa` is the command-line client.

- **The tree** is the same AccessKit tree pushed to AT-SPI, with the element's `id` attribute added as the author id. 36 actionable nodes on the demo, all with ids.
- **Actions** go to the node itself through AccessKit action requests:
  - `click` dispatches a DOM click on the element;
  - `set` replaces the editor text and fires `input`;
  - `focus` moves focus.

  No pointer is synthesised.
- **End to end** (`step5-agent-session.txt`):
  - clicking the counter three times;
  - setting the name field updated the derived greeting;
  - setting a multi-line value;
  - clicking a task's checkbox wrote to SQLite and the tree showed `checked: true`.
- In the real desktop the transport would be a compositor protocol, not a socket.

**For people (AT-SPI, `tools/atspi-dump.py`, `step5-atspi-tree.txt`).**

The app crashed on its AT-SPI thread as soon as a client read text: `index out of range` in accesskit_consumer `text.rs:1696`. Blitz's text runs carry no `character_lengths`. Fixed in `vendor/blitz-shell/src/accessibility.rs`, about 25 lines.

After the fix, what the AT-SPI client reads:
- the application by name;
- roles: button, entry, heading, landmark, list, list item, check box, label, paragraph;
- names, including from `<label for>` and `aria-label`;
- `accessibleId`, which is our author id;
- states: focused, editable, multi line, insensitive;
- the click action.

The click action works through AT-SPI `doAction`, but only because we wired `ActionRequested` to the DOM; upstream Blitz has it as a TODO.

**Gaps:**
- Text-field contents are not exposed: the single-line field has no text, and the textarea shows stale DOM child text. Blitz builds text runs from DOM text nodes, not from the Parley editor that holds the live text. Parley has AccessKit support, so the fix is in Blitz.
- Orca speech was not tested: there is no audio, and no Orca session was run headless.

### 6. Text and internationalisation

`step6-text.png` shows the following working:
- Latin;
- Arabic, shaped and right-to-left;
- Hebrew, and a bidirectional paragraph;
- Simplified Chinese and Japanese;
- Devanagari conjuncts and Thai;
- emoji: ZWJ sequences, flags, keycaps and skin tones, in colour;
- fallback across Noto fonts through fontconfig.

**Wrong:**
- **Korean:** open syllables such as 하, 세 and 요 render as decomposed jamo, while syllables with a final consonant compose (`step6-korean-zoom.png`). The likely cause is fallback cluster handling in Parley/fontique. Needs an upstream fix.
- **RTL input:** an `input dir=rtl` orders its text right but aligns it left.
- **Mixed LTR field:** text in the left-to-right mixed-script field sits low and is clipped at the bottom (`step6-bidi-field-zoom.png`).
- **Line breaking:** ICU4X logs "No segmentation model for complex script" for Chinese, Japanese and Thai. Dictionary line breaking is not compiled in, so Thai wraps only at spaces.

**Bidi editing works** (`step6-bidi-edit.txt`, `step6-bidi-caret-selection-zoom.png`):
- arrow keys move the caret visually through `abc אבג def`;
- insertion lands in logical order;
- a shift-selection across the direction boundary is drawn as split highlights and deletes the right logical range;
- ctrl+a then Backspace clears the field.

**IME (fcitx5 Pinyin over text-input-v3, `dev/ime.sh`):**
- Preedit is shown inline, underlined, with the active segment highlighted (`step6-ime-preedit-crop.png`).
- Commit inserts 你好 and 中 correctly (`step6-ime-commit-crop.png`).
- **Bug, fixed in `vendor/blitz-shell/src/lib.rs`:** Blitz enabled the IME with empty capabilities, so winit never sent a cursor rectangle. After the fix the candidate window appears.
- **Bug, still present:** the candidate window sits about 190 px too low (`step6-ime-candidates-crop.png`), because Blitz reports the whole field's box with a wrong y. The fix is in Blitz: compute the caret rectangle from Parley and convert it to window coordinates.
- Surrounding text and content type are not sent.
- IBus was not tested.

### 7. Layer-shell panel

winit, which Blitz uses for windows, has no layer-shell support. `crates/panel` (408 lines) is a small host built directly on smithay-client-toolkit 0.21:

- it creates a `zwlr_layer_surface_v1` anchored to the top edge, 48 px high, with an exclusive zone;
- it owns a Blitz `BaseDocument`;
- it paints with vello_cpu into a wl_shm buffer;
- it forwards pointer events as Blitz UI events;
- it redraws on frame callbacks.

Results:
- The panel renders.
- The app window moved down to y=48 and shrank to 1032 px.
- Clicking a workspace button switches the active one.
- The clock ticks.

Evidence: `step7-panel.png`, `step7-panel-strip.png`.

The panel uses Blitz directly, with HTML strings, rather than Dioxus. Dioxus Native's application layer is tied to winit.

**What this host lacks, and what it would take for real use:**
- keyboard, IME, accessibility, the GPU renderer, and Dioxus components;
- in effect, a second, small `blitz-shell` over SCTK, or layer-shell support in winit. Upstream winit has discussed it for years and does not have it.

**Estimate:** a few weeks to bring an SCTK host to feature parity with the winit host for our use.

### 8. Visuals

**Working on both renderers** (`step8-visual-cpu.png`, `step8-visual-gpu.png`):
- linear and radial gradients;
- `border-radius`;
- a large soft `box-shadow`, 80 px blur, clearly visible on the light strip;
- translucency (rgba backgrounds);
- a keyframe rotation;
- a `transition` with a spring-like cubic-bezier (`step8-transition.png`).

When animations stop, frames stop.

**`backdrop-filter: blur()` has no effect** on either renderer. The sharp text placed behind the "glass" panel shows through untouched (`step8-glass-gpu-vs-cpu.png`). Blitz parses it but never paints it. It needs a blur of the already-painted backdrop, which needs support in anyrender and in both Vello backends.

**CSS a polished shell would want that is missing or unverified:**
- `backdrop-filter`: missing, verified.
- `filter`, `clip-path`, `mask`, `text-shadow`, and `mix-blend-mode` beyond the basics: unverified; Blitz's status page lists most as partial or missing.
- 3D transforms, `position: sticky` and container queries: missing according to the status page.
- Scrollbars: off by default.

The 60 fps check passes on the CPU renderer in release: 57 fps at 1080p on vello_cpu. lavapipe could not keep up at 1080p; real-GPU numbers could not be measured.

### 9. No-GPU fallback in a container

`dev/container-run.sh` runs the release binary in rootless podman with:
- `--userns=keep-id` and `--network none`;
- no `--device`, no extra capabilities, not privileged;
- an image (`dev/container/Containerfile`) that holds no Mesa, Vulkan, libdrm or libglvnd packages.

Only the Wayland socket and the binary are mounted.

`step9-container.txt` records:
- `/dev` holding only the basic nodes;
- no GPU packages in the image;
- the app log `renderer: Cpu`.

`step9-container-cpu.png` shows the window rendered from the container, with two real pointer clicks counted.

**Notes from getting there:**
- winit loads `libwayland-client` and `libxkbcommon` with dlopen at run time, so `ldd` does not list them, but the image needs them.
- `--cgroups=disabled` was needed: this machine has no systemd user session for crun's cgroup delegation. It does not change device access or privileges.
- The app runs as PID 1 in the container and ignores SIGTERM; `podman run --init` would avoid that.
- **No automatic fallback.** Requesting the GPU renderer where there is no GPU panics in anyrender_vello_gpu: `Error creating surface: ... FailedToCreateSurfaceForAnyBackend`. Falling back to the CPU renderer when no adapter exists is a small change in our renderer enum. It needs the GPU renderer to return an error rather than panic, or a probe for an adapter first.

## Reactive SQLite (spec 10)

`crates/livedb` implements the pattern in `specs/10-reactive-data.md`. The demo's `model.rs` defines the schema and the domain writes; `tasks.rs` is the UI.

### The pattern, item by item

| Spec item | In this spike |
|---|---|
| One in-process connection, WAL, synchronous reads, no message passing | `LiveDb::open`: one `rusqlite::Connection`, `journal_mode=WAL`, `foreign_keys=on`. The handle is an `Rc` in Dioxus context; reads run on the UI thread during render. |
| A write wrapper: insert, update, upsert, delete, transaction | `LiveDb::{insert, update, upsert, delete, transaction}` and the same on `Tx` inside a transaction. |
| Knows which tables each write touched; publishes once after commit; nothing on rollback or when no rows change | Each `Tx` method marks its table only if `changes() > 0`. `transaction` commits, then publishes the set once; on error it rolls back and publishes nothing. `Tx::execute` takes the tables explicitly. SQLite's `update_hook` cross-checks: a table written but not declared is recorded in `stats.undeclared_tables`. |
| Delete marks cascaded tables | `table! { pub struct Task in "tasks" cascades_to ["ui_state"] {...} }` |
| Hook with a query from a typed table definition, filters, ordering; dependencies declared, not parsed | `use_query(Some(Query::<Task>::all().filter("done = ?", [..]).order_by("position")))`; `Query::depends_on("other_table")` adds tables. |
| Identity = SQL + parameters + tables; equal queries share a result and a subscription | Entries are keyed by that string and reference counted across components; acquired on first use, released on unmount or key change. |
| No query, no subscription | `use_query(None)`; the detail pane uses it when nothing is selected. |
| Re-run dependent queries in one read transaction | `publish` wraps all refreshes in one `BEGIN DEFERRED ... COMMIT`. |
| Rows interned by (table, primary key); deep-equal rows keep identity; unchanged lists keep identity | `Interner` maps `(table, pk)` to `Rc<Row>`; `RowRef` and `Rows` compare by pointer. A refreshed result whose rows all kept identity is not written to the signal. |
| UI state as rows | `ui_state` holds the tab, selected task and filter, read with `use_query_one`. |
| Typed text local, seeded once, saved with a delay | `TaskDetail` seeds signals from the row, saves through `use_debounced` (400 ms), and flushes on unmount. It is keyed by task id, so selecting another task remounts it. |
| Domain writes are plain functions | `model::add_task(&db, title)` and so on. Handlers call them. |
| Schema in code, generated migrations | `table!` declares the columns; `migrate::<T>()` creates the table and adds missing columns. That is the smallest version: no renames, drops or type changes, and no typed timestamps or validated structured columns. |
| Server sync | Not built. Nothing here prevents it; it would be a task writing through the same wrapper. |

### What it asks of the framework, and how Dioxus answers

- **Re-run on an external store change, with cheap skipping on identity.** Each live query holds a Dioxus `Signal`, owned by the root scope, so it outlives any one component. Reading it in render subscribes the component. `publish` writes the signal only when the result's identity changed. Props are compared with `PartialEq`, so passing a `RowRef` (pointer equality) to a `#[component]` skips the child unless its row changed. This is the same as `React.memo` over identity-stable props. Dioxus does it by default for every component; nothing was added.
- **Synchronous reads, never a stale frame.** When a component renders with a new query key, `use_live` acquires the entry, which runs the query on the spot, and returns the rows in the same render. There is no "loading" frame and no effect that fills in later.
- **A hook to subscribe.** `use_query`, `use_query_one` and `use_count`, all over the same `use_live`.
- **Stable handlers, cancellation.** `Signal`s are `Copy`, and `use_callback` returns a `Copy` handle. `spawn` ties a task to the component's scope, and Dioxus cancels it on unmount; the debounce timer uses this. `use_drop` runs cleanup (release the subscription, flush a pending save).
- **Keyed lists, including virtualised.** `for task in tasks.iter() { TaskRow { key: "{task.id}", .. } }`. The virtualised list is a live windowed query (`LIMIT/OFFSET` from the scroll position) inside a tall spacer. Keys keep row components when the window moves; only rows that enter are created.

**Invalidation granularity:**
- **Queries re-run per table.** Any write to `tasks` re-runs every mounted `tasks` query.
- **Components re-render per row.** Only rows whose contents changed get new identity.
- **Cost:** a re-run costs one SELECT per live query on that table, about 70 to 100 µs total for the 10,000-row screen's two queries. Finer granularity (row or predicate level) is possible but was not needed.

### The hook

```rust
pub fn use_live<Q: LiveQuery>(query: Option<Q>) -> Option<Q::Output> {
    let db = use_livedb();
    let slot: Rc<RefCell<Option<(String, Rc<Entry<Q>>)>>> = use_hook(|| Rc::new(RefCell::new(None)));
    {
        let slot = slot.clone();
        let db = db.clone();
        use_drop(move || {
            if let Some((key, _)) = slot.borrow_mut().take() {
                db.release(&key);
            }
        });
    }
    let key = query.as_ref().map(LiveQuery::key);
    let mut current = slot.borrow_mut();
    if current.as_ref().map(|(k, _)| k) != key.as_ref() {
        let old = current.take();
        *current = query.zip(key).map(|(q, k)| {
            let entry = db.acquire(k.clone(), q); // runs the query now if it is new
            (k, entry)
        });
        // Release after acquiring, so an entry shared with the old key survives.
        if let Some((k, _)) = old {
            db.release(&k);
        }
    }
    current.as_ref().map(|(_, e)| e.signal.read().clone()) // reading subscribes this component
}
```

### A component

```rust
/// One row. Props compare by identity, so this re-renders only when this row's
/// data changed or its selection flipped.
#[component]
fn TaskRow(task: RowRef<Task>, selected: bool) -> Element {
    let db = use_livedb();
    let id = task.id;
    let done = task.done;
    rsx! {
        li { class: if selected { "task selected" } else { "task" },
            input {
                id: "task-{id}-done",
                r#type: "checkbox",
                aria_label: "Done",
                checked: done,
                onchange: { let db = db.clone(); move |_| model::set_done(&db, id, !done) },
            }
            button {
                id: "task-{id}-select",
                class: if done { "title done" } else { "title" },
                onclick: { let db = db.clone(); move |_| model::select_task(&db, Some(id)) },
                "{task.title}"
            }
            button {
                id: "task-{id}-delete",
                class: "icon",
                aria_label: "Delete {task.title}",
                onclick: move |_| model::delete_task(&db, id),
                "✕"
            }
        }
    }
}
```

The screen that uses it reads everything live. There is no state copied out of the database:

```rust
let ui = use_query_one(Some(model::ui_query())).expect("ui_state row");
let query = match ui.filter.as_str() {
    "open" => base.filter("done = ?", [false.into()]),
    "done" => base.filter("done = ?", [true.into()]),
    _ => base,
};
let tasks = use_query(Some(query));
let selected = use_query_one(ui.selected_task.map(|id| Query::<Task>::all().filter("id = ?", [id.into()])));
```

### Extension: writes from other processes

This goes beyond the reference pattern, which has a single writer. Detection:

1. A thread watches the database file and its `-wal` file with inotify and wakes the UI task.
2. The UI task runs `PRAGMA data_version`. One pragma, and it changes only when another connection committed.
3. If it changed, the UI task reads `_livedb_versions`, a per-table counter that `migrate` maintains with insert, update and delete triggers.
4. It publishes exactly the tables whose counters moved.

Detection runs on the UI thread through the same `publish`. External changes are therefore invalidated per table and re-rendered per row like local ones.

Latency was 52 ms or less in the test. Local commits also check `data_version` first, so an external commit that landed just before ours is not lost.

**Costs:**
- every other writer's write also bumps a counter row, through the triggers;
- writers that bypass the triggers (another schema, `DROP TRIGGER`) are not seen;
- inotify does not work across machines or for every network filesystem.

## Developer experience

### What the code looks like

**Components and local and derived state** (`basics.rs`):

```rust
#[component]
pub fn Basics() -> Element {
    let mut count = use_signal(|| 0);
    let mut name = use_signal(String::new);
    // Derived: recomputed when `name` changes; no dependency array.
    let greeting = use_memo(move || {
        let n = name.read();
        if n.trim().is_empty() { "Hello, stranger".to_string() } else { format!("Hello, {}", n.trim()) }
    });
    let mut loaded = use_signal(|| None::<String>);
    rsx! {
        p { id: "greeting", "{greeting}" }
        button { onclick: move |_| count += 1, "Clicked {count} times" }
        button { disabled: count() == 0, onclick: move |_| count.set(0), "Reset" }
        input { value: "{name}", oninput: move |e| name.set(e.value()) }
        button {
            onclick: move |_| {
                // Async work: owned by this component, cancelled if it unmounts.
                spawn(async move {
                    livedb::sleep(Duration::from_millis(600)).await;
                    loaded.set(Some(format!("Loaded at click {}", count())));
                });
            },
            "Load (async)"
        }
        ul {
            for i in 0..200 {
                li { key: "{i}", "List item {i}" }
            }
        }
    }
}
```

**How it maps to React:**

| React | Dioxus 0.8 |
|---|---|
| function component, JSX | `#[component] fn`, `rsx!` (attributes and children in braces; `if`, `for`, `match` inline) |
| `useState` | `use_signal`, a `Copy` handle with `set`, `read`, `write` and `+=` |
| `useMemo` / derived | `use_memo`, which tracks what it reads automatically (no dependency array) |
| `useEffect` | `use_effect` (tracks reads), `use_drop` for cleanup |
| `useCallback` | `use_callback` (`Copy` handle) |
| `useContext` / provider | `use_context_provider` / `use_context` |
| `React.memo` | Default: props are compared with `PartialEq` and unchanged children are skipped |
| Suspense, data fetching | `use_resource`, `spawn` (scoped to the component) |
| `key` | `key: "{id}"` on any element or component in a list |
| children, composition | `children: Element` prop, component nesting, context |

The reactivity is finer-grained than React's. A component re-renders only when a signal it read changes, like Preact signals or Solid, but the component model and the hook rules (call order, no conditional hooks) are React's.

**Friction a React developer will hit:**
- **Ownership in closures.** A handler that needs a non-`Copy` value must clone it first:

  ```rust
  onclick: { let db = db.clone(); move |_| model::select_task(&db, Some(id)) }
  ```

  This is the main papercut. `Signal` is `Copy`, which helps a lot. A closure used by two handlers has to become `use_callback`; we hit this in `NewTask`.
- **Interpolation.** Format-string interpolation inside `rsx!` takes simple expressions only (`"{count}"`, not `"{x as i64}"`), so values get computed above the `rsx!`.
- **Names.** Keywords need raw identifiers (`r#type`, `r#for`), and attributes are snake_case (`aria_label`).
- **API churn.** 0.5, 0.6, 0.7 and 0.8 each renamed things. Agents and older docs produce outdated code. We hit `Key::Enter` (now `Key::Named(NamedKey::Enter)`) and winit 0.31 renames such as `with_surface_size`.

**Compiler errors.**
- Type errors in handlers and props are ordinary rustc errors and point at the right line: `Value: From<&str>` not satisfied, or "use of moved value: `submit`" pointing into the `rsx!` call where the closure was used twice.
- Errors in `rsx!` syntax point at the macro and are reasonable.
- A wrong attribute name is a compile error.
- **A wrong CSS property or value is silent.** It is just a string, and Stylo drops what it does not understand.

### Is `rsx!` with CSS "UI in code"?

**The structure, data flow and logic are code.** `rsx!` is a Rust macro, checked by rustc, with Rust expressions, `if`, `for` and `match` inline, typed props and typed events. It is as much "UI in code" as JSX is: not a separate language, and no template files. Element names are HTML's (`div`, `button`, `input`), which a React developer knows.

**Styling is CSS, which is a separate language.** In this spike it lives in `style.css`, included with `include_str!`. It is not type-checked; a typo is silently ignored at run time. The benefit is that it is real CSS: everything from flexbox to transitions is standard, documented, and known to every web developer and every coding agent.

**Ways to avoid CSS strings:**
1. Inline style attributes in `rsx!`. Dioxus accepts CSS properties as attributes (`div { border_radius: "24px", display: "flex" }`); the property names are checked by the macro, the values are still strings.
2. Class-name constants or a small typed style module (`style::CARD`) in Rust: names are checked, contents are not.
3. A typed style builder emitting style strings (`Style::new().radius(px(24)).shadow(...)`): fully typed, but nothing like it exists today for Dioxus Native; it would be ours to write.
4. Utility CSS (Tailwind) generated into a stylesheet at build time: Dioxus's CLI supports this on web, and the output is plain CSS that Blitz can load. Not tried here.

**Recommendation if we adopt it:**
- a design-token stylesheet shipped by the kit;
- component-level styles as class constants;
- inline property attributes for one-off layout.

Stylo is a full CSS engine, so we would not be fighting it.

### Productivity

**A React developer** would be productive within days: the concepts carry over one-to-one, and a database screen like `tasks.rs` is 300 lines with no state plumbing. What slows them down is Rust itself (ownership in closures, the `clone()` dance), not Dioxus.

**An AI coding agent** writes Dioxus well when given the version in use. Its knowledge skews to older releases, so it needs the docs for the exact alpha. The HTML and CSS vocabulary is a large advantage: agents are good at CSS layout, and nothing has to be learned about a bespoke layout system.

**Build times** shape the loop more than the framework does:
- 8 to 9 s incremental debug rebuild after an app-crate change on this contended machine;
- 66 to 92 s for release;
- see hot reload below.

## Hot reload

**Setup.**
- Tool: the prebuilt `dx` 0.8.0-alpha.4 (matching our `dioxus` and `subsecond` versions, pinned by checksum in `dev/setup.sh`).
- Command: `dx serve -p demo --bin rouge-dx-demo --features hot-reload --platform linux --renderer native`.
- The demo ran on the CPU renderer, on the database-driven Tasks screen.
- In 0.8, dx enables Rust hot-patching (subsecond) by default and uses template hot reload for `rsx!` changes it can apply without compiling. Both mechanisms were therefore exercised in one session; dx's log says which one handled each save.

**Method.** `dev/hot-reload-test.py` does the following:
- edits a file and timestamps the save;
- polls the app's semantic tree (the agent socket) every 50 ms until the change is visible; for handler logic, it probes by clicking every 0.5 s, so resolution is about 0.5 s;
- checks whether component-local state survived;
- reverts the edit, which is timed too.

Raw output: `results/hot-reload-hotpatch.txt`.

**When.** Taken between 21:55 and 22:15 on 2026-12-10, load average 0.5 to 4, so a quiet machine. Four rounds: round 1 all cases, rounds 2 to 4 all but the CSS-file case.

| Edit | Mechanism (dx log) | Save to screen | Worked |
|---|---|---|---|
| 1a. Literal text in `rsx!` (heading) | template hot reload | 0.05 to 0.11 s | 8 of 8 (edits and reverts) |
| 1b. Inline `style` attribute in `rsx!` (margin) | template hot reload | 0.06 s | 8 of 8 |
| 1c. Rule in `style.css` (loaded with `include_str!`) | hot-patch, "took 6 to 11 s" | **never appeared** (240 s timeout) | 0 of 1 |
| 2. Logic in an event handler (ticking a task also selects it) | hot-patch, dx reports 0.6 to 3.8 s | 1.5 to 3.1 s | 4 of 4 |
| 3. New state in a component (a `use_signal` added to `NewTask`, shown in its button) | hot-patch | 2.0 to 4.8 s (reverts 1.4 to 3.6 s) | 4 of 4, no crash; **the component's existing state (the typed draft) did not survive** |
| Cross-crate: edit in the `livedb` library crate (`use_count`) | hot-patch | 0.9 to 2.0 s (reverts 1.1 to 2.5 s) | 4 of 4 |

**Reliability.**
- Over the session: 35 hot-patches and 29 template reloads, with no crash, no hang, and no app restart.
- The only failures were a deliberately broken edit. dx showed rustc's error (`expected an FnMut(Event<FormData>) closure, found ()`) and kept the old app running; the next good save patched normally.
- Unlike the reports from the GPUI and Xilem spikes:
  - patches took effect on screen every time;
  - edits in a workspace library crate worked;
  - adding a hook to a component did not crash.

**State survival is the weak point.**
- **After a hot-patch, component-local state is reset.**
  - In `Basics`, the counter was at 2; after a hot-patch it was back to 0 (the next click showed 1 instead of 3).
  - The name field lost "Ada".
  - The new-task draft was lost.
  - The patched logic itself was live: clicks counted by 2 after the patch.
- **After a template reload, it depends where the edit is.**
  - The edited component kept its own state: the counter survived two edits to `Basics`' markup.
  - But `NewTask`'s draft was reset by template edits to its parent (`TasksScreen`) and to a sibling component in the same file (`TaskDetail`).
- **State in SQLite survived every reload**, because it is not in components at all: the open tab, selected task, filter, tasks, and text already saved by the debounce. With the spec 10 architecture, a reload therefore loses only text being typed at that moment and purely transient UI state. In an app that keeps state in signals, every logic edit would reset the screen.

**CSS edits.** Our CSS is a Rust string (`include_str!`), so editing it is a Rust change.
- dx hot-patched it but the screen did not change. The likely cause is either the `<style>` element's text change not being re-parsed by Blitz, or the patch not reaching the constant; this was not isolated.
- What works today: inline `style` attributes, which hot reload in 60 ms. Anything in the stylesheet needs a restart (`r` in dx).
- dx's designed path is a stylesheet asset (`asset!` with `document::Stylesheet`), which dx reloads as an asset. It was not tried: our vendored dioxus-native drops the networking feature that loads such assets.

**Other limits.**
- dx's first build is a cold build: its `desktop-dev` profile with hot-patch link flags does not reuse a normal debug build. It took **2,981 s at `-j 6` with load around 25**, once per checkout and profile.
- Template-only mode (`--hot-patch false`) was not run separately. In that mode a Rust change means a rebuild and restart: about 8 to 9 s of incremental debug build (measured with cargo), plus start-up. That figure is an estimate, not a dx measurement.
- Hot reload needs the `hot-reload` feature, debug builds only.

**For the decision.** This is the strongest pure-Rust hot reload of the three candidates:
- markup and inline-style edits in about 0.1 s;
- logic and cross-crate edits in 1 to 5 s, reliably.

Two things are below a React developer's expectation, where Fast Refresh keeps component state: state reset on patch, and stylesheet edits that do not apply.

## Measurements

Release build, aarch64 (Apple Silicon under OrbStack, 9 vCPUs, no GPU). The demo's Visual screen fills a 1920x1080 sway output: gradients, a large soft shadow, a translucent panel and a keyframe rotation.

- "Animating": the rotation runs.
- "Idle": it is stopped and nothing changes.
- Frame time is Blitz's `redraw()` (style, layout, accessibility tree, paint and present), from our `ROUGE_FRAME_LOG` instrumentation.
- CPU is process CPU over 5 s, as a percentage of one core.
- Load average during the run was about 3. Raw output: `results/step10-measurements.md`.

**CPU renderer (vello_cpu, softbuffer), with the frame-pacing fix:**

| scale | state | frames/s | avg frame | p95 frame | CPU (of one core) | RSS |
|---|---|---|---|---|---|---|
| 1 | animating | 56.6 | 5.3 ms | 7.0 ms | 123 % | 97 MB |
| 1 | idle | 0 | – | – | 0 % | 99 MB |
| 2 | animating | 57.4 | 7.6 ms | 10.6 ms | 192 % | 96 MB |
| 2 | idle | 0 | – | – | 0 % | 98 MB |

Without the pacing fix the same animation ran unthrottled: 433 fps at 2.3 ms per frame and 415 % CPU at scale 1. That also shows the CPU renderer has a lot of headroom at 1080p for this scene.

**GPU renderer on lavapipe (software Vulkan), so not representative of a real GPU:**

| scale | state | frames/s | avg frame | p95 frame | CPU (of one core) | RSS |
|---|---|---|---|---|---|---|
| 1 | animating | 58.0 | 17.3 ms | 18.8 ms | 484 % | 334 MB |
| 1 | idle | 0 | – | – | 0 % | 336 MB |
| 2 | animating | 44.6 | 22.4 ms | 26.6 ms | 590 % | 334 MB |
| 2 | idle | 0 | – | – | 0 % | 336 MB |

These are without frame pacing on the GPU path. When pacing was applied to both paths, the GPU path halved (31 and 21 fps), because the Vulkan swapchain already waits for the compositor. The fix is therefore gated to the CPU path. On lavapipe the "GPU" path costs four to five cores; real-GPU numbers could not be measured. The extra memory is mostly lavapipe and wgpu.

**Binaries and builds:**

| | |
|---|---|
| Demo binary, release, stripped, thin LTO | 35.1 MB (includes Stylo, wgpu, both Vello renderers, ICU data, bundled SQLite) |
| Panel binary (Blitz plus vello_cpu, no wgpu, no Dioxus) | 17.4 MB |
| Clean release build, demo and panel, `-j 3` | 2,335 s (39 min), build peak RSS 2.1 GB |
| Clean debug build, `-j 3`, under heavy contention (load 30 to 95) | about 4,900 s; not repeated on a quiet machine |
| Incremental debug, app crate (`tasks.rs`) touched | 8.3 s |
| Incremental debug, `livedb` touched | 9.0 s |
| Incremental release, app crate touched | 92 s (thin LTO dominates) |
| Incremental release, vendored `blitz-shell` changed | 66 s |
| Release build of demo, panel and the new minimal app after vendored changes, `-j 6`, load 6 to 18 | 642 s |
| `dx serve` first build (its own `desktop-dev` profile with hot-patch flags), `-j 6`, load about 25 | 2,981 s |
| Minimal app binary (one `div`) | 32.4 MB |

All build times are upper bounds: the machine was shared with other agents' builds, and builds ran with 3 jobs on 9 cores.

## Is this a web renderer, and what does that cost

**Short answer: no browser, but a browser's style system.**
- Dioxus Native does not embed a browser or a webview, and it runs no JavaScript.
- It does use the CSS engine of a browser (Firefox's Stylo) over a DOM-shaped tree.
- What that costs:
  - about 1 ms of style and layout per animated frame, and a third of a millisecond after a one-row change;
  - several megabytes of binary;
  - an estimated 10 to 15 MB of memory per process over a plain widget tree.
- What makes the process heavy today is mostly not the web model: about 30 MB of malloc arenas, and full repaints with no damage tracking. Both can be fixed.

### What Blitz is and is not

**From browser engines (Servo and Firefox):**
- **Stylo**: Firefox's CSS engine, developed in Servo. It parses stylesheets, matches selectors, runs the cascade, and computes values for every element, incrementally (only dirty subtrees are restyled).
- Its supporting crates: `selectors`, `cssparser`, `servo_arc`, `string_cache`, `to_shmem`.
- Servo's HTML and XML parsers (`html5ever`, `xml5ever`). Dioxus does not need them for `rsx!`; they come in through `blitz-html`, for parsing HTML strings.

**Not from a browser:**
- **Taffy** for layout: block, flexbox and grid, an independent Rust implementation. It is not Servo's or Firefox's layout engine.
- **Parley** for text.
- **Vello** and **vello_cpu** for painting: the same renderers Xilem uses.
- **AccessKit** for accessibility.
- **winit** for windows.

**Absent:**
- no JavaScript engine (`js-sys` in the lock file is only the WebAssembly binding and is not compiled on Linux);
- no webview;
- no network stack (no `hyper`, no `reqwest`); `tokio` comes in only through Dioxus's local asset resolver;
- no WebRender, no multi-process model, no compositor of its own.

**What an app pays for.** Every element in `rsx!` becomes a DOM node with attributes and Stylo style data. A change goes through four stages:
- Dioxus diffs its virtual DOM, a second tree, and emits mutations to the Blitz DOM;
- Stylo restyles the affected elements (selector matching and cascade);
- Taffy re-lays out the dirty part of the tree;
- Parley re-shapes any changed text.

A widget toolkit such as Masonry skips the selector and cascade stage and the second tree: style is set directly on widgets.

### Measured cost

**Conditions.**
- Release builds on aarch64, CPU renderer (vello_cpu with its default worker pool), sway headless at **1920x1080, scale 1**.
- Taken on 2026-12-10 between 22:40 and 23:10, with the machine busy with unrelated work. **The load average is given with each figure; timings are indicative only.**
- Memory, binary size and thread counts are not sensitive to load.
- Raw output: `results/cost-of-the-web-model.md`. Scripts: `dev/cost.py`, `dev/size-by-crate.py`.
- The "minimal" app (`crates/minimal`) is one styled `div` saying "Hello": the fixed cost of the stack.

**Start to first presented frame** (load about 18; 7 warm runs after one first run):

| app | first run after build | median of 7 | min |
|---|---|---|---|
| minimal (one div) | 1.81 s | 253 ms | 122 ms |
| demo, Tasks screen (SQLite open, 8 tasks) | 1.37 s | 136 ms | 103 ms |

The demo beating the one-div app shows how noisy this was. The "first run" includes paging in a 32 to 35 MB binary.

**Memory, idle after the first frame, one instance, fullscreen 1920x1080 window** (load 14 to 17):

| app | RSS | PSS | peak |
|---|---|---|---|
| minimal (one div) | 83 to 86 MB | 81 to 84 MB | 86 MB |
| demo, Tasks screen | 96 to 98 MB | 93 to 95 MB | 98 MB |
| demo, Visual screen | 96 MB | 93 MB | 97 MB |
| minimal, GPU renderer on lavapipe (software Vulkan; not representative) | 317 MB | 315 MB | – |

**Where the minimal app's 82 MB (PSS) goes:**

| part | MB |
|---|---|
| heap and anonymous memory | 43 |
| binary pages in use (code and read-only data) | 20 |
| window buffers (two 1920x1080 32-bit buffers shared with the compositor) | 16 |
| shared libraries | 2.5 |
| fonts, other | 1 |

**The heap is mostly malloc overhead, not data.**
- The process has 17 threads, mostly vello_cpu's worker pool, and glibc gives threads their own malloc arenas.
- With `MALLOC_ARENA_MAX=1`, the anonymous memory of the minimal app drops from 45 to 12 to 15 MB and its RSS to **53 to 56 MB**.
- The demo drops to **64 to 67 MB** (peak 67 MB on the Visual screen, 64 MB on Tasks).
- That roughly 30 MB is a configuration fix: an arena cap, another allocator, or a single-threaded renderer. It is not the web model.

**Second and third instances** (load about 17):
- Each extra minimal instance adds 41 to 42 MB of PSS; each extra demo, 45 to 53 MB.
- Binary pages are shared between instances; heap, arenas and window buffers are not.
- With several instances, sway tiles the windows, so each one is smaller than 1920x1080 and its buffers are too.

**Binary size, stripped, thin LTO:**

| binary | size |
|---|---|
| minimal (Dioxus, Blitz, both renderers, AccessKit) | 32.4 MB |
| demo (adds SQLite and the app) | 35.2 MB |
| panel (Blitz and vello_cpu only: no Dioxus, no wgpu, no AccessKit) | 17.4 MB |

By symbol size in an unstripped, non-LTO build of the demo (approximate):

| part | share |
|---|---|
| Stylo and its Servo crates | about 14 % (7.4 MB of 54 MB of symbols) |
| winit, Wayland and X11 support | 11 % (X11 alone about 2 MB) |
| wgpu and naga | 10 % |
| AccessKit and its D-Bus stack | 7 % |
| text: Parley, font parsing, shaping, ICU data | 6 % |
| image and SVG decoding | 5 % |
| Dioxus | 3 % |
| Blitz itself | 2 % |
| Taffy | 1 % |
| HTML parsers | under 1 % |
| unattributed (mostly constant data tables and C code such as SQLite) | about a third |

In the stripped release binary that suggests about 4 to 6 MB for Stylo and its data.

**Per frame, CPU renderer, 1920x1080:**

| scenario | load | frames/s | avg frame | of which style + layout | accessibility tree | paint + present | CPU |
|---|---|---|---|---|---|---|---|
| Visual screen, animation | 3 (step 10) | 56.6 | 5.3 ms | – | – | – | 123 % |
| Visual screen, animation | 9 | 30.8 | 30.4 ms | 1.0 ms | 0.0 ms | 29.4 ms | 170 % |
| 10,000-row list, continuous wheel scrolling | 9 | 17.6 | 10.2 ms | 0.4 ms | 1.2 ms | 8.6 ms | 22 % |
| any screen, idle | – | 0 | – | – | – | – | 0 % |

A run pinned to one core (`taskset -c 0`, load 8) gave 46 ms per animated frame and no scroll frames at all. Core 0 was busy with other work, so that run is not usable.

**After a one-row change** (bump a visible row of the 10,000-row list; load 16; median of 9):

| style + layout | accessibility tree | paint + present | whole frame |
|---|---|---|---|
| 0.33 ms | 0.65 ms | 13.2 ms | 14.2 ms |

Restyle and relayout are a small fraction of the frame. Painting the whole window again dominates, because Blitz has no damage tracking.

### Against the Xilem and Masonry reference

The reference, on the same machine type with vello_cpu single-threaded at 1920x1080: 43 MB peak memory, a 20 MB stripped binary, 10.3 ms per animated frame, zero idle CPU.

- **Memory: 86 MB peak by default, 56 MB with the malloc arena cap (minimal app); 64 to 67 MB for the demo.**
  - Most of the gap at the default is threads and their arenas (17 threads against a single-threaded renderer).
  - With that removed, about 13 MB remains for the one-div app. Our estimate of what it is made of:
    - Stylo's user-agent stylesheet and style data;
    - Dioxus's virtual DOM;
    - more binary resident;
    - ICU and font data.
  - Both pay the same 16 MB of window buffers.
  - **The HTML/CSS model's own memory cost looks like 10 to 15 MB per process.** That is real, but not a multiple.
- **Binary: 32 MB against 20 MB.**
  - Stylo accounts for about 4 to 6 MB.
  - The rest of the difference is Dioxus, AccessKit's D-Bus stack, X11 support and image decoders, some of which Xilem may also carry.
- **Frame time: same renderer, so similar paint cost.** Style and layout add about 1 ms to an animated frame and 0.3 ms to a one-row change.
  - Our only clean animation number is multithreaded: 5.3 ms at 123 % CPU, about 6.5 ms of CPU time per frame.
  - A clean single-threaded number could not be taken here.
  - The scenes also differ: ours is a full-window gradient and shadow scene.
- **Idle: identical**, zero frames and zero CPU.
- **Start-up:** there is no reference figure. Ours was 100 to 250 ms warm, under heavy load. Stylo's user-agent stylesheet parse and font enumeration are the likely fixed costs; we did not profile them.

### Can the web-model overhead be trimmed?

**Cheap:**
- Cap malloc arenas, or use another allocator, or fewer renderer threads: about -30 MB.
- Turn off winit's X11 backend: about -2 MB of binary.
- Turn off image formats and SVG we do not need, and `blitz-html` when no HTML strings are parsed: a few MB.
- For a CPU-only shell component, leave out wgpu: the panel is 17 MB.

**Medium: damage tracking in blitz-paint and anyrender, so a clock tick repaints a clock, not the window.** This is the biggest runtime win, and it is not specific to the web model.

**Expensive: a smaller style system.**
- Stylo cannot be meaningfully slimmed without forking it: its property set and static preferences are compiled in.
- Replacing it with a smaller CSS engine that supports only the subset we use would mean rewriting Blitz's style layer (months), and giving up the correctness that is the point of using Stylo.
- Dropping CSS for typed styles would turn Blitz into a widget toolkit: at that point, use one.

**Overall.** The web model's runtime cost per frame is small. Its fixed costs are a few MB of binary and an estimated 10 to 15 MB of memory per process, plus Dioxus's second tree. For a desktop with many small processes (panels, applets, twenty apps), that per-process overhead adds up and is the honest price of the model. The remaining gap to Xilem is configuration (malloc arenas, threads) and missing optimisation (damage tracking), not architecture.

## Bugs and gaps hit

Times are approximate.

| Problem | Where | Cost | Status |
|---|---|---|---|
| Renderer chosen only at compile time (cargo feature) | dioxus-native | 2 h | Worked around: vendored, run-time enum (`dioxus_renderer.rs`) |
| AT-SPI thread panics (`index out of range`, accesskit_consumer `text.rs:1696`) as soon as a client reads text: text runs lack `character_lengths` | blitz-shell accessibility | 1.5 h | Fixed in vendor (about 25 lines); needs upstreaming |
| AccessKit action requests (`Click`, `Focus`, `SetValue`) not handled (TODO upstream) | blitz-shell | 2 h with the agent server | Fixed in vendor |
| Text-field contents not in the accessibility tree | blitz-shell / blitz-dom | 30 min | Open; needs upstream (build text runs from the Parley editor) |
| IME enabled with empty capabilities, so no cursor rectangle and candidates not shown | blitz-shell `lib.rs` | 1 h | Fixed in vendor |
| IME cursor rectangle is the whole field, y about 190 px off | blitz-shell / blitz-dom | 30 min | Open; upstream |
| No surrounding text or content type sent to the IME | blitz-shell | – | Open; upstream |
| CPU path not frame-paced: animations render unthrottled (433 fps, 4 cores) | blitz-shell `window.rs` | 45 min | Fixed in vendor, gated to softbuffer |
| No damage tracking; every frame a full repaint | blitz-paint / anyrender | – | Open; upstream design work |
| `textarea` ignores `value` on first mount | blitz-dom `create_text_editor` | 30 min | Worked around in our code (text child); one-line upstream fix |
| Border right and bottom edges dropped at 1.5x scale | blitz-paint | 30 min | Open; upstream |
| `backdrop-filter` not painted | blitz-paint, anyrender, Vello | 20 min | Open; upstream, substantial |
| Korean open syllables decomposed | Parley / fontique | 30 min | Open; upstream |
| `dir=rtl` input aligned left; mixed-script field text sits low | blitz-dom / Parley | 20 min | Open; upstream |
| No dictionary line breaking (CJK, Thai) | Parley's ICU4X data | 10 min | Open; likely a feature or data flag |
| No scrollbars | dioxus-native feature set | 10 min | Open; feature exists in Blitz, not enabled |
| Kept rows laid out at min-content width once, not reproduced | blitz-dom / Taffy (suspected) | 1.5 h | Unresolved; a risk |
| GPU renderer panics with no GPU instead of erroring | anyrender_vello_gpu | 15 min | Open; we need a fallback |
| No layer-shell in winit | winit | half a day | Worked around: custom SCTK host (`crates/panel`) without keyboard, IME, accessibility or GPU |
| Hot-patching resets component-local state; template reload resets child components' state | Dioxus (subsecond, devtools) | 1 h | Open; upstream. Mitigated by keeping state in SQLite |
| Editing a stylesheet loaded with `include_str!` hot-patches but has no visible effect | Dioxus or Blitz | 30 min | Open; use inline styles, or the asset route (not tried) |
| 17 threads with glibc arenas: about 30 MB of resident memory is malloc overhead | vello_cpu threads plus glibc | 30 min | Not fixed; `MALLOC_ARENA_MAX`, another allocator or fewer threads |
| Headless testing: one-shot `wtype`/`wlrctl` lose events as sway's seat capabilities flicker | test harness, not Blitz | 3 h | Worked around: persistent virtual pointer (`crates/vinput`) and a long-lived `wtype` |

In total, about a day and a half went into the framework's bugs, and half a day into the test harness.

## Upstream: activity, staffing, licence

Checked December 2026.

**Releases:**
- Dioxus stable is 0.7.10; 0.8 is at alpha.4.
- Blitz is at 0.3.0-beta.7. Its README says it is beta with "many bugs".
- Blitz is released as crates and is pinned here to a git revision of 2026-12-10.

**Activity and staffing:**
- Blitz has about 4,600 stars and about 570 open issues.
- Commits by author: Nico Burns about 2,150, Jonathan Kelley (Dioxus's founder) about 60, everyone else 19 or fewer.
- Blitz is actively developed (commits most days) but effectively by one person, employed by Dioxus Labs.
- Dioxus itself has a broader team and community.
- **Bus factor for the native renderer: one.**

**Shared foundations.** Taffy, Parley, Vello, AccessKit and winit are shared with the Linebender ecosystem and other projects, so a large part of the stack has wider staffing than Blitz itself.

**Licence:**
- Dioxus, Blitz, Taffy, Parley, Vello, AccessKit and winit are MIT or Apache-2.0.
- **Stylo, Servo's CSS engine, is MPL-2.0.** That is file-level copyleft: using it unmodified as a crate places no obligation on our code, but modified Stylo files must be published. It is outside the brief's "MIT/Apache/BSD-style only" rule. Owner question.

**API stability.**
- There is none yet. Each Dioxus minor version renamed APIs, and Blitz's are beta.
- The application layer (dioxus-native) had to be vendored to select the renderer at run time, wire accessibility actions and fix IME. We would carry a fork until changes are upstreamed.

**Docs and components:**
- Dioxus's docs are good for the web and desktop-webview targets; native-renderer docs are thin, and the source is the reference.
- There is no component library built for the native renderer. We used plain HTML elements plus our CSS.
- Dioxus's own component primitives were not tried on Blitz.

## Blitz as the host for React in TypeScript

**The question:** could an ordinary Node.js or Bun process run real React, load the Rust UI framework as a native module, and drive the native tree through a custom React renderer? This is an assessment from reading Blitz's source and building this spike; nothing was prototyped.

**The DOM is already the right shape.** Blitz's `DocumentMutator` operations map one-to-one onto a React host config:
- `create_element` and `create_text_node`;
- `set_node_text`;
- `set_attribute` and `clear_attribute`;
- `set_style_property` and `remove_style_property`;
- `append_children` and `insert_nodes_before`, which also covers moves;
- `remove_node` and `remove_and_drop_node`;
- `replace_node_with`, `deep_clone_node` and `set_inner_html`.

`NodeId` is a `u64` that round-trips through JS. Dioxus itself drives Blitz this way, through `dioxus-native-dom`. A React reconciler would take the VirtualDom's place: there is no double diffing, and React's commit phase becomes a batch of these calls. Upstream already has a Preact TodoMVC running on Blitz with the Boa JS engine (`blitz-vibey-script`), and notes listing the DOM APIs react-dom needs.

**Two ways to do it:**
1. A custom reconciler: `react-reconciler`, with a host config that records mutations and sends one batch per commit over N-API. This is how React Native works.
2. Real `react-dom` against a DOM shim in Rust. It brings the whole react-dom event system and a long tail of DOM APIs to emulate.

The first is much smaller and more predictable.

**Threads and loops.**
- Blitz's `BaseDocument` is single-threaded but not bound to the main thread, and winit's Wayland and X11 backends allow an event loop on any thread. `crates/panel` shows Blitz running under a loop that is not winit's.
- The natural design: the Rust UI thread owns the document, layout and paint; JS runs on Node's main thread; each React commit becomes one mutation batch over a channel. This is React Native's "new architecture" split.

**What stays smooth on the Rust side, even while JS is busy:**
- CSS transitions and keyframe animations;
- scrolling, hover and focus styles;
- text editing: caret, selection, IME preedit in Parley;
- layout.

**What stalls with JS:**
- controlled inputs, where every keystroke round-trips to JS;
- scroll-driven virtualisation;
- JS-driven animation.

**Events.**
- Implement Blitz's `EventHandler` to forward DOM events (with the target `NodeId`) to JS.
- The hard part is that React expects synchronous `preventDefault` and `stopPropagation`. The options:
  - block the UI thread briefly waiting for JS;
  - declare default-prevention up front (React Native's approach);
  - defer default actions until JS answers.

**Accessibility** comes from semantic HTML and ARIA in the tree, which React components already produce. Author ids are the `id` attribute, and actions are executed on the Rust side, as in this spike. Nothing crosses to JS except the resulting events.

**How complete the CSS is.**
- Verified working here: flexbox (grid is supported by Taffy but not used in this demo), gradients, `box-shadow`, `border-radius`, 2D transforms, transitions and keyframe animations.
- Verified not working: `backdrop-filter` on both renderers.
- Unverified, partial or missing per Blitz's status page: `filter`, `clip-path`, masks, `text-shadow`.
- Missing per the status page: 3D transforms, `position: sticky`, container queries.
- Seen here: `direction` handled at block level only, with RTL inputs misaligned.

Libraries that assume a browser (measuring with `getBoundingClientRect` during render, `ResizeObserver`, portals into `document.body`, CSS-in-JS injecting `<style>` at run time) need shims.

**What would be awkward:**
- cancellable events across threads;
- controlled inputs;
- synchronous layout reads from refs, which need a blocking call into the UI thread;
- browser-assuming libraries;
- string conversion costs at the boundary;
- beta APIs that we would vendor.

**Verdict.** Blitz is a better fit for a React-in-TypeScript host than a widget toolkit would be, because its model is the DOM. React needs a host config, not an adapter to a foreign widget model. The hard parts are event semantics across threads and synchronous layout reads. A minimal host (reconciler, N-API module, event forwarding, no synchronous measurement) looks like a few weeks of work.

## Verdict per requirement

1. **React-like developer experience: meets it, the closest of any Rust option we know.**
   - Components, hooks with React's rules, keyed lists, context, scoped async; reactivity finer than React's, with no dependency arrays.
   - UI structure is Rust code through `rsx!`.
   - Styling is CSS: a separate, untyped language, but a standard one that agents and web developers know. Typed alternatives would be ours to build.
   - The main friction is Rust's closure ownership.
   - Hot reload:
     - about 0.1 s for markup and inline styles;
     - 1 to 5 s for logic, cross-crate included;
     - local state is lost on a patch, and stylesheet edits need a restart.
   - **Risk:** API churn between versions.
2. **SQLite drives the UI with no state layer: meets it.**
   - About 950 lines of our own, following spec 10.
   - Per-table query invalidation and per-row re-rendering; synchronous reads; external writers detected in about 50 ms.
   - Dioxus's signals and identity-based prop skipping made it natural.
3. **Text and internationalisation: partly meets it.**
   - Most scripts, bidi editing, emoji and fallback work.
   - Korean is broken, CJK and Thai line breaking is weak, RTL inputs are misaligned, and IME candidate placement is wrong.
   - All of these are fixable, in Parley or Blitz, upstream.
4. **Accessibility: meets it for agents, partly for people.**
   - The agent tree with author ids and direct actions works.
   - AT-SPI works after our crash fix and action wiring, but text contents are not exposed and Orca was not tested.
5. **GPU-first with a CPU fallback: meets it with caveats.**
   - Both renderers draw the same app correctly.
   - The CPU renderer is fast: 57 fps paced at 1080p with headroom. It runs with no devices in a container.
   - Run-time selection needed vendoring; there is no automatic fallback (the GPU path panics without a GPU); there is no damage tracking.
   - Real-GPU performance was not measured.
6. **Modern look: partly meets it.**
   - Rounded corners, large soft shadows, gradients, translucency, and transitions and animations at 60 fps all work.
   - **Blur (`backdrop-filter`) does not.** It is the most visible gap for a shell and needs upstream work in the renderers.
7. **Layer shell: does not meet it out of the box.**
   - winit has no layer-shell support; a custom SCTK host works for rendering and pointer input.
   - Making it a full host (keyboard, IME, accessibility, GPU, Dioxus components) is weeks of work that we would own.
8. **Usable as a library: weak today.**
   - Beta or alpha with no stability promise; vendored patches.
   - One maintainer for Blitz.
   - Native-specific docs are thin and there is no native component set.
   - Stylo is MPL-2.0.
   - Adopting it means contributing upstream heavily, and probably funding or co-maintaining Blitz.

**The owner's added performance requirement** (start-up, memory, run-time): **behind a plain widget toolkit, but not by a multiple.**
- Per-frame run-time is dominated by painting, with the same renderer as Xilem; style and layout add 0.3 to 1 ms.
- Memory is 83 to 98 MB per process at 1080p. Removable configuration overhead brings it to 56 to 67 MB, against Xilem's 43 MB. The rest, roughly 10 to 15 MB per process, is the price of the HTML/CSS model and Dioxus's virtual DOM.
- Binary: 32 to 35 MB against 20 MB.
- Start-up was 100 to 250 ms warm under heavy load; it still needs a quiet measurement.

**Main risks:**
- the bus factor of Blitz;
- the Stylo licence;
- the blur and damage-tracking work in the renderer;
- owning a layer-shell host;
- API churn until Dioxus and Blitz reach 1.0.
