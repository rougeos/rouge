# The core and the backend

The framework draws through one renderer today, Rune (specs/13-app-framework.md, section 10).
This page says where the line between our code and Rune runs, what a backend must provide,
where the code still leans on things only Rune does, and what is left on Rune's side for now.

## The crates

- `crates/core` (`kit-core`): ours, and names no renderer. The retained tree and its
  operations (`tree.rs`), the protocol's types and encoding (`protocol.rs`, docs/protocol.md),
  props by meaning (`props.rs`), our style properties with their resolution for appearance,
  window width and disabled state, and the inherited text properties (`style.rs`), roles
  (`role.rs`), the default colours and springs (`theme.rs`), the binding interpolation and
  virtual-list row maths (`bindings.rs`), the `Backend` trait (`backend.rs`) and the inspect
  interface (`inspect.rs`). Its dependencies are serde and serde_json. Its tests run with no
  window and no display.
- `crates/backend-rune` (`kit-backend-rune`): the only crate that names Rune. It turns the
  core's tree into Rune elements each time Rune runs its view, turns Rune's callbacks into the
  core's events, and implements the inspect interface on Rune's own facilities.
- `crates/node-host` (`kit-node-host`): the Node-API module. It decodes calls from JavaScript
  with the core's types and hands them to a `Backend`. It names the Rune backend in one place
  (`fn backend()`), the line that chooses the renderer.

## Trait or functions: what marks the line

- **`kit_core::backend::Backend`, a trait**, for what a host asks of a renderer: run a window
  (on this thread, or on a thread of its own where the platform allows), say when it is ready
  or why it failed, take a batch, answer a request, set the event sink, quit. The Node host
  uses only this trait, so a second backend plugs in with one changed line. A trait with one
  implementation is the right size here: it is the line a second renderer would have to meet.
- **`kit_core::inspect::Inspector`, a trait**, for the inspect interface (below). Tests and agent
  tools use only our socket and our format; the trait is what a backend implements to serve it.
- **Plain functions for everything else.** Building elements from the tree (`view.rs`), mapping
  our style properties onto Rune's builders (`paint.rs`) and the live values for bindings
  (`live.rs`) are functions inside the Rune backend, not behind traits. An abstract "element
  builder" with one implementation would be guesswork about what a second renderer looks like;
  the core gives the backend typed, resolved data (`Style::resolve`, `Inherited::text_style`,
  `single_line_input_padding`, `interpolate`, `visible_rows`) and the backend turns it into its
  own calls.

