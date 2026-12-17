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
| Paint | Fills, linear gradients, borders, corner radii (each corner), one shadow, a focus ring, opacity, scale, rotation, blur, translation. A border takes room in layout, as a CSS border does: padding and content lie inside it. | Rune's builders; `border_layout` for borders (Rune's border alone draws over the padding). |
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
| `{"op":"drawn","id":S}` or `{"op":"drawn","ids":[S…]}` | What is drawn now for a node (by `id`, else key), mid-animation included: `bounds` as drawn, `target` (where it is going), `opacity` (its own times its layer's), `scale`, `fill` (`#rrggbbaa`, absent when none), `moving`, `exiting` (removed and still drawn). `null` for a node not drawn. With `ids`, an object keyed by id, all read from the same frame. The motion checks sample it in wall time. |
| `{"op":"unsettled"}` | Every element drawn in the last frame that is not at rest: entering, leaving, or with any change playing (one drawn invisible or of no size is left out: it shows nothing). Each with `id` (else the backend's key), `path`, `opacity` as drawn, `bounds`, and `target` when it differs. The first-frame checks sample it (`tests/lib/frames.py`). |

**Review requests** (`crates/core/src/review.rs`), for tools that look at, measure and adjust an
interface precisely (the canvas's control API, [canvas-control.md](canvas-control.md)). The core
answers them; a backend only gives, through three more `Inspector` methods, where elements were
drawn (`layout`), read and write access to the core's tree and overrides on the drawing thread
(`read_core`, `write_core`), and a window resize (`resize`). Each has a default that refuses.

| Request | Answer |
| --- | --- |
| `{"op":"layout"}` | Every drawn element: `id`, `rect` in window points as drawn, and for text `baseline`, `text_size` and `font`; the device `scale` and the `window` size. |
| `{"op":"node","id":S}` | One element: kind, role, label, text, `src`, its `path` from the root, children, `declared` (`tw`, `style`) and resolved `style` (after variants and states, overrides included), `font`, `override`. |
| `{"op":"nodes"}` | The core's tree, compactly. |
| `{"op":"force","id":S,"states":{"press":true}}` | Forces states for the next frames: `hover`, `press`, `focus` (the focus style and ring drawn always, as keyboard focus shows them; real focus does not move), `open`, `checked`, `selected`, `highlighted`, `invalid`, `disabled`; `false` releases one. `press` and `focus` are the states the `force` prop sets ([protocol.md](protocol.md)): the core joins the two and paints them in one place (`Style::forced`), so it works for any element, not only our components. |
| `{"op":"override","id":S,"style":{…},"replace":B,"label":L}` | Tries a style object on an element, merged after its own (or, with `replace`, instead of its classes); `"style":null` removes it. |
| `{"op":"overrides"}`, `{"op":"clear"[,"id":S]}` | The overrides in effect; remove all, or one element's. |
| `{"op":"resize","width":W,"height":H}` | Asks for the window's content size in points. |

Overrides live in the core (`crates/core/src/overrides.rs`, `Overrides::effective_style`): the
backend asks it for the style to draw instead of merging `tw` and `style` itself, which without
overrides gives exactly the same style. The Rune backend maps `layout` from Rune's inspect tree
(rectangles, baselines, text styles), runs the tree closures inside `AppHandle::update_if`, turns
a forced focus into Rune's `focus(key, ring)` and the resize into Rune's `window.resize`.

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

## Motion

The rule the framework promises is in `docs/protocol.md` ("Motion") and
`crates/core/src/motion.rs`: a batch marked `animate` moves, and in it each element moves only
as its own motion asks. This section is how the Rune backend keeps that rule, and the Rune
behaviour it works with. Paths are in Rune's `crates/rune/src` at the pinned revision.

### When Rune animates a change

Rune animates a commit only if the commit has a cause. App windows turn on
`motion_needs_cause` (`runtime/shared_state.rs`, `tooling.rs`). When a frame drains the
pending updates (`runtime/frame/step.rs`, `runtime/frame/drain.rs`), a commit is *unprompted*
if no input in the window caused it and no update closure asked for motion:
`tx.unprompted = motion_needs_cause && why & CommitWhy::INPUT == 0 && !tx.asked_motion`. An
unprompted commit is `Commit::Unprompted`: its layout and paint land at once, and in
`runtime/commit/apply.rs` (`let cut = instant || tx.unprompted`) its mounts and unmounts
happen at once too, so no enter or exit plays. `Tx::animated()` (`el/tx.rs`) sets
`asked_motion` and makes the commit animated. Rune's own test
`background_app_handle_update_remains_unprompted_unless_animated` pins this down: an
`AppHandle::update` from outside the window stays unprompted unless it calls `tx.animated()`.

That was the defect. The app's batches arrive through `AppHandle::update_if` from the
JavaScript thread, so they are never input, and the backend never called `tx.animated()`. Even
a batch that answered a click came too late to count as input: the press handler had already
run as its own commit (`tx.live_only()`), and the batch was a later, unprompted one. Motion Rune
runs by itself (hover and press states, loops, bindings, drag springs) was unaffected.

Several closures drained in the same frame make one commit; `asked_motion` is OR-ed across them
and `Tx::instant()` wins for the whole commit.

### What an animated commit moves, by default and as we set it

In an animated commit Rune moves every element unless told otherwise:

- **Layout and paint** (frame, opacity, colours, transforms) on the element's `motion` spring,
  `tok::motion::DEFAULT` (`SETTLE`, 0.3 s, no bounce) unless set (`runtime/types/tables.rs`,
  `node_motion`). `El::motion` is inherited by the subtree; `Spring::NONE` lands changes at
  once. Colours use `color_motion` if set, else the same spring. `El::frame_motion` moves the
  frame alone on its own curve and is not inherited.
- **Enter and exit**: every element's default transition is `Transition::opacity()`, a fade of
  0.3 s in and 0.24 s out (`tokens::pair::SETTLE`). `Transition::none()` turns both off;
  `Transition::identity()` keeps the springs and, because removals are forced to opacity 0, an
  identity exit still fades. `El::transition_motion(enter, exit)` sets the two curves, springs
  or tweens (`Anim`, `Anim::INSTANT` for none).
- **Retargeting**: a new target mid-flight starts from the drawn value; a spring keeps its
  velocity, a tween adds onto the running one.
- **Scroll requests** glide (`Tx::scroll_to`) instead of jumping.
- **Virtual rows**: rows `virtual_rows` mounts while scrolling never replay their transition.

So turning on `tx.animated()` alone would move everything on the default spring and fade in
every new element. Our rule is the opposite: **motion is opt-in** (the owner, 2026-12-16: "It
should be opt-in, not opt-out"; D70). An element appears, leaves, moves, resizes and changes
colour at once unless its own style asks for motion. Two settings make that the default for
every element in the window, the ones Rune builds for us included:

- **Presence**: the app is started with `App::presence_opt_in(true)` (`src/lib.rs`), a setting
  of our fork (`crates/rune/src/runtime/motion/tracks.rs`, `default_transition`): an element
  that sets no transition takes `Transition::none()` instead of `Transition::opacity()`.
- **Changes**: the window's root sets `motion(Spring::NONE)` (`src/view.rs`), which every
  element inherits unless it sets a spring.

Setting `Transition::none()` on each element we build was not enough, and was how the default
was kept before: Rune builds elements of its own around ours, and those took its default fade.
The one that showed is the scroll bar's wrapper (`ScrollBar::scroll_bar_styled`,
`El::wrap_scroll_area`): it moves the scrolling element's transition onto the wrapper it builds
and leaves the scrolling element with none, so every scroll area, list and table (and the
canvas's stage, itself a scroll area) faded in over about 0.3 s whenever it was mounted in an
animated batch: in the canvas, the Files and Messages entries' contents on every switch to
them, and the thread or table of a screen built anew.

On every element it builds, the backend still sets (`src/motion.rs`, from
`kit_core::motion::plan`):

- `motion(spring)` from the element's own curve, else `Spring::NONE`; an ease curve is drawn
  as a spring of the same duration, because `El::motion` takes a spring only. `Spring::NONE` is
  still said on each element, not left to the root: Rune passes a spring down the tree, so the
  children of an element that moves would move on its spring.
- `frame_motion(curve)` for an element without a curve that sits inside a moving box or beside
  a sibling that moves (`kit_core::motion::flow`): Rune moves each element's frame on its own
  spring, so a child or sibling on `Spring::NONE` would jump to its final place while the box
  that pushes it is still moving.
- No transition unless the element has an `enter` or `exit` style (presence is opt-in); then
  `Transition::asymmetric(enter or identity, exit or identity)` with
  `transition_motion(enter curve or INSTANT, exit curve or INSTANT)`. The default enter and
  exit curves are the design's dialog curves, as tweens; a `presence` style (ease-in, linear)
  is played as the exact tween (`rune::Curve::tween` with `Easing::cubic`).
- Press states: `press_fill`, `press_border`, `press_color` (and `press_scale` or
  `press_offset` only when the style asks), with `press_motion(Anim::INSTANT, Anim::INSTANT)`: a
  press lands and lifts in the frame it happens in. Rune's own press curves (a 0.1 s spring down,
  a longer one up, a pop for scale and offset) are never used, and `El::motion` does not touch
  them. Hover styles get `hover_motion` at once both ways for the same reason (Rune's default
  fades a hover out over 0.1 s). An element on `Spring::NONE` keeps its bounds and scale through
  a press and its release (`motion.press-stays-put`).
- A pressed fill on an element whose fill fades (a motion style, such as the switch's track) is
  drawn as a shade over the fill (`El::press`, black or white at the alpha that turns the rest
  colour into the pressed one; `paint::press_shade`) instead of a replacement colour. The
  renderer moves the shade's colour with the fill, so a press during a fade darkens the colour
  on screen by the rung of that moment; a replacement would show the pressed colour of the
  state the fade is heading to (a switch clicked back mid-fade flashed accent-active). Still at
  once on press and release (`switch.interrupted.*` in the components' behaviour tests).
- `matched_motion` on a default spring for a shared-element morph without a curve of its own
  (a `Spring::NONE` motion would otherwise stop the flight).
- The window root, the rows' containers of the lists and empty virtual-list slots on
  `Spring::NONE`.

What moves, then, moves because it asks: the switch's thumb and track (`transition`,
`spring-*`), `enter-*` and `exit-*` classes, matched and layout motion; and what the renderer
runs as its own behaviour, not as a change: the caret's blink, the scroll bar's fade out and
widening, scrolling's physics, loops (the busy indicator's ring). The checks are
`first-frame.entries` (tests/lib/first_frame.py: every entry of the components and the
prototypes, switched to in the canvas, draws no frame between the old entry and its settled
picture) and the `settled.*` behaviour checks (packages/components/test/settled.py,
apps/prototypes/test/settled.py), on `unsettled` and pictures sampled in wall time
(tests/lib/frames.py). Lists have their own, frame by frame: `lists.*`
(packages/components/test/lists.py) adds, removes and moves rows in every kind of list (keyed
children of a scrolling view, the virtual list, the template list, List, Table, Sidebar),
remounts them and changes their key, at rest and while a flick glides, and requires every
drawn frame to show the list before or after the change, each row opaque, in its place and
with its own content. A control list that asks for motion (`layout`, `enter-fade exit-fade`)
must fail it. Lists do not animate for now (the owner, 2026-12-16); their motion is designed
later (T045).

And `apply_batch` calls `tx.animated()` when the batch says `animate`. The appearance switch
calls `tx.instant()`, and a `scrollTo` from the app uses `scroll_to_with(…, Spring::NONE)`, so
both still jump.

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
  style properties name them by meaning (`enter: "slide-up"`, `motion: {d, b}`, `loop`);
  `motion.rs` and `paint.rs` map them ("Motion", above).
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

The app's JavaScript runs on the interface thread by default, on every platform: the drawing
loop on the main thread, Node's event loop run from inside it (docs/threads.md). The worker
model (drawing loop on the main thread, app in a worker) is an explicit option per app, and
still the one dev mode uses. The single-context variant is Linux only, behind `cfg(target_os = "linux")` in
`kit-backend-rune` and `kit-node-host` and a platform check in the launcher. The inspect
socket server is behind `cfg(unix)`. Nothing else in the crates is Linux-specific; see
kit/README.md for what a macOS build needs.

## Scrolling physics

The framework's own touch and trackpad scrolling is the same on every platform and follows
classic macOS (D63). That covers the stretch past an end, the return to it, and the momentum
after the fingers lift. The core names it `ScrollPhysics::Classic`, the default.
`KIT_SCROLL_PHYSICS=renderer` gives the renderer's own, looser defaults for comparison, and
`KIT_SCROLL_PHYSICS=mac-list` (`ScrollPhysics::MacList`) a candidate: how a native macOS list
draws a trackpad flick, a pull past an end and its return (docs/scrolling.md, "As a native Mac
list"; also the scrolling mode `mac-list`, list D of the canvas's "Scrolling: compare"). The
backend maps the setting onto the renderer's `ScrollPhysics`, a patch we carry
(`patches/rune/README.md`).

The model is the one WebKit published for AppKit's scroll views
(`Source/WebCore/platform/mac/ScrollAnimatorMac.mm`, revision
`48bb35e344edb88bdd16767cf1e5db205e9fd3e4`, 2011):

- While a finger drags past an end, the content moves by a fraction of the overscrolled
  distance. WebKit's fraction is a constant; AppKit's is not (below), so ours is
  `c x / (1 + c x / D)`.
- The return to the edge is `(x0 + 0.27 v0 t) e^(-k t)`. It starts at once, slows smoothly
  and never overshoots the edge. `v0` is the speed at which momentum crossed the edge; after a
  held drag it is zero. WebKit's `k` is 12.5.
- Momentum decelerates exponentially.

The values were checked against AppKit itself, in four steps (kit/docs/scrolling.md has the
gesture-by-gesture comparison and how to repeat it):

1. A plain `NSScrollView` ran in a macOS 27 virtual machine.
2. Scripted trackpad events, with scroll and momentum phases, were posted to it through the
   system.
3. Its offset was recorded every 2 ms.
4. The same scripts were replayed through our renderer headless
   (`crates/backend-rune/examples/scroll_trace.rs`).

In the table, the residual is the root mean square of the offset difference over the whole
trace.

| Value | Ours | Source | Fit |
|---|---|---|---|
| Stretch while dragging | `c` 0.079, `D` 290 pt | measured (WebKit: a constant 1/20) | 120, 240 and 480 pt of pull: AppKit draws 9, 17 and 33 pt (whole points); `c` 0.077 to 0.082 with `D` 200 to 450 fit all three, no constant does; ours 9.2, 17.8, 33.5 |
| Return rate | 11.25 per second | measured (WebKit: 12.5) | held drags released 17 and 9 pt past the top: with AppKit's drawing 20 ms behind its events (measured on a drag) and its offsets in whole points, every frame fits 11 to 11.75, none fits 12.5, and no return from rest fits at any rate; ours within 0.5 pt of every frame AppKit drew (scroll-replay check) |
| Speed carried into the stretch | 0.27 | measured (WebKit: 0.31) | a glide reaching the top at about 1000 pt/s: AppKit stretches 8 whole points, 0.26 to 0.29 fits at our return rate, ours 8.8 (replay fixture glide-into-top). The first fit, on traces sampled every 2 ms, gave AppKit 10.8 to 12.1 ms of peak per unit of speed (0.31 gave ours 10.0 to 11.2); 0.27 gives about 9: the two measurements disagree, and a real trackpad's glide into an end decides |
| Mouse-wheel line (macOS only) | 10 points, at once | measured | five one-line notches: AppKit and ours both 10 pt a notch, no easing (replay fixture wheel-5); on other platforms the renderer's own wheel (120 pt a line on Linux, eased) until the wheel is designed with our compositor |
| Momentum deceleration | 4.0 per second | measured | flick at 3000 pt/s in mid-list: AppKit travels 812 pt, ours 816; residual 28 pt |

For comparison, the renderer's own defaults gave:

- residuals of 12 to 60 pt on the drags, with a stretch four to eight times larger;
- a residual of 607 pt on the mid-list flick, with twice the travel.

The traces leave two things open:

- **Real momentum.** macOS makes momentum only from a real trackpad, so the momentum in the
  traces was scripted. AppKit followed the scripted momentum for about 0.3 s, then slowed
  faster than it. The deceleration above is therefore how AppKit handles a scripted flick, not
  a measurement of a real one.
- **Feel.** How the scrolling feels under real fingers is for a person to judge.
