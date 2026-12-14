# GTK 4 from Rust: the fifth UI framework proof

Status: proof finished 2026-12-14, time-boxed to about five hours. Nothing here is a decision. The
owner asked "What about GTK 4 itself?" after four candidates had been proven and benchmarked
(sections 10.3 to 10.10 of [02-desktop-environment.md](../../specs/02-desktop-environment.md),
[desktop/bench](../bench/README.md)). This proof builds the same demo as the others in Rust, on
gtk4-rs 0.11 with Relm4 0.11 as the reactive layer and our own theme on GTK's empty stylesheet
(no Adwaita, no libadwaita), and measures it with the bench's own code. GTK 4.22.5 as Fedora 44
ships it, in the OrbStack machine (aarch64, no GPU). Mid-way the owner widened the goal (D49 to
D51); those questions have their own sections at the end.

## Verdict

**GTK 4 is the most complete candidate by far, and the cheapest at run time; it is the weakest on
developer experience and hot reload, and it is GNOME's toolkit, not ours.**

- Everything the other proofs had to build or patch is already there and works: complex text
  (Arabic, Hebrew, mixed direction, CJK, Devanagari, Thai, colour emoji), input methods, a real
  AT-SPI tree with actions and editable text, virtualised lists, layer-shell with keyboard,
  fractional scaling, three renderers from one binary, region repaint on the GPU renderers, and
  zero CPU when idle. (The input method did not work in the test session; see Text.)
- It is fast and small: 4 to 9 ms of CPU for a one-row change in 1,000 rows (the best of all
  candidates), 30 ms of CPU to the first frame of the minimal app, 44 MB for the task list at
  800×600 tuned (about the same as Dioxus, more than Xilem's 16), 17 MB for each further task
  app, a 3.3 MB binary. The GTK stack itself comes from the system and is shared.
- Our own look works without Adwaita: rounded corners, large soft shadows, transitions, keyframes,
  60 fps motion and, unexpectedly, **live blur behind a translucent panel** in about 60 lines,
  because GTK's scene graph has a blur node and can draw any widget as a texture.
- The costs are in how it is written. Relm4 is an Elm architecture over a retained,
  object-oriented widget tree: views are built once and patched through `#[watch]` setters, lists
  are GObject models with factories, and the reactive SQLite layer has to bridge Rust values into
  GObject properties. It is reactive enough, but it is not "UI as a function of data" the way React
  or Dioxus are.
- **Hot reload is the weak spot**: live CSS reload works (state kept), but any Rust change is a
  rebuild and restart (see the hot-reload section). No Rust GTK hot-patching exists.
- GNOME's direction matters: new widgets and the modern look live in libadwaita, which we would
  not use, and libadwaita apps from Flathub ignore GTK themes by design (D49 section).
- On macOS and Windows GTK runs but looks and behaves foreign, and packaging is heavy (D50
  section): it is a poor cross-platform story.

For the shell and our own first-party apps on Linux only, GTK 4 from Rust is a credible, low-risk
choice whose gaps are developer experience and hot reload. As the cross-platform framework of D50
it is not a good fit.

## Step results

| Step | Result | Evidence |
| --- | --- | --- |
| 1. Window, input, scale 1.5, GPU and CPU renderers | Works | Real pointer clicks and typing through the compositor; same binary on `cairo`, `ngl` (GL) and `vulkan` at 1.5×, sharp text and borders. `results/step1-scale1.5-{cairo,ngl,vulkan}.png` |
| 2. Counter, text field, derived state, async load, list | Works | `results/tab-basics.png`, `results/step5-basics-after-agent.png` |
| 3. SQLite task list, live queries, other-process writes, 10,000 rows | Works | Rows kept by identity; a changed row updates only its row object; writes from another process (the bench and `dev/sql.py`) appear; the 10,000-row list is GTK's virtualised `ListView`. `results/tab-tasks.png`, `results/tab-big.png` |
| 4. Developer experience | Works with caveats | See below: Elm architecture, macro-heavy, GObject plumbing for lists |
| 5. AT-SPI tree, stable ids, agent client | Works with caveats | Full tree with roles, names, states, actions, text; ids need a 10-line workaround; click and set-text by id in 2 to 21 ms. Check boxes expose no action, and `grab_focus` and bounds are broken. `results/step5-*` |
| 6. Text, right-to-left, input method | Works with caveats | All scripts correct, including Korean once a broken fallback font is out of the way (a machine font problem, which also explains the Korean bug of two earlier proofs). Right-to-left fields align by the UI's direction, not the text's. Input method: fcitx5 was active with Pinyin but nothing reached the GTK field; not resolved in the time box. `results/step6-*` |
| 7. Layer-shell panel with keyboard and accessibility | Works | gtk4-layer-shell: exclusive zone respected (the window starts 68 px down), keyboard on demand, AT-SPI ids and actions. `results/step7-panel.png` |
| 8. Look: corners, shadows, transition, animation, blur | Works | All five, including backdrop blur within a window. `results/tab-visual*.png` |
| 9. CPU renderer in a rootless container with no devices | Works | Rootless podman, `--network none`, no `/dev/dri`, Mesa's drivers removed from the image: with `GSK_RENDERER=cairo` it draws; left to itself GTK tries Vulkan and GL, both fail, and it falls back to Cairo on its own. `results/step9-container-*.png`, `results/steps-rest2.txt` |
| 10. Hot reload | Works with caveats | CSS: live; Rust: rebuild and restart. CSS edit to screen 2.8 to 9 ms; Rust edit to screen 1.3 s with an incremental debug build, in-memory state lost, SQLite state kept |

## Measurements

Measured with desktop/bench's own code (`dev/bench-gtk.py` imports `bench.py` and only supplies
the app list), in the same headless sway session, CPU renderer (`GSK_RENDERER=cairo`), the C GTK
reference rebuilt and run in the same session. Load average 0.4 to 3.3 on 9 vCPUs, far quieter
than the original bench run (load up to 18), so compare the C reference column here, not the old
one. Raw data and full tables: `results/bench/` (`summary.md`, `libs.txt`, JSON lines). The task
list's memory, rows and animation figures are from a second run (`*-zfix-*`) after a fix (see
"Bugs").

