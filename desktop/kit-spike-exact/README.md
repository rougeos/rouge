# Kit proof: Exact (Expo) on Linux

A time-boxed proof of [Exact](https://github.com/expo/exact), Expo's "agent-native" app framework, as
the UI framework for our shell, our own apps, and the framework we would offer outside developers.
Built and measured in the `rouge-de-kit` machine (Fedora 44, aarch64, OrbStack, no GPU: Vulkan is
Mesa's lavapipe), on Exact's `main` at commit `5b829f7` (2026-12-14). Everything below was run here
unless it says "desk check".

## Verdict

**Exact's Linux host is far better than its README's "a window, painting, basic input": every step of
our demo except the layer-shell panel worked, most of it on the first try, and its agent tooling is
the best of any candidate so far. But as a framework for us it fails on two owner requirements that
are not about the Linux host's maturity: views must be written in Contract, its own language, with no
TSX or React path (the project's own rules rule one out), and TypeScript logic runs only on embedded
Hermes behind an asynchronous request seam with no Node or Bun APIs. On D54's "pure speed" it is mixed:
start-up and idle are the best measured, memory and binary size are the worst of the Rust candidates
apart from GPUI, and every frame is drawn and sent whole (no partial repaint; Vello renders on the
GPU and is read back to the CPU).**

Recommendation: do not adopt Exact as our framework. Keep it as a reference design, specifically for
(a) the agent driver and its `state`/`layout`/`logs` vocabulary, (b) per-host native controls on
macOS (the D053 pattern), (c) compile-checked data shapes across the view/logic seam, and (d) the
plan-file hot reload that keeps state. If the owner wants Exact kept alive as an option, the question
for Expo is whether they would accept a TSX front end compiling to plans; their written policy today is
no.

Why, in one paragraph each:

- **What worked, and worked well.** A Wayland window at scale 1.5 with real pointer and keyboard
  input, on the CPU painter (tiny-skia) and on Vello over wgpu (lavapipe); counter, text field, derived
  state, async load with a pending state, filtered list; a SQLite task list that sees writes from
  another process (by polling: there are no live queries); a 10,000-row virtualised list; Arabic,
  Hebrew, mixed direction, CJK, Korean, Devanagari, Thai and colour emoji, right-to-left editing and
  fcitx5 Pinyin with a pre-edit underline and the candidate window placed at the caret; rounded
  corners, layered soft shadows, linear and radial gradients, an opacity transition, a scale spring, a
  width layout transition, a keyframe animation and a backdrop blur; an AT-SPI tree with our ids, roles,
  names, text-field contents and working actions; the CPU path in a rootless container with no devices;
  hot reload that keeps state in 0.6 to 0.8 s from save to screen; zero CPU and zero frames when idle.
- **What does not fit.** Contract is a separate language with its own grammar, its own type
  checker, its own formatter and no language server; logic in TypeScript runs on Hermes (no `fs`, no
  `child_process` from npm, no Node or Bun), is reached only through asynchronous `resource` and
  `mutation` requests, and must answer the shapes Contract declares. The project's rules defer a React
  tier and say "nothing runs JavaScript above the data seam". The plan format between the compiler and
  the hosts is documented in-tree but changes daily and its design documents are private.
- **Performance (D54).** First frame in 23 ms of wall time and 22 ms of CPU for the minimal app
  (medians of 15 warm runs; minimum 13 and 14 ms) on the CPU painter, faster than every candidate in
  desktop/bench. Idle: zero frames, near-zero CPU. But 63 MB PSS for the minimal app at 800x600 (42 MB
  with one malloc arena), about 19 ms of CPU per frame to animate a small element in a 1920x1080
  window, an 80 MB stripped binary, a full-window damage rectangle on
  every frame, and a GPU path that renders into a texture and copies it back to the CPU every frame
  before handing it to the compositor through shared memory. See [Measurements](#measurements).

## The step table

| # | Step | Result | Evidence |
| --- | --- | --- | --- |
| 1 | Wayland window, real pointer and keyboard, scale 1.5, GPU and CPU path | **Works.** Default painter here is Vello on wgpu on lavapipe ("painter: gpu — llvmpipe … (Vulkan)"); `EXACT_PAINTER=cpu` gives tiny-skia; `ink` (Exact's own instanced painter) also runs. Text is crisp at 1.5. Client-side decorations are drawn by sctk-adwaita (no GTK). | `results/step1-*.png`, painter lines below |
| 2 | Counter, text field, derived state, async load, list | **Works.** Pending state shows "Loading…" while an 800 ms TypeScript timer runs; filter narrows the list as you type. | `results/step1-input-auto.png`, `results/step2-basics-filter-pending.png` |
| 3 | SQLite task list (specs/10 pattern), 10,000 rows | **Works with caveats.** Add and toggle write through TypeScript to SQLite; a row inserted by the `sqlite3` CLI appears within the 500 ms poll. No live query: Exact has no change feed from SQLite, so the app polls a trigger-maintained version row. The 10,000-row list is virtualised and scrolls. | `results/step3-*.png` |
| 4 | Developer experience | **Works, with a separate language.** See [Developer experience](#developer-experience). | `results/step4-editor-cli.txt` |
| 5 | Agent driver and `verify`; AT-SPI | **Driver works headless; not on a live window.** All ten operations ran against a headless CPU instance of the demo; `check` (light/dark checks) is not carried by the Linux host; `tree --ax` says "no AT-SPI tree" headless. AT-SPI on the live window is excellent: our `testId`s as accessible ids, correct roles (page tab, entry, check box, button, label), names, text contents, `click` actions, `set_text_contents` and `grab_focus` all work. | `results/step5-*` |
| 6 | Text and input methods | **Works.** All scripts shape correctly; right-to-left field aligns right and edits in logical order; fcitx5 Pinyin pre-edit and commit work. Droid Sans Fallback did not break Korean; but the host ignores fontconfig's `<rejectfont>` and `FONTCONFIG_FILE`'s selections (it reads only font directories and generic aliases), so it cannot be configured that way. | `results/step6-*.png` |
| 7 | Layer-shell panel | **Not implemented.** No layer-shell code anywhere in the tree; windows come from winit, which has no layer-shell. | see [Layer shell](#7-layer-shell) |
| 8 | Visuals and motion | **Works** (CPU and GPU painters render the same). | `results/step8-*.png`, [perf](#d54-frame-cost-scrolling-and-animation) |
| 9 | CPU path, rootless container, no devices | **Works.** Rootless podman, `--network none`, no `/dev/dri`, no Mesa or Vulkan in the image: Exact logs "painting on the CPU: no GPU (no adapter …)" and draws the demo; the data module works once `HOME` is writable (with the image's read-only home it logged "app storage: Permission denied" and the async load stayed "Loading…"). Needs only `libwayland-client` and the X11/xcb libraries it loads at run time, plus fonts. | `results/step9-*` |
| 10 | Hot reload keeping state | **Works** for Contract edits: 0.62 to 0.81 s from save to new pixels, state kept in 9 of 9 runs (style, action logic, new state). TypeScript edits need the full dev loop, which needs a nightly toolchain and a WebAssembly build; not run. | `results/step10-hot-reload.jsonl` |
| 11 | Idle and partial repaint | **Idle: works** (0 commits, 0 CPU ticks over 5 s; no caret blink). **Partial repaint: not implemented** on Linux: every commit damages the whole buffer. | `results/step11-damage.txt` |

### Step notes

**1. Which renderer runs.** `EXACT_SMOKE=1` prints the painter and phase times (demo, 420x860
logical; first run below, `results/step1-painters.txt` holds a later run taken while the benchmark was running):

```
painter: gpu — llvmpipe (LLVM 22.1.8, 128 bits) (Vulkan); device 22.1 ms, shaders 61.5 ms (pipeline cache)
  boot 173.9 ms; paint 5.7 ms (render 5.2 ms, readback 0.1 ms)
painter: cpu
  boot 32.8 ms; paint 0.4 ms (render 0.4 ms, readback 0.0 ms)
painter: ink — llvmpipe (LLVM 22.1.8, 128 bits) (wgpu Vulkan)
  boot 531.2 ms; paint 2.1 ms (render 0.1 ms, readback 1.8 ms)
```

The running window mapped `libvulkan_lvp.so` and `libLLVM.so.22.1` on the default choice and none
of them with `EXACT_PAINTER=cpu`. With a GPU present, Exact picks Vello; with no Vulkan adapter, the
CPU painter. The "readback" figure is the copy from the GPU texture to the CPU buffer that every
Linux frame goes through.

**3. SQLite.** The demo's data module opens `app:/data/tasks.db` through Exact's storage API
(`$XDG_DATA_HOME/exact/<app id>/data/tasks.db`), keeps a `meta` version row updated by triggers, and
the screen polls it every 500 ms with a `task … every(500, poll)` while the Tasks tab is shown; the
task list is a resource keyed on that version. Exact also keeps the last answer of each resource
("kept" store) and shows it at the next start before the first query returns. Note on the bench: with
polling, 100 writes at 10 per second become about 20 refreshes, so "CPU per change" below is per
write, not per screen update.

**5. The driver.** `bun exact.mjs agent linux --size 800x600 <ops>` launches the app headless (CPU
painter, its own store) and ran `tree`, `tap`, `type`, `state`, `layout`, `logs`, `clock`, `prefer`,
`screenshot`, `perf` (`results/step5-agent-ops*.txt`, `results/step5-agent-screenshot-dark.png`).
`state` returns every slot, derive and pending request, the plan digest and the painter; `layout inc`
returns the node's source line (`app.contract:93:13`), every computed style and its geometry; `perf`
counts, per source line, instances created, evaluated, unchanged and moved. `check` refuses on Linux
("the web, iOS and Android hosts carry it, not linux"), and `verify` needs it. `tree --ax` on Linux
headless: "no AT-SPI tree". For apps not built with Exact the driver has nothing to read; AT-SPI is the
general path, and Exact's AT-SPI output is good enough to drive it (`results/step5-atspi-*`): clicking
`inc` twice over AT-SPI set "Count: 2"; `set_text_contents` on the `draft` entry updated the derived
label to "Upper: SET BY AT-SPI (13 chars)"; check boxes report `checked`.

| | Exact driver (headless) | AT-SPI on the live window |
| --- | --- | --- |
| Ids | `testId`, plus node numbers | `testId` as AccessibleId |
| Roles | Control, TextInput, Text, List, View | button, entry, label, check box, page tab, page tab list |
| Names, values | text, labels, `value=` for inputs, `checked=` | names, `Text` interface with contents |
| Actions | tap, type, clock, prefer, resize, back | click, set text, grab focus |
| State and data | all slots, derives, pending requests, kept store | none |
| Timing | virtual clock, settle, data | real time |
| Which instance | a separate headless instance | the user's window |

**6. Text.** Window screenshots at scale 1.5 on both painters (`results/step6-text-*.png`): Arabic
joins and reads right to left, Hebrew too, the mixed line orders runs correctly, CJK, Korean,
Devanagari conjuncts, Thai and colour emoji (Noto Color Emoji, COLRv1) render. Typing Arabic, a Latin
word and Arabic again into the `direction="rtl"` field, then Left three times and "X", inserted the X
three characters back in logical order (`results/step6-rtl-edit-gpu.png`). fcitx5 Pinyin: "nihao"
shows an underlined pre-edit with the candidate window at the caret; Space commits "你好"
(`results/step6-ime-*.png`). Fonts: with Droid Sans Fallback installed, Korean still renders with Noto
Sans CJK. We then tried to exclude Droid (and, as a control, Noto CJK) through `FONTCONFIG_FILE`: the
host loaded the same 275 faces each time and rendered identically, because it reads only `<dir>` and
generic `<alias>` entries from fontconfig files, not `<selectfont>` rules (`host/painted/src/text/fonts.rs`).
Its own fallback chose correctly here, but a platform cannot steer it with fontconfig.

**8. Visuals.** One screen (`results/step8-visual-*.png`): a 135° three-stop gradient stage with
20 px corners; cards with a two-layer soft shadow and 16 px corners; an opacity transition (400 ms);
a scale spring (`-exact-spring(180, 12, 1)`, captured mid-flight); a layout transition of a
card's width (300 ms) that pushes its neighbours; a radial-gradient orb with a shadow and a keyframe
pulse; a glass panel with `backdrop-filter: blur(16px) saturate(1.4)` (over a smooth gradient the blur
is not visible in a still; the saturation is). CPU and GPU painters render the same scene.

**10. Hot reload.** The window runs with `EXACT_DEV_PLAN=<plan file>`; on each edit we compile the
Contract (`bun exact.mjs contract build -o`, a fresh process each time) and replace the file; the
host notices, reloads the plan in about 4 ms ("reloaded demo.plan in 3.8 ms") and carries state.
`dev/hot-reload.py`, three runs each (load average about 3 on 9 vCPUs):

| Edit | Save to new plan (compile) | Save to host reload | Save to new pixels | State kept |
| --- | --- | --- | --- | --- |
| Style (button text colour) | 724 / 609 / 606 ms | 771 / 641 / 656 ms | 813 / 671 / 698 ms | 3 of 3 (count 1, 2, 3 kept) |
| Action logic (`count + 1` to `count + 10`) | 658 / 603 / 570 ms | 723 / 622 / 617 ms | (no visible change until clicked) | 3 of 3; next click added 10, then 1, then 10 |
| New state and a text showing it | 645 / 681 / 650 ms | 722 / 711 / 768 ms | 753 / 743 / 800 ms | 3 of 3 (count 24 kept; new text shows "new state N") |

Almost all of the time is the compiler process (about 0.6 s, most of it Bun and process start; the
compile itself is small). An editor integration keeping the compiler resident would bring this near
100 ms, which is what Exact's README budgets. TypeScript edits reload through the full dev loop
(`bun exact.mjs dev`), which needs the WebAssembly toolchain; we stopped there (it asks for a nightly
Rust and a wasm build of the web host before a native window can connect).

**11. Idle and damage** (`results/step11-damage.txt`, `WAYLAND_DEBUG=client`, window 1920x1080
pixels): one counter click produced 13 commits on the CPU painter and 15 on Vello (the button's press
and release transitions), every one with `damage_buffer(0, 0, 1920, 1080)`. Idle on a static tab: 0
protocol messages, 0 CPU ticks and 2 to 3 context switches per second over 5 s. A focused text field
does not blink its caret (0 commits in 3 s). On the Tasks tab the 500 ms poll costs about 0.6 % of a
core and about 150 context switches per second (Hermes executor round trips, nine per poll with our
data module), with no frames when nothing changed.

## Measurements

Method: desktop/bench's `bench.py`, imported unchanged by `dev/bench-exact.py`, in its own headless
sway session (scale 1, pixman), windows forced to 800x600 and 1920x1080; "single" pins the process to
one CPU with one malloc arena. Builds are Exact's `host-dev` profile (opt-level 3, no LTO; Exact's
`release` profile adds thin LTO and one codegen unit and is only used for signed production builds),
stripped. Load average on the shared machine during the run: 0.7 to 4. Raw data `results/bench/*.jsonl`,
all tables `results/bench/summary.md`. GPU figures are lavapipe (software Vulkan), so they measure
the GPU path's CPU cost on a machine with no GPU, as the other proofs did for GPUI.

### Headline, in the shape of desktop/bench's table

| | Exact, CPU painter | Exact, Vello on lavapipe | For comparison (desktop/bench): Xilem / Dioxus / React on QuickJS-ng / GTK 4 minimal |
| --- | --- | --- | --- |
| PSS, task list, 800x600 / 1920x1080 (MB) | 90 / 99 (single: 52 / 57) | 409 / 420 | 16 / 40 / 28 / – and 24 / 56 / 52 / – |
| Minimal app PSS, 800x600 / 1920x1080 (MB) | 63 / 67 (single: 42 / 47) | – | 14 / 28 / 24 / 29 and 19 / 50 / 46 / 35 |
| Each further app, 800x600 / 1920x1080 (marginal PSS, MB) | minimal 32 to 34 / 46 to 49; task list 53 / 64 to 67 | 331 / 360 to 364 | 6 / 15 to 16 / 10 / 10 to 11 and 14 / 27 to 31 / 26 to 27 / 22 to 25 |
| CPU to first frame, task list (ms, median of 15 warm) | 19 (min 14) | 98 (min 67) | 58 / 36 / 40 / – |
| CPU to first frame, minimal (ms) | 22 (min 14) | 125 (min 114) | 31 / 24 / 34 / 182 |
| Wall time to first frame, minimal (ms, median) | 23 (min 13) | 184 | – |
| CPU per one-row change, 1,000 rows (ms) | 1.8 to 2.8 (polling coalesces; see note) | 7 to 10 | 99 to 102 / 13 to 24 / 34 to 43 / – |
| Idle CPU / wake-ups per second, minimal | 0.01 % / 2 | – | 0 / 2, 0 / 2, 0 / 0, 0 / 0 |
| Idle CPU / wake-ups per second, task list (polls every 500 ms) | 0.3 to 0.75 % / 120 to 230 | 0.4 to 0.95 % / 170 to 205 | – |
| Continuous animation, CPU ms per frame, 800x600 / 1920x1080 (fps) | 17.1 (54) / 13.1 (58) | 117 (24) / 175 (22) | Xilem 8.7 / 8.4; Dioxus 13.0 / 19.9 (different scenes) |
| Threads, default / single | minimal 11 / 11; task list 21 to 23 / 15 | 38 to 40 / 17 to 19 | 7 / 7, 18 / 5, 10 / 2, 6 / 6 |
| Ships (stripped) | 80 MB binary, all in (Hermes, ICU data, both painters) | same binary + Mesa | 20 MB / 35 MB / 26 MB / 0.07 MB + GTK |

Notes:

- **Memory.** Most of the minimal app's 63 MB is private (USS 62 MB), not shared code: the second and
  third instances add 32 to 34 MB each at 800x600. With one malloc arena ("single") the same app is
  42 MB and further instances 10 to 12 MB, so a large part is glibc arenas across 11 threads; the
  platform could set that. The task list adds Hermes and its heap (about 27 MB more). The Vello path on
  lavapipe costs about 320 MB more per process; that is lavapipe's, and would differ on a real GPU.
- **Start-up** is the best of any candidate: the plan is baked into the binary and validated, not
  parsed from JavaScript, and Hermes is not needed before first pixel (the data module loads after it;
  the task list shows the "kept" answer from the last run first). Vello's start-up is dominated by
  device creation and shader compilation on lavapipe (`device 22 ms, shaders 62 ms` warm).
- **Row change.** The task list polls every 500 ms, so 100 writes at 10 per second become about 20
  refreshes; the figure is CPU per write over the whole run (including the polling), not per screen
  update. Per refresh it is about 9 ms on the CPU painter. It is not comparable one to one with the
  other candidates' live queries.
- **Idle.** Zero frames and near-zero CPU with nothing to do (minimal app). The task list's wake-ups
  are its own 500 ms poll through Hermes, about nine executor round trips each with our data module.

### D54: frame cost, scrolling and animation

At scale 1.5, window 1920x1080 pixels (`dev/scroll.sh`, `results/perf-scroll-anim.txt`; frames counted
as `wl_surface.commit`, which adds a little logging cost):

| Painter, config | Scroll the 10,000-row list: CPU per frame | Pulse animation on the Visual tab: CPU per frame (fps) | One 300 ms layout transition: CPU per frame (fps) |
| --- | --- | --- | --- |
| CPU (tiny-skia), default | 3.0 ms | 19.2 ms (52 fps, 100 % of a core) | 20.0 ms (50 fps) |
| CPU, single | 3.0 ms | 18.6 ms (54 fps) | 20.5 ms (49 fps) |
| Vello on lavapipe, default | 30.9 ms | 205 ms (19 fps, 386 %) | 217 ms (17 fps) |
| Vello on lavapipe, single | 23.3 ms | 131 ms (8 fps) | 144 ms (7 fps) |

Scrolling produced one frame per wheel step (our input tool sent about 9 per second; no kinetic
scrolling), so the scroll column is the cost of one scrolled frame of a list. Where the time goes:

- **Whole-frame painting.** Every frame repaints and re-sends the whole window: the full-surface
  damage seen in step 11, and the animation cost scales with the window, not with the 96 px orb that
  pulses. The Visual tab is mostly a full-window gradient with a backdrop blur, so a pulse costs
  about 19 ms of CPU per frame at 1920x1080: close to one core for a small animation.
- **GPU path through the CPU.** Vello renders into a texture, the host reads it back into memory and
  copies it into a shared-memory buffer for the compositor. On lavapipe the rendering itself is CPU
  work, so these numbers overstate a real GPU's cost; but the readback and the copy remain on real
  hardware, and nothing is presented through dmabuf or a Vulkan swap chain on Linux.
- **What is fast.** Layout, the VM and text: the `perf` output shows incremental updates per node,
  phase times at start-up are single-digit milliseconds, and a scrolled frame of the list costs 3 ms
  of CPU at 1920x1080 on the CPU painter.

For D54 ("optimised for pure speed/performance") the shape is right below the painter and wrong at
the bottom: we would need damage tracking, partial repaint and a zero-copy GPU present on Linux,
which would be our work on the painted host.

## Developer experience

### The same screen in Contract and in React with Tailwind

The task screen as built (`apps/tasks/app.contract`, view and state; the TypeScript data module is
`apps/tasks/app.ts`):

```
component Tasks
  state newTask = ""
  resource version = dbVersion() as shape Version
  resource tasks = loadTasks(version.n) as shape Task[] else empty()
  mutation saved as shape Saved refreshes version
  derive left = tasks.filter(t => not t.done).length
  action editTask(v: string)
    newTask = v
  action addTask
    if newTask.trim() != ""
      send saved = addTask(newTask.trim())
      newTask = ""
  action toggle(id: string, done: bool)
    send saved = setDone(id, done)
  action poll
    refresh version
  task watch mount
    every(500, poll)
  view
    column padding=16 gap=12 height="100%"
      row gap=8
        input value=newTask input=editTask submit=addTask placeholder="New task" flex=1 min-width=0
        button press=addTask
          text "Add"
      text `${left} left of ${tasks.length}`
      list virtualized=true estimated-item-height=40 flex=1 min-height=0
        for t in tasks key=t.id
          row gap=8 align-items="center" padding=8
            input type="checkbox" checked=t.done change=toggle(t.id) aria-label=t.title
            text t.title flex=1
```

The same screen as a React developer would write it (written for this comparison, not run; `useQuery`
stands for the specs/10 live-query hook):

```tsx
export function Tasks() {
  const [newTask, setNewTask] = useState("");
  const tasks = useQuery<Task>("SELECT id, title, done FROM tasks ORDER BY id");
  const left = tasks.filter((t) => !t.done).length;
  const add = () => { if (newTask.trim()) { db.run("INSERT INTO tasks (title) VALUES (?)", [newTask.trim()]); setNewTask(""); } };
  return (
    <div className="flex h-full flex-col gap-3 p-4">
      <div className="flex gap-2">
        <input className="min-w-0 flex-1" value={newTask} placeholder="New task"
               onChange={(e) => setNewTask(e.target.value)} onKeyDown={(e) => e.key === "Enter" && add()} />
        <button onClick={add}>Add</button>
      </div>
      <p>{left} left of {tasks.length}</p>
      <VirtualList className="min-h-0 flex-1" items={tasks} estimate={40} keyOf={(t) => t.id}>
        {(t) => (
          <div className="flex items-center gap-2 p-2">
            <input type="checkbox" checked={t.done} aria-label={t.title}
                   onChange={() => db.run("UPDATE tasks SET done = ? WHERE id = ?", [t.done ? 0 : 1, t.id])} />
            <span className="flex-1">{t.title}</span>
          </div>
        )}
      </VirtualList>
    </div>
  );
}
```

What the separate language costs a developer, plainly:

- **A new language to learn and read**, with its own rules: indentation-structured views; CSS
  properties written as attributes (`flex=1`, `border-radius=16`); `not` instead of `!`; actions with
  no loops and no `await`; no user-defined functions inside views beyond `fn`; state, derive,
  resource, mutation, task, action as separate declaration kinds. React knowledge carries over in
  ideas (state, derived values, keys, controlled inputs) but not in syntax or tooling.
- **No JavaScript in the view or in actions.** Anything that is not a pure expression or an
  assignment goes through the data seam as an asynchronous request to TypeScript (or Rust), and the
  answer comes back as a declared shape. A React developer's habit of calling a function in an event
  handler becomes "declare a mutation, send it, let it refresh a resource".
- **Ecosystem.** No component libraries, no hooks libraries, no CSS frameworks; Tailwind classes do
  not exist (styles are CSS properties and `style` blocks). npm packages are usable only in the data
  module, and only pure-JavaScript ones (no Node built-ins, no DOM, no native addons).
- **Tooling is the project's own.** Editor support is a TextMate grammar (VS Code, Helix, Neovim
  configurations), a formatter (`contract fmt`, tested: it normalises spacing), diagnostics through
  `contract build --json` (tested: precise, with suggestions, for example "unknown name `cuont`; did
  you mean `count`?" and "`+` joins two strings, given `number` and `string`: write a template"), a
  `contract symbols` query (definitions and references, tested), and an opt-in TypeScript 7.1 beta
  "content mapper" that gives hover, go-to-definition, rename and some completion by mapping the file
  to virtual TSX (desk check; it needs `typescript@7.1.0-beta`). There is **no language server**.
  A community tree-sitter grammar exists; Expo does not maintain it.

What it buys:

- **Everything is statically known.** The compiler checks every name, type and shape across the view
  and the TypeScript module: a TypeScript source that returns `done: number` where the Contract says
  `done: bool` fails the build with a precise error (tested). The compiler warns about real UI mistakes
  (plurals, fixed widths that break at large text sizes, colours that ignore dark mode).
- **Plans that a native host can run without JavaScript**: the view is compiled to tables and
  bytecode executed by a Rust VM, so first frame does not wait for a JavaScript engine (median 23 ms
  wall here) and an action never waits for one.
- **Hot reload that keeps state by construction**: a new plan is diffed against the old one and
  compatible state carries over (tested, 9 of 9).
- **A uniform agent surface**: every node has a stable id, and the driver can read state, derives,
  pending requests and the computed style of any node, because all of it lives in the plan.

The language is small and well checked, and a coding agent writes it fluently (that is its stated
purpose). For a human React developer it is a second language with no ecosystem; the owner's
"not the biggest fan of DSLs" is the right reading.

### How logic attaches

- **TypeScript**: one module, `app.ts`, exporting `grants` (capabilities such as
  `sqlite.open app:/data/tasks.db`) and `answer(source, args, store, storage, native)`. The compiler
  generates `app.contract.d.ts` with the types of every source. Each `resource x = source(args)` or
  `send m = source(args)` becomes a request; the module answers with a promise. On native hosts the
  module is compiled to Hermes bytecode at build time and run on a worker thread.
- **Rust**: `exact new --rust` puts the data sources in a Rust crate instead (`contract rust` generates
  the shapes); not built here.
- **What TypeScript on Hermes can do here** (from `docs/reference.md` and `docs/modules.md`, and the
  SQLite part tested): SQLite through `storage.sqlite.open('app:/…')` with a grant, asynchronous, one
  open at a time per file (we queue them); `fetch` with a `net.fetch` grant; `setTimeout` on the app's
  clock; `@exact/child-process` for child processes (desk check, not tried); files through the storage
  API under the app's own directories. **Cannot**: Node or Bun built-ins (`fs`, `path`, `Buffer`,
  `process`), `setInterval` and `requestAnimationFrame` (refused), synchronous reads during render,
  npm packages that need Node, the DOM or native addons (the bundler refuses them), and no live query
  or change notification from SQLite. `Intl` on Linux has full ICU 74 data. It is not an ordinary
  Node or Bun process, and cannot be made one without changing Exact's executor.
- **Cost of the seam**: every `await db.execute(...)` is a separate request and reply between Hermes
  and the host (the logs show one "continuation" per statement). Our data module re-runs its schema
  statements on every open, so one poll is about nine round trips; that is our code's cost, not a
  floor, but the design makes chatty data code expensive.

### Friction we hit

- `exact new` starts a background `cargo build` of the compiler with full parallelism (we killed it and
  set two jobs). `bun exact.mjs dev` with a native window needs the web WebAssembly toolchain
  (a pinned nightly Rust with `rust-src`) and every crate of the whole workspace fetched, even when only
  the Linux host is wanted.
- A data module is required even for an app with no data (an `app.ts` exporting `grants` and an
  `answer` of the generated type); an empty file fails the build with TypeScript errors on a generated
  entry file.
- An `input` has no `dir` attribute (`direction="rtl"` works).
- The generated app's `AGENTS.md` tells coding agents that feedback to Expo is "required" and to keep
  a diary; it is opt-in in fact (default `ask`), and we turned it off (`EXACT_FEEDBACK=0`).
- Error messages are excellent throughout: the agent driver lists valid targets when one is wrong,
  says which requests are still in flight, and tells you which `clock` step would settle them.

## Can Exact be used without Contract?

**Not today, and not by the project's own policy.**

- There is no TSX, TypeScript or Rust way to write views. `rules/DEFERRED.md`: "React tier. The door
  stays open … We do not build it. No React Facet bindings, no RecipeIR generation … One authoring
  model, one set of bugs. … nothing runs JavaScript above [the data seam] — not in Contract, not in
  the tree, not before first pixel." The README says the same ("No JSX or React tier").
- **Is there a lower layer another front end could target?** Yes in principle: the plan. It is a
  declared table format with a bytecode, validated on load, and the hosts, the motion system, the
  driver and hot reload all work from it. A TSX front end could compile a **static subset** of TSX
  (components as functions of props and state, JSX as the view, event handlers limited to assignments
  and requests) into plans. It could not run arbitrary JavaScript in render or in handlers, because
  the hosts have nothing to run it with above the seam; so it would be "TSX syntax for Contract", not
  React.
- **What that would cost us.** The plan format changes daily (8,188 commits since 2026-11-02, a format
  digest that rejects any mismatch), its design is in a private corpus (`LLP` documents, cited
  throughout the code), and Expo says it does not want a second authoring model. We would be
  maintaining a compiler to a moving private target, or forking. Neither is attractive.
- **Rust-owned views** are also deferred ("No Rust-owned UI roots").

So for an owner who finds TSX acceptable and DSLs unwelcome, Exact is Contract or nothing.

## Architecture in plain terms

From the source and docs, checked against what the running host printed and logged.

- **Compiler and plan.** `contract/` (Rust, about 425,000 lines with tests) compiles `app.contract` in
  four passes to a **plan**: relational tables (nodes, styles, slots, derives, resources, actions,
  regions) plus bytecode pools for expressions and actions. Our demo's plan is 15 KB ("11 slots, 4
  derives, 4 resources, 13 actions, 76 nodes"). The plan format is declared in
  `plan/tables/format.json`; every plan carries a format digest that every reader checks, and loading a
  plan is a validation pass. A build embeds the plan in the binary; development builds can also load
  one from a file or URL (`EXACT_PLAN`, `EXACT_DEV_PLAN`).
- **VM.** Native hosts run the plan in a Rust interpreter (`runner/`, about 280,000 lines with tests):
  state slots, derives (recomputed by dependency), actions (bytecode, no loops, no await), tasks on the
  app clock. Rendering is incremental at the node level: the `perf` output counts, per source line,
  which instances were evaluated, unchanged, moved or rebuilt.
- **Logic.** TypeScript data modules run on Hermes (prebuilt "lean" bundle, bytecode compiled at build
  time) on an executor thread; Rust data modules run in-process. The VM never calls into JavaScript
  synchronously: requests go out, answers come back as new epochs. A busy TypeScript source therefore
  delays its own answer, not the UI (from the design and the logs; we did not run a deliberate stall).
- **Layout** is a vendored, patched Taffy (`kernel/`, flexbox and grid with CSS semantics); text layout
  and shaping are Parley, fontique and swash (pure Rust; fontconfig files are read as files, the
  library is not linked).
- **Painting.** The painted host (`host/painted/`, shared by Linux, Windows and Android) turns the
  kernel's output into a display list and paints it with Vello on wgpu (the default when an adapter
  exists), tiny-skia on the CPU, or "ink", Exact's own instanced painter (wgpu, Metal or D3D11; the
  Windows default, opt-in on Linux). **Motion** (transitions, springs, layout transitions, keyframes)
  runs in `exact-motion` on a seekable clock inside the host, not in the logic thread.
- **Presenting on Linux.** The window is winit (Wayland or X11); every frame, whatever the painter, is
  copied into a shared-memory buffer through softbuffer and committed with a full-surface damage
  rectangle. The Vello path renders into a GPU texture and reads it back to the CPU first
  (`host/painted/src/gpu.rs`, `host/linux/src/window.rs`). Only Android presents Vello's output
  directly to a swap chain. There is also a full-screen DRM/KMS mode (dumb buffers, or direct Vulkan
  display) and a VNC mode.
- **Threads.** Minimal app on the CPU painter: 11 threads; the demo: 15 on the CPU painter, 35 to 36 on
  Vello with lavapipe (lavapipe's own threads included).
- **What stalls when logic is busy** (from the design and logs; we did not run a deliberate stall).
  Contract actions and derives run in the VM with the host's frame loop, so a pathological derive (for
  example filtering a very large array) would delay input and frames; data-module work runs on the
  executor and only delays its own answer. Our demo's derives (including over the 10,000 rows) caused
  no visible stalls.

## The Linux host, and what owning it would mean

**Size and activity** (lines of source including tests, `main` at `5b829f7`; commits from the GitHub
API for the last 30 days):

| Part | Lines | `#[test]` | Commits, last 30 days (all time) |
| --- | --- | --- | --- |
| `host/linux` (window, input, DRM/KMS, VNC, AT-SPI glue) | 32,000 | 227 | 87 (300) |
| `host/painted` (shared by Linux, Windows, Android: presenter, painters, text, accessibility tree) | 497,000 | 5,165 | 931 (998) |
| `host/apple` (Swift and Rust) | 847,000 | – | 1,901 (2,422) |
| `host/windows` | 44,000 | – | 143 |

The Linux-specific part is small because almost everything is in the shared painted host, which is
very active. The README's "Works: a window, painting, basic input" undersells it: in our run IME,
AT-SPI, right-to-left editing, virtualised lists, transitions, springs and backdrop blur all worked.
What is missing on Linux, by the README and our run: layer shell, partial repaint, direct GPU
presentation, a live agent attach to a running window (the `attach` feature exists but no build
turns it on: "No Linux display has one yet"), the light/dark `check`, a file picker ("The live Linux
picker is unavailable"), the Markdown editor (plain source), and a Thai/Lao/Khmer/Myanmar word
segmenter.

**D55 framing: how easy would it be for us to build our own** text input, input methods,
accessibility and agent access on this host?

- *Text input and IME*: the host already owns its text fields (painted, with Parley editing) and wires
  winit's `text-input-v3` (pre-edit, commit, cursor area). Replacing it with our own would mean
  replacing the painted field and the `window/input.rs` glue; the presenter already has a "hosted
  field" mechanism (Android's `EditText`, Windows' RichEdit) that could host our own field instead.
- *Accessibility*: AccessKit is fed from the presenter's own tree (`presenter/accesskit*`); swapping
  the AT-SPI adapter for our own protocol is a small, contained change (`window/accessibility.rs` is
  129 lines). The tree itself is good: ids, roles, names, values, actions.
- *Agent access*: the driver's vocabulary (tree, state, layout, logs, clock, perf) comes from the
  plan and the runner, so it is uniform; but on Linux it drives a **headless second instance** of the
  app with its own store, not the window the user sees. Our agents would need the attach path
  finished (a socket into the running window's runner), which exists in code but is off.
- *Layer shell and presentation*: winit has no layer shell, so the shell would need either a winit
  fork or a second windowing backend (smithay-client-toolkit is already a dependency, so a layer
  surface is feasible), plus a damage-aware present and a zero-copy GPU path (dmabuf or a Vulkan
  swap chain) to meet D54.

In effect, to use Exact for our shell we would be writing the Linux window layer (`host/linux`,
32,000 lines) ourselves and modifying the presenter's present path in `host/painted`, while tracking
a shared crate that changes about 30 times a day. The design makes the pieces separable; the pace and
the private design corpus make owning a fork expensive.

### 7. Layer shell

Not possible today. No file in the tree mentions `zwlr_layer_shell` or layer shell; windows are
created by winit 0.30, which has no layer-shell support. What it would take: a layer-surface
backend in `host/linux` built on smithay-client-toolkit (already in the dependency tree via
sctk-adwaita), feeding the same softbuffer or Vulkan surface; input and output scale handling for
that surface; and an Exact-level notion of anchors, exclusive zones and keyboard interactivity in
`app.json` or Contract. A few weeks of work by our estimate, in a part of the tree we would then own.

## macOS and Windows (desk check)

- **macOS**: an AppKit host in Swift (about 700,000 lines of Swift plus 120,000 of Rust in
  `host/apple`, shared with iOS). Real AppKit controls: text fields are `NSTextField`,
  `NSSecureTextField`, `NSSearchField` and `NSTextView` (322 references to `NSTextView`, 145 to
  `NSTextField`), buttons are
  `NSButton`, tables `NSTableView`. This satisfies D053 (dictation and system text services find real
  text fields), and is the most complete host in the project by size and activity.
- **Windows**: the painted host (same as Linux) with "ink" as the default painter, controls painted in
  a neutral style, and text fields hosted as RichEdit controls for UI Automation and the input stack.
  README status: "Early".
- **Android** (not asked, but relevant to D053's pattern): native `EditText` fields hosted over the
  painted canvas (`host/painted/src/presenter/hosted.rs`). That "hosted native field over a painted
  surface" mechanism is the one we would want on any painted host.

So the cross-platform story is real and leans the right way for D053: native controls where the
platform has them, painting elsewhere. But a Contract app on our OS and on macOS would not look the
same: AppKit controls on one, painted controls on the other. Our own style "defined once" (D049)
would apply fully only on painted hosts; on macOS Exact deliberately uses the platform's look
(`app.forma` design tokens adjust it within limits).

## Maturity and risk

- **Age and cadence.** Public since 2026-11-02 ("Initial public release"; the history before it was
  squashed, so the code is older than its public history). 8,188 commits on `main` in six weeks, about
  1,060 in the last seven days. Pre-1.0, "changes daily", no packaged release: an app builds against a
  checkout of the repository. 6,175 stars, 232 forks, 206 open issues at the time of writing.
- **Who.** Expo. Commits are dominated by two maintainers (about 4,700 and 1,000) and accounts that
  are explicitly agents (for example an `ide-agent` account with 165), plus a bot. Funding is Expo's;
  `exact new` prints links to Expo's cloud services (AppDrop, Exact Build) for distribution, which
  suggests the business model.
- **Agent-written code.** CONTRIBUTING: "Most of Exact is written by coding agents under the
  maintainers' direction." Pull requests are reviewed "usually with agents from more than one model
  family"; changes over about 1,000 lines must agree scope first. Issues filed automatically by
  users' agents are "100% fine and encouraged". The churn and size (the painted host alone is half a
  million lines) are consistent with that.
- **Private design documents.** Code and docs cite "LLP" design documents throughout (for example
  "LLP 1015 §7" in the driver's own output); CONTRIBUTING says the corpus is private. Outside
  contributors, and we, cannot read the reasons behind the code.
- **Licences.** Exact is MIT. Of the 441 crates in the demo's Linux build, all are MIT, Apache-2.0,
  BSD, ISC, Zlib or similar except: MPL-2.0 (`cssparser`, `dtoa-short`), Unicode-3.0 (the ICU4X
  crates, `zerovec` and friends), CDLA-Permissive-2.0 (`webpki-roots`) and IJG (`jpeg-encoder`). All
  are permissive or weak copyleft at file level; none is GPL. Hermes is a prebuilt C++ library (MIT)
  and on Linux links ICU 74 data. Full list: `results/licences.txt`.
- **Vendored forks.** Taffy, Parley, fontique, wgpu-hal, Vello (canvas), accesskit-windows, ureq,
  rapier3d and Expo's "ibex" Hermes bindings are vendored and patched in-tree: upgrades come only
  through Exact.
- **Telemetry.** We found and turned off one channel: the "authoring diary", feedback notes that an
  app's coding agent keeps and sends to an Expo endpoint; default `ask`, off with `EXACT_FEEDBACK=0`
  (set for every run). Expo Observe (performance monitoring) is per-app opt-in and was not enabled.
  `deploy.store.linux` is `"0"` in a new app, so the Linux binary has no over-the-air update store.
  We saw no network traffic attempted by the app beyond the dev loop (we did not capture packets; the
  container run used `--network none` and worked). Nothing was sent to the Exact project from this
  proof.
- **Risk summary.** A large, fast-moving, agent-written codebase from a single company, with private
  design rationale, no releases and a strong opinion against the authoring model our owner prefers.
  Adopting it would tie our platform's UI to Expo's roadmap; forking it would mean owning half a
  million lines of painted host.

## Offline, pinned build

- Rust 1.100.1 and Bun 1.4.2 are pinned (`rust-toolchain.toml`, `package.json`); `Cargo.lock` and
  `bun.lock` are committed; `cargo fetch --locked` works.
- **Hermes is not built from source.** `exact setup` downloads prebuilt, sha256-pinned bundles from
  GitHub releases of `expo/ibex2` (tag `hermes-vanilla-d412d3bd8512-v7`) into
  `~/.cargo/hermes-lean-sys/` (110 MB here); builds then run with `HERMES_LEAN_SYS_OFFLINE=1`. The docs
  say not to resurrect "Exact's deleted private source builder", so there is no in-tree way to build
  Hermes from source. For our from-source, offline base this is the main obstacle: we would need our
  own Hermes build matching the bundle's ABI (Hermes itself is open source; the "lean" API and
  attestation are Expo's).
- `setup` also installs a nightly Rust with `rust-src` (for the WebAssembly web host), `wasm-bindgen-cli`
  through `cargo install`, Binaryen (sha256-pinned download), Playwright's Chromium, and game SDK
  assets. None is needed to build a Linux app, but the native dev loop needs the WebAssembly toolchain.
- **Build cost.** First Linux build of an app: 10 min 42 s wall (20 min CPU) at two jobs, about 470
  crates; each further app about 1 to 2 minutes; an app rebuild about 35 s. The target directory grew
  to 14 GB for three apps, the compiler and the dev-loop attempt. The binary is 105 MB unstripped,
  80 MB stripped (full ICU data and Hermes are in it).
- **Dependencies on our base.** The binary links only glibc, libstdc++ and libgcc; it loads
  `libwayland-client` (and the X11/xcb libraries) at run time, and Vulkan when the Vello or ink painter
  is chosen. No GTK, GLib, Pango, Cairo, fontconfig library or portal library (D54): `cargo metadata`
  has none of `gtk`, `gdk`, `glib`, `gio`, `pango`, `cairo`, `atk`, `rfd` or `ashpd`; decorations come
  from sctk-adwaita (pure Rust), portals and AT-SPI go over zbus.

## Verdict per requirement

| # | Requirement | Verdict |
| --- | --- | --- |
| 1 | Platform vendor: our own style, defined once | **Partly.** `app.forma` design tokens and `style` blocks give one place for a style, and painted hosts draw whatever we define. But the style is per app, not per platform, and on macOS Exact uses AppKit's look on purpose. Owning a platform-wide style would mean owning the painted host's control drawing. |
| 2 | Framework for outside developers, one codebase, native on our OS, also macOS and Windows | **Strong on reach, weak on authoring.** One Contract source runs on web, macOS, iOS, Android, Linux and Windows hosts, with real AppKit controls on macOS. Developers must learn Contract; there is no package ecosystem for views. |
| 3 | State of the art vs macOS: animation, accessibility, agent control | **Animation good** (transitions, springs, layout transitions, keyframes, backdrop blur, all on CPU and GPU). **Accessibility good on Linux** (AT-SPI tree with ids, roles, values, actions). **Agent visibility the best seen**: state, derives, pending requests, computed style and source line of any node. But on Linux the driver runs a headless copy, not the user's window. |
| 4 | DX close to React; hot reload keeping state | **Hot reload: yes** (0.6 to 0.8 s, state kept, for Contract edits). **Close to React: no**: a separate language, no JSX, no hooks, no component ecosystem. |
| 5 | App code in TypeScript and Rust; Node or Bun preferred | **Rust: yes. TypeScript: only on embedded Hermes**, only below an asynchronous seam, no Node or Bun APIs, pure-JS npm packages only. |
| 6 | Native, not web; state-of-the-art start-up, memory, speed | **Native: yes. Start-up: best measured** (median 23 ms wall, 22 ms CPU, minimal app on the CPU painter). **Memory: poor** (63 MB PSS minimal at 800x600, 42 MB with one malloc arena; more than every Rust candidate but GPUI, between React on Bun and on Node). **Frame cost: high** (full-frame repaint; Vello through readback). |
| 7 | GPU-first with CPU fallback; Wayland; layer shell | **GPU and CPU: both work**, chosen automatically. **Wayland: yes.** **Layer shell: no.** GPU path is not zero-copy on Linux. |
| 8 | Full text, i18n, input methods | **Yes** for the scripts and IME we tried; full ICU in Hermes on Linux. Gaps: no Thai word segmenter on Linux; fontconfig rules ignored. |
| 9 | Battery: partial repaint, no work when idle | **Idle: yes** (no frames, no caret blink, near-zero CPU). **Partial repaint: no** (whole-buffer damage, whole-frame paint). |
| 10 | SQLite live queries driving the UI | **No live queries.** SQLite works through the storage API, asynchronously; reflecting another process's writes needs polling (we polled a trigger-kept version row every 500 ms). |
| 11 | MIT; built from source offline with pinned inputs | **MIT: yes. Offline from source: no for Hermes** (prebuilt, pinned bundles only); everything else is pinned and fetchable. |

## Bugs and gaps hit

Bugs (observed, not reported upstream):

- **Row overflow at 800 px.** In the task app, an `input flex=1 min-width=0` beside a button in a
  `row` lays out about 50 px wider than an 800 px window, so the "Add" button is clipped at the right
  edge (`results/bench/shots/exact-tasks-*-800x600-3s.png`). Not investigated further; it may be a
  min-content rule for inputs that `min-width=0` does not override.
- **fontconfig selections ignored** (`<selectfont>`, `<rejectfont>`), as above.
- **The dev loop's native path needs the whole web toolchain** (nightly Rust with `rust-src`, the full
  workspace's crates), even for a Linux window.
- **Headless agent fonts differ from the window's.** A screenshot through the driver uses a different
  sans-serif and shows no colour emoji (`results/step5-agent-screenshot-dark.png` against the window
  shots), so the driver's screenshots are not what users see on Linux.

Gaps (missing, by design or not yet built), each with the step that found it:

- Layer shell (7). Partial repaint and damage tracking on Linux (11). Zero-copy GPU presentation on
  Linux: Vello renders then reads back (1, 11). Live agent attach to a running Linux window (5).
  `check`/`verify` on Linux (5). Live queries or change notification from SQLite (3). A language
  server for Contract (4). A TSX or React authoring path (4). Hermes from source (offline build). A
  Linux file picker (desk). Thai/Lao/Khmer/Myanmar word segmentation on Linux (desk). Caret blink
  (11; arguably a feature for battery).

Time spent on gaps: the native dev loop (TypeScript hot reload) was abandoned after two attempts
(crate fetch fixed; then it required the nightly WebAssembly toolchain), well inside 30 minutes.

## What is in this folder

- `apps/demo/` — the demo (`app.contract`, `app.ts`): tabs Basics, Tasks, 10,000, Text, Visual.
- `apps/tasks/` — the task screen alone, for the benchmark. `apps/min/` — the minimal app (a heading
  and a counter button; the empty data module the build requires).
- `dev/session.sh`, `dev/input.sh`, `dev/ime.sh`, `crates/vinput/` — the headless sway session at a
  chosen scale, real pointer and keyboard input through a wlr virtual pointer and `wtype`, and fcitx5
  (adapted from the GTK proof, which credits the Dioxus proof).
- `dev/run.sh` — launch a built app in the session. `dev/devloop.sh` — start or stop `bun exact.mjs dev`.
- `dev/atctl.py` — a small AT-SPI client (tree, get, click, set-text, focus), from the GTK proof.
- `dev/fonts.sh`, `dev/fonts/*.conf` — step 6's font configurations.
- `dev/hot-reload.py` — step 10. `dev/damage.sh` — step 11. `dev/scroll.sh` — frame cost while
  scrolling and animating at scale 1.5. `dev/container-run.sh`, `dev/container/Containerfile` — step 9.
- `dev/bench-exact.py`, `dev/bench-all.sh`, `dev/summarize-exact.py` — desktop/bench's measurements on
  these apps (imports `desktop/bench/bench.py` unchanged).
- `results/` — screenshots, driver and AT-SPI transcripts, damage and idle logs, hot-reload timings,
  licence list; `results/bench/` — the raw benchmark JSON lines, `summary.md` and the screenshots the
  benchmark took.

To reproduce, in the machine: fetch Exact's source (commit above), run its Hermes installer and
`bun scripts/exact.mjs new <dir>` for each app, copy `apps/<app>/*` in, and run `bun exact.mjs linux`
with `CARGO_BUILD_JOBS=2` and `EXACT_FEEDBACK=0`; then `dev/session.sh start 1.5` and the scripts above.
