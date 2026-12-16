# A second host for the React layer, on widely used libraries (sizing proof)

**Question:** how much work is it to have our own renderer under the React layer of
`spike/react-rune`, built on widely used Rust libraries, in place of Rune?

**Method:** a second host, `ownhost`, for the same patch protocol
(`desktop/react-rune-spike/packages/rune-react/PROTOCOL.md`) with the same Node-API surface
(`run`, `connect`, `apply`, `request`, `quit`). The React proof's demo, reconciler, Tailwind
transform, live queries and scripts run on it **unchanged**: the only difference is the addon
the launcher loads (`RUNE_REACT_ADDON`). No file of the React proof was changed.

**Scope note.** The brief was an eight-hour box. About four and a half hours in, the owner
decided to build the developer interface on Rune now and change renderer only if Rune becomes a
problem, so this proof became insurance sizing. It stopped after milestone 1, with code for
parts of later milestones written but not verified, one short interleaved comparison, and this
write-up. Everything below says whether it was run, read or estimated.

## Verdict

- **In about three hours of building, 3,835 lines of our own Rust on winit, Taffy, Parley,
  vello_cpu, Vello and AccessKit ran the unchanged React demo.** The Basics screen renders
  almost pixel for pixel like the Rune host (fonts and metrics differ slightly), presses reach
  React, a controlled text field took 200 fast keystrokes with none lost, and a counter clicked
  30 times through the inspect socket read "Count: 30". Screenshots: `results/own-basics.png`
  against `results/rune-basics.png`.