Two settings affect every GTK app in this machine and were applied to all, the C reference
included: `GDK_DEBUG=no-portals` (xdg-desktop-portal is installed but no backend runs in a
headless session, so GTK otherwise waits 2 × 25 s at start), and `GSK_RENDERER=cairo` (without
it GTK chooses Vulkan on lavapipe, see below).

| | GTK from Rust, task list | GTK from Rust, minimal | GTK 4 C minimal (same session) | Earlier bench, for reference: Xilem / Dioxus task list |
| --- | --- | --- | --- | --- |
| PSS, 800×600, tuned (single) | 43.7 MB (window 975×600) | 29.8 MB | 28.9 MB | 16 / 40 MB |
| PSS, 1920×1080, tuned | 50.5 MB | 35.0 MB | 36.1 MB | 24 / 56 MB |
| PSS, 800×600 / 1080p, default | 50.5 / 63.0 MB | 40.7 / 47.5 MB | 33.6 / 44.6 MB | 16–30 / 42–92 MB |
| Each further app, 800×600 tuned | 17.1 to 17.7 MB | 8.7 to 9.8 MB | 10.9 to 12.9 MB | 6 / 15 MB |
| Each further app, 1080p tuned | 29.3 to 30.1 MB | 16.1 MB | 24.5 to 25.9 MB | 14 / 27 to 31 MB |
| CPU to first frame, min / median (default) | 51 / 59 ms (first buffer 1100×760) | 28 / 30 ms | 41 / 63 ms | 25–58 / 32–36 ms |
| CPU per one-row change, 1,000 rows (virtualised) | 3.6 / 4.4 ms (800, default / single); 8.6 / 7.1 ms (1080p) | – | – | 99 to 102 / 13 to 24 ms |
| Idle CPU / wake-ups per second | 0 / 0 after the fix (was 0.5–1 % and 51/s, see Bugs) | 0 / 0 | 0 / 0 | 0 / 2 |
| Animation, Visuals tab (keyframes, motion, live backdrop blur) | 7.6 to 8.0 ms per frame at 55 to 56 fps (800×600), 10.1 to 11.3 ms at 58 fps (1080p) | – | – | different scenes: 8 to 12 / 13 to 20 ms |
| Threads | 7 | 7 | 6 | 7 / 5 to 18 |
| Binary, stripped | 3.3 MB (SQLite bundled) + GTK from the system | 0.66 MB | 0.07 MB | 20 / 35 MB |
| Shared objects mapped | 115 (Fedora's GTK build) | 115 | 115 | 20 / 23 |

- **The default renderer without a GPU is a trap.** Left to itself GTK 4.22 rejects llvmpipe for GL
  and the CPU Vulkan device, then uses Vulkan on lavapipe anyway: 208 MB tuned and 295 to 300 MB
  default per app, 115 to 210 MB per further app, 46 threads. Agent desktops must set
  `GSK_RENDERER=cairo` (or we patch the selection in our build).
- **The cost of Relm4 and Rust over C is small**: the Relm4 minimal app is within 1 MB of the C
  reference tuned and starts on less CPU. The task list adds about 14 MB over the minimal app
  (SQLite with 10,000 seeded rows in the database's page cache, five page components built at
  start, the theme).
- **Wider window, same task**: GTK enforces the content's minimum width, so the task list window
  could not be made narrower than 975 px; its 800×600 figures are for 975×600.
- **Fedora's GTK pulls in a lot**: GStreamer, glycin, TinySPARQL, CUPS, colord, Avahi, Kerberos
  and X11 are mapped even by the C hello window (`results/bench/libs.txt`). A from-source GTK
  with media, print, tracker and X11 off would map far fewer; most of it is shared memory.
- Animation: GTK repaints only the damaged region (below), so these figures are for the moving
  stage and the panel, not the whole window. Each frame re-blurs the panel's area in software.

### Partial repaint

`dev/damage.sh` logs the damage rectangles the app sends to the compositor (`WAYLAND_DEBUG`),
1920×1080 window (`results/step-damage.txt`):

| | Cairo (CPU) | Vulkan (lavapipe) |
| --- | --- | --- |
| Caret blinking for 3 s in a field | 95 frames, each **the whole window** | 99 frames, each **1×20 px** (the caret) |
| One label changes (counter click) | 1 frame, whole window | 1 frame, whole window |

- GTK's scene graph knows exactly what changed (the GPU renderers send only the caret's
  rectangle), but **the Cairo renderer in 4.22 reports the whole window** every frame. Whether it
  also repaints the whole window or only reports it was not checked. On a CPU-only agent desktop
  this matters; the compositor proof should measure it.
