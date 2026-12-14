# React in TypeScript driving GTK 4 (GTKX): a time-boxed proof

Question from the owner: "What about GTK 4 itself? I believe there are projects to drive it with
React." This proof answers it with evidence, against the owner's requirements (D40 to D48, D119)
and side by side with the React-on-Blitz proof (branch `spike/react`, section 10.5 of
[02-desktop-environment.md](../../specs/02-desktop-environment.md)). Nothing here is a decision.

Run on 2026-12-14 in one OrbStack Linux machine (Fedora 44, aarch64, 9 vCPUs, no GPU), GTK
4.22.5, Node 26.15.0, Bun 1.4.5, GTKX 2.4.0. CPU rendering (`GSK_RENDERER=cairo`) throughout,
as in `desktop/bench`.

## Verdict

**React on GTK 4 works today, through GTKX. It is the most complete React desktop stack seen in
these proofs, but it falls short on memory, on threading and on reach.**

What works:

- Every demo step ran on it with real input:
  - a virtualised 1,000-row list;
  - a layer-shell panel;
  - a custom theme that does not look like Adwaita;
  - Fast Refresh that keeps state (median 100 ms);
  - right-to-left editing and a Pinyin input method;
  - an AT-SPI tree that an outside agent drove by id.
- GTK provides what the Blitz proof had to build or did without: real text entry, IME,
  accessibility, list views and partial repaint.
- Our style can be applied to every app as a GTK theme, with no per-app work (D49, tested).

What falls short:

1. **Memory.** The task list takes 130 MB of PSS at 800x600, against 79 MB for React on Blitz
   and 29 MB for GTK in C. Each further app adds 55 to 76 MB.
2. **Start-up.** At best 140 to 250 ms of CPU, about 2 to 3 times React on Blitz.
3. **One thread.** GTK runs on the JavaScript thread. While JavaScript is busy, animation,
   scrolling, typing feedback and the accessibility bus all stop: 0 frames were drawn during a
   2 s stall. On macOS, animation would keep running.
4. **Reach (D50).** Linux only. A port to macOS and Windows looks plausible, but nobody has done
   it.
5. **Dependency risk.** One author, the MPL-2.0 licence, and about one major version a month.

For first-party apps on our own OS, it is a credible option, provided the memory cost is
acceptable and apps keep heavy work off the main thread. It is not yet the cross-platform,
state-of-the-art framework that D50 and D51 describe. To get there, we would have to adopt and
port a young project with one author, and we could not change its threading model.

## 1. Survey: what drives GTK 4 from React today

| Project | How it binds to GTK | Runtime | GTK 4 | Licence | Maintainers, activity | Maturity |
| --- | --- | --- | --- | --- | --- | --- |
| **GTKX** (`gtkx-org/gtkx`, npm `@gtkx/*`) | Own React reconciler; TypeScript bindings generated from GIR at build time; a Rust Node-API addon (napi-rs) calls C through libffi, one native call per property write or method call; GLib's main context is driven from inside Node's libuv loop on the JS thread | Node 26.7+; Bun and Deno through a helper thread | Yes (4.20+), plus libadwaita 1.8+ (required) | MPL-2.0 | One main author (about 1,730 of about 2,080 commits; the rest bots and five occasional contributors). Created April 2025; 2.0 to 2.4 released between 2 and 10 December 2026; about 100 commits in the three days before this proof; 494 stars | Most complete by far: every GIR class is a JSX element (codegen), collection views (ListView, GridView, ColumnView), Fast Refresh, Vitest with real widgets, MCP inspector, packaging, i18n, animation, docs site |
| `react-native-gtk4` (same author) | React renderer on node-gtk | Node | Yes | MPL-2.0 | Archived 2025-12; superseded by GTKX | Dead |
| `react-native-gtkx` (`itsmepetrov`) | React Native API on top of GTKX | Node | Yes | MIT | One author, 10 stars, last push 2026-11 | Experiment |
| node-gtk (`romgrk/node-gtk`) | GObject-Introspection bindings for Node (no React renderer of its own) | Node 22 to 26 | Yes (now ships prebuilt GTK 4) | MIT | 580 stars, last push 2026-07, 73 open issues | Bindings only; a React layer would be ours to write |
| `@reactgjs/renderer` (`react-gjs/renderer`) | React renderer for GJS (SpiderMonkey) | GJS, not Node | No: its components are GTK 3 | MIT | Last push 2025-04, "early development" | Not usable for GTK 4 |
| `craig0990/react-gjs`, `selaux/react-gtk` | Experimental reconcilers on GJS | GJS | No | various | Inactive since 2021 or earlier | Dead |
| gnim (`Aylur/gnim`), gsolid | JSX with signals (not React) on GJS | GJS | Yes | MIT, Apache-2.0 | Active (gnim) | Not React and not Node: fails D44 |

**Strongest: GTKX**, and it is not close. It is the only one that is React (not React-like), on
Node with full Node APIs (D44), on GTK 4, maintained, and complete enough to build the whole
demo without touching its source. The others are dead, GTK 3, GJS rather than Node, or bare
bindings. Its risks are its bus factor (one author) and its pace (a major version every few
weeks: 1.x to 2.4 within this year), covered in section 14.

