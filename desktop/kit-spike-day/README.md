# Proof: Day on its GTK 4 backend

This proof evaluates Day (github.com/daybrite/day, version 0.8.3, MPL-2.0) as the UI framework for the desktop shell and first-party apps. It was time-boxed to about four hours. The app ran on the GTK 4 backend, on Fedora 44 aarch64 in a headless sway session. The measurements use the method in `desktop/bench`.

## Verdict

**Day is not a fit as our framework. Keep it as a reference for agent tooling and for the API.**

It is the most finished and most carefully specified framework of those evaluated so far, and on Linux it works better than its "Tier 2" label suggests. Every step of the demo worked on GTK 4, at a memory cost of about 15 to 20 MB of PSS over plain C GTK. It fails our requirements in three places, each one structural:

1. **Hot reload.** There is none, by design ("no hot reload in v1"). The inner loop is rebuild and restart: **about 3.2 s from save to a new window**, and the app's state is lost. That is not comparable to React's hot reload. TypeScript exists only in a separate "miniapps" side project (`day-lite`).
2. **Ownership.** One person wrote 94% of the commits; every other commit is a bot. The repository is five months old. Releases ship almost daily. Contributions are by invitation only, with copyright transferred to "The Daybrite Project". The GTK backend is a 13,900-line `lib.rs` that we could not steer.
3. **Its goal is the opposite of ours.** Day wants apps that look like the platform vendor's. On GTK it hard-requires libadwaita, so its idea of "native on Linux" is GNOME. We can be that vendor (a global `gtk.css` restyles every Day app with no per-app work, tested below), but only from underneath Day, through GTK CSS that Day does not model and does not test against.