- The caret blink in GTK 4 is a fade, so a blinking caret makes **about 30 frames a second**, not
  two; it stops after GTK's blink timeout (10 s by default), so idle stays at zero.
- The counter click produced one full-window damage on both renderers; the button's press
  state probably invalidated more than the label. Not investigated.

## Hot reload

`dev/hot-reload.py`, load average about 3 (`results/steps-rest2.txt`).

| Change | Route | Save to frame on screen | State |
| --- | --- | --- | --- |
| (a) Style (CSS) | Live: the app watches its stylesheet (`APP_THEME`) and reloads it | **2.8 to 9.3 ms** (8 edits; parse 0.4 to 1 ms) | Kept (counter value survived all 8 edits) |
| (a) Markup (the `view!` tree) | Rebuild and restart | as below | as below |
| (b) Logic in an event handler | Rebuild and restart (`cargo build`, debug, one crate changed) | **1.27 to 1.36 s** (build 1.2 to 1.3 s; 4 edits) | In-memory state lost; everything in SQLite kept (the open tab came back) |
| (c) New state in a component | Same route, measured edit was (b) | about the same: one crate rebuilds | Same |

- Live CSS reload is GTK's strength and costs about 30 lines: GTK can replace a stylesheet at run
  time and restyles in one frame. GTK's Inspector (Ctrl+Shift+D, `GTK_DEBUG=interactive`) also
  edits CSS live and shows the widget tree, which helps a great deal.
- For Rust there is no hot-patching for gtk4-rs or Relm4. The rebuild is fast because GTK is not
  compiled, and because state that matters lives in SQLite (spec 10), a restart puts the user back
  where they were except for transient state (the counter, a half-typed field).
- An `update` function could in principle be hot-patched with Dioxus's `subsecond`; views built
  once in `init` could not. Not tried.
- GtkBuilder XML (`.ui` files) can be reloaded at run time, but that is a separate UI language,
  which the owner ruled out (D41).

## Developer experience

What a component looks like (the counter, from `crates/demo/src/basics.rs`):

```rust
#[relm4::component(pub)]
impl SimpleComponent for Basics {
    type Init = ();
    type Input = Msg;          // enum Msg { Inc, Dec, Name(String), Load, Loaded(Vec<String>) }
    type Output = ();

    view! {
        gtk::Box {
            add_css_class: "card",
            gtk::Label {
                add_css_class: "big",
                #[watch]
                set_label: &model.count.to_string(),
            },
            gtk::Button { set_label: "+", add_css_class: "primary", connect_clicked => Msg::Inc },
        }
    }

    fn init(_: (), root: Self::Root, sender: ComponentSender<Self>) -> ComponentParts<Self> {
        let model = Basics { count: 0, /* … */ };
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Msg, sender: ComponentSender<Self>) {
        match msg { Msg::Inc => self.count += 1, /* … */ }
    }
}
```

Next to React:

- **It is the Elm architecture, not components with hooks.** State is a struct, changes are
  messages, `update` mutates. There is no `useState`; a new piece of state is a field, a message
  variant and an arm in `update`. Acceptable under the owner's terms, but more ceremony than React
  for small things.
- **The view is built once.** `view!` creates widgets in `init`; `#[watch]` marks setters that
  re-run after every `update` (all of them, unconditionally; `#[track]` and the tracker crate
  narrow it). Structure cannot depend on state: conditional or repeated UI means a `gtk::Stack`, a
  `set_visible`, a Relm4 factory or a GTK list model. This is the biggest difference from "UI as a
  function of data".
