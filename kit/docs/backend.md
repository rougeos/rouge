# The core and the backend

The framework draws through one renderer today, Rune (specs/13-app-framework.md, section 10).
This page says where the line between our code and Rune runs, what a backend must provide,
where the code still leans on things only Rune does, and what is left on Rune's side for now.

## The crates

- `crates/core` (`kit-core`): ours, and names no renderer. The retained tree and its
  operations (`tree.rs`), the protocol's types and encoding (`protocol.rs`, docs/protocol.md),
  shared styles and glyphs on the wire (`styles.rs`), props by meaning (`props.rs`), our style
  properties with their resolution for appearance, window width and disabled state, and the
  inherited text properties (`style.rs`), roles (`role.rs`), the default colors and springs
  (`theme.rs`), what moves and on which curve (`motion.rs`), the binding interpolation and
  virtual-list row math (`bindings.rs`), overlays (`overlay.rs`, docs/overlays.md), template
  lists (`template.rs`, docs/lists.md), surfaces (`surface.rs`, docs/web-view.md), the
  `Backend` trait with the window's settings (`backend.rs`), and the inspect interface
  (`inspect.rs`) with its review requests (`review.rs`), the tree described for them
  (`describe.rs`) and style overrides (`overrides.rs`). Its dependencies are serde and
  serde_json. Its tests run with no window and no display.
- `crates/autocorrect` (`kit-autocorrect`): ours, and names no renderer and no dictionary. The
  rule that corrects a typed word, its word lists (`data/`, under their own licences) and their
  loader, which reads them off the asking thread (its README; docs/proposals/autocorrect.md).
  Its one dependency is flate2. The caller says which words the user's dictionary accepts: in
  kit, the renderer's `accepted_in`, from stage 3.
- `crates/backend-rune` (`kit-backend-rune`): the only crate that names Rune. It turns the
  core's tree into Rune elements each time Rune runs its view (`view.rs`, `paint.rs`,
  `motion.rs`, `live.rs`, `icons.rs`), turns Rune's callbacks into the core's events
  (`pointer.rs`, `range.rs`), draws overlays, template rows, virtual-list rows, surfaces and the
  scroll bar (`overlay.rs`, `template.rs`, `rows.rs`, `surface.rs`, `scroll_bar.rs`), keeps the
  window's busy state (`busy.rs`), says where the platform's behavior replaces ours
  (`platform.rs`), and implements the inspect interface on Rune's own facilities (`inspect.rs`).
- `crates/node-host` (`kit-node-host`): the Node-API module. It decodes calls from JavaScript
  with the core's types and hands them to a `Backend`. It chooses the Rune backend in one place
  (`fn backend()`). It also reaches past the trait in the interface-thread model: `here.rs` calls
  `kit_backend_rune::js_enter`, `js_leave` and `set_js_on_interface_thread`, which the
  backend's busy watchdog and its rows need. A second backend means changing that line and
  those calls, or moving the three into the trait.
- `crates/web` (`kit-web`) and `crates/web-cef` (`kit-web-cef`): the web view, behind the
  native module's `web` feature (docs/web-view.md).

## Trait or functions: what marks the line

- **`kit_core::backend::Backend`, a trait**, for what a host asks of a renderer: run a window
  (on this thread, or on a thread of its own where the platform allows), say when it is ready
  or why it failed, take a batch, answer a request, set the event sink, quit; and, with
  defaults, a surface by name, the busy state's `pong`, and a way to post work to the interface
  thread. The Node host uses this trait, except for the three calls of the interface-thread
  model named above. A trait with one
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

**One tree in the program, a state for each root.** A root is a node at the top of the tree that is
drawn on its own: a shell surface, or a window. The Rune backend keeps the tree once
(`host.rs`, `Program`), on the drawing thread, and each surface or window has a state of its own
(`Host`) that reads it: the root it draws, its text editors, whether it is active, its last
environment. A batch is applied to the tree once; what it asks for (focus, scrolling, an input's
text) is then done in the state of the root that holds the element. A program draws as many shell
surfaces, or windows, as its tree has at the top; one whose tree says no window has one, which draws all
that is at the top. The app's own window, made before its code runs, is drawn by the state that applies the
batches, and each further one by a state made with it (`windows.rs`).