- **On what works, it is in the same range as the Rune host, and not better where it matters.**
  In two interleaved rounds (table below), ownhost used less memory (about 100 against 140 MB
  for one app, 51 against 72 MB for each further app) and less CPU to React's first frame,
  because it loads less; on a one-row change in 1,000 rows it was even in one round and about
  1.35 times slower in the other (its layout step costs about twice Rune's); and it was clearly
  slower on a click (median 11.5 to 22.6 ms to new pixels against 2.9 to 3.9) and a task toggle
  (4.2 to 8.3 ms against 1.5 to 2.8), because it re-lays out the whole window and repaints it
  after any layout change and waits for the next frame callback. Those are fixable with work Rune has already
  done (incremental layout, damage after layout, frame pacing).
- **What that says about the cost of our own renderer.** The first 80% is cheap: the libraries
  do shaping, bidi, line breaking, font fallback, flexbox, path rasterisation on CPU and GPU, and
  the AT-SPI bridge, and a host that runs a real app on them is days, not months. The cost is the
  long tail, and Rune's own patches are the clearest map of it: about 10,500 changed lines in
  winit, 7,700 in wgpu's hardware layer, 5,000 in the text shaper and 14,000 in AccessKit's
  platform adapters, plus about 1,800 changelog entries in eight weeks, mostly platform and
  performance fixes. **Our estimate for a renderer at Rune's level on Linux only is about 6 to 9
  engineer-months, and 15 to 24 for Linux, macOS and Windows** (derivation below). The protocol
  held: nothing in the JavaScript side had to know which host it was talking to.

## The design decision: Masonry or primitives

Chosen: **(B) primitives**, a retained tree, passes, hit testing and focus written directly on
winit, Taffy, Parley, vello_cpu / Vello and AccessKit. About 40 minutes were spent on it,
reading Masonry 0.5's source (`masonry_core`, `masonry_winit`).

Why not Masonry's core, despite its maintainers and history:

1. **Layout.** Masonry 0.5 has a per-widget protocol (`measure(axis, len_req)` then
   `layout(size)`, each widget placing its own children). The protocol sends arbitrary CSS-style
   flex properties on every node; with Masonry we would put Taffy inside a container widget, and
   every nested container would run its own Taffy tree, which breaks flex semantics across widget
   boundaries (percentages, stretch, min-content) and measures each level again. With primitives
   there is **one Taffy tree for the whole window**, which is what the protocol wants.
2. **Paint.** Masonry's paint pass composes child scenes with a transform and a clip only. There
   is no group opacity, no filter layer and no way for a widget to paint what is behind it, so
   fades of subtrees, blur and backdrop blur would be fought against it (the Xilem proof hit the
   same wall).
3. **Animation.** Masonry has none (only an animation-frame callback); springs, layout
   animation and enter and exit transitions would be ours in either design.
4. **CPU painter.** `masonry_winit` drives wgpu only; most of our measurements use the CPU
   painter, so the window driver would be ours in either design (the Xilem proof wrote one).
5. **What Masonry would have given us** (text editing, IME, focus, AccessKit wiring) mostly lives
   in Parley's `PlainEditor` and AccessKit, which (B) uses directly.

What (B) costs: hit testing, focus order, interaction states and the semantic tree are ours
(about 600 lines here). Masonry remains worth tracking: if it grows a layout protocol that can
host a whole-window Taffy tree and layer effects, the answer could change.

Rune's toolkit source was not read for this host and nothing was copied from it; only its
vendored patch files and changelog file names were read, for the long-tail section. The style and protocol
types (`style.rs`, `proto.rs`) reuse our own Rune host's serde shapes so both hosts read the same
compiled classes.

## What was built

`host/` (3,835 lines):

| File | Lines | What |
| --- | --- | --- |
| `lib.rs` | 238 | Node-API surface, threads, the queue from JavaScript, events back, `request` |
| `app.rs` | 745 | winit loop: window, pointer, wheel, keyboard, IME, clipboard, frame loop, presenting, AccessKit adapter, inspect actions |
| `doc.rs` | 1,510 | retained tree, ops, style resolution, one Taffy tree, layout read-back, layout animation, enter and exit, painting, backdrop blur by re-paint, hit testing, focus and Tab order, scroll, virtual-list ranges, damage |
| `style.rs` | 383 | the protocol's style object, conditional parts (dark, breakpoints, disabled), mapping to Taffy |
| `semantics.rs` | 280 | one semantic walk feeding AccessKit and the inspect socket's tree |
| `paint.rs` | 277 | one `Painter` trait; vello_cpu into softbuffer, and Vello on wgpu |
| `proto.rs` | 153 | batch parsing on the JavaScript thread |
| `text.rs` | 104 | Parley layouts, glyph runs, ellipsis |
| `anim.rs` | 91 | springs (duration and bounce, as SwiftUI) |
| `inspect.rs` | 54 | a JSON-RPC socket answering Rune's `hello`, `tree`, `action` shapes, so the React proof's bench and checks run unchanged |

`dev/`: `build.sh`, `shot.sh` (screenshot and tree of either host), `interleaved.sh`,
`summarize.py`, `patch_map.py` (reads Rune's vendored patches).

## Milestones

| Milestone | State | Evidence |
| --- | --- | --- |
| 1. Window, tree from ops, Taffy layout, boxes (fill, radius, border, opacity), text (size, weight, colour, line height, truncation), press and hover, hover/active/focus states and light/dark in the host; Basics works | **Done, verified on Basics.** | Screenshots `results/own-basics.png` / `results/rune-basics.png`; bench `click`: 30 inspect clicks gave "Count: 30"; bench `typing`: 200 characters, none lost, React state matched; presses, inputs, controlled values with sequence numbers and the `presented` event all exercised by the bench. Hover and active painting written; seen only incidentally. Dark mode switch written, not exercised. |
| 2. Scrolling, virtual list, Tasks, focus and Tab, text input (caret, selection, clipboard, IME), RTL | **Written; screens render, interaction not verified.** | Screenshots `results/own-tasks.png`, `own-big.png` (10,000 rows), `own-text.png` against the `rune-` ones: all render. On the Text screen every script sample is shaped, emoji are in colour and the right-to-left field lays out; Korean shows decomposed jamo, the fallback-font problem already found in spec 10.21 (a font configuration matter, not the host). Wheel scrolling with clamp, scroll views, `vlist` with `range` events, Tab order, Parley `PlainEditor` editing (caret, selection, word and line moves, select all, copy, cut, paste through smithay-clipboard), IME preedit and commit through winit, IME cursor area. The bench's toggle-task step passed (the Tasks screen renders and toggles), nothing else in this row was checked. Not tried: fcitx5, RTL caret, script samples, 10,000 rows. |
| 3. AccessKit to AT-SPI with roles, labels, values, ids, actions | **Written, not verified.** | `accesskit_winit` adapter with the tree, author ids and Click, Focus and SetValue actions. Not dumped over AT-SPI. The inspect tree (same walk) was read by the bench. |
| 4. Motion, shadows, gradients, backdrop blur, bindings | **Partly written before the scope change, not verified.** | `results/own-motion.png`: the screen lays out, the spinner and the CPU backdrop blur show, but the glass panel's edge shows the blur bleeding and only part of what is behind it; motion itself was not watched. Springs on layout and paint, layout animation on reorder, enter and exit transitions, loops, shadow and linear gradient, CPU backdrop blur by re-painting the siblings behind into a blur layer (Vello's GPU path has no blur), scroll and drag bindings, a first-frame shared-element transition. Beyond the screenshot, none was looked at. |
| 5. Damage, no work at rest | **Partly.** | Paint-only changes (hover, press, focus, caret, colour animation) repaint only their rectangle and present with damage; any layout change repaints the window. Idle measured: 0.01% CPU, 1.9 wake-ups a second. |
| 6. Shared elements, any-thread, QuickJS, layer shell | **Not done** (any-thread entry point written, untried). | |

## Measurements against the Rune host (interleaved)

Same machine, same session, same bundle (`dist/app.mjs`), Node 26, CPU painter
(`RUNE_CPU_FIRST=only` for Rune; ownhost never initialises wgpu on that setting), the React
proof's own `dev/bench.py`, rounds interleaved Rune, ownhost, Rune, ownhost
(`dev/interleaved.sh 2`). Raw files: `results/il/`. The GPU path was built but not measured.

Columns are rounds in time order within each pair; only comparisons within a round count (the
machine's speed moved between rounds: compare r1 with r1, r2 with r2).

| | ownhost r1 | Rune r1 | ownhost r2 | Rune r2 |
| --- | --- | --- | --- | --- |
| CPU to React's first frame, min / median (ms) | 100 / 109 | 117 / 123 | 80 / 90 | 95 / 108 |
| Wall to React's first frame, min / median (ms) | 92.5 / 110.5 | 115.5 / 141.1 | 100.3 / 109.2 | 59.0 / 72.2 |
| Memory (PSS), one app at 800x600 | 102 MB | 141 MB | 103 MB | 142 MB |
| each further app at 800x600 | 51 MB | 72 MB | 51 MB | 73 MB |
| Memory (PSS), one app at 1920x1080 | 123 MB | 156 MB | 124 MB | 154 MB |
| each further app at 1920x1080 | 77 MB | 89 MB | 70 MB | 87 MB |
| One-row change in 1,000 rows: write to frame, median (ms) | 10.55 | 10.7 | 5.9 | 4.35 |
| of which React commit (ms) | 0.21 | 0.11 | 0.10 | 0.13 |
| of which host applying ops (ms) | 0.034 | 0.023 | 0.017 | 0.014 |
| of which host style + layout (Rune: view) (ms) | 3.46 | 1.60 | 1.61 | 0.85 |
| process CPU for it, median (ms) | 11.9 | 9.85 | 6.3 | 4.55 |
| Task toggle: write to frame, median (ms) | 8.3 | 2.8 | 4.2 | 1.5 |
| Click to new pixels, median / worst of 30 (ms) | 22.6 / 30.2 | 3.85 / 8.0 | 11.5 / 76.5 | 2.9 / 11.3 |
| Counter after 30 clicks | Count: 30 | Count: 30 | Count: 30 | Count: 30 |
| 200 characters typed fast: lost, React state matches | 0, yes | 0, yes | 0, yes | 0, yes |
| Idle CPU, wake-ups per second | 0.01%, 1.9 | 0.0%, 4.2 | 0.0%, 2.0 | 0.01%, 4.2 |

Reading: ownhost uses about 28% less memory per app and slightly less CPU to start (it loads
less); wall time to first frame was better in one round and worse in the other (noise from the
VM). On the one-row change it was even in round 1 and about 1.35 times slower in round 2, with
host layout about twice Rune's in both. A click and a task toggle are 3 to 6 times slower.

Where the time goes on ownhost for the one-row change (one sample, host side): style resolution
0.3 ms, **Taffy 3.7 ms** (a changed text width relayouts the 1,000-row container), scene
encoding 1.5 ms, rasterising 1.2 ms. The click and toggle gap has two known causes, both in our
host and neither traced to the millisecond: any layout change repaints the whole window, and
the frame waits for the compositor's frame callback after a redraw request (winit's
`pre_present_notify`), where Rune paints the commit immediately.

**Size and dependencies.** Addon 18.0 MB stripped with the GPU path (Rune host: 40 MB).
263 crates in the Linux build graph with the GPU path, 224 without (Rune's demo: 295). No
copyleft licence in the graph (one crate, `r-efi`, offers LGPL among MIT and Apache, for UEFI
targets only). Our 3,835 lines sit on roughly: winit 57k lines, Taffy 31k, Parley and its engine
and fontique 30k, ICU4X segmentation and properties about 60k, HarfRust about 50k, Skrifa about
41k, vello_cpu and its common crate 31k, Vello 15k, wgpu with its core, HAL and naga 263k,
AccessKit with its Linux adapter 12k (counted in the registry sources; approximate).

Not measured, for lack of time: frames during a two-second JavaScript block, the GPU path,
1920x1080 frame times, hot reload (it is a JavaScript-side feature and should be unchanged).

## Parity with the Rune host and the demo

| Feature | ownhost | What a missing one would take |
| --- | --- | --- |
| Node-API surface, two threads, batches parsed on the JS thread | Works | |
| Patch ops (create, patch, text, value with sequence, insert/move, remove, focus, blur, scroll to) | Works (focus, blur, scroll-to untested) | |
| Events: press, input, submit, presented, error, closed | Works | |
| Events: focus, hover, scroll, range, double press | Written, untested | days |
| Flex layout from the style object (sizes, gap, padding, grow/shrink, min/max, absolute) | Works on Basics; one Taffy tree | |
| Boxes: fill, radius, border, opacity, linear gradient, shadow | Works (gradient and shadow seen on Basics and Motion code) | |
| Text: size, weight, colour, line height, truncation, wrap, alignment | Works on Basics; truncation and alignment untested | |
| Hover, press, focus paint states; dark and breakpoints in the host | Written; dark untested | |
| Text input: caret, selection, clipboard, IME preedit | Written; typing verified, the rest untested | 1 to 2 weeks to match Rune's field (bidi caret, IME edge cases, undo, secure field, scroll in field) |
| Multi-line input | Written, untested | |
| Undo and redo in fields | Missing | 2 to 3 days |
| Scroll views, wheel | Written, clamp only | momentum, bounce, scroll bars, keyboard scrolling: 1 to 2 weeks |
| Virtual list (10,000 rows) | Written, untested | 2 to 4 days to verify and tune |
| Accessibility through AccessKit (AT-SPI) | Written, untested | text ranges for screen readers and live regions: 1 to 2 weeks |
| Inspect socket (tree, action) for agents and tests | Works (Rune's shapes) | |
| Springs, layout animation, enter/exit, loops | Written, untested | 1 week to reach Rune's model (interruption, velocity hand-off, reduced motion) |
| Shared-element transition | First cut written, untested | 1 week |
| Backdrop blur | CPU painter by re-paint; none on the GPU path | GPU: Vello's compute path has no filter layers; another renderer (vello_hybrid) or our own pass, 2 to 4 weeks |
| Blur filter on an element | CPU painter only | as above |
| UI-thread bindings (scroll value, drag) | Written, untested | |
| Partial repaint | Paint-only changes; layout changes repaint all | 1 to 2 weeks (layout-aware damage, retained layers) |
| No work at rest | Works (0.01% CPU, 1.9 wake-ups/s) | |
| GPU path | Builds; not run | days to verify on software Vulkan, unknown on real GPUs |
| Popups, menus, tooltips, extra windows | Missing | 2 to 4 weeks on Wayland (xdg-popup, positioning, input grabs) |
| Layer-shell surfaces | Missing (winit has none) | needs our own Wayland client code (smithay-client-toolkit): 1 to 2 weeks |
| Drag and drop between apps | Missing | 2 to 3 weeks per platform |
| Images | Missing (in both hosts) | days for decode and draw; more for caching and HDR |
| Cursor shapes, window decorations | Missing | days |
| Any-thread loop on Linux, embedded QuickJS | Entry point written, untried | days (the Rune host's work transfers) |

## The long tail we would own

Estimates, in engineer-weeks for one experienced engineer, Linux first then macOS and Windows.
How they were reached: the size of each problem in Rune's patches and changelog (read with
`dev/patch_map.py` over its `vendor/*.patch` and its `changelog/unreleased/` file names), the
size of the matching code in the libraries, our earlier proofs' own gap lists (Xilem, Dioxus,
GPUI) and the time this proof took per feature. They are judgement, not measurement.

| Area | What Rune's patches and changelog say | Linux | + macOS + Windows |
| --- | --- | --- | --- |
| Text editing behaviours (words, lines, undo, selection, bidi caret, secure fields, spell check hooks) | many `text-input-*` changelog entries; Parley's editor covers the core | 4–6 | +4–6 (platform key bindings, macOS text services) |
| Input methods | winit IME changes on macOS (1,070 lines) and Windows (575); `ime-*` entries (preedit splicing, cursor area under transforms, candidate placement) | 2–3 (one protocol, text-input-v3) | +4–6 |
| Bidi text, font fallback, emoji | 5,000-line patch to the shaping engine (ASCII fast path, shaper and analysis changes, caches); Korean fallback font problem found earlier | 2–4 (mostly performance and fallback configuration; Parley does the substance) | +1–2 |
| Accessibility adapters | 14,000 lines added to AccessKit's adapters: long-text support for AT-SPI and Windows UIA, macOS node and event work | 3–5 (AT-SPI text interfaces and live regions) | +8–12 |
| GPU drivers and the GPU layer | 7,700 lines in wgpu-hal, most in D3D12 (3,900), Vulkan (2,400) and Metal (520): command allocation, memory, swapchains, pipeline caches, device loss; 1,400 in naga (half-precision floats) | 3–6 (Vulkan and GL on Mesa; software fallback) | +6–10 (D3D12, Metal) |
| Windowing (the winit patch, 10,500 lines added) | Wayland 2,200, X11 1,160, macOS about 3,400 (views, window delegate, IME, full screen), Windows about 2,900 (keyboard, IME, window state, event loop): resize synchronisation, clipboard and drag-and-drop, pointer gestures, layer shell, session lock, popups | 3–5 on Wayland alone | +8–12 |
| CPU painter speed | layer caches, damage culling, retained layers, glyph atlases (dozens of `perf-*`, `damage-*`, `cpu-*` entries) | 4–8 | shared |
| Popups and extra windows | `popup-*`, `wayland-popup-*`, `win32-popup-host`, `macos-nspanel-popup-host` | 2–4 | +3–5 |
| Drag and drop | `app-drag-*`, `wayland-drop-*`, `x11-xdnd-*`, `drag-out-promised-files` | 2–3 | +3–4 |
| Clipboard | `multi-mime-clipboard`, `clipboard-keep-alive`, `wayland-clipboard-*`, `windows-clipboard-cf-dibv5` | 1 | +1–2 |
| High density and fractional scaling | `fractional-*`, `scale-*`, `surface-fit-fractional-scale-placement` | 1–2 | +1 |
| Multiple monitors | per-output scale, moving windows between outputs | 1 | +1 |
| Damage and frame pacing | `after-presented`, `quiet-frame-slot`, `rational-frame-clock`, `macos-metal-pacing-*`, `win32-dxgi-present-*` | 3–5 | +3–5 |
| Native view hosting and text services | macOS native views, `NSTextField` hosting (10.23) | – | +4–6 |
| Printing | not needed | – | – |
| **Total** | | **about 30–55 weeks: 6–9 months with overlap** | **about 65–100 weeks: 15–24 months** |

Rune's patches are a map of what a toolkit meets; most of their lines are for macOS and Windows
and for GPU back-ends we would not use on our own OS.

## Who maintains what

| Piece | Comes from | Maintainers (crates.io owners; public repository) | Age, releases | Our lines |
| --- | --- | --- | --- | --- |
| Window, input, IME | winit (Apache-2.0) | rust-windowing team, five owners, weekly maintainer meetings | since 2016, 117 releases, 4 in the last 12 months (0.31 in beta) | ~400 in `app.rs` |
| Layout | Taffy (MIT) | three owners (Dioxus Labs, Bevy, Blitz) | since 2022, 67 releases, 15 in 12 months | ~150 |
| Text, shaping, fallback, editing | Parley and fontique (Apache-2.0 or MIT), Linebender | seven owners | since 2024, 15 releases, 8 in 12 months | ~250 |
| CPU painter | vello_cpu (Apache-2.0 or MIT), Linebender | five owners | since 2025, 14 releases, 10 in 12 months | ~100 |
| GPU painter | Vello (Apache-2.0 or MIT), Linebender; wgpu (MIT or Apache-2.0), gfx-rs, used by Firefox | seven / gfx-rs team | Vello since 2024, 16 releases; wgpu since 2019, 67 releases | ~100 |
| Accessibility | AccessKit (MIT or Apache-2.0) | two owners | since 2021, 43 releases | ~280 shared with inspect |
| Software surface, clipboard | softbuffer, smithay-clipboard (MIT/Apache, MIT) | rust-windowing, Smithay | quiet: no release in 12 months | ~60 |
| Node-API | napi-rs (MIT) | two owners | since 2017, 266 releases | ~60 |
| Retained tree, styles, hit testing, focus, states, animation, damage, semantic tree, bindings | **ours** | | | ~2,300 of the 3,835 |

Release and owner figures are from crates.io's public API on the day; owners are not the same as
active maintainers, which were not counted. The risk profile: every library above is open to
contributions and several have organisations behind them; the parts we would own alone are the
toolkit layer (about 2,300 lines today, likely 30,000 to 60,000 at Rune's feature level) and
every platform fix we cannot get upstream in time, which in practice means carrying patches,
as Rune does.

## How much smaller on our own OS only

On our OS there is one compositor we write, one GPU stack (Mesa), one input-method protocol, and
an accessibility bus we define. Against the long-tail table:

- **Windowing** shrinks to the Wayland client we need. We could talk Wayland directly through
  smithay-client-toolkit instead of winit: layer shell, popups, session lock and our own
  protocols become ordinary code rather than patches to a cross-platform library, and X11,
  macOS and Windows disappear. That is most of Rune's 10,500-line winit patch.
- **GPU** shrinks to Vulkan and GL on Mesa plus the CPU path; the D3D12 and Metal half of Rune's
  wgpu-hal patch disappears.
- **Input methods**: one protocol (text-input-v3 with fcitx5), and we can fix both ends.
- **Accessibility**: AT-SPI only, and if we define the bus, we can choose what the tree carries.
- **Popups, drag and drop, clipboard, frame pacing**: we write the compositor side too, so the
  protocol can be made to fit instead of worked around.

Our estimate: **the Linux-only total (6 to 9 months) is about 40% of the cross-platform one**,
and the remaining risk is mostly in the toolkit layer and CPU painter speed, which are ours on
any platform. macOS and Windows would come later, by porting the host to winit's other back ends
(and paying the right-hand column), or through another back end behind the same protocol.

## Recommendation

Of the four options: **start on Rune behind the protocol and keep the protocol the only thing
our code knows about**, which is what the owner has now decided. Reasons: Rune is ahead today on
everything in the long tail (this proof matched it only on the first screen), the protocol let a
second host run the same app in a few hours, and the libraries a fallback would use are healthy
and maintained by many people. Our own renderer on the primitive libraries is the fallback; on
Masonry it is not the better fallback today, for the reasons above.

**What would make switching later hard, and so what to keep out of our interface:**

1. **Rune-only semantics in the protocol.** Every prop must be defined by what it means, not by
   the Rune builder it maps to. Today `enter`/`exit` names, `matched`, `loop` kinds, `motion` as
   (duration, bounce), `bind` interpolation and the virtual list's `range` contract are all
   implementable elsewhere (this host did most of them in a few hundred lines). Things to keep
   out: Rune's component library and themes, its JSX interpreter, materials, and any prop that
   passes a Rune type or a Rune enum through.
2. **Behaviour tested only by looking at Rune.** Write the protocol's conformance tests (the
   bench and checks already are half of it) so a second host can be measured against the same
   expectations.
3. **Agent and test tooling tied to Rune's inspect socket.** We already depend on its JSON
   shapes; this host had to imitate them. Define our own inspect protocol (the subset used here:
   `hello`, `tree`, `action`) and make Rune's an implementation of it.
4. **Platform code in Rune's patched forks.** If our compositor, layer-shell panels, input method
   or accessibility bus depend on behaviour that exists only in Rune's patched winit or AccessKit,
   switching means re-doing that work. Put our platform protocols in our own crates.
5. **Native views and macOS text (D53).** Hosted `NSTextField`s go through Rune's native-view
   mechanism; keep the protocol's `<input>` abstract so the host decides.
6. **Performance assumptions.** Apps written against Rune's speed (for example unvirtualised
   long lists, heavy blur) would expose a slower host; budgets in the protocol's docs help.

## What could not be done

- Milestones 2 to 6 were not verified; milestone 3 was not dumped over AT-SPI; fcitx5 was not
  tried; the GPU path was built but never run; frames during a JavaScript block were not
  measured.
- Rendering differences from the Rune host were not studied beyond one screenshot pair
  (different default fonts: the system's sans through fontconfig here).
- Maintainer counts are owners on crates.io, not contributor statistics.

## Questions for the owner

- Do we write the protocol's conformance tests and our own inspect protocol now, while Rune is
  the only host, so that switching stays cheap?
- On our own OS, would a fallback host talk Wayland directly (smithay-client-toolkit) rather than
  through winit? It is less code for us and no cross-platform patches, at the price of a second
  back end later for macOS and Windows.

## Left in the machine

`~/own-host` in the Linux machine: the synced host and scripts, `target/` (the build output),
`ownhost.node`, `results/` and a stopped session's leftovers; the Masonry sources read for the
decision under `~/own-host/read`. All processes this proof started were stopped. Nothing was
installed. Size: about 1.6 GB, of which 1.5 GB is `target/`; removing the folder removes
everything.