- **Lists are GTK's model-view.** For a keyed, virtualised list we write a GObject subclass for the
  row (`RowObject`, 50 lines with `glib::Properties`), a `SignalListItemFactory` whose rows bind to
  the object's properties through expressions, and `ListSync`, which diffs a query result into a
  `gio::ListStore` by key. Once written it is the best list in any candidate (virtualised, only the
  changed row redraws, 4 to 9 ms per change), but it is plumbing a React developer would not expect.
  Relm4's `FactoryVecDeque` is simpler but index-based, not keyed, and not virtualised.
- **Reactivity to SQLite** works on the spec 10 pattern (`crates/livedb`, about 480 lines with the
  GTK bridge): live queries by table, shared equal queries, rows kept by identity, one publish per
  transaction, other-process writes through a `gio::FileMonitor` and `PRAGMA data_version` (no
  thread, no polling). A live query delivers into a component as a message (one main-loop hop),
  or straight into a `ListSync`. Reads are synchronous.
- **Async**: `relm4::spawn_local` runs futures on the GTK main loop; no thread needed.
- **Compiler errors** are mostly good, because most code is plain gtk4-rs calls; errors inside
  `view!` point at the right line but sometimes name generated code. Two runtime mistakes cost
  time: calling `gtk::Settings::default()` before GTK is initialised panics (Relm4 initialises GTK
  only in `run`), and subclassing `gtk::Widget` needs `@implements gtk::Accessible, gtk::Buildable,
  gtk::ConstraintTarget` spelled out.
- **Docs and examples are plentiful** (GTK's own docs, the gtk-rs book, Relm4's book and ~45
  examples), and GTK concepts are stable and well known.
- **Build times** are short: the first debug build of the workspace took about 50 s and an
  incremental build of the demo about 1 to 3 s (3 jobs, low load). GTK's C libraries are not compiled.
- **Would plain gtk4-rs or another layer serve better?** Plain gtk4-rs is the same widgets with
  more boilerplate (manual signal wiring and state cells); Relm4 is the better layer of the two and
  cost nothing measurable (minimal app within 1 MB of C). A React-like layer on GTK would need a
  reconciler that creates and patches widgets from a virtual tree; such projects exist only as
  small experiments for Rust. The parallel GTKX proof covers the TypeScript version of that idea.

## Accessibility and agents

`dev/atctl.py` (about 130 lines, standard AT-SPI through pyatspi) lists any GTK app's tree and acts
by id: no extra code in the app, no synthetic input. Session log: `results/step5-tree-tasks.jsonl`.

- **By default, with no developer effort**, every GTK 4 widget is in the tree with its role, name,
  states (focused, checked, editable, showing…), actions (`click` on buttons and toggles,
  `activate` on fields) and text. Text fields implement EditableText: `set-text` replaced the
  contents and the app's derived label updated at once. List rows created by the virtualised list
  appear as they scroll into view and carry the bound data (the row's check box is named after
  the task).
- **Stable ids need a workaround.** GTK answers AT-SPI's `AccessibleId` with the widget's
  GtkBuildable id, which only GtkBuilder (XML) sets. A UI written in code has none. `agent.rs` sets
  the same private object data from the widget's name (`gtk-builder-set-id`); 10 lines, but it
  depends on a GTK internal. Upstream would need a public setter.
- Measured: click by id 2 to 21 ms, set text 8 ms (Python client, including the tree walk).
- **Gaps:** check boxes expose no action (an agent cannot toggle a task's done box by id;
  clicking its row or a real click works); `Component.GrabFocus` returns an error; bounds are
  offset (they miss CSS padding and margins, so bounds-based clicking is wrong by tens of pixels);
  label nodes list eight clipboard and link actions each, which is noise.
- A screen reader speaking was not tested; GTK 4 with Orca is GNOME's everyday configuration.

## Text and input

Screenshots `results/tab-text.png`, `results/step6-*.png`; log `results/steps-rest2.txt`.

- **Rendering**: Arabic (joined, right-to-left), Hebrew, mixed direction with numbers, Chinese,
  Japanese, Devanagari (conjuncts), Thai and colour emoji (skin tones, families, flags) all
  correct through Pango and HarfBuzz, in labels, entries and the multi-line editor.
- **Korean** appeared as loose jamo. The cause is the machine's fonts, not GTK: fontconfig prefers
  *Droid Sans Fallback* for Hangul before Noto Sans CJK, and that font draws Hangul as separate
  jamo; `pango-view` shows the same (`results/pango-view-korean.png`), and with that font
  rejected through fontconfig the same text renders as syllables
  (`results/step6-text-droid-fallback-rejected.png`). The Xilem and Dioxus proofs ran in this
  machine and blamed Parley for broken Korean; this is very probably the same font.