**Licence.** GTKX is MPL-2.0: file-level copyleft. An MIT app can depend on it and ship it
unchanged; files of GTKX we modify must stay MPL-2.0 and be published. That is compatible with
D122 (the project is MIT) but means GTKX itself can never become MIT code of ours. Everything
else used: React (MIT); GTK 4, GLib and libadwaita (LGPL-2.1-or-later, dynamically linked);
gtk4-layer-shell (MIT); Node (MIT); Bun (MIT, embedding LGPL-2 JavaScriptCore); SQLite through
`node:sqlite` / `bun:sqlite` (public domain); fcitx5 (LGPL-2.1-or-later, test only); wtype (MIT,
test only); the virtual pointer helper (MIT OR Apache-2.0, copied from the React-on-Blitz proof).
GTKX's dev tooling pulls in Vite, Rolldown, SWC, Oxc and the React Compiler (MIT); the
production bundle lists its bundled licences in `dist/BUNDLED-NOTICES`.

## 2. Steps

Evidence is under `results/`; every screenshot is the real 800x600 window in a headless sway
session. Pointer clicks are real pointer events from a virtual pointer device (`tools/vpointer`,
`tools/atspi.py clickxy`); keys are real key events from a Wayland virtual keyboard (`wtype`).

| # | Step | Result | Evidence |
| --- | --- | --- | --- |
| 1 | Survey | **Done**: GTKX is the only live React-on-GTK 4 renderer on Node | section 1 |
| 2a | Counter with real pointer clicks | **Works** | `step2a-counter.png`: three clicks, "Clicked 3 times"; `steps.log` |
| 2b | Text field filtering a scrolling list; Arabic, Hebrew, CJK, Korean, emoji, a ZWJ sequence, mixed direction | **Works** | `step2b-filter-an.png` (typed "an", 5 of 40), `step2b-scrolled.png` (wheel scrolling, emoji and mixed-direction rows) |
| 2c | SQLite task list on the 10-reactive-data pattern (add, toggle, filter, rename, delete; only the touched row re-renders) | **Works** | `step2c-added/toggled/filter-done/renamed/deleted.png`; the `rN` badge on each row counts its renders: the toggled row goes to r2, the renamed row to r4 (edit, rename, done), every other row stays r1. `node:sqlite` (Node) and `bun:sqlite` (Bun), in process. The data layer (`src/db/`) is the React-on-Blitz proof's, unchanged but for one import |
| 2d | 1,000-row list on GTK's virtualised list view | **Works** | `step2d-1000-rows.png`, `step2d-1000-rows-scrolled.png`. `ListView` from `@gtkx/components` wraps `Gtk.ListView`; only the visible rows exist as widgets (14 rows in the accessibility tree out of 1,000, `step5.log`) |
| 2e | Panel anchored to a screen edge through layer-shell | **Works with caveats** | `step2e-panel.png`: a React-rendered `GtkWindow` anchored top, left and right with an exclusive zone (the app window moved down 34 px); a real click on its button counted. Needs `LD_PRELOAD` of `libgtk4-layer-shell.so` (GTKX issue 1197) and a 30-line element behaviour of our own (`src/elements.ts`, from GTKX's guide) |
| 2f | Custom-themed screen: rounded corners, soft shadows, a transition; not Adwaita | **Works** | `step2f-theme*.png`: gradient card, layered shadows, a CSS transform+shadow transition caught mid-way, a `GtkRevealer` slide, a keyframe pulse. The whole app is styled by `src/theme.css`, which starts with `* { all: unset; }`; nothing of Adwaita's look remains |
| 3 | Hot reload keeping state | **Works** | `hmr.jsonl`, `step3-hmr-run*.png`; section 3 |
| 4 | Styling experience | **Works with caveats**: no utility classes; layout is widget props | section 4, `step4-gtk-css-probe.json` |
| 5 | AT-SPI tree, stable ids, act by id from outside | **Works with caveats** | `step5-a11y-tree.json`, `step5.log`, `step5-before-act.png` → `step5-after-act.png`; section 5 |
| 6 | Right-to-left editing; an input method | **Works** | `step6-*.png`, `step6.log`: Arabic and Hebrew typed, caret moved inside an RTL run; fcitx5 Pinyin preedit with candidate list, "你好中文" committed; section 6 |
| 7 | Measurements with the desktop/bench method | **Done** | `results/bench/*.jsonl`, `results/bench/summary.md`; section 7 |
| 8 | The boundary: per-call FFI or batched; what stalls when JS is busy | **Done** | `step8.log`, `step8-*.png`, `ffi-bench.jsonl`; section 8 |
| + | Same bundle under Bun | **Works** | `runtime-bun-counter.png`: real click counted under Bun 1.4.5 with `bun:sqlite`; measured in section 7 |


## 3. Hot reload

`gtkx dev` runs Vite in one process and the app in a second (`gtkx-dev-runner`), with React
Fast Refresh. It worked out of the box; nothing was added for it (the React-on-Blitz proof had
to write its own Vite module-runner setup). The measurement repeats the React-on-Blitz proof's
three edits on the task screen (`tools/hmr.mjs`): text typed into the "New task" field
(`useState`) is the state checked; save time is taken just before writing the file, frame time
from the window's GdkFrameClock `after-paint` for the first frame after the refresh commit.

| Edit | Save to frame on screen (3 runs) | Median | Component state |
| --- | --- | --- | --- |
| Style (`style={{ color, letterSpacing }}` on the heading) | 337, 100, 86 ms | 100 ms | **Kept** |
| Logic in an event handler (`addTask(title.toUpperCase())`) | 142, 101, 99 ms | 101 ms | **Kept**; the new handler ran (`step3-hmr-run*-handler-effect.png`: the next task arrived upper-cased) |
| Shape of state (a new `useState` hook) | 308, 98, 104 ms | 104 ms | **Reset for `Tasks` only** (React's rule: a changed hook signature remounts the component). Tasks, filter and tab, held in SQLite, survived |

Load average 0.6 to 1.0 during the runs. The first edit of a session is slower (Vite's first
transform). The React-on-Blitz proof measured a median of 153 ms (84 to 831 ms) for the same
edits with the same outcome for state. Every row re-renders on a refresh (the `rN` badges step
up), as React Fast Refresh does everywhere.

Two things GTKX adds without being asked: the **React Compiler** runs on app code by default (it
skipped three of our functions with warnings, harmlessly), and an **MCP server** (`@gtkx/mcp`)
lets a coding agent inspect and click the running dev app. Hot reload exists under Node only;
the production bundle runs under Bun as well.


## 4. Styling: what a React developer writes

**Layout is widget props, not CSS.** GTK CSS has no `display`, `flex`, `grid`, `gap`, `width`
or `height` (`step4-gtk-css-probe.json`). A layout is a tree of `GtkBox` (orientation, `spacing`,
`homogeneous`), `GtkGrid`, `GtkCenterBox`, `GtkOverlay`, `GtkScrolledWindow`, `GtkPaned`, and per-
widget `hexpand`/`vexpand`, `halign`/`valign`, `marginStart`/`marginEnd`/`marginTop`/`marginBottom`.
This is closer to React Native's model than to the web's, and more verbose:

```tsx
<GtkBox orientation={Gtk.Orientation.VERTICAL} spacing={10} cssClasses={["card"]} vexpand>
  <GtkBox spacing={8}>
    <GtkEntry hexpand placeholderText="New task…" text={draft} onChanged={(e) => setDraft(e.getText())} />
    <GtkButton cssClasses={["primary"]} label="Add" onClicked={submit} />
  </GtkBox>
</GtkBox>
```

against `<div className="flex flex-col gap-2.5 p-4 rounded-2xl shadow">` with Tailwind. There
is no wrapping (flex-wrap), no percentage sizes, no `justify-content: space-between` (a
`hexpand` spacer or `GtkCenterBox` instead), and no responsive breakpoints in CSS
(`@media (min-width)` is rejected; `Adw.Breakpoint` exists but we do not want Adwaita).

**Paint is CSS, and GTK's CSS is good at it.** Three ways to apply it, all supplied by GTKX:
a `style` prop with camelCase properties per widget (`style={{ background: c }}`), `css`/`cx`
from `@gtkx/css` (Emotion-style generated classes) and plain `.css` imports
(`import "./theme.css"`), which is what this proof uses. Supported and used here: custom
properties and `var()`, `calc()`, `rem`, `oklch()`, `color-mix()`, relative colours,
`border-radius`, multi-layer `box-shadow` (also built from variables), gradients, `filter`,
`transition`, `@keyframes`, `transform` (translate, scale, also from variables), `outline` for
focus rings, `@media (prefers-color-scheme)` and, on GTK 4.22, reduced motion. Rejected:
`@layer`, `@property`, `:where()`, `:is()`, nesting, `text-overflow` (ellipsizing is a label
property), `width`/`height` (`min-width`/`min-height` exist).

**Utility classes.** None exist for GTK and GTKX ships none. Tailwind's output cannot be loaded
as is: v4 wraps everything in `@layer`, declares `@property` and uses `:where()`, all three
rejected by GTK. A paint-only utility set (`bg-*`, `text-*`, `rounded-*`, `shadow-*`, `p-*`,
`m-*` as margins, `min-w-*`, `opacity-*`, `transition-*`, `hover:`/`focus-visible:` variants)
would parse fine (escaped class names such as `.hover\:bg-red:hover` and `.w-1\/2` are accepted),
so a generator in the manner of the encre-css work in 10.10 is feasible for paint. Layout
utilities (`flex`, `gap-*`, `grid-*`, `w-*`, `justify-*`) cannot be CSS at all; they would have
to become components or props (`<Row gap={2}>`, `<Col>`), the React Native route. Estimate: a
paint-utility generator plus a handful of layout components, 1 to 2 weeks; we would own it.

**Theme.** Starting from `* { all: unset; }` removes every rule of GTK's built-in theme and of
libadwaita's stylesheet (GTKX loads and initialises libadwaita even when no `Adw*` element is
used), so the look is entirely ours (`step2f-theme.png`). The cost is that every widget we use
must be styled from scratch, including carets, selections, scrollbars and focus rings. Flathub
GTK apps (D124) will keep their own Adwaita look regardless.


## 5. Accessibility and agents

- **The tree is GTK's own AT-SPI tree**, the one Orca reads: roles, names, states, actions,
  text and editable text (`step5-a11y-tree.json`). Nothing was written for it.
- **Stable ids need a small workaround.** GTK 4 exports a widget's *buildable id* as AT-SPI's
  `AccessibleId`, but not its `name`, and `gtk_buildable_set_buildable_id` is not public API.
  A 10-line element behaviour (`src/elements.ts`) writes every JSX `name` prop through the
  `GtkBuildable.set_id` interface slot (GTKX's `callVfunc`), which is what GtkBuilder does. After
  that, 32 controls on the task screen carry stable ids (`tab-tasks`, `task-3-toggle`, ...).
- **Acting by id from another process, with no pointer or keyboard input, works**
  (`tools/atspi.py`, `step5.log`): switch tab, set the new-task field's text through
  `EditableText`, press Add, toggle task 1, all by id; 4 to 8 ms per AT-SPI call. Ten clicks by
  id on the counter gave "Clicked 10 times". The before/after screenshots show the result.
- **Caveats found.** (1) The `click` action on a `GtkButton` emits `clicked` about 250 ms later
  (GTK's activate animation), and two actions inside that window coalesce into one. (2) Bounds
  from `Component.GetExtents` are relative to the parent widget, not the window, so an agent
  cannot turn them into screen coordinates. (3) A virtualised list exposes only its realised rows
  (14 of 1,000), so an agent must scroll to see more, as a screen reader does. (4) A button with
  a text label ignores `accessibleLabel` (GTK's rule), so our "✓" checkbox button is announced
  as "✓"; a real app would use `GtkCheckButton`. (5) While JavaScript is busy, the accessibility
  bus is not served (section 8).
- GTKX's own testing library and MCP server query the same tree by role and name inside the
  process; neither was needed for the out-of-process path.


## 6. Text and input

- **Complex text** is Pango with HarfBuzz and fribidi: Arabic, Hebrew, Chinese, Japanese,
  Korean, colour emoji and a ZWJ sequence render (`step2b-scrolled.png`, list rows), with fonts
  found by fontconfig.
- **Right-to-left editing works** (`step6.log`, `step6-rtl-*.png`): "مرحبا بالعالم" typed with
  real keys; Home then Left twice then "X" gave "مرXحبا بالعالم", i.e. the caret moves visually
  inside the RTL run as it should; Hebrew mixed with Latin and digits ("שלום עולם abc 123") is
  laid out in bidi order. The entry stays left-aligned because the widget direction follows the
  locale (LTR here); that is GTK's normal behaviour.
- **An input method works**: fcitx5 5.1.25 with Pinyin through its GTK 4 module
  (`GTK_IM_MODULE=fcitx`), triggered with Ctrl+Space. Typing "nihao" showed the preedit with the
  candidate list (`step6-ime-preedit.png`); space and "1" committed "你好中文"
  (`step6-ime-committed.png`). Nothing in GTKX or the app is involved: it is GTK's IM support.
  Not tried: the Wayland `text-input-v3` path (sway's input-method relay), which is what a real
  session would use.
- Test-harness note: every `wtype` call creates a new virtual keyboard and the app loses the
  first key after it, and a new keyboard resets the IM preedit; scripts therefore send each
  sequence in one `wtype` call with a leading pause.


## 7. Measurements (desktop/bench method)

**Method.**

- `bench/bench_gtkx.py` imports `desktop/bench/bench.py` unchanged and adds the GTKX candidates.
- `bench/run-all.sh` runs the memory, rows and start-up phases:
  - at 800x600 and 1920x1080;
  - in the default configuration and pinned to one CPU;
  - with a GTK 4 reference in C (`gtk-min`) measured in the same session.
- The app is the production bundle from `gtkx build`, run with `NODE_ENV=production` and
  `GSK_RENDERER=cairo`.
- "Minimal" is a label and a button, with no stylesheet. "Task list" opens the demo on its
  task list.
- Raw data: `results/bench/*.jsonl`. All tables: `results/bench/summary.md`.

**Load.** The machine has 9 vCPUs. The 1-minute load average was:

| Phase | Load |
| --- | --- |
| Memory, 800x600 | 0.2 to 0.5 |
| Memory at 1920x1080, rows, start-up | 1.3 to 6.6 |

Start-up and rows figures are therefore noisier than memory, so minimums are given beside
medians.

**Headline.** The table follows the shape of desktop/bench's summary and uses the
single-CPU configuration, as that summary does. Figures are in MB or ms of CPU. The two
React-on-Blitz columns are copied from desktop/bench.

| | GTKX, Node | GTKX, Bun | Blitz, Node | Blitz, Bun | GTK 4 in C (ref.) |
| --- | --- | --- | --- | --- | --- |
| PSS, task list, 800x600 | **130** | 129 | 79 | 64 | 29 |
| PSS, task list, 1920x1080 | **139** | 134 | 101 | 87 | 35 |
| Each further app, 800x600 (marginal PSS) | **61 to 62** | 55 to 56 | 22 | 15 to 17 | 10 to 12 |
| Each further app, 1920x1080 (marginal PSS) | **74 to 76** | 69 | 38 to 43 | 34 to 36 | 24 |
| PSS, minimal app, 800x600 / 1920x1080 | **117 / 123** | 114 / 119 | 69 / 93 | 50 / 74 | 29 / 35 |
| CPU to first frame, task list, min / median | **248 / 454** | 294 / 389 | 85 | 76 | – |
| CPU to first frame, minimal, min / median | **140 / 166** | 227 / 528 | 124 | 81 | 85 / 131 |
| CPU per one-row change in 1,000 rows, `Gtk.ListView` | **6 to 18** | 10 to 33 | 19 to 27 | 22 to 30 | – |
| CPU per one-row change, 1,000 rows in a `GtkBox` | 18 to 100 | 24 to 63 | | | |
| Idle CPU / wake-ups per second | **0 / 0** | 0.1 to 0.4 % / 90 to 125 | 0 / 0 | 0.1 to 0.3 % / 100 to 150 | 0 / 0 |
| Threads, default / single | 12 / 12 | 20 / 12 | 16 / 8 | 23 / 7 | 6 / 6 |

Notes on the table:

- GTKX on Node in the default configuration started the task list in 198 ms minimum, 232 ms
  median.
- desktop/bench measured 182 ms for the GTK reference's minimal app.
- Blitz has no virtualised list, so its row figures are for a plain list of 1,000 rows.

**What ships:**

| Candidate | Ships |
| --- | --- |
| GTKX on Node | Node 153 MB + `gtkx.node` 2.5 MB + 3.3 MB of JS, plus GTK and libadwaita from the system |
| GTKX on Bun | Bun 107 MB + the same addon and JS |
| React on Blitz, Node | Node 153 MB + a 22 MB addon + 0.2 MB of JS |
| React on Blitz, Bun | Bun 107 MB + a 22 MB addon + 0.2 MB of JS |
| GTK 4 in C | 0.07 MB, plus GTK |

**Where the memory goes.** For one instance of the task list (800x600, single CPU), PSS splits
into anonymous and file-backed memory:

| | Anonymous | File-backed |
| --- | --- | --- |
| GTKX on Node | 56 MB | 73 MB |
| GTK 4 in C | 8 MB | 21 MB |

**Findings.**

- **Memory is the weak point.**
  - A GTKX app costs about 100 MB more than the same window in C, and 50 MB more than React on
    Blitz.
  - Each further app costs 55 to 76 MB, because almost all of it is private memory:
    - V8's heap, with React;
    - the 2.1 MB of generated GTK bindings, parsed into functions, and their metadata
      (`gtkx-schemas.json`);
    - libadwaita and the GTKX addon, mapped by every process.
  - The JavaScript runtime costs the same as on Blitz. What grows is the binding layer: it is
    generated for all of GTK, GLib, Gio, Pango, GDK and Adw, not only for what the app uses.
  - Not tried: tree-shaking the generated bindings, V8 snapshots, sharing one runtime between
    apps.
- **Start-up is 2 to 3 times slower than React on Blitz.** At best it takes 140 to 250 ms of
  CPU, against 85 ms for Blitz. Most of it, again, is parsing the bindings. The GTK reference
  in C measured 85 ms at best here.
- **Updates are cheap where GTK does the work.**
  - With `Gtk.ListView`, a one-row change costs 6 to 18 ms of CPU on Node. Only the visible
    rows exist as widgets, and exactly one row component re-renders: the rows phase counted
    100 row renders for 100 changes, plus the first render of the visible rows.
  - A plain `GtkBox` of 1,000 rows costs 18 to 100 ms per change. React diffs 1,000 children
    and GTK lays out 1,000 widgets again.
  - The spread is large because the load varied from 0.3 to 6.6 between runs.
- **Idle is truly idle on Node:** no CPU and no wake-ups over 10 s. Bun wakes about 100 times a
  second on its own, as it did on Blitz, and it also runs GTKX's helper polling thread.
- **Calls across the boundary are cheap** (`results/ffi-bench.jsonl`: 100,000 calls each, three
  runs).
  - Each call takes 0.6 to 1.0 µs, on Node and Bun alike (`getVisible`, `setMarginStart`,
    `setLabel`, `getLabel`).
  - A commit that sets 1,000 properties spends about 1 ms crossing the boundary, so this is not
    where the time goes.

**Could a lighter runtime host it?** Not without real work.

- GTKX needs Node-API, because its native module is a napi-rs addon.
- It also needs an event loop it can drive GLib from: libuv on Node, a helper thread on Bun and
  Deno.
- QuickJS-ng and LLRT have no Node-API.
- A host like the React-on-Blitz proof's `qjs-host` would need GTKX's FFI layer rebuilt
  against QuickJS's C API, with its own loop driven by GLib. That means porting `@gtkx/native`
  and `@gtkx/runtime`; no setting does it.
- Bun works today with the same `.node` file. Deno was not tried.
- Bun saves 5 to 15 MB per app against Node, less than it did on Blitz.

## 8. The boundary: how commits reach GTK, and what stalls when JavaScript is busy

**How commits reach GTK: one call per change, not batched.**

- GTKX's reconciler applies each change during React's commit phase by calling the generated
  binding, for example `label.setLabel(...)`.
- The binding calls `@gtkx/native` (napi-rs), which calls the C function through libffi.
- There is no list of operations between JavaScript and GTK. The React-on-Blitz proof, by
  contrast, sent one JSON batch of operations per commit.
- At 0.6 to 1 µs per call (section 7), this costs little.

**Threads: there is one UI thread, and it is the JavaScript thread.**

- GLib's main loop is driven from inside Node's libuv loop, on the JavaScript thread.
- GTK is single-threaded, and every widget call happens on that thread.
- On Bun, a helper thread only polls GLib's file descriptors and wakes the JavaScript thread.

**What stalls.** The test runs a 2 s busy loop in JavaScript, started by a signal, at a load
of about 1.4. Scripts: `tools/boundary.sh` and `tools/boundary-typing.sh`. Evidence:
`results/step8.log` and `step8-*.png`.

| While JavaScript is busy for 2 s | Result |
| --- | --- |
| A CSS animation (the pulse keyframes) | **Stops.** 57 frames in the second before, **0 frames** during, longest gap 2,004 ms |
| Typing in a text field | **Frozen on screen:** "he" stays visible during the stall (`step8-typing-during-busy.png`). The compositor queues the keys and none are lost: "hello" is complete afterwards (`step8-typing-after-busy.png`) |
| Scrolling with the wheel | **Frozen**, then applied in one jump when JavaScript returns (`step8-scroll-*.png`) |
| An AT-SPI query from another process | **Blocked:** answered after 1,838 ms, when the busy loop ended |

The first typing run lost every key, but only because the test tool created its virtual
keyboard during the stall. The second run creates the keyboard first and includes a control
run.

**What this means.**

- Any long JavaScript task freezes the whole app: animation, scrolling, typing feedback, resizing
  and the accessibility bus. Examples of such tasks: a big JSON parse, a synchronous SQLite
  query over many rows, a heavy render.
- A GTK app in C freezes the same way when its main thread blocks.
- The React-on-Blitz proof put the UI on its own thread. There, busy JavaScript delayed only
  React updates, while scrolling, typing and the caret blink went on.
- GTK cannot move off the JavaScript thread: it is not thread-safe, and GTKX calls it
  synchronously.
- The only remedies:
  - app discipline: heavy work in `worker_threads`, SQLite queries off the main thread, and
    React's concurrent rendering yielding to the loop;
  - running the React tree in a separate process or thread that talks to a GTK thread, which
    would no longer be GTKX.

## 9. Side by side with React on Blitz

| | React on GTK 4 (GTKX) | React on Blitz (`spike/react`) |
| --- | --- | --- |
| Renderer | Maintained upstream (one author), MPL-2.0 | Our own reconciler on Blitz 0.3 beta |
| Widgets | GTK's: entry, IME, selection, menus, popovers, list and grid views, file chooser | HTML elements; we build every control |
| Layout and styling | Boxes and grids as props; GTK CSS for paint; no utility classes | Web CSS with flexbox and grid; utility classes possible (10.10) |
| Hot reload | Built in: median 100 ms, state kept | Our own Vite setup: median 153 ms, state kept |
| Accessibility | GTK's AT-SPI, which Orca expects; text fields readable and editable; ids need a small behaviour | AccessKit; we wrote ids and actions; some actions not implemented upstream |
| Complex text, RTL, IME | Pango, HarfBuzz, fribidi; fcitx5 works | Parley; IME works; less mature |
| Large lists | `Gtk.ListView`, virtualised | None |
| Threads | One: busy JavaScript freezes everything | UI on its own thread: busy JavaScript delays only updates |
| PSS, task list, 800x600, single CPU, Node | 130 MB | 79 MB |
| Each further app | 61 to 62 MB | 22 MB |
| CPU to first frame, task list | 198 to 454 ms | 85 ms |
| One-row change in 1,000 rows | 6 to 18 ms (virtualised) | 19 to 27 ms |
| Lighter runtime | Needs Node-API: Node or Bun | A QuickJS-ng host was built and measured (46 MB) |
| macOS, Windows | No: Linux only | Blitz runs there; not tried |

## 10. Bugs and gaps hit

In GTKX 2.4.0 (none blocked the demo):

- `gtkx build` refuses a bundle that names a module it cannot resolve at build time, which
  includes `bun:sqlite` behind a runtime check; we compute the specifier at run time
  (`src/db/sqlite.ts`).
- libadwaita is required, loaded and initialised even when no `Adw*` element is used (its
  stylesheet is then overridden by ours); codegen starts from `Adw-1`.
- Layer-shell needs `LD_PRELOAD` (GTKX issue 1197) and our own element behaviour.
- Widget `name` does not reach AT-SPI; stable ids need our own behaviour (section 5).
- The production bundle carries 2.1 MB of generated GTK bindings plus 0.76 MB of runtime even
  for a two-widget app, and V8 parses them at every start (section 7).

In GTK 4.22 (upstream, not GTKX):

- AT-SPI extents are relative to the parent widget, so agents cannot map them to the screen.
- A button's AT-SPI `click` lands about 250 ms later and rapid actions coalesce.
- A plain `GtkBox` with 1,000 rows costs 60 to 100 ms of CPU per one-row change (section 7);
  long lists must use `Gtk.ListView`.

In the test harness (ours): headless sway has no pointer, so clicks need a persistent virtual
pointer (`tools/vpointer`); `wtype` loses the first key of each call.


## 11. Our own style at platform level (D49)

Could the platform publish its look once, so that every React-on-GTK app follows it with no
per-app work? **Yes. GTK already has the mechanism.**

**The test.** `tools/platform-theme.sh` runs the minimal app, which carries no stylesheet,
three ways (`results/d49-*.png`):

| How it ran | Result |
| --- | --- |
| As shipped | GTK's default look (`d49-plain.png`) |
| With the test stylesheet installed as a GTK theme (`GTK_THEME`, and a folder `themes/<name>/gtk-4.0/gtk.css`) | The dark window, the gradient pill button and the soft shadow all apply (`d49-gtk-theme.png`) |
| With the same file as the user stylesheet (`gtk-4.0/gtk.css` in the config folder) | The same result (`d49-user-css.png`) |

GTKX loads libadwaita, but that does not stop a GTK theme from applying. Apps written with
`AdwApplication` do ignore themes; ours would not use it.

So the platform can ship its style as the system GTK theme. Every GTK 4 app that is not built
on libadwaita, ours or third-party, then picks it up with no work.

**How it would be structured.**

- **A theme in GTK CSS:**
  - tokens as custom properties;
  - every widget we use restyled, starting from `all: unset`;
  - motion as transitions;
  - installed system-wide and set as the default theme.

  It would also restyle plain GTK 4 apps from Flathub. Apps built on libadwaita keep Adwaita's
  look unless we also ship an override of libadwaita's stylesheet, which GNOME does not
  support.
- **A component library** (`@platform/ui` on npm): React components over GTK widgets that
  carry our layout rules and class names, such as `<Card>`, `<Toolbar>`, `<ListRow>` and
  `<Stack gap={2}>`. Apps then compose the style instead of writing CSS. GTKX's element
  behaviours and `@gtkx/css` are enough to build it, and nothing in GTKX has to change.

**What a GTK theme cannot do.**

- Change structure, such as a header bar's layout or a dialog's button order.
- Add behaviour.

Those must be components. Apps that write their own CSS can still override the platform's
style, through CSS priority; whether that should be allowed is the platform's choice.

## 12. A framework for outside developers, cross-platform (D50): desk check

**macOS and Windows: not supported.**

- GTKX's README says "GTKX 2.4 requires Linux".
- The native addon is published only for x64 and arm64 glibc Linux: `@gtkx/native` lists
  `linux-x64-gnu` and `linux-arm64-gnu`, nothing else.
- I found no issue or plan for other platforms.

A port looks plausible. GTK 4 itself runs on macOS and Windows, and the addon is Rust with
libffi and libloading. The work would be:

- build the addon for each platform;
- load GTK's dylib or DLL by its name on that platform;
- ship GTK with every app (tens of MB, from Homebrew or MSYS2 builds).

Nobody has done it.

**How it would look there: like our platform, not like macOS or Windows.**

- GTK draws its own widgets everywhere. With our theme bundled, an app would look identical on
  all three platforms. Whether "ours everywhere" is wanted is open (Q72).
- GTK 4 apps on macOS are known to fall short of native ones (from general knowledge, not
  tested here):
  - no native menu bar by default;
  - imperfect HiDPI and input-method integration;
  - non-native file dialogs before GTK 4.10's new dialog API;
  - no system controls.

**Documentation: good.**

- A real documentation site: getting started, and guides for styling, lists, testing,
  animation, packaging, MCP and layer-shell.
- Generated API docs for every GIR class.
- It carried us through the whole demo. The only time I read GTKX's source was for the
  stable-id workaround.
- A React developer must still learn GTK's widget set, whose documentation is written for C.

**API stability: low so far.**

- Twelve releases in five weeks: 1.6.1 on 8 November, 2.0.0 on 30 November, 2.4.0 on
  10 December. A major version falls inside that window.
- About 100 commits in the three days before this proof.
- Good for momentum, hard on outside developers until it settles.
- One author holds about 85 % of the commits.

**Tooling: better than anything else seen in these proofs.**

- A scaffolder (`npm create gtkx`).
- Fast Refresh and the React Compiler.
- Vitest with real widgets (`@gtkx/testing`).
- An MCP server for coding agents.
- i18n.
- Packaging: `gtkx build` makes a self-contained bundle; there are guides for Flatpak and Snap.
- No visual inspector of its own, but GTK's inspector works.

**A familiar model: partly.** React and hooks, yes. The DOM, CSS layout and the npm UI
ecosystem (component kits, Tailwind, Framer Motion), no. It is closer to React Native than to
React for the web.

## 13. State of the art against macOS (D51)

### (a) Animation and transitions

What React on GTK can reach, all through GTK or listed in GTKX:

| Mechanism | Runs on | Tried here |
| --- | --- | --- |
| GTK CSS `transition` (colour, shadow, `transform`, opacity) | GTK's frame clock | Yes: the lift card and the button press scale (`step2f-theme-lift-midway.png`) |
| GTK CSS `@keyframes` | GTK's frame clock | Yes: the pulse (`step2f-theme-pulse.png`) |
| `GtkRevealer`: slide and crossfade | GTK's frame clock | Yes: the details panel (`step2f-theme-revealed.png`) |
| `GtkStack` page transitions: slide, crossfade, over and under, rotate | GTK's frame clock | Not built; the demo's tabs use conditional rendering. It is one prop on `GtkStack` |
| libadwaita's `AdwTimedAnimation`, `AdwSpringAnimation`, and navigation push and pop | GTK's frame clock | Not tried. Adwaita's look is not wanted, but its animation classes can be used on their own |
| `@gtkx/animated` (react-spring) | JavaScript, which writes props on every frame | Not tried |
| Blur | `filter: blur()` parses. GTK 4.22 cannot blur what lies behind a widget; blur behind a window is the compositor's job | Checked with the CSS parser only |

**Every animation stops while JavaScript is busy.** GTK's animations run on GTK's frame clock,
not in JavaScript, but that clock runs on the JavaScript thread: 0 frames were drawn during a
2 s stall (section 8). On macOS, Core Animation renders in a separate server, so animations go
on while the app's main thread is busy. This is the largest gap to macOS found here.

**What GTK lacks against macOS:**

- a layer tree whose layers animate on their own;
- implicit animations;
- spring physics in GTK itself (libadwaita has springs);
- shared-element or matched-geometry transitions;
- backdrop materials.

**The richest thing built here** is the theme screen. It combines transform and shadow
transitions, a revealer and a keyframe animation, and runs smoothly at 57 to 60 frames per
second on the CPU renderer.

### (b) Agent control by default

Every GTKX app exposes GTK's full accessibility tree over AT-SPI: roles, names, states, text and
actions. An agent can read it and act on it (click, set text) by name and role, with no work by
the developer.

Missing before this works by default:

- **Stable ids.** They need our 10-line behaviour. The platform's component library, or a patch
  to GTKX, would include it.
- **Window-relative bounds.** AT-SPI reports positions relative to the parent widget, a GTK bug.

Also:

- GTKX's MCP server gives agents a richer view from inside the process, in development only.
- A busy JavaScript thread blocks the bus (section 8).

### (c) Accessibility by default

The app gets GTK's accessibility, which is the most complete on Linux:

- Orca works with GTK 4 apps (known, not run here);
- text fields expose their text, caret and editing;
- lists expose their rows;
- keyboard focus navigation works.

Gaps:

- A virtualised list exposes only the rows that exist as widgets.
- A button's label overrides its accessible name.
- `* { all: unset; }` removes GTK's focus rings, so a platform theme must put them back.
- Orca itself was not run.

## 14. Risks

- **Bus factor and churn.**
  - One author; twelve releases in five weeks, with a major version among them.
  - Adopting GTKX means being ready to fork and maintain a reconciler, a code generator and a
    Rust FFI addon.
  - GTKX is MPL-2.0, so our changes to its files stay MPL.
- **Memory.** 130 MB for a small app and about 60 MB for each further one: the worst of the
  React candidates measured. Most of it is the generated bindings and V8, not GTK.
- **One thread.** Busy JavaScript freezes the UI, animation and accessibility. That is the
  opposite of the React-on-Blitz design and of macOS.
- **Linux only** today, against D50's cross-platform ideal.
- **libadwaita is a hard dependency** of both codegen and runtime, even though we do not want
  its look. It is in freedesktop-sdk, so it costs memory, not packaging.
- **Fresh versions required:** Node 26.7 or later and GTK 4.20 or later. That is fine for a
  base built from source, but it ties the framework to recent releases of both.
- **Layout is not the web's.** React developers lose flexbox, grid and the ecosystem built on
  CSS. A utility-class story would be ours to build (section 4).

## 15. How to run it

Inside the Linux machine (Fedora 44 with `gtk4-devel libadwaita-devel gobject-introspection-devel
gtk4-layer-shell-devel sway grim wtype python3-gobject python3-pyatspi python3-pillow fcitx5
fcitx5-gtk4 fcitx5-chinese-addons rsync` and the Noto Arabic, Hebrew, CJK and colour-emoji fonts;
Node under `/opt/node-v26.15.0`, Bun under `/opt/bun-v1.4.5`):

```sh
cd desktop/react-gtk-spike
tools/sync.sh                     # copy app/ to ~/rgtk/app (node_modules and bindings live there)
(cd ~/rgtk/app && npm install && npx gtkx codegen && npx tsc)
(cd tools/vpointer && CARGO_TARGET_DIR=~/rgtk/target cargo build --release)
tools/run.sh start 800 600        # headless sway (desktop/bench/session.sh)
tools/vp.sh start                 # persistent virtual pointer
tools/dev.sh                      # app under gtkx dev (Fast Refresh)
tools/steps.sh                    # step 2, real input, screenshots
FRAME_LOG=1 tools/dev.sh && tools/run.sh -- node tools/hmr.mjs run1 >> results/hmr.jsonl
tools/a11y.sh                     # step 5
tools/text-ime.sh                 # step 6
tools/boundary.sh                 # step 8
APP_PANEL=1 LD_PRELOAD=/usr/lib64/libgtk4-layer-shell.so tools/dev.sh   # the panel
tools/vp.sh stop; tools/run.sh stop; tools/kill.sh
(cd ~/rgtk/app && npx gtkx build) # production bundle in ~/rgtk/app/dist
bench/run-all.sh                  # step 7, both window sizes; then
python3 bench/summarize.py > results/bench/summary.md
```

Layout: `app/` is the GTKX app (`src/main.tsx` entry and benchmarks, `src/app/*` screens,
`src/db/*` the live-query layer from the React-on-Blitz proof, `src/theme.css`,
`src/elements.ts` the layer-shell and stable-id behaviours); `tools/` the drivers; `bench/` the
desktop/bench wrapper; `results/` the evidence.

