# GPUI kit spike

One of three spikes testing a UI framework for the desktop shell and first-party apps against the
same demo. This one uses **GPUI 0.3.0** (crates.io, released 2026-12-09, Apache-2.0), the
framework from the Zed editor, on Linux/Wayland with software rendering only.

Everything here was built and run in an aarch64 Fedora 44 Linux machine with **no GPU**. GPUI drew
through Mesa's lavapipe (software Vulkan), and also through llvmpipe (software GL) in step 9.
**Real-GPU performance could not be measured.** The machine was shared with other builds and was
heavily overloaded throughout (load average 25 to 90 on 9 cores, memory exhausted and swapping), so
every timing below is an upper bound.

## Contents

- [Set up and run](#set-up-and-run)
- [Results by step](#results-by-step)
- [Step details](#step-details)
- [The data layer (step 3)](#the-data-layer-step-3)
- [Developer experience (step 4)](#developer-experience-step-4)
- [Hot reload](#hot-reload)
- [Measurements (step 10)](#measurements-step-10)
- [Gaps](#gaps)
- [Why Olo dropped GPUI](#why-olo-dropped-gpui)
- [How tied GPUI is to Zed](#how-tied-gpui-is-to-zed)
- [GPUI as a host for a TypeScript/React reconciler](#gpui-as-a-host-for-a-typescriptreact-reconciler)
- [Verdict against the eight requirements](#verdict-against-the-eight-requirements)

## Set up and run

On a Fedora 44 machine (aarch64 or x86_64), as a user with sudo:

```sh
dev/setup.sh                       # packages, rustup, the pinned toolchain, an emoji font, dx
. dev/env.sh && cargo build --bins # the one build command (debug); add --release for step 10
```

Running headless, as the spike did:

```sh
dev/session.sh start 1280x800 1    # headless sway (pixman) with its own session D-Bus
. dev/env.sh                       # exports WAYLAND_DISPLAY, SWAYSOCK, the bus, CARGO_TARGET_DIR
dev/input.sh start                 # a virtual pointer and keyboard (the headless seat has none)
$CARGO_TARGET_DIR/debug/demo &     # the demo (tabs: Basics, Tasks, Text, Visuals)
$CARGO_TARGET_DIR/debug/panel &    # the layer-shell panel
grim shot.png                      # screenshot
```

What is pinned:
- the toolchain, in `rust-toolchain.toml` (1.100.0);
- every crate, in `Cargo.lock` (`gpui = "=0.3.0"`, no git dependencies);
- the container base image, by digest;
- the emoji font, by tag and SHA-256.

Fedora packages are not pinned; `dev/setup.sh` lists them.

### Binaries

| Binary | What it is |
|---|---|
| `hello` | Step 1: a window showing its scale factor, plus a click counter. |
| `demo` | Steps 2–6, 8 and 10. Environment variables: `SPIKE_TAB`, `SPIKE_SEED=n` (rows to seed), `SPIKE_DB`, `SPIKE_BENCH=1` (prints fps and CPU every 2 s), `SPIKE_ANIMATE=1`, `SPIKE_TRACE=1`. |
| `panel` | Step 7: a layer-shell dock along the bottom edge. |
| `vinput` | Test tool: a persistent `zwlr_virtual_pointer_v1` plus `zwp_virtual_keyboard_v1`, driven by `dev/input.sh`. |

### Scripts in `dev/`

| Script | What it does |
|---|---|
| `step1.sh` | Runs the step 1 checks. |
| `step3.sh` | Runs the step 3 checks. |
| `step3-10k.sh` | Runs the 10,000-row test. |
| `step6-bidi.sh` | Runs the bidirectional editing test. |
| `step6-ime.sh` | Runs the input method test. |
| `step10.sh` | Runs the measurements. |
| `hotreload.sh` | Applies one hot-reload edit and times it. |
| `container/run.sh` | Runs a binary in the rootless container (step 9). |
| `container/Containerfile` | The container's runtime image (step 9). |
| `session.sh` | Starts and stops the headless sway session. |
| `input.sh` | Drives the virtual pointer and keyboard. |
| `env.sh` | Sets up the environment for builds and runs. |
| `shot.sh` | Waits until a window has drawn, then takes a screenshot. |
| `a11yctl.py` | The accessibility and agent command-line tool (step 5). |

`results/step6-text.png` is the Text tab with Fedora's COLRv1 emoji font, where emoji are blank.
`results/step6-text-cbdt-emoji.png` is the same tab with the CBDT font.

### Source in `src/`

| File | What it is |
|---|---|
| `livedb.rs` | The reactive SQLite layer. |
| `tasks.rs` | The task list screen. |
| `kit/` | The button and text field written for this spike. |
| `agent.rs` | The in-app agent endpoint. |

## Results by step

| # | Step | Status | Evidence |
|---|---|---|---|
| 1 | Wayland window, software rendering, input, fractional scale | **Works** | `results/step1-window-scale1.png`, `results/step1-window-scale1.5.png`, `results/step1-window-scale2.png`; `dev/step1.sh` output below |
| 2 | Basic demo: label, button, list, text fields | **Works with caveats**: GPUI has no button or text field widget, so both were written here | `results/step2-basics.png`, `results/step2-basics-interacted.png`, `results/step2-basics-scrolled.png` |
| 3 | SQLite-driven task list, reactive queries, external writes, 10,000 rows | **Works** | `results/step3-tasks*.png`, `results/step3-10k-scrolled.png`; counters below |
| 4 | Developer experience | Written up below | — |
| 5 | Semantic tree with stable ids, agent actions; AT-SPI for people | **Works with caveats**: buttons, tabs, check boxes and list items are fine; text content (field values, static text) does not reach AT-SPI, and there is no public action API, so this repo has its own endpoint | `results/step5-*.json`, `results/step5-after-agent-actions.png` |
| 6 | Text and internationalisation, IME | **Works with caveats**: shaping, bidi display, CJK, Indic, Thai and emoji (with a CBDT font) display correctly; caret and selection inside right-to-left text are wrong; Thai has no word-break dictionary; the input method works | `results/step6-text.png`, `results/step6-emoji-crop.png`, `results/step6-bidi-sequence.png`, `results/step6-ime.png`, `results/step6-ime-ltr.png` |
| 7 | Layer-shell panel | **Works** | `results/step7-panel.png`, `results/step7-panel-clicked.png` |
| 8 | Rounded corners, soft shadow, blur, 60 fps animation | **Works with caveats**: rounded corners, large soft shadows, gradients and animation work; there is no in-window backdrop blur; the animation is 20–25 fps on lavapipe | `results/step8-visuals.png`, `results/step10-scale*-animate.png` |
| 9 | Software Vulkan and GL fallback; rootless container with no devices | **Works** | `results/step9-gl-llvmpipe*.png`, `results/step9-container.png`, `results/step9-container-devices.txt` |
| 10 | Measurements | **Done**: idle is free; animation runs at 20–25 fps at scale 1 and 7–9 fps at scale 2 on lavapipe | `results/step10-measurements.txt`, `results/step10-*.png` |
| — | Hot reload | **Works with caveats**: render and handler edits in the binary crate patch in 7–20 s and keep state; edits in library crates do not patch; a struct change crashes the app (rebuild and restart about 13 s) | `results/hotreload-*.png` |

## Step details

### Step 1: window, input, scale

GPUI 0.3.0's Linux backend (`gpui_platform` with the `wayland` feature) renders through wgpu 31.
It enumerates adapters, ranks software adapters last, and picks the first that passes a
configuration test. Here it chose `llvmpipe (Vulkan)`, which is lavapipe; with Vulkan hidden it
chose `llvmpipe (Gl)` (step 9).

`dev/step1.sh` output, from the `hello` binary:

```
renders after start: 6
renders after 5 s idle: 6
renders after pointer moved onto button (hover): 6
render #10: scale=1 clicks=2
render #12: scale=1.5 clicks=2
render #14: scale=2 clicks=2
```

- **Redraws only on change: yes, at the level of view renders.** No renders happen while idle, and
  hover styles repaint without re-running `render`.
- **Not at the level of pixels.** Every frame that is drawn repaints and presents the whole
  window, with no damage regions; see [Gaps](#gaps).
- **Fractional scale.** Setting the output scale to 1.5 and to 2 (`swaymsg output … scale`)
  re-renders at the new scale (wp_fractional_scale_v1), with crisp text in the screenshots.
- **Pointer and keyboard input.** The pointer clicks and keyboard input above came through a real
  Wayland seat. A headless sway seat has no devices, so `vinput` creates a virtual pointer and
  keyboard. `wlrctl` and `swaymsg seat … cursor` clicks never reached the app.

### Step 2: basic demo

`results/step2-basics-interacted.png` shows the following, all done through the virtual pointer
and keyboard:
- three clicks on the counter;
- a name typed into the single-line field, which the heading echoes live;
- a multi-line note that wraps;
- the list scrolled by mouse wheel.

What GPUI 0.3.0 provides as elements:
- `div`, `text`, `img` and `svg`;
- `canvas`, `anchored` and `deferred`;
- `list` and `uniform_list`, both virtualised;
- `surface`;
- the `with_animation` wrapper.

**It has no widgets**: no button, text field, check box, menu or scroll bar widget.

- **Button.** `src/kit/mod.rs` is about 40 lines: a styled `div` with a role, an id and a click
  handler.
- **Text field.** `src/kit/text_field.rs` is about 630 lines, adapted from GPUI's
  `examples/input.rs` (Apache-2.0). Additions:
  - multi-line wrapping;
  - up and down navigation;
  - debounced saves;
  - accessibility (role, value, SetValue).
- **Component libraries.** The community component library, Longbridge's `gpui-component` 0.13,
  was not usable: it depends on `gpui-pre` 0.3.16, a separate snapshot of Zed's tree, and its types
  do not mix with the official `gpui` 0.3.0 (see
  [How tied GPUI is to Zed](#how-tied-gpui-is-to-zed)).

### Step 5: accessibility

Two paths were built and shown end to end:

1. **For agents: our own endpoint, `src/agent.rs`.**
   - Each window serves a Unix socket at `$XDG_RUNTIME_DIR/gpui-spike-agent/demo.sock`.
   - It accepts these operations: `gpui_tree`, `list`, `click`, `set_value`, `focus` and `stats`.
   - Controls register their handlers under their author id when they render (for example
     `basics.counter`, `tasks.row.42.done`).
   - An agent action runs the same closure that the pointer click runs, on the UI thread, with no
     synthetic input.
2. **For people and agents: AT-SPI**, through GPUI's AccessKit tree and AccessKit's Unix adapter.
   - `dev/a11yctl.py tree` prints every interactive node with:
     - its role and name;
     - its author id (AT-SPI `AccessibleId`, from `.accessibility_id(..)`);
     - its states, actions and bounds.
   - `dev/a11yctl.py click ID` performs the AT-SPI `click` action, and `focus ID` calls
     `Component.GrabFocus`.

Shown end to end (`results/step5-tree-basics.json`, `results/step5-tree-after-actions.json`,
`results/step5-after-agent-actions.png`):

| What was checked | Result |
|---|---|
| Tree with ids | 28 nodes over AT-SPI, every interactive one carrying its author id. Tabs are `page tab` with `selected`; the button is `push button`; fields are `entry` with `editable`; rows are `list item`; check boxes are `check box` with `checked`. |
| Clicking `basics.counter` twice over AT-SPI | The count went from 0 to 2; the button's accessible name updated to "Clicked 2 times". |
| `set basics.name "Set by an agent"` | The field and the heading updated. This used our endpoint, because AT-SPI has no way to do it (see below). |
| Focusing `basics.notes` over AT-SPI | The field took keyboard focus (caret shown, `focused` state set). |
| Reading the tree | 2.5 to 3.8 s for 28 nodes, from Python, one D-Bus round trip per property, on the overloaded machine with a debug build. Our socket's `gpui_tree` answers in one call. |

Where it is partial (GPUI 0.3.0 with accesskit 0.24 / accesskit_unix 0.22):

- **Text content.** Text field contents are not exposed over AT-SPI. GPUI's AccessKit node has the
  value (`results/step5-gpui-debug-tree.json` shows `"value": "Set by an agent"` on `basics.name`),
  but AccessKit's Unix adapter exposes the Text interface only for nodes with text runs, which
  GPUI does not produce. A screen reader hears the field's name, not what is in it.
- **Static text.** Static text has an empty name over AT-SPI: the `Label` node shows as
  `label ""`. Upstream issue #224 in the GPUI repository (Linux static text exposes no Text
  interface) covers this.
- **Setting a value.** No AT-SPI `EditableText`, so a client cannot set a field's value; numeric
  `SetValue` only. GPUI does deliver AccessKit's `SetValue` to `on_a11y_action`, and our field
  handles it, but nothing on Linux sends it.
- **Rich text editing.** No editable-text role with value and selection (upstream #274, backlog).
- **Bounds.** Element bounds are window-relative and the frame has no extents (upstream #223).
- **Lazy tree.** The tree is built only after an AT-SPI client turns accessibility on
  (`a11yctl.py enable`), which is right for performance.
- **No in-process action API.** `handle_a11y_action` is `pub(crate)`. The public
  `window.debug_a11y_tree_json()` omits author ids and bounds, and adds element ids only in debug
  builds. That is why this repo needs its own agent endpoint and registry.

**Not tested:** a screen reader speaking (Orca is not installed; there is no audio). The findings
above are what Orca would read.

**What Zed plans.** The open issues above are in GPUI's backlog, mostly scoped to macOS first. I
found no committed Linux plan.

**What Olo did.** Olo built its agent tree separately from GPUI's element tree, which it disliked;
see [Why Olo dropped GPUI](#why-olo-dropped-gpui).

### Step 6: text and internationalisation

`results/step6-text.png` and `results/step6-text-cbdt-emoji.png`.

**Display.** All of these shape and display correctly:
- Latin with ligatures;
- Arabic joining, Hebrew, and a mixed-direction line with numbers;
- Chinese, Japanese and Korean;
- Devanagari conjuncts (क्ष) and Thai.

Text is shaped by cosmic-text and rendered by swash.

**Emoji:**
- With Fedora 44's emoji font, every emoji is blank. Fedora ships Noto Color Emoji only as COLRv1,
  and swash reads COLRv0 and CBDT but not COLRv1.
- With the CBDT build of the same font, all of these render (`results/step6-emoji-crop.png`): skin
  tones, the ZWJ family, flags, the rainbow flag and ❤️‍🔥.
- If both fonts are installed, GPUI's fallback picks the COLRv1 one and emoji stay blank.
  `dev/setup.sh` therefore removes Fedora's package and installs the CBDT font.
- This needs fixing upstream (COLRv1 in swash or in GPUI's renderer), or we ship CBDT fonts.

**Font fallback.** Greek, Cyrillic, CJK and ☃ inside a Latin run fall back correctly. Gujarati
shows boxes because no Gujarati font was installed, which is correct.

**Thai line breaking.** GPUI logs `ICU4X data error: No segmentation model for complex script:
Thai`, so Thai cannot break between words when wrapping. Lao, Khmer and Burmese would be the same.

**Bidirectional editing** (`results/step6-bidi-sequence.png`, first line
`abc אבג 123 def` in logical order):
- Display is correct: the right-to-left run and the number are reordered properly, and Hebrew
  typed at the end shapes correctly.
- **The caret and selection are wrong inside right-to-left text.**
  - Right ×4 and Right ×6 leave the caret in the same place.
  - Shift+Right ×5 highlights one rectangle spanning the whole run, not the five characters.
  - In the Arabic-first second line, the caret after typed Latin text is drawn at the wrong end.
- The cause is in GPUI, not in our field. `ShapedLine::x_for_index`
  (`gpui/src/text_system/line_layout.rs`) returns the x of the first glyph, in visual order, whose
  index is at or past the target, and the line layout carries no direction information.
- The preedit underline in the IME test is misplaced the same way.
- Fixing this needs upstream work in GPUI's line layout (direction-aware caret positions and
  selection rectangles). Zed itself does not support right-to-left editing.

**Input method** (fcitx5 5.1.23 with Pinyin, through sway's input-method-v2; the app uses
text-input-v3). Confirmed in a `WAYLAND_DEBUG` trace and in screenshots
(`results/step6-ime-ltr.png`, `results/step6-ime.png`):
- GPUI enables text-input-v3 on focus and sends `set_cursor_rectangle` as the caret moves.
- **Preedit**: displayed underlined in the field.
- **Candidate window**: placed at the caret in a left-to-right field.
- **Commit**: "你好" and then "茶匙能够" were inserted.

Caveats:
- In right-to-left text, the cursor rectangle inherits the caret bug above, so the candidate window
  is misplaced.
- GPUI never sends surrounding text and ignores `delete_surrounding_text`, which breaks input
  methods that rewrite text before the cursor (some Korean, Vietnamese and Indic setups).
- A single-character commit is turned into a key press (a Zed vim-mode hack in
  `gpui_platform_linux`).
- An input method started after the app had already focused a field was not activated until the
  field was focused again. The cause (GPUI or sway) was not established.

### Step 7: layer-shell panel

`src/bin/panel.rs` opens a `WindowKind::LayerShell` window:
- top layer;
- anchored to the left, right and bottom edges;
- 80 px exclusive zone;
- no keyboard interactivity;
- transparent background.

GPUI 0.3.0 supports this directly through the `wlr-layer-shell` protocol.
`results/step7-panel.png` shows:
- the dock along the bottom edge;
- sway shrinking the demo window to 720 px to honour the exclusive zone;
- the clock ticking.

`results/step7-panel-clicked.png` shows pointer clicks on the dock ("2 clicks").

### Step 8: visuals

`results/step8-visuals.png` shows:
- **Rounded corners**: any radius, per corner.
- **Shadow**: a 64 px blurred drop shadow under the card, via `BoxShadow`, which also has an
  `inset` field.
- **Translucency and gradients**: translucent fills and linear gradients.
- **Backdrop blur: not possible inside a window.** GPUI's only blur is window-level, asking the
  compositor through `ext-background-effect` or KDE's blur protocol. GPUI has no backdrop-filter
  element and no custom shader API, so the translucent panel is drawn without blur. Adding it
  needs a renderer change, which means upstream work or a fork.
- **Animation**: a spring-eased width animation through `with_animation` with a custom easing
  function. It is smooth in shape but **not 60 fps in software**: 20–25 fps at 1920×1080 scale 1
  and 7–9 fps at scale 2 on lavapipe, because every frame repaints the whole window (see
  [Measurements](#measurements-step-10)). `results/step10-scale2-animate.png` catches it
  mid-animation.

### Step 9: no-GPU fallback

- **lavapipe (Vulkan)**: the default here; all screenshots above use it.
- **llvmpipe (GL)**: with Vulkan hidden (`VK_DRIVER_FILES=/nonexistent.json`), GPUI logs
  `Selected GPU adapter: "llvmpipe" (Gl)`. The demo and the visuals tab render identically
  (`results/step9-gl-llvmpipe.png`, `results/step9-gl-llvmpipe-visuals.png`).
- **Rootless container**: `dev/container/run.sh` runs the debug demo in a rootless podman
  container (`results/step9-container.png`, `results/step9-container-devices.txt`). The container:
  - has `--network=none`, `--cap-drop=all` and `no-new-privileges`;
  - has no devices: `/dev` holds only the standard nodes, with no `/dri`;
  - is built from Fedora 44 pinned by digest, with only runtime libraries and Mesa
    (`dev/container/Containerfile`);
  - receives only the compositor's Wayland socket and the binary.

  GPUI picked lavapipe and drew its first window in 8 s, on the debug build with the machine
  loaded. Two fixes were needed on the way, both in this repo:
  - the agent endpoint no longer panics when it cannot create its socket;
  - crun needed `--cgroups=disabled`, because this Linux machine has no user systemd.

## The data layer (step 3)

Built to the pattern in the reactive-data spec (`specs/10-reactive-data.md`). The layer is
`src/livedb.rs`, about 500 lines including comments; the screen is `src/tasks.rs`.

| Pattern item | How it is done here |
|---|---|
| One in-process synchronous connection | A `rusqlite` connection in a GPUI `Global`, used only on the UI thread. It is opened with WAL, `foreign_keys` and `synchronous=NORMAL`. |
| Every write through one wrapper that publishes changed tables after commit | `livedb::write(cx, \|tx\| …)`. `Tx::insert`, `upsert`, `update`, `delete` and `execute` record a table as changed only when rows were affected, and `update` and `upsert` skip no-op writes (`… IS NOT excluded.col`). Returning an error rolls back and publishes nothing. After commit, `publish` re-runs every live query that depends on a changed table, all inside one read transaction. |
| Live queries that declare their tables and are shared by key | `Query::<Task>::all().filter(..).order_by(..)` names its table, and `.depends_on(t)` adds more. The key is the SQL, its parameters and its tables. One `Entity<LiveQuery<R>>` exists per key, held weakly by the registry and strongly by the components using it. |
| Refresh per table, rows interned by primary key | Each re-run maps rows through an interner keyed by `(table, primary key)`. If a row's values are unchanged, the same `Rc<Task>` comes back. If every element of the result is the same `Rc` as before, the query entity is not notified (counted as "skipped (same rows)"). |
| UI state in a table, read live | The selected task and the open tab are rows in `ui_state`, read with the same hook. Changing either is a `livedb::write`. |
| Typed text held locally, saved after a short delay | The title and notes editors are `TextField` entities keyed by the task id. Their text is local. `.debounced(300 ms, \|text\| rename(cx, id, text))` saves through the write wrapper, and a newer keystroke cancels the pending save (the `Task` is dropped). |

### The hook

```rust
pub fn use_query<R: Record>(window: &mut Window, cx: &mut App, slot: impl Into<ElementId>,
                            q: Option<Query<R>>) -> Rows<R> {
    let Some(q) = q else { return Rc::from(Vec::new()) };
    let key = q.key();
    let slot: ElementId = slot.into();
    // GPUI re-renders a cached view only when that view itself is notified; reading another
    // entity during render does not subscribe it. So the hook subscribes explicitly.
    let view = window.current_view();
    let holder = window.use_keyed_state(ElementId::NamedChild(Arc::new(slot), key.into()), cx, |_, cx| {
        let entity = live_query(cx, &q);                       // shared by key, run synchronously
        let sub = cx.observe(&entity, move |_, _, cx| App::notify(cx, view));
        Holder(entity, sub)
    });
    let entity = holder.read(cx).0.clone();
    entity.read(cx).rows.clone()
}
```

- It is built on `window.use_keyed_state`, GPUI's hook-like per-element state.
- The state lives as long as the element is rendered.
- When it is dropped, the subscription and the strong reference to the query go with it, and the
  registry forgets the query at the next publish.
- If the key changes (different SQL or parameters), the slot holds a new query.

### One component

```rust
impl Render for TaskRow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let id = self.id;
        let row = use_query(window, cx, "row", Some(Query::<Task>::all().filter("id = ?", [Value::Integer(id)])));
        let sel = use_query(window, cx, "sel", Some(ui_state("selected_task").filter("value = ?", [Value::Text(id.to_string())])));
        let Some(task) = row.first().cloned() else { return div().id(("row", id as usize)) };
        let done = task.done;
        div().id(("row", id as usize))
            .accessibility_id(format!("tasks.row.{id}")).role(Role::ListItem).aria_selected(!sel.is_empty())
            .h(px(36.)).px_3().flex().items_center().gap_2()
            .when(!sel.is_empty(), |d| d.bg(rgb(0xdbeafe)))
            .on_click(move |_, _, cx| select(cx, id))
            .child(div().id(("check", id as usize)).role(Role::CheckBox) /* … */
                .on_click(move |_, _, cx| { cx.stop_propagation(); set_done(cx, id, !done) }))
            .child(div().flex_1().truncate().child(task.title.clone()))
    }
}
```

The list keeps one keyed, cached child view per row:

```rust
uniform_list("tasks.list", tasks.len(), move |range, window, cx| {
    range.map(|ix| {
        let id = tasks[ix].id;
        let row = window.use_keyed_state(("task-row", id as usize), cx, |_, _| TaskRow { id });
        AnyView::from(row).cached(StyleRefinement::default().h(px(36.)).w_full())
    }).collect()
})
```

### What happened (`dev/step3.sh`, 12 seeded rows)

`results/step3-tasks-after-ui-writes.png`, `results/step3-tasks-renamed.png`,
`results/step3-tasks-external-write.png` and `results/step3-tasks-deleted.png` show these actions,
each persisted (checked with `sqlite3`) and reflected on screen:
- adding a task from the field;
- ticking two check boxes;
- selecting a row, which is stored in `ui_state`;
- renaming it in the detail pane (saved about 300 ms after the last key);
- an update and an insert by a separate `sqlite3` process;
- deleting the selected task.

**How fine-grained is it?** Each of these actions came through the agent endpoint, so no pointer
was involved:

| Action | Screen renders | Row renders |
|---|---|---|
| Tick one row | +1 | +1 |
| Select one row | +1 | +1 |
| External write to one row | +1 | +1 |

Why only those views re-render:
- The list query re-runs on every `tasks` write, but interning keeps every unchanged row the same
  `Rc`, and each row view is cached and re-renders only when its own queries notify.
- An external write to a column no row shows (`notes`) re-rendered the screen and only the one
  affected row.

**But pointer clicks re-render everything.** Every mouse down or up on a clickable element calls
`window.refresh()` inside GPUI's `div` (to update `.active()` styles). That marks every view
dirty, cached ones included. So a mouse click re-renders the screen and all 13–15 visible rows,
three times per click (`results/step3-tasks-renamed.png` shows about 40 row renders per click).
Fine-grained invalidation therefore holds for data changes but not for pointer interaction. This
is GPUI behaviour, not something this layer can avoid.

**What this asks of the UI framework, item by item:**

- **Components that re-run when an external store changes, with cheap skipping on identity:
  natural.**
  - Entities plus `observe` plus cached views do exactly this.
  - Skipping works through interned `Rc`s.
  - One wrinkle cost an hour. Reading an entity during render does subscribe the window to it, but
    for a cached view the notification only marks dirty the entity itself, not the view that read
    it.
  - Child rows therefore did not update until something else refreshed the window. The hook now
    subscribes the calling view explicitly.
- **Synchronous reads during render: yes.**
  - A new query runs synchronously on first use, so the first frame is never empty or stale.
  - Writes publish synchronously before the next frame.
- **Hooks for subscribing to a query from a component: yes, close to React.**
  - `window.use_keyed_state` gives per-element state with a lifetime.
  - Hooks are keyed by an explicit string slot, not by call order, so no rules-of-hooks.
- **Stable handlers for writes, and cancellation of in-flight work: yes.**
  - Handlers are plain closures and need no `useCallback`.
  - Async work is a `Task` that is cancelled when dropped, so a component or entity going away
    cancels it (the debounced save relies on this).
- **List rendering keyed by row identity, including long virtualised lists: yes.**
  - `uniform_list` (fixed height) and `list` (variable height) virtualise.
  - Keys are `use_keyed_state` element ids.
  - Cached row views are the equivalent of `React.memo`.

**10,000 rows** (`dev/step3-10k.sh`, `results/step3-10k-scrolled.png`):
- The virtualised list shows only the visible rows.
- Every newly visible row creates its own by-id live query; 40 wheel steps created about 700 of
  them.
- Each publish re-runs the 10,000-row list query plus every live row query that depends on
  `tasks`. In the debug build a one-row toggle took 230 ms and an external write 630 ms.
- In the release build: a toggle took 11 ms and an external write 7.4 ms to publish, and scrolling
  cost 22–29 ms of CPU per frame.
- **This design scales with the number of live queries.** A per-row query is cheap to subscribe to
  but costs a re-run on every write. The fix is in the layer, not GPUI: drop dead queries promptly,
  and/or let row views read from the list query's interned rows instead of their own query.

**Separate extension: writes by other processes.**
- How it works:
  - At open, triggers on each table bump a counter in `_livedb_versions`.
  - An inotify thread watches the database directory and wakes the UI thread through an async
    channel.
  - The UI thread compares versions and publishes only the tables whose version changed.
- The cost is triggers on every write (one small `UPDATE` per statement) and one version read per
  wake-up.
- Shown in `results/step3-tasks-external-write.png`: a title change and an insert from `sqlite3`,
  both visible within a fraction of a second.
- Plain `PRAGMA data_version` would tell only that something changed, not which table, so the
  triggers buy table-level invalidation.
- Caveat: typed text is held locally, so an external rename of the task open in the detail pane does
  not replace the text in its editor. That follows the pattern.

**Crash found on the way:**
- After `wtype` exits, sway can hand the app a `NoKeymap` keymap event.
- GPUI 0.3.0 then panics on the next modifiers event, an `unwrap` on `None` in
  `gpui_platform_linux/src/linux/wayland/client.rs:2122`.
- Worked around in the test scripts by keeping a persistent virtual keyboard. It needs an upstream
  fix.

## Developer experience (step 4)

**A component** is either:
- a struct that implements `Render` and lives in an `Entity` (a stateful view), or
- a struct that implements `RenderOnce` with `#[derive(IntoElement)]` (a stateless component taking
  props by value).

`render` returns a tree built with Tailwind-like builder methods. UI is entirely Rust code; there
is no macro DSL and no markup.

```rust
struct Counter { count: u32 }                         // local state = the entity's fields

impl Render for Counter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().flex().gap_2().items_center()
            .child(format!("Clicked {} times", self.count))           // derived: plain code
            .child(div().id("inc").px_4().py_2().rounded_lg().bg(rgb(0x2563eb))
                .child("Add one")
                .on_click(cx.listener(|this, _, _, cx| { this.count += 1; cx.notify(); })))
    }
}
```

| React idea | GPUI 0.3.0 | Notes |
|---|---|---|
| `useState` | Fields on the view struct, plus `cx.notify()` after mutating. Or `window.use_keyed_state(key, cx, init)`, which returns an `Entity<T>` owned by the element. | Forgetting `cx.notify()` is the classic bug: nothing re-renders and there is no warning. |
| Derived state / `useMemo` | Compute in `render`. | No memo primitive; caching is per view (`AnyView::cached`). |
| `useEffect` / async | `cx.spawn(async move \|this, cx\| …)` returns a `Task`; drop it to cancel. Timers come from `cx.background_executor().timer(d)`. | Cancellation by drop is better than React's cleanup functions. |
| Props and children | `RenderOnce` structs with builder methods; `ParentElement` for children. | More typing than JSX props, but type-checked. |
| Context | `cx.global::<T>()`, or pass entities down. | — |
| Keyed lists | Element ids (`("row", id)`) and `use_keyed_state`; `uniform_list` / `list` for virtualised lists. | — |
| `React.memo` | `AnyView::from(entity).cached(style)`. | Needs an entity per memoised child, and its layout size given up front. |
| Event handlers | Closures; `cx.listener(...)` to get `&mut Self`. | No stale-closure problem: handlers receive the current state. |

**Ceremony compared with React:**
- About the same for layout and styling: the builder chain is close to Tailwind class names.
- More for state, because every piece of stateful UI wants its own entity with its own `Context`.
- `Window`, `App` and `Context<T>` are threaded through every call.
- Closures need `move` and clones of ids and entities.
- In this spike about a quarter of the UI code is plumbing of that kind:
  `let id = id.clone(); let key_s = key.to_string(); …` (see `src/bin/demo.rs`'s sidebar).

**Compiler errors** were all clear and local. The ones hit, all from API drift between 0.2 examples
and docs and 0.3.0:
- `open_window` now returns a `Task`;
- `cx.update` in async contexts returns the value, not a `Result`;
- `BoxShadow` gained an `inset` field;
- `ActionData` moved under `gpui::accesskit`;
- `ElementId::NamedChild` wants an `Arc`.

The worst surprises were **runtime panics**, not type errors:
- `"hover style already set"` when `.hover()` is called twice on one element, which bit a
  "quiet button" variant built by restyling a button;
- the Wayland `NoKeymap` panic in step 3;
- GPUI's documented re-entrancy rule: updating an entity while it is being read or updated panics.
  It was not hit here, but Olo hit it.

**Iteration speed** (aarch64, contended machine, debug with lld, `-j3`):
- Incremental rebuild after a change in the library crate, relinking all binaries: 19.3 s.
- First render of the demo after start: 1.8 s on a quiet moment, up to 2 minutes when another
  build ran.
- The clean build is in the measurements below.
- There is no live preview. Hot reload is covered below.

**For a React developer:**
- The mental model (render as a function of state, a tree of components, keyed lists, closures
  as handlers) carries over directly.
- What does not carry over:
  - ownership and borrowing in closures;
  - explicit `cx.notify()`;
  - entities as the unit of state;
  - three different context types.
- I expect a few weeks to become comfortable.

**For an AI coding agent:**
- Workable, but there is little training data for 0.3.0 and the API moved from 0.2. Most examples
  online and in models' memory are for 0.1/0.2 or for Zed-internal GPUI.
- The compiler catches most mistakes.
- The missing widgets (no text field, no button) mean an agent has to write or copy a 600-line
  text editor before it can build a form.

## Hot reload

**What exists.** GPUI 0.3.0 has a `hot-reload` cargo feature, enabled here as `--features
hot-reload`:
- It applies only to debug builds.
- It uses Dioxus's `subsecond` hot-patching, version 0.7.10. Every `Render::render` call goes
  through `subsecond::HotFn`, so a patched render function is called the next time the view
  renders.
- At start-up the app connects to `dx serve --hot-patch`'s websocket.
- Patches are applied between updates, followed by `cx.refresh_windows()`.

This repo uses the prebuilt `dx` 0.7.10, pinned in `dev/setup.sh`; it must match subsecond's
version. Command:

```sh
dx serve --hot-patch --linux --bin demo --features hot-reload --interactive false
```

dx's first build took about 4 minutes. It builds into its own target directory, so it is a full
debug build.

**Results.** The task list screen was open, with:
- a row selected (database state);
- "unsaved typing" in the new-task field (local in-memory state).

| Edit | Save → visible | State kept? |
|---|---|---|
| 1. Styling change in the task screen, which lives in the **library** crate (`src/tasks.rs`, check-box border colour) | dx built and applied a patch in **7.3 s**, but the change **never appeared**: the rows kept the old colour even after they re-rendered. dx hot-patches only the binary ("tip") crate, so code in library crates is not patched. | Yes (nothing restarted) |
| 1b. The same kind of styling change in the **binary** crate (`src/bin/demo.rs`, sidebar colour) | **19.9 s** to visible (`results/hotreload-1-style-bin.png`) | **Yes**: the selected row and the unsaved typed text survived |
| 2. Logic change inside an event handler (the sidebar tab's `on_click`, binary crate) | Patch applied about **7.6 s** after the save; the next click ran the new code | **Yes** |
| 3. Change to the shape of a component's state (a new field on the `Demo` view struct) | The patch applied in about 9 s, then the app **panicked and exited** (`AnyView::downcast(..).unwrap()` in `gpui/src/view.rs:185`: the patched type no longer matches the live entity). dx did not relaunch it. | No |
| 3, fallback: incremental rebuild and restart | 6.8 s rebuild + 5.9 s to the first drawn frame = **about 13 s** | Only what is in the database (the open tab, selection, tasks); typed text and other in-memory state lost (`results/hotreload-3-state-shape-restart.png`) |

Patch times varied from 7 to 20 s with the machine's load. dx reported 7.2, 19.6, 7.6 and 8.8 s
to build each patch.

**More caveats:**
- **Cached views keep stale output.** `refresh_windows()` after a patch re-renders ordinary views
  but not views wrapped in `AnyView::cached`: the task rows' render count did not move after a
  patch. A style change to a cached row component would appear only once each row is invalidated
  for another reason.
- **The keymap panic.** Any restart in this setup is exposed to the `NoKeymap` panic described
  under step 3.

**Compared with React Fast Refresh** (sub-second, state kept, any component file), this is:
- slower: 7–20 s on this machine, likely 2–5 s on a quiet modern laptop;
- limited to code in the binary crate and to render and handler bodies;
- fatal for struct changes.

**What it would take to do better:**
- Have dx patch workspace library crates. Subsecond's design allows it; dx 0.7.10 did not do it
  here.
- Make GPUI's hot-reload path invalidate cached views.
- Have GPUI or dx restart the app automatically on a type-layout change.
- Keep state in SQLite rather than in entities, as the data pattern already encourages, so a
  restart loses little.
- Keep screens in the binary crate during development.

On this evidence, pure-Rust GPUI does **not** give a hot-reload experience similar to React's
today.

## Measurements (step 10)

All on aarch64 (Apple Silicon host, Linux VM), **software rendering only (lavapipe)**, on a machine
shared with other builds (load average 12–14 during the runs, far higher during the builds).
Treat every number as an upper bound. Real-GPU numbers could not be measured. Raw output:
`results/step10-measurements.txt`, written by `dev/step10.sh`.

**Frame time and CPU, release demo, 1920×1080, visuals tab.** CPU is the whole process, including
lavapipe's rasteriser threads; "ms CPU per frame" is CPU time divided by frames drawn.

| Case | fps | CPU (% of one core) | ms CPU per frame | Resident memory |
|---|---|---|---|---|
| Scale 1, idle | 0 (nothing redrawn) | 0–0.5 % | — | 390 MB |
| Scale 1, spring animation looping | 20–25 | 300–340 % | 125–167 | 329 MB |
| Scale 2, idle | 0 | 0 % | — | 392 MB |
| Scale 2, spring animation looping | 7–9 | 155–220 % | 196–241 | 296 MB |

What this shows:
- **Idle is truly idle.** Nothing is drawn and no CPU is used.
- **Animation is far from 60 fps in software.** Animating one 160-pixel bar costs 125–240 ms of
  CPU per frame, because each frame re-runs layout and paint and lavapipe rasterises and presents
  the whole 1920×1080 window, including a full-window gradient and a 64 px blurred shadow (128 px
  at scale 2).
- This is exactly the cost Olo measured and left GPUI over (see
  [Why Olo dropped GPUI](#why-olo-dropped-gpui)), and it is magnified by software rendering.
- With damage tracking, only the bar's rectangle would need redrawing.
- On a real GPU this workload would very likely hold 60 fps; not measured.

**Memory.** About 300–390 MB resident for the demo. That includes:
- lavapipe;
- the glyph atlas;
- the Noto CJK fonts loaded for fallback;
- SQLite.

It was not broken down further.

**Data layer at 10,000 rows (release).**
- Start-up, including seeding 10,000 rows in one transaction: 1.9 s to first window.
- Toggling one row: 11 ms to publish (re-running the 10,000-row list query and 38 others).
- An external write: 7.4 ms to publish.
- Wheel scrolling: 22–29 ms CPU per drawn frame.
- The equivalent debug-build figures were 230 ms, 630 ms and 230–460 ms, so use release builds
  even for development of data-heavy screens, or optimise dependencies in the dev profile.

**Binary size (release, aarch64, `debug = false`).**

| Binary | Size | Stripped |
|---|---|---|
| `demo` | 42.1 MB | 28.1 MB |
| `panel` | 38.1 MB | 25.1 MB |
| `hello` | 37.8 MB | 24.9 MB |

GPUI's baseline is about 25 MB stripped. No LTO, `opt-level` or `panic` tuning was tried.

**Build times** (`CARGO_BUILD_JOBS=3` as required on the shared machine; clang plus lld):

| Build | Time |
|---|---|
| Clean release build, all binaries, 443 crates | **57 min 03 s** wall, 1.07 GB peak resident memory of the largest single process (load average around 25 from other builds) |
| Clean debug build, all binaries | about 8–9 min on an earlier, partly cached run; not re-measured clean |
| Incremental debug, real edit in the library crate (`tasks.rs`) | 7.4 s (2.5–2.7 s for smaller edits) |
| Incremental debug, real edit in the binary (`demo.rs`) | 3.4 s |
| Incremental release, library change, `demo` only | 15.6 s |
| Earlier incremental debug rebuild of all binaries after a library change (load around 28) | 19.3 s |

Incremental times are what matter day to day; the clean build is dominated by GPUI's dependency
tree (wgpu, naga, cosmic-text, zbus, AccessKit, and so on).

## Gaps

Times are wall-clock time spent on this machine, which was slow throughout. "Ours" means worked
around in this repo; "upstream" means it needs a change in GPUI or a dependency (or a fork).

| Gap | Cost | Where it gets fixed |
|---|---|---|
| No widgets: no button, text field, check box, scroll bar or menu. The text field (about 630 lines) was adapted from GPUI's example. | ~3 h | Ours, or a component library |
| `gpui-component`, the main community component library, builds on `gpui-pre`, a separate snapshot, and cannot be combined with official `gpui` 0.3.0 | 30 min | Ecosystem |
| Every pointer down or up on a clickable element calls `window.refresh()`, re-rendering every view including cached ones | 1 h to find | Upstream |
| A cached view is not re-rendered when an entity it read is notified; the live-query hook subscribes the view explicitly | 1 h | Ours (in the hook) |
| No damage regions: every frame repaints and presents the whole window (the cost Olo measured and left over) | — | Upstream or a fork |
| AT-SPI exposes no text content (field values, static text) and no `EditableText`. There is no public API to perform an accessibility action in-process, and the debug tree lacks author ids. Our own agent endpoint fills the gap for agents. | ~3 h | Upstream (GPUI must emit text runs; AccessKit's Unix adapter needs `EditableText`) |
| Caret and selection are wrong inside right-to-left text (`x_for_index` assumes left-to-right glyph order) | 1 h to find | Upstream |
| No Thai/Lao/Khmer/Burmese word-break data (`ICU4X: No segmentation model`) | 10 min | Upstream (or bundle the data) |
| COLRv1 emoji fonts render blank; Fedora's default emoji font is COLRv1 | 1 h | Upstream (swash), or ship a CBDT font as here |
| IME: no surrounding text, `delete_surrounding_text` ignored, a single-character commit turned into a key press (vim-mode hack) | — | Upstream |
| No in-window backdrop blur and no custom shader API | — | Upstream or a fork |
| Panic on a Wayland `NoKeymap` keymap followed by a modifiers event (`client.rs:2122`) | 30 min | Upstream |
| Panic "hover style already set" when restyling an element | 15 min | Ours (build variants differently) |
| A headless sway seat has no input devices, and `wlrctl` clicks did not reach the app; wrote `vinput` (virtual pointer and keyboard) | 1.5 h | Test tooling, ours |
| Debug builds are very slow on lavapipe (first frame up to 2 minutes on the loaded machine; 0.5–2 fps scrolling 10,000 rows) | — | Use release builds, or optimise dependencies in dev (`[profile.dev.package."*"] opt-level`) |
| GPUI tracks the latest stable Rust with no minimum version, so the toolchain moves with it | — | Process |
| Licences: of the 487 crates built for aarch64 Linux, all are MIT, Apache-2.0, BSD, ISC, Zlib, Unicode or Unlicense (or dual-licensed with one of them), except `option-ext` 0.2.0, **MPL-2.0**, pulled in by `dirs-sys` ← `dirs` ← `zed-font-kit` ← `gpui_renderer_wgpu`. MPL-2.0 is file-level copyleft: fine to link, but changes to that crate's files would have to be published. Nothing is taken from Zed's GPL-licensed parts. | 10 min | Accept, or replace `dirs` upstream |
| GPUI's contribution rules require a CLA and refuse contributions from autonomous agents | — | Process: upstream fixes need a human author |

## Why Olo dropped GPUI

Sources: Olo's repository at its 2026-12-10 head (`CLAUDE.md`, `README.md` Licence section, `docs/OLO-BOOK.md`, `docs/HACKING.md`, `docs/TODO.md`, entry "From GPUI to Olo's own kits", and `vendor/README.md`).

- **When and how.** Olo moved its apps to GPUI (its own fork of GPUI 0.2.2, then still in Zed's monorepo, rendering through Blade) around 2026-11-01. On 2026-11-10 its author decided to replace it "with our own beos inspired retained mode, smp first, message passing architecture … messages typed instead of dynamic". Every app was ported by 2026-11-12, and the rules now say "GPUI is gone, for good … never add GPUI back".
- **The measured reason was redraw cost.** Before deciding, Olo measured GPUI at 3456×2234, scale 2, release: "GPUI's frames are 0.4–0.9 ms of CPU, a third of it laying out and painting what didn't change, and 1.1–2.5 ms of GPU, because every frame draws the whole window and says the whole surface changed (a caret's blink, a full-screen pass)." The new kits keep a retained view tree, lay out and draw only what changed, and tell the compositor only that damage. Their per-app comparisons afterwards show 20–70% less CPU per frame (for example the greeter's caret frame 775 µs against 2,511).
- **Threading model.** GPUI runs every window of an app on one foreground thread. Olo wanted a thread ("looper") per window, so one busy window never stalls another, plus a display thread that keeps scrolling and animating while app code is busy.
- **Shared mutable entities.** Olo hit GPUI's re-entrancy rule: reading an entity while it is being updated panics ("… while it is already being updated"), which it had to work around with `Entity::try_read`. Its kits change state only through typed messages on the owning thread.
- **The agent tree.** Olo wanted the tree agents read to be the view tree itself; with GPUI's immediate-mode element tree that rebuilds every frame, it was a separate recording.
- **Bugs fixed in its fork along the way:** an atlas panic (`BladeAtlas::remove`), a Wayland resize that acknowledged a stale configure serial (a protocol error that killed the app), resizes waiting on frame callbacks, glyphs placed a fraction of a pixel off.
- **What it kept.** GPUI's lower half (the Wayland client, text system, scene, GPU renderer and atlas), now Olo's own code under Apache-2.0 in `crates/interface`; Blade and the style macros live in `vendor/`.

Bearing on this choice: the redraw-cost and damage complaint applies directly to GPUI 0.3.0 on Linux (still no damage regions: every frame redraws and presents the whole window; see the measurements), and is worse on lavapipe, where GPU work is CPU work. The threading point applies unchanged. The renderer itself has changed since (Blade replaced by wgpu), and accessibility (AccessKit) did not exist in the GPUI Olo used.

## How tied GPUI is to Zed

- Since 2026-12-09 GPUI has its own repository (`zed-industries/gpui`, Apache-2.0), docs site and crates.io releases (0.3.0, the first since 0.2.2 in October 2025). Zed keeps governance.
- Pre-1.0 with no stability promise: "releases can include breaking API changes", tracks the latest stable Rust, no MSRV. Main already has breaking changes after 0.3.0 (crate renames, accesskit 0.25).
- Contributions: discussion first for any public API change, a CLA, and "we don't accept contributions from autonomous agents". That matters for a project whose code is largely written by agents: upstream fixes would need a human author.
- Zed-shaped behaviour in the platform layer: on Wayland, an IME commit of a single character is turned into a key press "because those keys are needed for vim mode"; surrounding text is never sent to the input method; layer shell and blur protocols exist because Zed's community asked for them.
- The ecosystem is split. The main community component library, Longbridge's `gpui-component` 0.13 (2026-12-07), depends on `gpui-pre` 0.3.16, a third-party snapshot of Zed's tree published by Longbridge's maintainer, not on the official `gpui` 0.3.0. Two copies of `gpui` cannot share types, so it cannot be used with official GPUI today. Other forks on crates.io: `open-gpui`, `rgpui`, `kael`. One downstream project's port from `gpui-pre` to official 0.3.0 hit "50 errors in 7 categories" plus behaviour changes and a toolchain bump.

## GPUI as a host for a TypeScript/React reconciler

The question: Node or Bun runs real React; GPUI is loaded as a native module; a custom React renderer (react-reconciler host config) creates, updates, inserts, removes and reorders native nodes.

**No retained element tree to mutate.** GPUI's element tree is rebuilt every frame from `Render::render` (Rust code returning `div()` chains). What persists between frames are entities (`Entity<T>`) and per-element state keyed by element id. There is no node object with `set_property`, `append_child` or `insert_before`. A reconciler host would have to supply that layer itself:

- one Rust struct per host node (type, props, children ids, text), stored in a slab or as `Entity<HostNode>`;
- a generic `Render` for host nodes that turns props into style calls (`.flex()`, `.bg(..)`, `.rounded(..)`) and children into child elements, every frame;
- mutations from JavaScript applied to that store, then `cx.notify()` on the touched node's entity. With each host node a cached view (`AnyView::cached`), only touched nodes re-render, much like this spike's task rows.

That is workable, and it is close to what React Native's Fabric does over Yoga, but it is a second retained tree that GPUI does not know about, and styling has to be re-expressed as a prop schema (GPUI's style is a Rust builder, `StyleRefinement`, not a serialisable object; mapping a CSS-like prop object onto it is mechanical but large).

**Threads and the event loop.** GPUI's `App`, `Window` and entities are `!Send` and must stay on the thread that created the platform. On Linux that thread need not be the process's main thread: the dispatcher records whichever thread created it, and the Wayland backend runs its own calloop loop there. So on Linux GPUI can own a dedicated UI thread inside a Node process, with JavaScript on the main thread, talking through channels (mutations in, events out). On macOS AppKit requires the real main thread, which Node also owns; that would need GPUI to be driven from Node's loop or Node embedded differently. GPUI 0.3.0 does have `Application::run_embedded` for platforms whose run loop belongs to an embedder (Wasm, or a view hosted in a foreign app), but the Linux platform's `run` still blocks in its own event loop, so on Linux the dedicated-thread approach is the practical one.

**What stays on the Rust side.** Because frames are produced on GPUI's thread from the retained host store, anything GPUI does itself keeps working while JavaScript is busy: `with_animation` animations (they request frames themselves), scrolling of `uniform_list`/`list` and overflow containers, hover and active styles, focus rings, and text editing if the text field is a Rust widget whose content is only reported to JavaScript (controlled inputs round-tripping each keystroke through JavaScript would lag under load, exactly as in React Native). Long lists would want a Rust-side virtualised list fed by a data source rather than thousands of host nodes.

**Crossing the boundary.**
- Layout: Taffy runs inside GPUI on the host-node styles; JavaScript never measures, unless it asks for bounds (GPUI exposes element bounds only after prepaint, via callbacks).
- Events: `on_click`, key actions and text changes become messages to JavaScript with the host node id; handlers run there and send mutations back. Propagation control (`stop_propagation`) must be decided synchronously on the Rust side, so it has to be declared as a prop.
- Accessibility: host-node props map directly to GPUI's `role`, `aria_*` and `accessibility_id` builders, so the AccessKit tree, AT-SPI and stable author ids come for free once the props exist.

**What would be awkward.**
- GPUI's API surface is Rust builder methods and generic element types; a dynamic, prop-driven element needs a large hand-written mapping and loses compile-time checking on both sides.
- No retained tree means every visible host node is turned into elements again whenever its view re-renders; per-node cached views mitigate it but add one entity per node.
- Pre-1.0 churn lands in the bridge.
- GPUI already gives Rust developers a React-like model; the bridge adds a second state world (JavaScript) next to the SQLite-driven one, which the database pattern is meant to avoid.

Verdict for this use: possible on Linux with a custom retained host layer and a dedicated UI thread; GPUI provides nothing specific for it, and on macOS the threading model fights Node.

## Verdict against the eight requirements

GPUI 0.3.0 is the most React-like of the Rust options in practice: render functions,
entities as state, hook-like keyed state, async tasks cancelled on drop, and virtualised keyed
lists. The SQLite pattern maps onto it cleanly. It renders well on software Vulkan and GL, in a
locked-down container, and does layer-shell panels out of the box.

Against that:
- It is a toolkit without widgets.
- Its text editing is wrong for right-to-left scripts.
- Its accessibility does not expose text content on Linux.
- It redraws whole windows.
- It has no in-window blur.
- It is pre-1.0, governed by Zed's needs, and closed to agent-written contributions.

| # | Requirement | Verdict | Main risk |
|---|---|---|---|
| 1 | React-like, reactive, UI in Rust, UI as a function of data | **Meets.** The closest of the Rust frameworks to React's model; Elm-free. | Ceremony: `cx`, `window`, entities, `cx.notify()`. Hot reload works only for render and handler code in the binary crate, in 7–20 s here. Pointer interaction refreshes the whole window. |
| 2 | SQLite drives the UI directly | **Meets.** Hook, shared live queries, interning and cached row views work as the spec asks; external writes work too. | Must be written by us (about 500 lines here), and a per-row query design needs care at 10,000 rows. |
| 3 | All text and internationalisation | **Partly.** Shaping, fallback, CJK, Indic and IME are good. | Caret and selection in right-to-left text are wrong. No Thai-family word breaking. COLRv1 emoji are blank. IME surrounding text is missing. Fixes are upstream. |
| 4 | Accessibility for screen readers and agents | **Partly.** Roles, names, states, author ids and click/focus over AT-SPI are good, and our own endpoint gives agents set-value. | Screen readers cannot read field contents or static text on Linux, there is no `EditableText`, and there is no public in-process action API. Fixes are upstream, in GPUI and AccessKit. |
| 5 | GPU-first, software fallback | **Meets** functionally on lavapipe and llvmpipe and in a rootless container; idle costs nothing, but animation is 20–25 fps at 1080p in software. | Whole-window redraw and present on every frame, costly in software. Real-GPU performance was not measured. |
| 6 | Modern look | **Partly.** Rounded corners, large soft shadows, gradients and animation are fine. | No backdrop blur inside a window, and no shader API to add it. |
| 7 | Layer-shell surfaces | **Meets.** | — |
| 8 | Usable as a library | **Weak.** Apache-2.0 and now on crates.io with docs, but pre-1.0 with breaking changes already on main. | No widget set. The main component library is on an incompatible fork. Governance follows Zed. CLA required, and agent-authored contributions are refused, so we would likely fork, as Olo did. |