## What a backend must provide

What the proof's host asked of Rune, and so what a second backend would have to do:

| Area | What is needed | In the Rune backend |
| --- | --- | --- |
| Windows | Open one window of a size and title, run the loop on the calling thread until it closes; on Linux optionally on a thread of its own; report closing. | `App::run`; `run_detached` with the threading patch. |
| The window's title bar | Open a window without its title bar when asked (`TitleBar::Hidden`): the content fills it, the elements marked `moves_window` move it, and the window's own controls sit where `window_controls` asks, its element as wide as they are ([protocol.md](protocol.md), "The window's title bar"). | On macOS `App::titlebar` with `Titlebar::traffic_lights`, set again from the view (`Cx::set_titlebar`), `Cx::titlebar_inset`, `.window_drag()` (`window.rs`). Elsewhere nothing, for now. |
| Frame scheduling | Take a batch from another thread and apply it before the next frame; rebuild only what changed; report when a given frame is on screen. | `AppHandle::update_if`; `memo_with_hash` keyed on node versions; `Tx::after_presented`. |
| Layout | Flex rows and columns, gap, padding, margins, fixed, fractional, full and fit sizes, min and max, grow and shrink, alignment, absolute offsets, clipping. | Rune's builders on its Taffy layout. |
| Paint | Fills, linear gradients, borders, corner radii (each corner), one shadow, a focus ring, opacity, scale, rotation, blur, translation. A border takes room in layout, as a CSS border does: padding and content lie inside it. A clip is of the content: a box that clips keeps its own shadow. | Rune's builders; `border_layout` for borders (Rune's border alone draws over the padding); a box that clips and casts a shadow drawn as two (`clip_box.rs`; Rune's rounded clip cuts the box's own shadow as well). |
| Text | Shaping with size, weight, line height, tracking, monospace, italic, alignment, colour, truncation, line clamp, wrapping; a default font stack. | Rune's text (Parley). |
| Text editing | Editable single- and multi-line fields with a caret, selection, IME composition, secure entry and a placeholder; text changed from outside without disturbing an edit in progress. | Rune's `TextEdit`, created and replaced from the core's `Effect`s; `on_input_change`, `on_submit`. |
| Passwords | A field whose text stays in the editor: told to the core as empty or not, wiped when it is dropped, and sent only in a call of `kit_core::password_calls`, from the thread that draws (`Backend::call_with_passwords`). | `password.rs`; Rune's secure field, which wipes its text. |
| Scrolling and virtualisation | Scroll views on either axis with momentum; scroll to an offset; a list of N rows of estimated height that asks for the visible rows by index. | `.scroll()`, `.scroll_x()`, `Tx::scroll_to`, `on_scroll_offset`, `virtual_rows`. |
| Interaction states | Hover, press and focus styles painted without a rebuild; hover groups; press, double press, held press, hover and focus callbacks; drag with a spring back. | Rune's paint states (`hover`, `pressed`, `focused`), `hover_group`, `on_press`, `on_double_press`, `on_long_press`, `on_hover_change`, `on_focus_change`, `on_drag`. |
| Animation | Springs on layout and paint changes; enter and exit transitions; shared-element morphs; looping motion; values evaluated every frame from a scroll or drag offset without a rebuild. | `.motion(Spring)`, `.transition`, `.matched`, loop specs, `Live` values with `live_opacity`, `live_scale`, `live_rotation`, `live_blur`, `live_offset` and `Tx::live_only`. |
| Appearance | Light or dark from the platform, with an override for tests. | Rune's portal reading; `dark_override` in the backend. |
| Accessibility | Roles, names, values, states and bounds exposed to the platform (AT-SPI on Linux), keyboard focus order. | AccessKit inside Rune; we pass role, label, description, checked, disabled and focusable. |
| Inspect | The interface below. | Proxied to Rune's inspect socket. |
| Overlays, template lists, surfaces | Draw the core's overlays above the content, build template rows while drawing, show frames made outside the tree. | `overlay.rs` (a portal into one overlay layer), `template.rs`, `surface.rs` (Rune's native surfaces). |

## The inspect interface

Tests and agent tools never talk to a renderer's own sockets. The core defines a small
interface (`crates/core/src/inspect.rs`): one JSON request per line on a Unix socket, at the path
given in `KIT_INSPECT`, answered with `{"ok": …}` or `{"error": "…"}`.