- **Right-to-left editing**: a real click into the Arabic field, Home, typing Arabic, Ctrl+Left
  and typing again gave the expected logical text (` xجديدمرحبا بالعالم`, read back over AT-SPI)
  with the caret moving visually right to left (`results/step6-rtl-edit.png`). The field stays
  left-aligned: GTK aligns by the widget's direction (the UI locale), not by the text; an app sets
  `xalign` or the direction per field.
- **Input method**: fcitx5 was active with Pinyin (`fcitx5-remote` state 2), yet typed keys went
  nowhere: no pre-edit, nothing committed (`results/step6-ime-preedit.png`). GTK 4 talks to input
  methods over Wayland's text-input protocol or the fcitx/IBus GTK module; which link was broken
  in this headless sway was not found in the time box. GTK 4 with fcitx5 and IBus is in everyday
  use on GNOME and KDE, so this is likely the test setup, but it is **not verified here**, and
  candidate window placement was not seen.

## The look

The whole look is `crates/demo/src/theme.css` (145 lines) on GTK's built-in **Empty** theme, which
draws nothing, so nothing of Adwaita remains (`results/tab-*.png`).

- Rounded corners, borders, gradients, **large soft multi-layer shadows** (`box-shadow`, any blur
  radius), outlines and focus rings: plain CSS, all renderers.
- **Transitions**: CSS `transition` on any animatable property, including `transform`
  (the "+" button scales on press, the "Transition" box changes size, radius and colour), and
  `GtkStack` transitions (crossfade between pages, slides, rotations).
- **Continuous animation**: CSS `@keyframes` (the pulsing dot) and frame-clock motion from Rust
  (`add_tick_callback`, the moving shapes), synchronised to the compositor's frame callbacks.
- **Blur behind a translucent panel exists after all**, within a window: `visuals.rs` has a 60-line
  widget that draws a `WidgetPaintable` of whatever is behind it through `Snapshot::push_blur`,
  clipped to its rounded shape, with the translucent tint on top. It follows the moving shapes live
  at 55 to 58 fps on the CPU renderer. GTK has no CSS `backdrop-filter` and cannot blur other
  windows; behind a panel over other apps, blur is the compositor's job (as the compositor proof
  found).
- What a custom theme costs: every widget we use needs rules (we wrote buttons, entries, check
  boxes, scroll bars, lists, text views); a complete theme for all of GTK's widgets is a real
  design job (Adwaita's is several thousand lines of SCSS). Icons come from the icon theme.

## Upstream

Desk research, not verified in depth.

- **GTK 4**: a GNOME project, LGPL-2.1-or-later, maintained by a small core (Matthias Clasen and
  Benjamin Otte of Red Hat, with Emmanuele Bassi, Carlos Garnacho and others) and funded mostly
  through Red Hat and the GNOME Foundation. A stable minor release about every six months with
  GNOME (4.22 in this machine), API-stable within 4.x, with deprecations ahead of an unscheduled
  GTK 5. Linked dynamically, LGPL is fine for an MIT project.
- **gtk4-rs**: the gtk-rs team (Bilal Elmoussaoui, Sebastian Dröge and others), MIT. Releases
  follow GTK about twice a year; each 0.x release has small breaking changes.
- **Relm4**: a small team led by Aaron Erhardt, Apache-2.0 OR MIT, 0.x with breaking releases about
  yearly; a few active maintainers, so a modest bus factor. Easy to fork if needed: it is a thin layer.
- **gtk4-layer-shell**: one maintainer (William Wold), MIT; the Rust binding is MIT.
- **rusqlite**: MIT, SQLite bundled (public domain).
- **GNOME's direction**: new widgets (adaptive layouts, dialogs, toasts, navigation views, spring
  animations) go into libadwaita, which carries Adwaita's look and discourages restyling; GTK
  itself grows the scene graph and renderers. A non-GNOME desktop that themes GTK keeps working,
  but builds its own widget layer for whatever libadwaita offers, and its theme is unsupported
  territory: GTK's CSS node names and classes can change between minor releases (they did
  between 4.x releases), so a theme needs testing on every GTK update.

## What GTK 4 needs at run time, and BuildStream

From the mapped libraries (`results/bench/libs.txt`) and GTK's build options. Checked by element
name against freedesktop-sdk `release/26.08` (`elements/components`) and gnome-build-meta `master`
(`elements/sdk`) with `dev/element-lists.py`; versions and options were not checked.