The core keeps state a renderer should not own: the tree, node versions for memoising
rebuilds, the input fence (each field's text and edit number), the virtual list's index-to-node
cache, and a queue of effects the backend carries out (`Effect`: focus, blur, scroll, and
inputs created, replaced, reconfigured or removed). The backend keeps the state that belongs to
the drawing: Rune's text editors (caret, selection, composition), its live values and its
element tree.

## What a backend must provide

What the proof's host asked of Rune, and so what a second backend would have to do:

| Area | What is needed | In the Rune backend |
| --- | --- | --- |
| Windows | Open one window of a size and title, run the loop on the calling thread until it closes; on Linux optionally on a thread of its own; report closing. | `App::run`; `run_detached` with the threading patch. |
| Frame scheduling | Take a batch from another thread and apply it before the next frame; rebuild only what changed; report when a given frame is on screen. | `AppHandle::update_if`; `memo_with_hash` keyed on node versions; `Tx::after_presented`. |
| Layout | Flex rows and columns, gap, padding, margins, fixed, fractional, full and fit sizes, min and max, grow and shrink, alignment, absolute offsets, clipping. | Rune's builders on its Taffy layout. |
| Paint | Fills, linear gradients, borders, corner radii (each corner), one shadow, a focus ring, opacity, scale, rotation, blur, translation. | Rune's builders. |
| Text | Shaping with size, weight, line height, tracking, monospace, italic, alignment, colour, truncation, line clamp, wrapping; a default font stack. | Rune's text (Parley). |
| Text editing | Editable single- and multi-line fields with a caret, selection, IME composition, secure entry and a placeholder; text changed from outside without disturbing an edit in progress. | Rune's `TextEdit`, created and replaced from the core's `Effect`s; `on_input_change`, `on_submit`. |
| Scrolling and virtualisation | Scroll views on either axis with momentum; scroll to an offset; a list of N rows of estimated height that asks for the visible rows by index. | `.scroll()`, `.scroll_x()`, `Tx::scroll_to`, `on_scroll_offset`, `virtual_rows`. |
| Interaction states | Hover, press and focus styles painted without a rebuild; hover groups; press, double press, hover and focus callbacks; drag with a spring back. | Rune's paint states (`hover`, `pressed`, `focused`), `hover_group`, `on_press`, `on_double_press`, `on_hover_change`, `on_focus_change`, `on_drag`. |
| Animation | Springs on layout and paint changes; enter and exit transitions; shared-element morphs; looping motion; values evaluated every frame from a scroll or drag offset without a rebuild. | `.motion(Spring)`, `.transition`, `.matched`, loop specs, `Live` values with `live_opacity`, `live_scale`, `live_rotation`, `live_blur`, `live_offset` and `Tx::live_only`. |
| Appearance | Light or dark from the platform, with an override for tests. | Rune's portal reading; `dark_override` in the backend. |
| Accessibility | Roles, names, values, states and bounds exposed to the platform (AT-SPI on Linux), keyboard focus order. | AccessKit inside Rune; we pass role, label, checked, disabled and focusable. |
| Inspect | The interface below. | Proxied to Rune's inspect socket. |

## The inspect interface

Tests and agent tools never talk to a renderer's own sockets. The core defines a small
interface (`crates/core/src/inspect.rs`): one JSON request per line on a Unix socket, at the path
given in `KIT_INSPECT`, answered with `{"ok": …}` or `{"error": "…"}`.

| Request | Answer |
| --- | --- |
| `{"op":"tree"}` | The tree as the platform's accessibility sees it: nodes with `id` (our `id` prop), `role` (our role names), `label`, `value`, `bounds` `[x, y, w, h]` in window points, `states` and `children`. |
| `{"op":"act","id":S,"action":"press"\|"focus"}` | Perform an accessibility action on a node by id. |
| `{"op":"snapshot","path":P}` | Write a PNG of the window as the backend drew it. |
| `{"op":"idle","timeout":S}` | Wait until no animation or rebuild is pending, or the timeout. |
| `{"op":"frames"}` | The number of frames presented so far. |

The Rune backend serves this socket itself and answers from Rune's inspect socket, which it
opens next to ours (`<path>.renderer`). It maps Rune's accessibility roles to ours, Rune's keys
to ids and Rune's names to labels, and it hides Rune's tree revisions: Rune acts on a node of a
given revision, so the backend reads the revision, acts, and retries if an animation or a
commit moved the tree in between. Rune also writes snapshots only under the working or
temporary folder, so the backend renders to a temporary file and moves it to the path asked
for. `tests/lib/kitapp.py` is the client the tests use.

### What the checks still use that the interface does not cover

The proof's checks and benchmarks were ported onto this interface; none talks to Rune's
socket. They still use, from outside the interface:

- **The compositor** for real pointer input (vinput), keyboard input (wtype), the window's
  place on the output (swaymsg) and screenshots as composited (grim). These test the platform
  path, which is their point, and stay. The interface's `snapshot` covers the backend's own
  drawing.
- **The demo's probe socket** (`apps/demo/src/probe.ts`) for React and bridge counters, the
  JavaScript heap, timed writes, the `presented` time of the next commit, and the host's
  `request` calls (`stats`, `value`, `appearance`). It is part of the demo, not of the framework.
- **`/proc`** for per-thread CPU and memory.
- **One backend variable**, `RUNE_CPU_FIRST=only`, which the tests set to measure with Rune's
  software painter as the proof did (`PAINTER_ENV` in `tests/lib/kitapp.py`).

What the interface would need to replace the rest: text input into a node by id (the typing
benchmark uses wtype, which is right for a platform test but slow and needs a compositor), a
scroll by id, an appearance switch (today a test-only `request`), a way to choose the painter,
and the counters `stats` gives. The next steps can add these as they are needed.

## Where the proof leaned on Rune-only behaviour

- **Memoised rebuilds.** Rune runs the whole view function on each change and memoises
  subtrees by a hash; the backend keys each node on its version from the core, so an unchanged
  subtree costs a hash. A retained renderer would take the core's changes directly instead,
  and the version counters are what it would use.
- **Paint states without a rebuild.** Hover, press and focus styles, and hover groups, are
  Rune element properties, so they cost no rebuild and no JavaScript. That is why the style
  compiler limits what a state may change (`STATE_PROPS`). Another backend must paint these
  states itself or the limit has to change.
- **Live values.** Scroll-linked and drag-linked properties use Rune's `Live` values, updated
  without a view run (`Tx::live_only`). The interpolation is ours (`kit_core::bindings`); the
  per-frame evaluation is Rune's.
- **Text editing.** Caret, selection, composition, and the rule for replacing text while the
  user types are Rune's `TextEdit`. The fence that decides whether a replacement may happen is
  ours (`Tree::apply` on `v`), so the protocol keeps an `input` abstract.
- **Accessibility and inspection.** The accessibility tree and the actions on it are AccessKit
  inside Rune; our interface is a translation of Rune's dump.
- **Transitions, springs, loops and shared-element morphs** are Rune's animation system; our
  style properties name them by meaning (`enter: "slide-up"`, `motion: {d, b}`, `loop`), and
  `paint.rs` maps them.
- **Start-up marks** (`request marks`) read Rune's own instrumentation.

## Left on Rune's side for now, and how each would move

- **The element tree and its layout.** We rebuild Rune elements from our tree; we do not keep
  our own layout. Moving it would mean computing layout in the core (Taffy is a separate crate)
  and giving the backend positioned boxes. Not worth it while one backend exists.
- **Text editing state.** Stays in the backend by design (it is platform input). A second
  backend brings its own editor and keeps the same fence.
- **Accessibility tree.** Built by Rune from the roles and labels we set. To move: build the
  AccessKit tree from the core's tree (it has roles, labels and states already) and give it to
  the backend; the inspect interface could then answer `tree` from the core without asking the
  backend, except for bounds.
- **Frame counting, idle detection and snapshots** come from Rune's inspect socket. They would
  move into the backend trait as methods (a frame counter, an idle signal, a render to an
  image) once a second backend needs them.
- **The software painter switch** is Rune's environment variable (above).
- **Window appearance** (the light or dark signal) is read by Rune from the desktop portal.
  It would move to the host, which would push it through `request appearance`.

## Platforms

The two-context model (drawing loop on the main thread, app in a worker) is the default
everywhere. The single-context variant is Linux only, behind `cfg(target_os = "linux")` in
`kit-backend-rune` and `kit-node-host` and a platform check in the launcher. The inspect
socket server is behind `cfg(unix)`. Nothing else in the crates is Linux-specific; see
kit/README.md for what a macOS build needs.