| Request | Answer |
| --- | --- |
| `{"op":"tree"}` | The tree as the platform's accessibility sees it: nodes with `id` (our `id` prop), `role` (our role names), `label`, `description` (absent when none), `value`, `bounds` `[x, y, w, h]` in window points, `states`, `misspelled` (a text field's words marked as misspelled, in order; absent when none) and `children`. |
| `{"op":"commands"}` | The window's commands as its registry last published them ([commands.md](commands.md)): the platform, each command with its `id`, `title`, `shortcuts`, `isEnabled`, `isClaimed`, `isChecked`, `handlers` and `hasConflict`, the menus as drawn, each thing in them with its `number`, and the last errors. `null` for an app that has no command registry. |
| `{"op":"menuitem","number":N}` | Runs the item of the window's menu bar with this number (`commands` above gives them), as the desktop's bar will: sends the app the `menuitem` event ([protocol.md](protocol.md)). `true` once it is sent, also where the app then runs nothing. |
| `{"op":"act","id":S,"action":"press"\|"focus"}` | Perform an accessibility action on a node by id, on the node as it is once the app has answered the input sent before the request (T440): it first waits, up to 2 s, until the app has answered the last input it was sent and the batches it sent with that answer are applied (not the streams: `idle` below), then acts. Input held in the renderer for the app's answer (T444) is waited for too: it came first. A refusal ("target declined action") is retried while an answer is outstanding and for 200 ms after, within the 2 s, and a tree revision refused because the window still has a commit or input queued is retried 5 ms later, within the same 2 s; its error then says which: "still refused N ms after the app had answered the input before it", or "the app had not answered after N ms: the last input unanswered, B batches not applied". |
| `{"op":"snapshot","path":P}` | Write a PNG of the window as the backend drew it. |
| `{"op":"idle","timeout":S}` | Wait until the app has answered the last input it was sent (the events a press, key or text made, not the streams a list or a drag sends: `busy.rs`, `input_made`) and every size it was told, so that what it draws to a measured size is there (T2448), the batches it sent with those answers are applied and no input waits in the renderer's hold (T444), and no animation or rebuild is pending and no image element is loading its picture, or the timeout. |
| `{"op":"frames"}` | The number of frames presented so far. In a program of shell surfaces, the sum over its surfaces, one the compositor keeps off the screen included (T1194). |
| `{"op":"present","timeout":S}` | Draws one more frame, even with nothing changed, and answers once it is on screen: `frame` (its sequence number), `batch` (the last batch applied before it), and `shown`: `"display"` when the display system confirmed it (with `shownAt`, ms on the wall clock), `"sent"` when the platform only took it, or did not confirm it within 3 s of it being drawn (said once on the app's log); `discarded: true` if the window hid first. With no answer in `timeout` seconds it is an error that says what the window's frames came to since: none at all, or skipped and why (T843). A picture taken after the answer shows at least everything applied before the request: `kitapp.screenshot` asks for it before each capture, and returns the answer (T173). It sees only what the backend has applied: an app still answering an input commits later, so a check that acted waits for the app first. The software painter on Wayland answers `"sent"` until the renderer carries `patches/rune/proposed/cpu-presentation-feedback.patch`, then `"display"`. |
| `{"op":"drawn","id":S}` or `{"op":"drawn","ids":[S…]}` | What is drawn now for a node (by `id`, else key), mid-animation included: `bounds` as drawn, `target` (where it is going), `opacity` (its own times its layer's), `scale`, `fill` (`#rrggbbaa`, absent when none), `moving`, `exiting` (removed and still drawn). `null` for a node not drawn. With `ids`, an object keyed by id, all read from the same frame. The motion checks sample it in wall time. |
| `{"op":"appearance","dark":true\|false\|null}` | Draw the window light or dark, or follow the system again (`null`). |
| `{"op":"reduced_motion","on":true\|false\|null}` | Tests only: draw as if the system asked for reduced motion, or did not, or follow the system again (`null`). Under it the renderer drops travel (slides, rolls, scales) and keeps a short fade. The interface cannot read the setting; nothing but tests should set it. |
| `{"op":"motion_scale","scale":0.05 to 1\|null}` | The checks' build only (the `test-hooks` feature): the window's animation clock runs at this share of real time, the waits before a motion with it, until `null`. A check that judges a motion frame by frame records it so, to see enough frames of it on a slow machine (T2600). |
| `{"op":"accent"[,"color":"#rrggbb"\|null]}` | Tests only: stand in for the accent the desktop gives, or follow it again (`null`). Answers the accent in light: `now`, and `first`, as it was in the program's first frame. |
| `{"op":"lists"[,"record":B]}` | Each list's rows in the last presented frame and which were empty slots; `record: true` starts recording every presented frame, `record: false` stops and returns the recording (docs/lists.md, "Checking it"). |
| `{"op":"busy"}` | The window's busy state: whether the app is answering, since when it has not, and each period past the limit (docs/threads.md, "Busy state"); `watcher`: whether the watchdog is parked (nothing to watch) and how often it has been woken. Answered without the interface thread. |
| `{"op":"scroll","id":S,"y":N[,"glide":MS]}` | Scrolls the scroll area or list with this id to `y` points from its top, at once or gliding over about `glide` milliseconds, as a fling does. |
| `{"op":"drags"}` | The delay of the recent drags, from each pointer input to the frame that showed it, with its stages (docs/protocol.md, "Drag delay"). Read only, recorded always, answered off the interface thread. |
| `{"op":"window"}` | The window as the platform has it: `titleBar`, `shown` or `hidden` as the app asked; `frameless`, whether that changed the window here (macOS; false elsewhere for now); `controls`, the frames of the window's own controls over the content, `[x, y, width, height]` in window points from the start (macOS's three buttons; none under a title bar of the platform's, in full screen or elsewhere), read from the platform itself; `fullScreen`; `shaped`, whether the app's windows are opened for our compositor's shape, and `shape`, what the window last told it (`radius`, `dark`, `controls`, the place of the compositor's controls, `disabled`, those of them that take no press, and `region`, what moves the window), null where nothing was told; `closable` and `minimizable`, whether the person may close and minimize it; `buttons`, whether macOS's close, minimize and zoom buttons take a press (null elsewhere); `drawnOn`, what draws it ("What draws a window", below); `inactive`, whether it was last drawn with its `inactive:` styles; `material`, on our compositor the window's material as last told (`rects`, `drawn`, the compositor's answer, `opaque`, the region the window declared, and `fill`, the background the compositor paints for the marked elements, null while they paint their own), null where nothing is asked ([protocol.md](protocol.md), "The window's material"); in an app of shell surfaces, that of each surface that has some, by its name ([shell-surfaces.md](shell-surfaces.md), "The material"); `windowPictures`, in an app of shell surfaces under our compositor, the places last told for its small pictures of windows, by the surface's name (empty where there are none, null on macOS; [shell-surfaces.md](shell-surfaces.md)); `id` and `title`, what the app calls the window (null: nothing, and it has the app's name); `windows`, the `id` of each window open, in the order they opened (null for one that has none). A field added here is named in this row and in `packages/inspect/test/windowReport.test.mjs`, with the check that judges it (T1140). |
| `{"op":"clock","advance":MS}` | For pictures of a movement at exact times ([pictures.md](pictures.md#a-movement-kit-canvas-film)); off screen only. The window's animation clock stops following real time, what waits is drawn, the clock moves by `MS` milliseconds and the frame of that time is drawn; answers `{"t": seconds}`. 0 draws and lets no time pass; `null` follows real time again. The app's own timers go by real time throughout. |
| `{"op":"input","type":T,"id":S}` | Off screen only: input as a person's, through the renderer's hit test. `T` is `hover` (the pointer onto the node), `down`, `up` or `click`; `{"type":"key","name":N}` types a key (`tab`, `escape`, `space`, a letter) into what has the focus. |
| `{"op":"unsettled"}` | Every element drawn in the last frame that is not at rest: entering, leaving, or with any change playing (one drawn invisible or of no size is left out: it shows nothing). Each with `id` (else the backend's key), `path`, `opacity` as drawn, `bounds`, and `target` when it differs. The first-frame checks sample it (`tests/lib/frames.py`). |

**In an app of shell surfaces** ([shell-surfaces.md](shell-surfaces.md), T543), the requests
that take a window take a surface: `act`, `snapshot`, `idle` and `drawn` take `"surface"`, the
surface's name. Without one they take the one surface asked to be shown (opening or shown), and
answer an error when none is or several are. **In an app of several windows** (T820) the same requests,
`tree`, `frames`, `resize`, `layout` and `window` take a window's `id` there; without one they take the
window the person used last, and `window` lists the ids of all that are open.
`tree` answers every surface, each with its content (below). What the renderer gives a surface
is not all it gives a window, so:

- `tree`: each `shellSurface` node holds the surface's content as the renderer describes it, with
  the same roles, ids, labels and states as a window's, its bounds in the surface's points.
  Nothing while the surface is hidden.
- `idle`: the renderer's own wait takes windows only. The backend reads the overlay's idle and
  frame count in the renderer's `windows` answer, every 16 ms, until two reads in a row say idle
  with the same frame, the app has answered every event and every batch it sent is applied, and
  no picture is loading (`wait_overlay_idle` says why two reads).
- `act`: the renderer takes actions on windows only. A press is sent as a pointer press at the
  node, through the renderer's input path (its hit test, as a person's press goes); `focus`
  answers an error that says so.
- `snapshot`: the renderer draws no picture of a surface, and the request answers an error. A
  surface's picture is what the display shows there: `kitapp.surface_picture(app, surface, rect,
  path)` takes it from the display (grim), at the place the caller gave the surface, checked
  against the surface's size in the tree. It is not the app's own render.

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
| `{"op":"resize","width":W,"height":H}` | Asks for the window's content size in points; answers `{"width","height"}`, the size it was given: never below the window's minimum ([shell-surfaces.md](shell-surfaces.md), `minSize`), and a clamped size is said in the app's log. |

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
way to choose the painter, and the counters `stats` gives. A scroll by id and an appearance
switch have since been added (`scroll`, `appearance`, above). The rest can be added as needed.

## Which frame first showed the rows

For a check that times an app's start and has to know that the frame it timed had the right listing (T1441):
`KIT_FIRST_ROWS=FILE` writes, for each opening of each window, its first 60 drawn frames to FILE, a JSON line
each. It is in the shipped build, so that the test PC can read an installed app. **For generated folders
only:** the lines hold the rows' keys, which for a list of files are their names.

```json
{"window": null, "open": 1, "frame": 1, "encodedAt": 1766650000123.4, "presentedAt": 1766650000131.0,
 "lists": [{"id": "files-table", "count": 200, "rows": [{"i": 0, "key": "new-000", "whole": true, "seen": true}]}]}
```

- `window`: null for the app's own, else `window-N`. `open`: its opening, from 1. `frame`: the renderer's
  number for the frame, which its presentation carries too.
- `lists`: each virtual list (a `Table`, a `List`) with an element in this frame; `count` is how many rows it
  has in all. `rows` are the ones it built: `i` their place, `key` the record's key (a list whose rows the app
  renders: the row element's `testID` or inspect key), `whole` false for a slot with no row in it.
- `seen`: some of the row is inside every clip around it and inside the window, its opacity is over 0 and it
  is not on its way out. A list builds rows past its edge: they are there with `seen` false.
- `presentedAt` is null when the display system threw the frame away or gave no time. In our check the
  second frame of a window's opening, drawn by the processor's painter, has none; it changes nothing on the
  screen, which is the likely reason. A frame it never answers for has no line, unless a later one was answered.

**Reading it.** The first frame of an opening with `presentedAt` set is the first the person can have seen.
Judge its `seen` rows: none built (`rows` or `lists` empty), built and none seen, an earlier listing, or
the one wanted. The first presented frame whose seen keys are the wanted ones is the one to time.

**The clock.** Both times are wall-clock milliseconds since 1970, the caller's own on the same machine.
`presentedAt` is the display system's time of the presentation, on its monotonic clock, carried over to the
wall clock as the answer is read; `encodedAt` is when the drawing thread had encoded the frame, carried over
the same way. Carrying over costs microseconds; a clock that is set between the two ends of a measurement
moves it by as much. Where each measurement starts is the caller's: the record has no start of its own.

- A cold start: the time taken just before the process is started, given to it as `KIT_LAUNCHED_AT` too, so
  that `KIT_TRACE_LAUNCH`'s lines count from it.
- A window of a process that runs already: the time taken just before `Activate` is called. It includes the
  bus's way to the app.

**What it cannot say.** What is over the row: an element of the window drawn on it, another window, or
anything else the compositor puts there. What the row painted: its text and pictures are not read, nor an
opacity or a color of something inside the row that would hide it. That the light left the screen: the time is
the display system's word. Shell surfaces and popups of their own are not recorded, and on macOS it has not
been checked.

**Cost.** Without the variable: it is read once a process, each frame tests one flag, and the display system
is asked about no frame on the record's account (`first-rows.off`). With it, the renderer asks about every frame the window draws, and
the first 60 are read element by element, which makes those frames slower: time the app with
`KIT_TRACE_LAUNCH` or the `present` request, not with this on, or say that it was on.

`packages/components/test/first_rows.py` is an example: an app whose rows are right at once, come late, follow
an earlier listing or are drawn with no opacity, cold and opened again.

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
- For an element whose own curve is a tween (a motion style whose curve leaves 0..1, such as
  the switch thumb's `ease-overshoot`), the exact tween as well, on everything Rune tweens per
  element: `frame_motion`, `offset_motion`, `scale_motion`, `rotate_motion` and
  `opacity_motion`, each `rune::Curve::tween_proportional` with `Easing::cubic` (Rune's cubic
  keeps y control points outside 0..1, so the overshoot is drawn). `Blend::Proportional` is
  CSS's rule for an interrupted transition: the new one starts from the drawn value, and a
  reversal takes the share of the duration already travelled. Colours, corners, borders and
  shadows stay on `motion(spring)`, the spring of the tween's duration with no bounce, as a
  colour must not overshoot; Rune has no per-element tween for them.
- `frame_motion(curve)` for an element without a curve that sits inside a moving box or beside
  a sibling that moves (`kit_core::motion::flow`): Rune moves each element's frame on its own
  spring, so a child or sibling on `Spring::NONE` would jump to its final place while the box
  that pushes it is still moving.
- No transition unless the element has an `enter` or `exit` style (presence is opt-in); then
  `Transition::asymmetric(enter or identity, exit or identity)` with
  `transition_motion(enter curve or INSTANT, exit curve or INSTANT)`. The default enter and
  exit curves are the standard's Appear, as springs; a `presence` style (ease-in, linear)
  is played as the exact tween (`rune::Curve::tween` with `Easing::cubic`).
  The entrance's curve carries `rest_within(1/512)`, except for a push and a roll, which travel the
  element's own size: the renderer otherwise ends a presence spring within 1/100,000 of its way, and
  an entrance of 0.25 s went on drawing until 0.61 s instead of 0.34 (T1696). An exit needs none: what
  leaves is let go as soon as it is too faint to see, 0.24 s after it began for a spring of 0.2 s.
- `scale-N` is `Transition::scale(N / 100)`, and `zoom-N` the same with the insertion's opacity at
  1. With a blur both take the renderer's composited path (`gpu_presence_scale`): the subtree is
  drawn once and that drawing is scaled and blurred. A backdrop blur, a shader or a surface inside
  turns that path off. A removal cannot stay whole and blur: its blur follows its opacity's window.
- `enter_delay(seconds)` for an entrance that waits (the core's `Plan::enter_delay`).
- The curves and the delay again on the scroll bar's wrapper of a scrolling element
  (`motion::presence_timing`): the wrapper takes the element's transition from it, but neither of
  these. Until 2026-12-23 a scroll area appeared and left on the renderer's own 0.3 s spring,
  whatever its classes said.
- `roll-up` and `roll-down` are `Transition::roll(Edge::Bottom)` and `roll(Edge::Top)` with our
  own fade windows (`paint.rs`: the removal's `opacity_window` (0.0, 0.7), the insertion's
  (0.3, 1.0), in place of the renderer's (0.30, 1.0) and (0.45, 1.0), which had the leaving digit
  gone about 80 ms into the roll). A `child_exit` presence (the core's `Plan::child_exit`) is
  `El::child_exit` with the same mapping and `El::child_exit_motion` on the element's own curve,
  set on every build of the element (the renderer uses them for the children removed in that
  commit). Without `child_exit_motion` the renderer keeps a removed child's own exit curve,
  which is instant for a child that has an entrance and no exit: every digit a change had
  brought in left at once (found 2026-12-21).
- A blur fade (the core's `Presence::blur`) sets the effect's blur on both the insertion and the
  removal: `Effect::blur` for a radius in points, `Effect::sized_blur = 1.0` for a radius by size
  (the renderer reads the node's size each frame). `blur` is `Transition::opacity()` with that
  blur. Both need the renderer patch `kit/patches/rune/presence-blur.patch` (in the pin since
  3c837460): before it,
  the renderer dropped a presence blur on anything that travels (a roll), capped it at 4 points,
  and blurred linearly across the whole presence rather than within the fade window.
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
`first-frame.entries` (tests/conformance/first_frame.py: every entry of the components and the
prototypes, switched to in the canvas, draws no frame between the old entry and its settled
picture) and the `settled.*` behaviour checks (packages/components/test/settled.py,
apps/prototypes/test/settled.py), on `unsettled` and pictures sampled in wall time
(tests/lib/frames.py). When `first-frame.entries` fails, the pictures of its first five bad
samples are kept, each in a folder of `first-frame-failures/` named after its number and entry:
`bad.png` (the frame that broke the rule), `previous.png` (the frame sampled just before it, or
the picture before the switch for the first sample), `settled.png`, and `sample.json` (the
entry, the entry shown before the switch, the sample's number, time and frame, the difference
from the settled picture as a box and a pixel count, and what `unsettled` reported). The folder
is in the repository's `build/ci-logs/` when that exists: on a runner that is the job's logs
artifact, `kit-logs-conformance-<arch>` (`gh run download <run> -n
kit-logs-conformance-ARM64`). Elsewhere it is in the check's run folder,
`first-frame/shots/` under `kit/tests/run` (or under `/tmp/kit-run-*` for a checkout on a long
path).
The check's FAIL line names each folder under `pictures`. Pictures of good samples are deleted
as before. Lists have their own, frame by frame: `lists.*`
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

## The active look

Whether a window is drawn as the active one (`inactive:` styles), and when its open menus close
because the person left it (`activation.rs`, T560, T593).

- **On Wayland the display server says it**, with the window's activated state
  (`App::on_activated`, a patch of ours on the renderer). The keyboard is another thing: a menu in
  a popup holds it while the window stays active, and another app's window that takes it from that
  menu makes the window inactive though the window itself had no keyboard to lose.
- **Everywhere else the keyboard says it**: on macOS, and for a shell piece's surface. There the
  keyboard gone to a popup of the window's own does not count as the window left.
- A window that opens behind the others is told so once its first frame has been shown, so that
  first frame has the active look. One that opens in front never has a frame with the inactive one.
- A shell piece that takes the keyboard (a launcher) closes the window's open menus, as before; the
  window keeps the look its display server gives it.
- Held keys and the caret follow the keyboard, in the renderer.

`KIT_TRACE_WINDOW` prints each word of the display server's (`activated`) and each change of the
look (`look`). Checked by the part `active-look`, on sway and under our compositor.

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

## What draws a window

Two things can: a graphics card, through Vulkan, or the renderer's own painter on the processor. An
app does not choose. To see which one it is, ask the inspect interface's `window` request: `drawnOn`
has `on` ("gpu", "gpu-software", "cpu", or "pending" for the first frames), `gpu`, the card's name,
and `why`, the reason there is none. The app's log says the same in one line each time it changes:

    kit: the window is drawn on: cpu; the GPU was given up: this machine has no graphics card

On Linux a window opens on the processor's painter, and the card takes it over once the card is
ready. A machine with no card is known by its device files, before any driver is loaded (T420): there
is no render node in `/dev/dri`, or only a virtual machine's without 3D. The app then loads no
driver, Mesa's software GPU included, and stays on the painter. (Vulkan's loader, a small library, is
in every app from its start: T1887.) Whatever cannot be read counts as a card, and Vulkan is asked.

What that saves, in the demo on a machine with no card (arm64, five starts each, two pools): 148 MB
to 117 with its share of what is shared. Most of it is the drivers' files, which all apps share, so
each further app saves 3 to 4 MB. The first frame comes 3 ms sooner.

**A card that comes late.** The device files are read as the app starts and again for each window it
opens, never kept. So:

- a window that is open stays on the painter until it closes. It works as before, and `why` still says
  there is no card;
- a window opened after the card came, and an app started after it, use the card.

Nothing watches for a card. On our image the compositor needs it before any app starts, so a late one
is a card plugged in while the session runs.

**A frame only a GPU can draw** (the renderer's shaders, effects and masks) still takes Mesa's software
GPU on such a machine, and loads it then. Nothing of ours asks for one there: a scene is plain
([scenes.md](scenes.md), "Without a GPU").

**The desktop's own surfaces** (a bar, a dock, a background) are not windows, and on Linux the renderer
draws them through Vulkan only. With no card they run on the software GPU, whatever this section says.

## Platforms

The app's JavaScript runs in a worker thread by default, on every platform, dev mode included:
the drawing loop on the main thread, the app in a worker with its own event loop (D76,
docs/threads.md). Running it on the interface thread, with Node's event loop run from inside
the drawing loop, is an option per app; it works on Linux and does not yet draw a real macOS
window's first frame. The single-context variant is Linux only: `run_detached` is behind
`cfg(target_os = "linux")` in `kit-backend-rune`, and the launcher checks the platform. The
inspect socket server is behind `cfg(unix)`; the interface-thread model watches Node's loop with
epoll on Linux and kqueue on macOS (`here.rs`). See kit/README.md for what runs on macOS.

## Scrolling physics

The framework's own touch and trackpad scrolling is the same on every platform: our own code,
with the physics a native Mac list (`NSScrollView`) draws, chosen by the owner against a native
list (T020; D62 as refined on 2026-12-17). It covers the stretch past an end, the return to it,
and the glide after the fingers lift; a platform's own momentum events are ignored. The core
names it `ScrollPhysics::MacList`, the default; `KIT_SCROLL_PHYSICS=renderer` gives the
renderer's own, looser defaults for comparison. The backend maps the setting onto the renderer's
`ScrollPhysics` (the preset `APPKIT_NATIVE`, with the launch set by the backend), a patch we
carry (`patches/rune/README.md`).

- **Glide:** a cubic ease-out, `v0 (1 - t/T)^3` with `T = 0.063 v0^(1/3)` s.
- **Launch:** an exponential average of the finger's speed over its movements, at most
  20,000 pt/s, the newest movement weighted 0.2: as a native list launches, fitted on its glides
  under a real trackpad (the owner's choice, T080). The launch the owner first felt (0.8, about
  2.5 times the distance) stays a switch away: the protocol's request (not an inspect one;
  docs/protocol.md) `{"op":"launch","launch":"native"|"chosen"}` (core `GlideLaunch`, default `Native`) sets it for
  the process, and the canvas's "Glide and stretch" entry has the switch.
- **When a lift glides:** only when the last movement before the lift is at least 100 pt/s
  (the renderer's `ScrollPhysics::min_lift_speed`), as macOS sends momentum (T220; scrolling.md,
  "When a lift glides"; in the renderer since pin-2026-12-21d).
- **Stretch while dragging:** `c x / (1 + c x / H)`, c 0.075, H the list's own visible length.
- **Return:** `(s0 + a u t) e^(-12.5 t)`: it starts at once, slows smoothly and never
  overshoots; `u` is the speed a glide reaches the end with (`a` 0.31), or the fingers' speed
  when they lift past the end while still pulling (`a` 0.273, the renderer's
  `ScrollPhysics::lift_carry`: a native list's, fitted on its returns under real fingers, T331),
  zero after a held drag. There is no switch for it since the owner chose the native one (T331,
  2026-12-22).
- **Mouse wheel on macOS:** 10 points a line, at once (AppKit's); elsewhere the renderer's own.

The values, how each was read and checked against AppKit, and the replay checks that hold them
are in kit/docs/scrolling.md ("As a native Mac list", "The AppKit reference") and
kit/docs/macos-scrolling-values.md. Until 2026-12-17 the default was a first fit to classic
macOS (WebKit's published model, with a stretch, a return rate and an exponential glide fitted to
AppKit in a virtual machine); it was removed with the owner's choice (scrolling.md, "History").