| Needed by GTK 4 | freedesktop-sdk 26.08 | gnome-build-meta |
| --- | --- | --- |
| glib, cairo, pango, harfbuzz, fribidi, fontconfig, freetype, pixman, libpng, libtiff, libxkbcommon, wayland, wayland-protocols, libepoxy, libdrm, Vulkan loader, at-spi2-core, sqlite | yes | glib, cairo, pango, at-spi2-core overridden with newer versions |
| graphene, gdk-pixbuf | yes | also overridden |
| libjpeg (turbo) | not found under that name (likely `libjpeg-turbo`, not checked) | – |
| **GTK 4 itself** | no (only `gtk3.bst`) | `sdk/gtk.bst` |
| libadwaita | no | `sdk/libadwaita.bst` (we would not ship it for our apps) |
| gtk4-layer-shell | no | no: our own element |
| Media (GStreamer), glycin, TinySPARQL, CUPS, colord | GStreamer, CUPS, colord yes | – : all optional in GTK's build; we can turn them off |

So GTK 4 is one element of our own (or GNOME's `sdk/gtk.bst` through a junction), plus
gtk4-layer-shell. GNOME overrides several freedesktop-sdk libraries with newer versions, which
suggests GTK's current release may need newer glib or pango than the SDK has; that was not
checked and is the main risk.

## Third-party GTK apps from Flathub

- GTK 4 apps in Flatpak use the GNOME runtime's GTK, not ours. Plain GTK 4 apps follow the GTK
  theme if it is installed where they can see it; there is no Flatpak theme extension for GTK 4
  as there was for GTK 3, so a theme must reach them as a user stylesheet or by a runtime change.
- libadwaita apps (most new GNOME-ecosystem apps) ignore GTK themes; see D49 below for what the
  user-stylesheet route does to them.
- Using GTK 4 ourselves does not by itself make Flathub apps look like ours; the same theme
  question exists for every candidate. What it does give: our apps and plain GTK apps share one
  stylesheet language and one set of widgets, so a platform theme written once serves both.

## Bugs and gaps hit

- **An infinite CSS animation on a hidden page keeps GTK's frame clock running**: the pulsing dot
  on the (hidden) Visuals page made the app wake 51 times a second and use 0.5 to 1 % CPU on the
  Tasks tab. Fixed by enabling the animation only while the page is mapped (`.on-screen .pulse`);
  idle is then 0 wake-ups (`dev/idle-probe.sh`). A tick callback on a hidden page has the same
  effect; ours now stops on unmap. Battery rule for our kit: no infinite animation without a
  visibility guard.
- GTK waits 25 s per portal at start when xdg-desktop-portal is installed but has no backend
  (headless sessions, containers). Our sessions must run a portal backend or set
  `GDK_DEBUG=no-portals`.
- Without a GPU GTK picks Vulkan on lavapipe (300 MB per app); `GSK_RENDERER=cairo` is needed.
- AT-SPI: no settable accessible id from code; no action on check boxes; `GrabFocus` fails;
  bounds offset by CSS padding.
- Right-to-left fields align to the widget direction (the UI locale), not the text.
- Relm4: `#[watch]` runs every watched setter on every message; `gtk::Settings` before `run`
  panics unless `gtk::init()` is called first.
- A fallback font in the machine (Droid Sans Fallback, preferred by fontconfig before Noto CJK)
  renders Hangul syllables as separate jamo; `pango-view` shows the same. The Korean bug reported by
  the Xilem and Dioxus proofs is very probably this font, not Parley. Our fontconfig must prefer
  Noto CJK (or not ship Droid Sans Fallback).

## Verdict per requirement

| Requirement | Result |
| --- | --- |
| React-like, UI in code, UI as a function of data (D41) | Partly. UI in code with no separate UI language, reactive through Relm4's Elm architecture; views are built once and patched, lists need GObject models. |
| SQLite drives the UI (spec 10) | Meets, with the best one-row update of all candidates (4 to 9 ms, virtualised); about 480 lines of our own layer, other-process writes included. |
| Text, internationalisation (D42) | Meets for rendering and editing; the input method was not shown working here (test setup, likely); RTL alignment follows the UI direction. |
| Accessibility (D42) | Meets best of all candidates by default; gaps for agents listed above. |
| Native performance (D48) | Meets: 30 to 60 ms CPU to first frame, 30 to 50 MB per app tuned, 17 to 30 MB per further app, 3 MB binary. Heavier than Xilem, about like Dioxus. |
| GPU-first with CPU fallback (D40) | Meets: GL and Vulkan renderers and Cairo, one binary; the fallback must be chosen explicitly. |
| Hot reload (D45) | Weak: live CSS only; Rust changes rebuild and restart. |
| Modern look of our own, not Adwaita | Meets, including in-window backdrop blur; a full theme is real work. |
| Battery: draw only what changed, idle is free | Meets on the GPU renderers (region damage) with zero wake-ups when idle if animations are guarded; the Cairo renderer reports whole-window damage. |
| Licence | LGPL GTK linked dynamically; everything else MIT or Apache-2.0. |

## D49: one platform look for every GTK app, ours and Flathub's

Tested in the machine with `dev/theme-thirdparty.sh` (our demo's stylesheet installed as a GTK
theme named Rouge in a throwaway data folder), screenshots `results/d49-*.png`.

- **Plain GTK 4 apps follow a platform theme completely.** `gtk4-widget-factory` and `gtk4-demo`
  with `GTK_THEME=Rouge` take our look with no change to the apps
  (`results/d49-widget-factory-our-theme.png`). A theme is chosen per system through the
  `gtk-theme-name` setting (`settings.ini` or the settings portal) or `GTK_THEME`.
- **libadwaita apps ignore the theme setting by design** and always load Adwaita; only the
  `GTK_THEME` variable (meant for debugging) and the user stylesheet `~/.config/gtk-4.0/gtk.css`
  reach them. Both produce a **hybrid** in GNOME Calculator: our buttons, frames and background
  over Adwaita's layout and colours, with the blue "=" accent lost, the drop-down arrows gone and
  Adwaita's grey keypad keys kept under the user stylesheet
  (`results/d49-calculator-default.png`, `…-gtk-theme.png`, `…-user-css.png`). Nothing crashed;
  the result is simply neither look. That is GNOME's stated position: libadwaita apps are
  designed and tested against Adwaita only, their custom widgets carry their own CSS, and
  restyling them is unsupported.
- **What does work for libadwaita apps** is its own variables: accent colour (system setting,
  honoured since libadwaita 1.6), light or dark, and its named colours (`@define-color
  window_bg_color …`, CSS variables in newer versions) set in the user stylesheet. That gives our
  colours and accent to every libadwaita app, but not our shapes, shadows or motion.
- **Flathub**: apps use the GNOME runtime's GTK and libadwaita, not ours. A GTK 4 theme reaches
  them only as the user stylesheet (Flatpak exposes `~/.config/gtk-4.0` to apps that request it,
  and most GNOME-ecosystem apps do) or through the settings portal for accent and dark mode.
  There is no Flatpak theme extension for GTK 4.
- **Our own widget library in place of libadwaita** is possible: libadwaita is a widget library on
  GTK, and ours would be the same (adaptive layouts, navigation, dialogs, toasts, spring
  animations). But it only styles apps written against it; third-party apps keep libadwaita.
- **Verdict**: on GTK, "define the look once" holds for our apps and plain GTK 4 apps; for the
  libadwaita majority of new Flathub apps it gives accent and colours, not the look. Taking GTK
  does not solve D49 for third-party apps any better than another toolkit would, except through
  colours. Doing better would mean shipping a patched libadwaita in a custom runtime, which
  Flathub apps do not use.

## D50: GTK 4 and Relm4 outside Linux

Desk check only; nothing was built on macOS or Windows.

- **Runs**: GTK 4 has macOS (Cocoa backend, GL or Metal-less GL renderer) and Windows (Win32
  backend, GL, Vulkan or Cairo) support, and gtk4-rs and Relm4 build there. Maintenance is thin:
  the macOS backend has had one or two part-time maintainers, and both ports trail Linux in bugs
  fixed.
- **Look and feel**: foreign on both. GTK draws its own widgets with its own theme (Adwaita or
  ours), its own file choosers unless the native dialog API is used, its own menus (no global menu
  bar integration on macOS beyond a basic one), its own text input handling with known IME and
  accessibility gaps: there is no AT-SPI on macOS or Windows, and GTK 4 does not implement
  NSAccessibility or UI Automation, so **apps are invisible to screen readers and agents outside
  Linux**.
- **Packaging**: the app must ship GTK and about 40 to 60 shared libraries (glib, pango, cairo,
  harfbuzz, gdk-pixbuf, librsvg, icon theme, schemas), typically from MSYS2 on Windows or Homebrew
  or gtk-osx on macOS, bundled by hand or with scripts (no `cargo bundle` path that just works);
  tens of megabytes before the app. Signing and notarising on macOS adds work.
- **Blunt**: GTK 4 is a Linux toolkit that happens to run elsewhere. As a cross-platform framework
  for outside developers it would be the weakest of the candidates on macOS and Windows; only
  Linux users would get the native-feeling result.

## D51: state of the art, measured against macOS

### Animation and transitions

What GTK 4 has (all verified in the demo unless marked):

- CSS `transition` on any animatable property, including `transform` (2D and 3D matrices),
  `opacity`, `filter`, `box-shadow`, colours, sizes; CSS `@keyframes`; easing curves.
- `GtkStack`, `GtkRevealer` and `GtkPopover` transitions (crossfade, slide, rotate, swing).
- A frame clock synchronised to the compositor, for any motion in code (`add_tick_callback`).
- A scene graph (GSK) with transforms (3D perspective included), opacity, blur, shadows, rounded
  clips, masks, blend modes, cross-fades, colour matrices and GL shaders (`GskGLShader`
  deprecated; new renderers do not run custom shaders), all composable in a widget's `snapshot`.
- Live backdrop blur within a window (our `Glass`, measured above).
- In libadwaita, not GTK (desk): `AdwSpringAnimation` (damped springs), `AdwTimedAnimation`, and
  navigation views with gesture-driven, interruptible swipe transitions.

What is missing next to Core Animation and SwiftUI:

- **No implicit, interruptible, layout-aware animation.** SwiftUI animates any state change
  (`withAnimation`), including layout (position and size of every view that moved) and
  insertion and removal, with springs that retarget mid-flight. GTK animates CSS properties and
  stack pages; a widget moving because the layout changed jumps. Matching SwiftUI means our own
  layer: record positions before an update, apply transforms, animate them back (FLIP), which a
  widget library could do with `snapshot` transforms.
- **No matched-geometry or shared-element transitions**, no animated list insertions in
  `ListView`, no animation of layout managers.
- **Springs and gesture-driven motion** exist only in libadwaita, which we would not use; we would
  reimplement them (small: a spring is a few dozen lines on the frame clock).
- **No compositor-side animation**: every frame is drawn by the app on the main thread; Core
  Animation runs layer animations in the render server, smooth even when the app is busy.
- **Blur behind other windows** is the compositor's job on Linux, not GTK's.

The richest thing built here: the Visuals tab (`results/tab-visual.png`) combines a page
crossfade, CSS transitions on size, radius, colour and scale, a keyframes pulse, frame-clock motion
of three shapes, and a live blurred glass panel over them, at 55 to 58 fps on the CPU renderer.
A 3D card flip or a spring was not built in the time box; GSK's 3D transforms make the flip a
transition on `transform`.

### Agent control by default

- **Yes, largely, with no developer effort.** Every GTK 4 app on Linux exposes its widget tree over
  AT-SPI: roles, names (from labels), states, text, editable text, actions (`click`, `activate`),
  values. `dev/atctl.py` drove our app, the panel and would drive any GTK app the same way.
- **Without stable ids.** Only apps built with GtkBuilder `.ui` files carry ids (their object ids),
  so most apps written in code expose none; agents must address controls by role, name and
  path, which breaks when the text or layout changes. Our kit can set ids everywhere (`agent.rs`),
  third-party apps would not.
- **Gaps seen**: check boxes have no action, focus by AT-SPI fails, bounds are offset by CSS
  padding. For third-party apps these are GTK bugs to fix upstream; for ours, a kit can paper
  over them.
- **No semantic layer**: AT-SPI shows controls, not the app's data or commands. An agent can click
  "Add" but cannot ask for "the tasks"; GTK's `GAction`s (app and window actions) are exported on
  D-Bus for apps that use `GtkApplication` and could serve as a command list (desk, not tested).

### Accessibility by default

- GTK 4's accessibility is built in: every standard widget has a role and states, labels name their
  controls (`mnemonic_widget`, `labelled-by`), and text widgets implement the text interfaces Orca
  needs. It is GNOME's daily configuration, maintained, and the best default of any candidate.
- What developers still must do: name icon-only buttons (`tooltip` or accessible label), relate
  custom widgets, and set roles on custom widgets (our `Glass` has the generic role).
- It is Linux-only (see D50). A screen reader speaking was not tested here.


## Verified, assumed, not done

- Verified in the machine: every step result and figure above, unless marked desk research.
- Assumed or desk research: upstream staffing and cadence, GNOME's direction, Flathub theming
  behaviour beyond the one libadwaita app tested, macOS and Windows (D50), BuildStream versions.
- Not done: a real GPU, a screen reader speaking, IBus, cold start, memory after long use,
  hot-patching of Rust code (no tool exists for GTK; Dioxus's `subsecond` could in principle patch
  `update` functions but not views built once, and was not tried).

## Left in the machine

`gtk4-devel`, `gtk4-layer-shell-devel`, `sqlite-devel`, `gtk4-devel-tools`, `libadwaita` and
`gnome-calculator` installed with dnf (`fcitx5-gtk` was upgraded as a side effect); the build
folder `~/target/kit-spike-gtk` (debug and release builds and the benchmark binaries); the podman
image `gtk-spike-runtime` (755 MB; Fedora's GTK 4 with its dependencies). Everything started in the machine was stopped (`dev/clean.sh`).