The look we want is reachable. Rounded corners, large soft shadows, springs, layout animation, a continuous animation and **real backdrop blur** (through GTK 4.22's CSS `backdrop-filter`, from an escape hatch) all render, on the CPU renderer too.

**Compared with GTK 4 from Rust with Relm4:** both end in the same GTK 4 widgets, so text, input methods, accessibility and memory are about the same. Day adds three things:
- a SwiftUI-like fine-grained reactive API;
- its own layout engine (every container is a `GtkFixed`);
- a cross-platform story.

It costs three things:
- a mandatory libadwaita;
- one maintainer;
- an extra layer between us and GTK.

Relm4 keeps GTK's own layout and CSS-first model, which suits a platform that owns its theme.

## Step table

| # | Step | Result | Evidence |
|---|---|---|---|
| 1 | Wayland window, real pointer and keyboard, fractional scale 1.5, both renderers | **Works.** One caveat: the "GPU" path is lavapipe (software Vulkan), because the machine has no GPU. | `results/shots/*-s15.png` are crisp at 1.5. A persistent wlr virtual pointer clicked the buttons. The virtual keyboard (wtype) typed into fields; its first key is dropped unless it pauses first, which is a wtype artefact, not Day's. The Cairo renderer was used throughout. Vulkan through lavapipe used 13.7% CPU against Cairo's 64% for the same animation (`results/drive/animcpu-notes.txt`), so it really rendered. |
| 2 | Counter, text field, derived state, async load, list | **Works** | `results/drive/basics-*`, `results/drive/engine-notes.txt`. `day::task` with `day::sleep` runs async work on the main loop; the result arrives 700 ms later. |
| 3 | SQLite task list on the spec 10 pattern; writes from another process; 10,000 rows | **Works, with caveats** | `results/drive/tasks*-notes.txt`. See [the data layer](#the-sqlite-task-list-spec-10). External UPDATE visible in 63 to 115 ms. The 10,000-row `list` is virtualised (GtkListView): only 16 row labels exist. The caveat: a one-row change re-runs the bindings of **every visible row**, so the cost grows with window height: 4.2 ms at 800x600 and 16 ms at 1920x1080. |
| 4 | Developer experience | **Good API, no hot reload** | [Developer experience](#developer-experience) |
| 5 | Accessibility and agents | **Works, with caveats** | The AT-SPI tree has roles, names, actions and editable text. `do_action` and `set_text_contents` drove the app from outside. **No AT-SPI ids on GTK.** Day's own engine (dayscript) acts by stable id with no pointer, but only when the app is launched with a port and token. |
| 6 | Text | **Works** | `results/shots/text-s15.png`, `results/drive/fonts-nodroid.png`. Arabic, Hebrew, mixed direction, CJK, Devanagari, Thai and colour emoji render, and the right-to-left field works. Korean is broken by this machine's font configuration, not by Day: it renders correctly once Droid Sans Fallback is rejected. Fluent plurals and bidi isolation work. The input method was **not tested**. |
| 7 | Layer-shell panel | **Works, through an escape hatch** | `results/drive/panel-after.png`. A `tweak(gtk(...))` on an inner widget runs before the window is realized, so `gtk_layer_init_for_window` takes. The result is a full-width top panel that is clickable and absent from sway's window tree. The caveat: it came out 200 px tall, not the 44 px asked for. |
| 8 | Our own look | **Works, mostly through Day's API; blur needs GTK CSS** | `results/drive/visual-*.png`, `results/drive/theme-*.png`. See [our own look](#our-own-look). |
| 9 | CPU renderer in a rootless container with no devices | **Works** | `results/container/`: `/dev` has only the basic nodes (no dri, no input). Rootless podman, `--network=none`, `GSK_RENDERER=cairo`, 63 MB RSS. |
| 10 | Hot reload | **Fails: none exists.** Rebuild and restart takes **3.1 to 3.3 s**, and state is lost. | `results/hotreload-release.jsonl`. See [Hot reload](#hot-reload). The `subsecond` attempt was dropped to stay in the time box. |

## Architecture in plain terms

**The reactive engine** (`day-reactive`, 3,400 lines) works like Solid's or SwiftUI's observation, not like React's re-rendering.
- It is built on `Signal`, `Memo` and `Effect`.
- The piece tree is built **once**. Each reactive property (`label(move || ...)`, `.opacity(move || ...)`) becomes its own effect that writes to one widget property when its inputs change. Nothing is diffed.
- Structure changes through `when` (conditional), `each` and `keyed` (lists of subtrees), and `list`, a recycling virtualised list in which a cell is rebound with `ItemSlot`.
- `day-model` adds stores observable per field.

**From pieces to widgets.**
- `day-pieces` (62,000 lines) holds the builder API.
- `day-spec` defines the `Toolkit` trait that each backend implements.
- The GTK backend (`day-toolkit-gtk`, 20,700 lines, 13,900 of them in `lib.rs`) maps a button to a `GtkButton`, a label to a `GtkLabel`, a text field to a `GtkEntry`, and a list to a `GtkListView`.
- The window is `AdwApplicationWindow` plus `AdwToolbarView` plus `AdwHeaderBar`.
- Navigation, alerts, toasts, tabs and preferences use libadwaita widgets.

**Layout.** Day computes layout itself, the same on every toolkit. On GTK every container is a `DayFixed` (a `GtkFixed`) in which Day places children at the positions it computed. GTK's own box layout and its CSS margins and paddings do not decide placement.

**Styling.**
- `.surface(...)`, `.corner_radius(...)` and `.shadow(...)` become CSS, with one CssProvider per decorated widget at APPLICATION priority.
- Colours are semantic (`SystemColor::Accent`, ink roles) and each toolkit resolves them from its theme. An app may declare a tint.

**Animation.**
- On GTK, Day steps every animated property itself on the frame clock (`add_tick_callback`), because GTK has no property animator.
- Animation therefore runs on the main thread and stalls with it.
- A colour animation rewrites the CSS every frame.

**Threads.** UI and reactive work run on the GTK main thread. `day::task` runs futures on the main loop, and the app uses `std::thread` for blocking work. The process had 7 to 12 threads, against 6 for plain GTK.

**Agent tooling.**
- `day-script`, the dayscript engine, is compiled into every app. It is a newline-JSON TCP server on 127.0.0.1 that starts only when `DAYSCRIPT_PORT` and `DAYSCRIPT_TOKEN` are set.
- `day drive` and `day mcp-server` (in the 98,000-line CLI) wrap it as MCP tools for coding agents: build, launch, drive and screenshot.

## The SQLite task list (spec 10)

Day ships `day-persistence`, a first-party SQLite crate with live queries (`query().live()`). It notices writes from another process only when the app calls `check_external()`, and there is no automatic cross-process watch. To compare like with like, the proof builds the spec 10 pattern directly on `rusqlite` (`app/src/data.rs`, 277 lines):
- one version signal per table;
- live queries as `Memo`s that read the versions of their tables;
- rows kept by identity (`Rc<Task>` reused when unchanged);
- the list's `Memo` returns the old `Rc<Vec>` when every row is pointer-equal;
- writes in `BEGIN IMMEDIATE` transactions that bump the versions;
- a watch on the WAL file through inotify, plus `PRAGMA data_version`, for writes from other processes.

What Day gives this pattern:
- Signals and memos fit it naturally, and the query re-runs once per change (`query_runs` +1 per write in the trace).
- `list(items(...), key, |slot| ...)` keeps native cells by key.

What it does not give:
- **Only the changed row updates on screen, but every visible row's bindings re-run.** `list` rebinds every bound slot when the item vector changes. The trace showed 16 label-binding runs for one toggle in a 4-row list, and 5 to 13 for each later change. Each native property write is skipped when the value is equal, so the screen does not flicker, but the CPU cost grows with the number of visible rows: 4.2 ms per change at 800x600 and 16 ms at 1920x1080 (table below).
- A `keyed` or `each` over per-row signals would avoid this, but then the list is not virtualised.

## Developer experience

The counter, in Day:

```rust
let count = Signal::new(0);
column((
    label(move || format!("Count: {}", count.get())).font(Font::Title),
    button("Add one").action(move || count.update(|c| *c += 1)),
))
.spacing(Space::M)
.padding(Space::L)
```

It is close to SwiftUI: modifiers are chained methods and controls take typed tokens (`Space::L`, `Font::Title`, `Radius::XL`). Unlike React, the closure is the binding, and components do not re-run. `Signal` is `Copy`, so closures need no cloning.

**How reactive it really is: all the way down, finer-grained than React.**
- A derived value is a `Memo`.
- An async result is set into a signal from `day::task`.
- Every property is reactive, including frame, opacity, rotation and background, as the visual screen shows.

**What is missing or awkward:**
- There are no components with props in React's sense; a component is a plain function that returns `impl Piece`.
- The list API (`items` plus `ItemSlot.field(...)`) is its own idiom, which the first-party examples have to teach.
- Some things are not in the prelude: `with_animation` is in `day::prelude`, `WindowChrome` is at `day::WindowChrome`.
- Some guesses failed: `.frame_width` does not exist, so it is `.width`.

**Compiler errors** were ordinary rustc errors and clear: "cannot find function `with_animation` in crate `day`", "no method named `frame_width`". All three errors met were found and fixed in minutes. Every other API guess compiled the first time, which says the API is regular.

**Escape hatches:**
- `.tweak(day_toolkit_gtk::gtk(|widget, class| ...))` runs at mount with the real `gtk4::Widget`.
- `NativeRef` gives access to it later.
- Both worked for the CSS class used for blur, for a layer-shell panel, and for setting object data.
- Day does not tell you which widget a piece becomes. The glass label's widget was a `DayFixed` wrapper, not the `GtkLabel`.

**Tooling for an outside developer:**
- `day new`, `day launch`, `day relaunch`, `day test`, `day pack` and `day doctor`;
- a VS Code extension;
- an inspector;
- a recorder that writes replayable scripts;
- 92,000 lines of Markdown docs (`docs/`), detailed and current, with a capability matrix per toolkit.

**Telemetry and network.** The `day` CLI's only network call is an update check against crates.io, which `DAY_NO_UPDATE_CHECK=1` turns off. It has no telemetry. The proof did not use the CLI to build; it used plain `cargo` with `day-build` in `build.rs`.

## Hot reload

There is no hot reload. DESIGN §16.9 says "no hot reload in v1". The documented inner loop is `day relaunch` plus a dayscript replay that brings the app back to the screen being worked on. Reloading a dylib is listed only as a research item.

Rebuild and restart, measured. Each run is: save, then an incremental `cargo build --release` of the app crate (`CARGO_BUILD_JOBS=2`), then a restart, ending when the new window maps (sway IPC). There were three runs per edit, starting from a built, unedited tree each time. The 1-minute load average was 0.3 to 1.2 on 9 virtual CPUs. Source: `hotreload.py`, `results/hotreload-release.jsonl`.

| Edit | Build (s) | Start to window (s) | Save to window (s), three runs |
|---|---|---|---|
| Style: a font token | 2.87 to 2.90 | 0.19 to 0.27 | 3.17, 3.07, 3.10 |
| Logic in a handler | 2.98 to 3.05 | 0.19 to 0.20 | 3.18, 3.20, 3.26 |
| New state in a component | 2.94 to 2.99 | 0.19 to 0.20 | 3.14, 3.19, 3.16 |

All three kinds of edit cost the same: one rustc run over the app crate plus the link. Every restart loses the app's state (the counter returns to 0) unless the app persists it. A larger app would build more slowly; these numbers are for a 780-line crate.

`subsecond` (Dioxus's hot-patching) was **not attempted**. It was dropped first, as the coordinator allowed, to stay in the time box. It would have to patch closures held inside Day's reactive graph and GTK signal handlers, and Day has no hook for it.

**TypeScript.** `day-lite` (a separate repository) runs JS or TS "miniapps" that drive real Day pieces through a dynamic registry, with Day signals exposed to JS and SQLite built in. It is a side project, not the main way to write apps. It was not evaluated.

## Accessibility and agents

**The AT-SPI tree** (`results/drive/*-atspi.txt`) comes from GTK, so its quality is GTK's:
- buttons have the role "button", the action "click" and the label as name;
- text fields expose EditableText;
- labels expose Text;
- a 53-node tree was walked in 0.07 s.
- It is deeper than plain GTK's, with many unnamed `panel` nodes, one for each `DayFixed` container.

**Acting from outside, with no synthetic pointer:**
- `Atspi.Action.do_action(button, 0)` returned true and the app counted.
- `EditableText.set_text_contents` set a field, and the derived label followed ("15 characters; upper case: SET OVER AT-SPI").
- In one run a label's AT-SPI name lagged behind the screen right after an action.

**Stable ids.** Day ids (`.id(id!(name))`) **do not reach AT-SPI on GTK**; the docs say "no public settable AT-SPI id today, inspector-visible only". Every control's accessible id was empty. Setting GTK's buildable id from a tweak (`native::expose_id`) did not bring it into AT-SPI either. With AT-SPI, an outside agent can find controls only by role and name, and names change with the language.

**Day's own agent channel works well, with stable ids.**
- With `DAYSCRIPT_PORT` and `DAYSCRIPT_TOKEN` set, the app serves JSON steps on loopback (`results/drive/engine-notes.txt`):
  - `id_catalog` returns every id declared in the build;
  - `id_mounted` returns the ids on screen;
  - `tap {id, repeat}`, `input`, `assert_text` (which retries for up to 5 s) and `scroll_to` run on the main thread as synthesized Day events, in 1 to 8 ms each.
- Keyed list rows need a key: `tap fruit` without one failed with "no element".
- `day mcp-server` wraps this for coding agents.

**Would it serve our agents?** In part.
- It is a per-app test and automation port, off by default and token-gated. It is not a system-wide semantic tree that a desktop agent can read in any running app.
- It covers only elements the developer gave an id. It is not "by default with no developer effort".
- For our agent-first goal we would need it always on, behind an OS permission instead of an environment token, with automatic ids. That would be a change to Day itself.

**Accessibility by default** is good where GTK is good. Day sets roles, labels, heading levels and announcements (GTK 4.14 or later).
- Per the coverage matrix, GTK lacks several capabilities: `UndoBridge`, `EditBridge`, list swipe and delete actions, spell check, and window material.
- `TransparentWindow` and `Announce` are marked "?".

## Text and localisation

All the scripts render through Pango and HarfBuzz (`results/shots/text-s15.png`).

**Korean renders as separate jamo on this machine.** The cause is the font configuration: Droid Sans Fallback (`google-droid-sans-fonts`) wins fallback for Hangul but lacks most precomposed syllables. With it rejected through `fonts-no-droid.conf`, Korean is correct (`results/drive/fonts-nodroid.png`). **This is probably also the cause of the "Korean" bug reported in earlier proofs that ran on the same machine.** Worth re-checking before blaming Parley.

**Right-to-left editing.** A `text_field` with `.layout_direction(Rtl)` aligns right and edits Arabic.

**Fluent.**
- `resource/locales/<lang>/*.ftl` files compile to typed accessors (`res::str::counter_value(count)`).
- Plurals work: "3 tasks left", "11 tasks left", and Arabic's six plural forms are declared.
- Arguments are wrapped in bidi isolation marks (U+2068/U+2069), so an Arabic name inside an English sentence orders correctly. Those marks also appear in AT-SPI names, which a screen reader handles but a naive agent must strip.

**Input method: not tested.** The `dnf` transaction that installed the build dependencies removed `fcitx5-gtk` and `fcitx5-gtk3`. Day uses `GtkEntry`, so the input method is GTK's.

## Our own look

**Through Day's own API** (`results/drive/visual-cairo-*.png`):
- Rounded corners and large soft shadows: `.surface(Surface::new().fill(..).corner_radius(Radius::XL).shadow(Shadow::new(color, 48.0).offset(0, 18)))`. They render cleanly on Cairo and on Vulkan.
- Gradients: `LinearGradient`.
- **Springs**, implicit (`.animation(AnimSpec::spring(0.45, 0.7))` on opacity and scale) and explicit (`with_animation(spec, || ...)`).
- **Layout animation**: a frame animated from 80 to 260 px wide with its colour blended at the same time.
- **A continuous animation**: a rotation with `repeat_forever`.
- Delays, repeat and autoreverse. The spring is SwiftUI's `spring(response:dampingFraction:)`.
- Animations are declarative, as in SwiftUI.

What Day does not have on any toolkit:
- no shared-element ("matched geometry") transitions;
- no insertion or removal transitions for `when`/`each` subtrees;
- no blur or material API on GTK (`WindowMaterial` is unsupported there).

`corner_radius` on a plain `rectangle().background(...)` did not round it; it rounds a `.surface`.

**Through GTK CSS from an escape hatch: real backdrop blur.** `backdrop-filter: blur(20px)` on the glass panel's widget blurs the stripes behind it, on Cairo and on Vulkan (`visual-cairo-1200ms.png`). This is GTK 4.22's CSS, inside one window. It is not blur of other windows behind a translucent panel; that would need the compositor.

**As the platform vendor** (`theme/gtk-4.0/gtk.css` loaded via `XDG_CONFIG_HOME`, `results/drive/theme-*.png`): one file restyled every Day screen with no change to any app:
- a dark background;
- pill buttons with a gradient and a coloured shadow;
- rounded entries;
- the header bar and window buttons.

It works because Day's widgets are ordinary GTK widgets and libadwaita reads CSS like the rest of GTK.

**The hazard is visible too.** The theme's `label { color }` sits at USER priority, above Day's per-widget providers. It overrode the app's own card styling, leaving light text on a white card. A real platform theme must be written against semantic roles, and Day's own styles would have to defer to it. Neither Day nor libadwaita promises that.

**Can libadwaita be left out? No.** It is a hard dependency of the GTK backend: 107 uses in `lib.rs`, including the application, window, header bar, navigation, dialogs and toasts.

**Cost of a continuous animation** (the visual screen, 900x700, rotation running; `results/drive/animcpu-notes.txt`; load average up to 3.4 from other agents):

| Renderer | CPU, % of one core |
|---|---|
| Cairo, spinning | 64.4 |
| Vulkan on lavapipe, spinning | 13.7 |
| Either, nothing animating | 0.0 |

The Cairo number is high because the frame redraws the gradient and the blur. Idle is truly idle.

## We are the platform vendor (D049)

**Can a platform owner define the look once and have every Day app follow it with no per-app work?** **Yes, through GTK, not through Day.**

Option 1: **our own GTK theme under Day's GTK backend.**
- Tested and it works: one `gtk.css` (in practice the system's GTK theme, or a stylesheet the OS loads) restyles every Day app, including libadwaita's widgets.
- Day's semantic colours (`SystemColor::*`, the accent) resolve from the toolkit's theme, so apps that stick to roles follow it.
- Limits:
  - we style libadwaita's structure, so we are restyling GNOME's design rather than replacing it;
  - Day's explicit per-widget styles and our theme fight over priority;
  - window chrome stays `AdwHeaderBar`;
  - Day's tests do not cover a foreign theme, so every Day release can shift what our CSS targets.

Option 2: **a new Day backend for our platform** (for example GTK without libadwaita, or our own toolkit). The size of the existing backends:

| Backend | Lines of Rust |
|---|---|
| AppKit | 29,800 |
| UIKit | 26,500 |
| GTK | 20,700 |
| Qt | 9,200, plus a 14,200-line C++ shim |
| WinUI | 9,100, plus 7,000 lines of XAML bindings |
| ArkUI | 19,700 |
| Web (DOM) | 8,100 |
| Mock | 4,000 |

A complete backend is therefore 10,000 to 30,000 lines, and each comes with a conformance suite and dayscript walkthroughs.
- A "GTK without libadwaita" variant would mostly mean replacing the 100-odd `adw::` uses: window, header bar, navigation, dialogs, toasts and preferences. Our estimate is weeks for one engineer with agents, then upkeep against Day's churn.

**Does "contributions by invitation" block it? Not technically.** DESIGN §15.5 ("external toolkits", Stage 0, shipped 2026-08) lets a crate outside the repository declare a toolkit. But the toolkit interface (`day-spec`'s `Toolkit` trait) is marked unstable and unpublished, so an outside backend must pin a git revision and follow every change. In practice we would be maintaining a backend against a moving interface owned by one person who decides what is merged upstream.

## A product for outside developers, cross-platform (D050)

This is a desk check; nothing was built for other platforms.

**Platform tiers:**
- Tier 1 (best tested): macOS (AppKit), iOS (UIKit), Android (Material).
- Tier 2: Linux GTK, Linux Qt and Windows (WinUI). Windows has a full walkthrough in CI and packs to `.msix`.
- Tier 3: web and HarmonyOS.

**CI.** It runs the GTK and Qt walkthroughs on Ubuntu 24.04 under **X (xvfb)**, not Wayland, plus macOS builds of the GTK and Qt backends. We found no Wayland coverage in CI.

**How finished the backends are**, from the coverage matrix and the line counts: the Apple backends are the most complete and GTK is close behind. GTK's gaps are listed above; Qt's list is emulated over a `QScrollArea` and its toggle is a `QCheckBox`.

**Docs** are a strength: extensive, precise and current. Each feature page has a per-toolkit capability table and its limitations.

**API stability:**
- The project promises compatibility from 0.8: a deprecated item is kept for one minor release.
- 0.8.0 shipped on 2026-12-12, two days before this proof, and 30 releases have shipped since 2026-10-26.
- An outside developer gets a capable tool that moves very fast.

**Tooling:** a CLI (new, launch, test, pack, doctor), MCP tools for agents, a VS Code extension, an inspector and a recorder. This is the best agent-oriented developer tooling of the candidates so far.

For a developer who wants one codebase that looks native on macOS, Windows and Linux, Day is aimed at exactly that. "Native on our OS" would mean our GTK theme, with the limits above.

## State of the art, compared with macOS (D051)

**(a) Animation and transitions.**
- Declarative, implicit and explicit, with SwiftUI's spring, delay, repeat and autoreverse. Frame, opacity, transform and background colour animate on every toolkit with the same timing contract, tested by conformance cases.
- Layout animation works: a frame change inside `with_animation`.
- Missing:
  - matched-geometry and shared-element transitions;
  - enter and exit transitions for conditional subtrees;
  - a blur or material API on Linux;
  - layer effects beyond opacity, transform, shadow and corners.
- On GTK, animation runs on the main thread, stepped by Day each frame, so it stalls whenever the main thread blocks. Core Animation animates out of process; Day on GTK cannot.
- The richest result on Linux is in `results/drive/visual-*.png`: a soft-shadow card, a spring fade-and-scale, a spring resize with a colour blend, a continuous rotation, and backdrop blur through GTK CSS. A macOS developer would find the vocabulary familiar and the transitions thinner.

**(b) Agent control by default.**
- Every Day app contains the dayscript engine, but it is off unless launched with a port and token.
- It addresses only elements given an id.
- On GTK, AT-SPI exposes roles, names and actions but no ids.
- So "every app readable and drivable with no developer effort" is not met. It is closer than most candidates: the protocol exists and is good, and making it default-on with automatic ids is a contained change. But it would be a change to Day.

**(c) Accessibility by default.** It is GTK's, which is reasonable: roles, names, actions, text and editable text come with no developer effort, with the gaps noted above. The tree is noisier than a hand-built GTK app's because of the `GtkFixed` containers.

## Measurements

These used the `desktop/bench` method, with `bench.py` and `summarize.py` unchanged, through `bench/day_bench.py` and `bench/summarize_day.py`. All apps used the Cairo renderer (the machine has no GPU), at 800x600 and 1920x1080, under the default and single-CPU configurations. The reference `gtk-min` was measured in the same run. Raw data: `results/bench/*.jsonl`; summary: `results/bench/summary.md`; libraries: `results/bench/libs.txt`. The 1-minute load average was 0.3 to 0.8 on 9 virtual CPUs.

**PSS of one instance, idle 3 s after the first frame (MB):**

| App | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 C minimal (reference) | 36.6 | 28.0 | 43.4 | 34.7 |
| Day minimal | 54.6 | 38.9 | 51.3 | 40.6 |
| Day task list (SQLite) | 58.7 | 42.6 | 60.8 | 42.9 |

**Marginal PSS of the 2nd / 3rd instance (MB):**

| App | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| GTK 4 C minimal | 21.9 / 20.3 | 11.4 / 11.5 | 34.6 / 34.2 | 25.9 / 23.8 |
| Day minimal | 31.0 / 30.9 | 15.5 / 15.0 | 33.6 / 32.8 | 22.2 / 21.2 |
| Day task list | 34.0 / 30.9 | 15.5 / 14.3 | 36.1 / 35.4 | 23.1 / 21.0 |

**CPU to first frame, warm, 15 runs at 800x600 (ms):**

| App | Default, min / median | Single CPU, min / median |
|---|---|---|
| GTK 4 C minimal | 36 / 50 | 26 / 54 |
| Day minimal | 72 / 96 | 62 / 94 |
| Day task list | 56 / 98 | 56 / 92 |

**One-row change in a 1,000-row task list, 100 changes at 10 per second (CPU ms per change):**

| App | 800x600 default | 800x600 single | 1920x1080 default | 1920x1080 single |
|---|---|---|---|---|
| Day task list | 4.2 | 4.1 | 16.0 | 15.1 |

The 4x growth with window height is the rebinding of every visible row described above.

**Idle over 10 s:** 0.00% CPU and 0.0 to 0.2 context switches per second for every app, in every configuration.

**Threads:** 6 for GTK; 7 to 12 for Day.

**Binary size** (stripped, aarch64, release): day-min **5.3 MB**, day-demo 5.9 MB, gtk-min 68 KB. The dayscript engine, Fluent and the Day runtime are linked statically.

**Shared libraries loaded:** day-min 139, gtk-min 115. Day adds libadwaita, librsvg, AppStream and the like. libgtk4-layer-shell is in the list only because this proof links it.

## Bugs and gaps hit

- No AT-SPI ids on GTK. Ids reach only Day's own engine.
- `list` rebinds every visible row on any change to its items (`values_flow_by_reload`).
- The GApplication id comes from `DAY_APP_ID`, and every app that does not set it shares `dev.daybrite.day.app`. A second instance of *any* such Day app is forwarded to the first and exits. The benchmark had to set a distinct id per instance (`bench_app_id`).
- A layer-shell panel set up from a tweak on the root piece did nothing. From an inner widget it worked, and its height was 200 px instead of the 44 asked for.
- `corner_radius` has no effect on a `rectangle()` with `.background`.
- A platform theme at USER priority overrides app-level Day styles, such as text colour on a card.
- Animation on GTK is stepped on the main thread, and a colour animation rewrites CSS every frame (documented).
- On this machine: the Droid Sans Fallback font breaks Korean, and `dnf` removed fcitx5-gtk when installing the build dependencies.

## Maturity and risk

| | |
|---|---|
| Age | Repository created 2026-07-02, five months old. |
| Activity | 1,446 commits: 1,363 by one person, the rest dependabot. All 84 pull requests are from bots. 67 stars, 7 forks. |
| Releases | 30 releases from 0.6.1 (2026-10-26) to 0.8.3 (2026-12-14), often two in a day. |
| API churn | The compatibility promise starts at 0.8: a deprecation is kept for one minor release. Before 0.8 there was none. |
| Maintainer and funding | "The Daybrite Project", an org of 37 repositories. No sponsor or funding is stated anywhere we found. |
| Contributions | By invitation only, with copyright transferred to The Daybrite Project. We could not get a fix merged without an invitation. We would carry patches in a fork, under MPL-2.0. |
| Coding agents | The project is built for agents: agent instructions, MCP tools and agent tutorials. We found no stated policy on contributions written by agents. The commit history shows no agent co-author trailers (one message matched our search). |
| Test coverage on Linux | GTK and Qt conformance tests and dayscript walkthroughs in CI on Ubuntu under xvfb (X11). None on Wayland. Tier 2: "less thoroughly tested". |
| Size | About 453,000 lines of Rust and 93,000 lines of Markdown, written in five months. |

**The main risk is the bus factor and pace.** It is a remarkable body of work by one person, moving daily. Adopting it means tracking it closely or forking it.

### Licences

The dependency graph for the demo (Linux, GTK) has 177 crates (`results/licenses.txt`):
- MIT or Apache-2.0: 107;
- Unicode-3.0: 39;
- **MPL-2.0: 22, all of them Day's own crates**;
- Zlib, ISC, BSL-1.0 and Unlicense: a few.

No GPL-only crate is in the graph: `self_cell` is "Apache-2.0 OR GPL-2.0-only". The system libraries (GTK, libadwaita, librsvg) are LGPL.

**What MPL-2.0 would oblige us to do.** The MPL is file-level copyleft.
- If we ship Day's files, changed or not, we must make the source of **those files** available under the MPL, and keep their notices.
- Our own files can stay MIT, and the combined binary can be under our licence, provided we say where the MPL source is.
- It does not reach our code.
- A fork that patches Day's files must publish those patched files.
- Whether MPL dependencies are acceptable under D122 is the owner's question (below).

### Building it from source, offline, for our base

- **Rust.** Every crate comes from crates.io and can be vendored with `cargo vendor`, at pinned versions with `Cargo.lock`. `day-build` (used in `build.rs`) generates the resource accessors and the Fluent code from local files. We found no network access in it; the GitHub URLs in it are template strings for project scaffolding.
- **System libraries** as build elements: GTK 4 (4.10 or later; we used 4.22), libadwaita (1.5 or later; we used 1.9), librsvg and SQLite. **libadwaita and librsvg would be new elements for us** on top of GTK 4. Qt is not needed for the GTK backend.
- **Rust toolchain:** we used 1.100.1. A cold release build of the demo took 1 min 55 s wall, 216 s user CPU and about 1.7 GB peak RSS with two jobs.
- We did not use the `day` CLI for building. Its update check is off with `DAY_NO_UPDATE_CHECK=1`.

## Verdict per requirement

| Requirement | Verdict |
|---|---|
| React-like developer experience, reactive, UI in code | **Met.** Fine-grained signals, SwiftUI-style builders, typed tokens, regular API. Not React's model, but reactive all the way down. |
| Hot reload (and TypeScript) | **Not met.** None. Rebuild and restart takes about 3.2 s and loses state. TypeScript exists only in the side project `day-lite`. |
| SQLite driving the UI through live queries | **Met, with a caveat.** The spec 10 pattern fits the signals. Writes from other processes need our own watcher. The virtualised list rebinds every visible row on each change. |
| Text, internationalisation, accessibility | **Mostly met.** It is GTK's text stack, plus Fluent with plurals and bidi isolation. AT-SPI works but carries no ids. The input method was not tested. |
| Native performance | **Acceptable.** About +15 to 20 MB PSS and +40 ms CPU to first frame over plain GTK, a 5.3 MB binary and true idle. The per-change list cost scales with visible rows. |
| GPU first, CPU fallback | **Met, as GTK is.** Cairo works in a container with no devices. Vulkan works (on lavapipe here). |
| Our own look | **Partly met.** Corners, shadows, springs, layout animation and a continuous animation come through Day's API. Blur comes through GTK CSS from an escape hatch. A platform theme comes through GTK CSS under libadwaita. libadwaita cannot be removed. |
| Battery: draw only what changed, no idle work | **Met for idle** (0% CPU, near-zero wake-ups). A continuous animation on Cairo is expensive (64% of a core with blur). |
| Agent-first semantic tree with stable ids | **Partly met.** Day's engine has stable ids and good verbs, but is off by default and covers only elements given an id. AT-SPI has no ids. |
| MIT project, from-source offline build | **Met technically.** It vendors cleanly. MPL-2.0 is file-level copyleft and needs the owner's answer. libadwaita and librsvg would be new elements. |

## What was verified and what was assumed

**Verified by running:**
- every step in the step table except the input method;
- the benchmark tables;
- hot-reload timings;
- the platform theme;
- backdrop blur;
- the layer-shell panel;
- the container run;
- the Korean font cause;
- the dayscript engine.

**Taken from reading the source and docs, not run:**
- the backend sizes;
- the tiers and the coverage matrix;
- the CI contents;
- external toolkits ("Stage 0");
- `day-persistence`, `day-lite` and the MCP tools;
- the absence of telemetry;
- the macOS and Windows state.

**Assumed:**
- that the "GPU" result on lavapipe carries over to a real GPU;
- that `day-build` makes no network calls at build time (from reading the code, not from an offline build).

**Not done:**
- the input method;
- the Qt backend (dropped for time);
- `subsecond` (dropped for time);
- a debug-profile hot-reload loop;
- the row-binding count at 1,000 rows directly (it is inferred from the CPU scaling).

## Files

- `app/`: the demo, with screens basics, tasks, big, text, visual and panel chosen by `DEMO_SCREEN`.
  - `src/data.rs` is the spec 10 data layer.
  - `src/native.rs` holds the GTK escape hatches.
- `build.sh`, `session.sh`, `shot.sh`, `shots-basic.sh`: build, headless session, screenshots.
- `drive.py`, `drive.sh`, `vpointer/`: real pointer and keyboard input, AT-SPI, the dayscript engine, and the scenarios.
- `bench/`: the benchmark adapter and summary over `desktop/bench`.
- `hotreload.py`, `hotreload.sh`: rebuild-and-restart timings.
- `container.sh`: the rootless, device-less container run.
- `theme/gtk-4.0/gtk.css`: the stand-in platform theme.
- `fonts-no-droid.conf`: the font test.
- `licenses.py`: the dependency licences.
- `results/`: screenshots, AT-SPI dumps, notes, logs and raw data.
