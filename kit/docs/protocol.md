# The protocol between an interface and the core

This is the boundary between the code that describes an interface (React today, through
`packages/react/src/reconciler.ts`) and the native side: the calls, the batches and their
operations, the props, the events and the requests. A different JavaScript renderer, or a Rust
one, can drive the same calls with the same operations. Three things sit beside it and have
pages of their own: the inspect interface that tests and tools use ([backend.md](backend.md)),
the web view's calls (`webOpen` and the rest, built with the native module's `web` feature;
[web-view.md](web-view.md)), and the list additions explained at length in
[lists.md](lists.md), which are also listed here. The Rust types and their encoding
are in `crates/core/src/protocol.rs`; this page is the reference for both sides. Nothing in it
names a renderer: the backend that draws the tree (docs/backend.md) is behind the core.

Wire format: JSON text, one batch per commit. It was chosen in the proof for simplicity and
measured as cheap enough there (a few microseconds per commit for the demo's batches); a
binary encoding is a later, measured decision.

## Calls

The native module (`crates/node-host`) exposes these to JavaScript (`packages/react/src/platform.ts`).

| Call | Thread | What it does |
| --- | --- | --- |
| `run(title, width, height, backendArgs)` | main | The worker model, the default (D76; docs/threads.md): opens the window and runs the drawing loop; blocks until the window closes. The app's JavaScript runs in a worker thread, which calls `connect` and `apply`. |
| `runHere(title, width, height, backendArgs, start, drain)` | main | The interface-thread model, an option per app: opens the window and runs the drawing loop here, with the app's JavaScript on this same thread; Node's event loop is run from inside the drawing loop (docs/threads.md). Called from a tick before Node's loop has started. `start` loads the app once the window exists; `drain` is `process._tickCallback`. Blocks until the window closes. Events then go to the `connect` callback directly, on this thread. |
| `runOnThread(title, width, height, backendArgs)` | main | Linux only: starts the drawing loop on a thread of the module's own and returns, so the app's JavaScript can run on the main thread (the single-context variant; needs the patched renderer, `patches/rune/README.md`). |
| `connect(onEvent)` | JS | Registers the event callback; waits up to 10 s for the window. Fails with the reason if the window could not start. |
| `apply(batchJson) -> opCount` | JS | One commit. Decoded on the JavaScript thread, applied on the drawing thread before its next frame. |
| `request(json) -> json` | any | Synchronous reads and test controls, below. |
| `quit()` | any | Closes the window. |
| `pong(seq)` | JS | Worker model: the app has reached the `ping` event numbered `seq`, so it has handled every event sent before it (docs/threads.md, "Busy state"). |

`backendArgs` pass through to the backend unchanged; they are for diagnostics and are not part
of the interface. The environment variable `KIT_INSPECT=<path>` asks for the inspect interface on
a Unix socket at that path (docs/backend.md).

## A batch

```json
{"seq": 12, "notify": false, "animate": true, "ops": [["c", 7, "view", {"tw": {"dir": "row"}, "ev": 1}], ["a", 0, 7, 0]]}
```

`seq` numbers commits. `input` (optional, `{"n", "received", "handled", "committing", "sent"}`,
wall-clock milliseconds from the native module's `now()`) names the latest `track` or `drag` input the app
handled since its last batch: when it reached the app's thread, when its handler returned, when
React started to commit (0 if it did not), and when this batch was sent ("Drag delay"). A batch may name an input and carry no ops: the app handled it and placed nothing new,
which is what a dragged element waits for ([drags.md](drags.md)). `notify: true` asks for a `presented` event once the frame containing
this batch is on screen. `animate: true` lets the batch's changes move as each element's motion
asks (below, "Motion"); without it (the default) the batch lands at once. An `an` op says otherwise
of the ops that follow it. The ops of a batch apply in order, all before the same frame.

Two more fields serve the lists ([lists.md](lists.md)): `answers: req` says that this batch, or
an earlier one, holds the rows the `rows` event numbered `req` asked for (sent even with no
ops, so a frame waiting for rows learns that nothing more is coming), and `trace` carries
timings the interface measured for the commit, for diagnostics only; a backend may record or
ignore it.

Six more are what an interface built before 2026-12-24 says of its app's one window, each sent when it
changes: `loading`, `controls` (`{"closable", "minimizable"}`), `content_size`, `min_size`, `first_size`
(each `{"width", "height"}`, or null for none) and `tells_late_size`. They are of the app's own window, the
one it started with, and go over what the `window` node in it says; since then that node says them itself
(its `window` prop, below), so that an app may have several.

## Motion

What moves is decided per element, as CSS transitions do; whether anything moves at all is
decided per batch. The rule is in `crates/core/src/motion.rs` (`plan`), with unit tests.

- **The batch.** A batch with `animate: true` moves. Any other batch lands at once; motion an
  earlier batch started keeps running, and a new target in a later batch retargets it from where
  it is drawn (a spring keeps its velocity). The React renderer sends every commit as animated
  except three: the first (the app appearing), the commits of a hot reload (a remounted
  component must not replay its entrance), and the rows a virtual list renders in answer to a
  `range` event (they must not fly in). App code can do the same with `instantly(fn)` from
  `@rouge-kit/react`. What caused the commit (a press, a key, a timer, a live query, a network
  reply) does not matter.
- **A picture that is to stand** (`rs`, T2506). Motion that an earlier batch started goes on through a batch
  that lands, so a surface that is given no more frames would keep it half way. With this op everything the
  program draws is at its end in the frame that draws the batch: what the batch changes, what moved already,
  and what was leaving, which is gone. `atRest(fn)` from `@rouge-kit/react` sends it after what `fn` changes.
  Which of the two: `instantly` for a change that is seen and should not move, `atRest` only for one of the
  desktop's own surfaces as it is covered or put to rest.
- **Both in one frame** (T2394). Two batches can reach one frame, and one batch can hold changes of
  both kinds (`an`, above). Each change keeps its own: what lands is there at once, with what it
  holds, and what moves goes on its curve, also inside something that lands. Where both change one
  element, the last one counts for all of it. An element beside one that lands does not follow that
  one's curve; with a curve of its own it moves to where it is pushed.
- **The element.** In an animated batch, an element moves only if it asks: a `spring` prop, a
  motion style (`motion`, from the `transition`, `duration-*`, `ease-*` and `spring-*` classes),
  or the `layout` prop (on a default spring). Its size, place, colours, opacity, blur and
  transforms then move on that curve; everything else lands at once. The asking is not inherited, with one
  exception that keeps a layout whole while it moves (`motion::flow`): an element without motion
  of its own moves its size and place on the curve of the box it is in, or else of the first of
  its siblings that asks, so a dot pushed by a growing spacer travels with it instead of jumping
  to where it ends up. Its paint still lands at once.
- **Following a size that animates** (T532). That exception goes no further: an element takes a
  curve from the box it is in or from a sibling, never from deeper inside. So when a child's size
  moves on a spring (a `CrossFade`, an `AnimatedNumber`), what is beside it in the same row
  follows, but a box around it, sized by its content, takes its new size and place at once, and
  so does everything outside that box. The author says what follows: the box around is given the
  same spring, and what is in it then follows that box.

  ```tsx
  // A row centered in a box of fixed width. This one jumps: it takes its new width and place
  // at once, and the two words with it.
  const Jumps = tiwi(Row)`items-center gap-2`;
  // This one follows: the row and the words move on the text's curve.
  const Follows = tiwi(Row)`items-center gap-2 motion-resize`;

  <Follows><Words>by</Words><CrossFade>{title}</CrossFade><Words>now</Words></Follows>
  ```

  Measured on that example (`packages/components/test/cross_fade.py`, `cross-fade.follow.*`):
  with the spring, the row and both words are, in every frame, at the share of their way that the
  text's box has grown (within 0.01); without it, the row and the word before jump the whole way
  in the first frame, and the word after jumps back by its way and then slides. A box between the
  text and its row is the same case: given the spring, what is after it follows.

  Not done, and why: an ancestor following a descendant's size on its own. Stated from the style
  alone, the rule needed a definition per axis of "sized by its content", a case for stretched
  children, a limit on which curves start and a pass both ways, and it still moved things nobody
  asked to move (a column of toasts, a box holding a spring that moves only by transforms).
  Stated after layout ("a box follows the child whose frame changed in this commit") it is one
  sentence, but only the renderer has both frames, after it lays out, so it would be a patch on
  our fork carried through each rebase. The next renderer move (T385) reads whether upstream grows
  such a thing.
- **Entering and leaving.** An element with an `enter` style plays it when it is added in an
  animated batch; one with an `exit` style plays it when it is removed, and is drawn until it
  ends. Both run on the element's motion curve if it has one, otherwise on the standard's Appear
  (D229): springs with no bounce, 0.25 s in and 0.2 s out (`theme::ENTER_CURVE`,
  `theme::EXIT_CURVE`). An element without an `enter` appears whole, one without an `exit` is
  gone at once.
  `enter_delay` (`enter-delay-40`; seconds on the wire) holds the entrance that long after the
  element is added, on the backend's clock: it is laid out at once and not drawn while it waits.
  Without an `enter` it means nothing, and under reduced motion it stays.
- **From and to a size.** `scale-N`, N any whole number from 50 to 110 (`enter-scale-95`,
  `exit-scale-104`; `style={{ exit: "scale-104" }}`): the element comes from, or leaves to, N percent of
  its size about its center, and fades. `zoom-N` (`enter-zoom-95`) comes in the same way but whole,
  with no fade, for a screen that something over it uncovers; leaving, it fades, as every element
  that leaves does. With a `blur_fade` the element blurs on the same curve, and the renderer draws
  it once and moves that drawing. A frosted panel anywhere inside (`backdrop-blur-*`) turns that
  off: the element is then drawn again at every size, which on a whole screen costs several times
  as much (T310), so nothing in it should be frosted while it moves.
- **Rolls, and how removed children leave.** `roll-up` and `roll-down` (`enter-roll-up`,
  `exit-roll-up`, `enter-roll-down`, `exit-roll-down`) are a counter's roll: the element comes in
  from one side by its own height and leaves through the other by its own height, a line apart,
  so the two never overlap. The leaving one stays whole for the first 30% of its way and fades
  out over the rest; the entering one shows from 30% of its way in.
  An element leaves with the `exit` it had when it was last drawn, before anyone knew why it
  would go; a parent with `child_exit` (`exit-children-roll-up`, `exit-children-roll-down`) says
  instead how the children a batch removes from it leave, on the parent's own curve (or the exit
  curve), so a counter's old digit leaves the way the change that removes it goes, also when it
  came in on a roll and has no exit of its own. Children still present and children
  already leaving keep their own. A backend that cannot draw a roll fades instead.
- **Blur fade.** `blur_fade` (`blur-fade`, `blur-fade-<points>`, `blur-fade-none`) adds a blur
  to every entrance and exit of the element that fades (`enter`, `exit` and its `child_exit`, a
  roll included): full when the element is invisible, none when it is whole, on the opacity's
  curve and within its fade window (a roll's leaving digit is sharp while it is still whole).
  `"auto"` blurs by the element's size, an eighth of its smaller side within 2 to 12 points (the
  core's `BlurFade::radius`), read from the size it is drawn at; a number is a radius in points,
  at most 12. `blur` (`enter-blur`, `exit-blur`) is a fade with a blur by size unless
  `blur_fade` says otherwise. At rest nothing is blurred and no layer is kept for it. Reduced
  motion drops the blur and keeps the fade; a backend that cannot blur fades alone.
- **Curves.** A change moves on a spring: a CSS curve that settles inside 0..1 (ease-out,
  ease-in-out) becomes a spring of its duration with no bounce, and one that ends at speed
  (ease-in, linear) is a build error, since no spring draws it. A `cubic-bezier()` that leaves
  0..1 (an overshoot, such as `ease-overshoot`) is played exactly instead: the style compiler
  gives it as `motion: {"d": seconds, "e": [x1, y1, x2, y2]}`, and the element's size, place,
  translation, scale, rotation and opacity follow the curve, overshoot included, while its
  colours move over the same duration without one. Interrupted, such a change turns from where
  it is, as a CSS transition does (a reversal takes the share of the duration already travelled). Entrances and exits are tweens, so on an element with `enter-*` or `exit-*`
  classes such a curve is accepted and times the entrance and exit alone, exactly: the style
  compiler gives it as `presence: {"d": seconds, "e": [x1, y1, x2, y2]}`, and the element's other
  changes land at once. A motion of duration zero (`transition-none`) asks for no motion.
  A motion with `"travel": true` is Move's (`motion-move`, `motion-move-out`): under reduced
  motion, an element whose place changes (its `abs` edges or `off`) fades in at the new one
  (docs/motion.md, "Reduced motion and travel").
- **What never moves:** the appearance switch (light to dark) lands at once, colours included; an
  `input`'s text set from the client; a `scrollTo` (`["s", id, x, y]`), which jumps (a `show`
  or a `reveal` may move: [scrolling.md](scrolling.md#bringing-into-view)); the
  bindings (`bind`, `drag`, `scroll_value`), which follow their source every frame anyway. A
  pressed element changes only what its `press` style sets, on the renderer's press curves: a
  colour change never moves or scales it (checked by the `motion.press-stays-put` conformance
  checks).
- **Gestures driven by the app.** A zoom (the `zoom` event) or any value the app moves frame by
  frame itself should be committed with `instantly`, so elements with transitions do not chase
  each step; the canvas does this for its stage zoom.

## Operations

Node ids are unsigned 32-bit integers chosen by the client and never reused. Id 0 is the root.

| Op | Meaning |
| --- | --- |
| `["c", id, kind, props]` | Create a detached node. Kinds: `view` (a box), `text`, `input` (an editable field), `scroll` (a scrolling box), `vlist` (a virtual list whose rows the interface renders), `tlist` (a template list whose rows the core builds from a template and records, [lists.md](lists.md)), `raw` (a bare text run inside a `text`; a `text` inside a `text` is a styled or pressable run of the same paragraph, [proposals/inline-text.md](proposals/inline-text.md)), `icon` (a vector glyph, below), `surface` (pictures made outside the tree, such as a web page, [web-view.md](web-view.md)), `scene` (a built-in moving picture, [scenes.md](scenes.md)), `shell_surface` (a surface of an app with no window, attached to the display: only at the top of the tree, laid out as a `view` inside; its `shell` prop below, [shell-surfaces.md](shell-surfaces.md)), `window` (a window of the app with what it shows inside, laid out as a `view` that fills it: only at the top of the tree. Added, its window opens; removed, it closes ("Windows", below). An app that sends none has one window, which draws what is at the top), `image` (a picture from a file or bytes, fitted to its box and laid out as a `view`, its children over it; its `image` prop below, [images.md](images.md)). |
| `["u", id, {prop: value or null}]` | Patch props; `null` removes a prop. |
| `["t", id, text]` | Set a raw node's text. |
| `["cm", doc, root?]` | The commands of the window whose node is `root` (none: the app's one window, with no node), as its registry describes them ([commands.md](commands.md), "What the inspect interface reports"): kept whole by the core until the window goes, and answered to `{"op":"commands"}`. Sent in the batch of the commit that changed them, only when they changed. `null`: the window has none any more. |
| `["v", id, value, ack]` | Set an input's text. Dropped if the user has edited the field since the input event numbered `ack`, or if the value equals the field's (see "Inputs"). |
| `["a", parent, child, before]` | Insert or move `child` into `parent`, before `before` (0 appends). |
| `["d", parent, child]` | Remove `child` and delete its subtree. |
| `["an", moves]` | The changes after it in this batch move (`true`) or land at once (`false`), whatever the batch's `animate` says. The React renderer sends one where a change made with `instantly` and an ordinary one are in one batch. |
| `["f", id]`, `["b"]` | Focus a node; clear focus. Focusing by `f` scrolls nothing: an app that moves the focus to something that may be out of sight sends `ff`, or `rv` beside it. Tab and the arrow keys bring what they reach into view themselves. |
| `["s", id, x, y]` | Scroll a scroll view or a `multiline` `input` to an offset, in points. |
| `["sh", id, place, animated?]` | Show a place in a list, a scroll view or a `multiline` `input`, in the frame that draws this batch or by moving there ([scrolling.md](scrolling.md#bringing-into-view): without `animated`, `row` and `visible` move and the other places do not; `top` always jumps): `"start"`, `"end"` (its left and right ends for a scroll view that scrolls sideways only, its top and bottom for any other), `{"offset": points}` from its start, along the same way (one that scrolls both ways keeps its place sideways), or `{"offset": {"x", "y"}}` both ways, as the `scroll` event tells it, `{"row": key}` (a template list's record, centred unless already in view), `{"visible": key}` (that record brought into view by the smallest move, none if it is already fully visible: the keyboard moving a selection), or `{"top": {"key": key, "inset": 8}}` (that record's row as the first in view: its top `inset` points below the list's edge, or, with no `inset`, clear of the list's whole `scroll-fade` there; as far as the list scrolls, near its end). Sent with the ops that change the rows, the new rows are first drawn at that place. |
| `["zt", id, zoom, about]` | Zoom a `zoomable` scroll view to `zoom` (`"fit"` or a scale), animated, about the point `[x, y]` of the view, or its middle without `about` (`native.zoomTo`; [zoom.md](zoom.md)). Any other node ignores it. |
| `["it", id, text]` | Insert text at an input's caret, over its selection, as a paste does: one undo step, told with `input` and then `selection`. A one-line input takes line breaks as a space. While an input method composes in the input, the text waits, and goes in after what was composed. A `disabled` input ignores it, and so does a `secure` one, which answers no `caret` request either (`native.insertText`). |
| `["ed", id, edit]` | Do an edit in an input as the edit's key does there: `undo`, `redo`, `cut`, `copy`, `paste` or `selectAll`; in a `document`, also `taskList` (the selected lines become tasks, or text again; from the title, a new task under it), which also gives the input the focus, since a press on a button has taken it. Told as the key's is (`input`, `selection`). One it can do nothing with changes nothing, the clipboard included; a `disabled` input ignores them all (`native.edit`; T1094). |
| `["cp", id]` | Empty a password field (`password.clear()`; D248). Any other input ignores it. |
| `["rv", id]` | Bring any node into view by the smallest move, both ways, with movement or at once ([scrolling.md](scrolling.md#bringing-into-view)): in the nearest scroll view around it that scrolls up and down, and the nearest that scrolls sideways. A node already in full view moves nothing. (`native.reveal`; a template list's row: `sh` with `visible`.) |
| `["sa", id, words]` | Say the words to assistive technology, in the window that draws the node, whether or not anything there has the focus, and also while a modal menu is open over it (`native.say`). The same words are said again each time. |
| `["fl", id, speed]` | Scroll a scroll view on by itself at this many points a second (positive: further from its start) until it reaches that end or something else moves it; 0 stops it where it is. (`native.fling`.) |
| `["ff", id, ask]` | Give the keyboard's focus to the node, or to the first thing inside it that can take it, and bring the node into view as `rv` does (`native.focusFirst`). What can take it: what says `focusable`, a pressable that does not refuse, a field, a range control, a surface, a template list with such rows; nothing hidden or disabled. Judged on the tree as the whole batch leaves it, and answered by the event `focusedfirst`; with nothing to focus, neither the focus nor a scroll moves. The ring follows `f`'s rule: drawn if the last input was the keyboard. `ignores_autofocus` around the node does not stop it: that is only for `autofocus`. |
| `["fp", id, ask]` | Ask where what has the keyboard's focus inside the node is, in the frame now on screen (`native.focusPlace`). Answered by the event `focusplace`; moves nothing. A dialog asks it once it is open, so that nothing out of view keeps the focus (T915). |
| `["pi", id, ask]` | Ask to be told once the window that the node is, or is in, shows a frame that holds this batch (`presentedIn`). Answered by the event `presentedin`, by that window alone. It draws a frame for it even if nothing in it changed. |
| `["hd", ask]` | Ask to be told once every shell surface that is shown has given the display server its picture with this batch (`surfacesHanded`). Answered by the event `handed`. It says nothing of the screen, and draws no frame of its own where nothing changed. After a no the client asks again, with a new `ask` and a pause, for up to 400 ms while it has a shell surface. |
| `["rs"]` | The picture is to stand as this batch leaves it: its changes land, and all that moves already is at its end ("Motion", above; `atRest`). In every window and surface of the program, each of which draws a frame for it even if nothing in it changed. |
| `["rd", id, start, delete, records]` | Splice a `tlist`'s records: remove `delete` records from `start` and insert `records` (JSON objects) there. |
| `["sv", name, value]` | Set the shared value `name` (a number), the source of `bind`s, as a scroll or a drag sets one: what is bound to it follows in the frame that draws this batch, with no element rebuilt (`native.setValue`). A table's resizable columns bind every cell's width to one (`table.tsx`, T191). |
| `["st", id, style]` | Define shared style `id` (a style object, as `tw`), below. |
| `["gl", id, glyph]` | Define shared glyph `id` (an icon's path data, as `glyph`), below. |

### Shared styles and glyphs

Many elements carry the same resolved style (every button of a size, every switch). An
interface may send each distinct style once, as `["st", id, style]`, and give elements
`"tws": id` instead of `"tw": style`, in `c` and in `u` (`"tws": null` removes the style). The
definition travels in the same batch as the first element that uses it, ahead of it, so one
update still reaches the screen in one pass.

The core replaces each `tws` by the style it names while it decodes the batch: no element holds
an id, so nothing already drawn depends on the table. Elements with the same style point to one copy
of it, as sent and as read, which is never changed: an element whose style changes points to another
(T1100). An id names one content for the interface
that defined it: a style whose content changes (a theme saved, a hot update) gets a new id, and a
definition always replaces what its id held. The table lives as long as the interface (for
React, its JavaScript thread); a `tws` that names no defined style refuses the batch. Templates
(`tlist`) keep their styles and the glyphs they choose among (a `case`) inline: they are sent once
a list.

An icon's glyph is shared the same way, with its own ids: `["gl", id, glyph]` defines it, and
the icon carries `"gls": id` instead of `"glyph": glyph` (the same path data is otherwise sent
once for every icon that shows it).

A record of a `tlist` names the drawing of its row's icon the same way: `{"gls": id}` in the field
that the template binds to an icon's glyph, where the glyph itself may also stand. A folder of
12,000 files then sends its few drawings once each. The core does not put the drawing back in each
record: the rows share one, held by the list while a record names it, so that nothing already
drawn depends on the table here either. A record that names no defined glyph does not refuse the
batch: its row draws no icon, everything else of the batch applies, and the native side prints a
warning, once for each such id.

A batch that does not decode (bad JSON, an unknown op, a bad kind) is refused whole: `apply`
throws. An op that names an unknown node is skipped when the batch is applied, the others
still apply, and an `error` event says which. A value that cannot be read, in
the props, in a style or in a row's template, costs only itself: the node keeps the others, and the
native side names it once for each kind of node
(`kit: view: the prop tw.curve cannot be read and is left out: …`). A part of a row whose `shown`
cannot be read is not shown.

## Props

Props are defined by what they mean, not by any renderer's types.

| Prop | Meaning |
| --- | --- |
| `tw`, `style` | Style objects, below. `tw` comes from compiled classes, `style` from inline styles; `style` wins. |
| `id` | Stable id for tests, agents and accessibility: the node's id in the inspect tree. Defaults to `n<id>`. |
| `role` | An ARIA role name: `button`, `checkbox`, `switch`, `list`, `listitem`, `heading`, `link`, `tab`, `tablist`, `tabpanel`, `textbox`, `progressbar`, `img` (or `image`), `tree` and `treeitem`, `grid`, `row`, `columnheader` and `gridcell` (tables), `group`, … Unknown names become `group`. |
| `label` | The accessible name. An element that has none and is named from its content (a button, a status, a row that takes the focus) is named by its texts. They stop at 400 bytes, at the end of a character, for every such role but a button, a link, a check box, a radio button and a plain menu item, which are named by the whole. |
| `description` | The accessible description: a longer text that assistive technology offers after the name (`aria-description` in TSX). On Linux it is the object's description, on macOS its help. |
| `assistive_refusal` | `{"with_keyboard": text, "without": text}` (`assistiveRefusal` in TSX). Assistive technology presses nothing inside the element, a dialog or a menu opened in it included, and moves the focus to nothing inside: what it asks leaves all as it is, and a text is said, the first while the window or the surface has the keyboard, else the second. The `actions` inside are not offered; a link in a text is not covered. The pointer and the keys work as ever. For what only a key or a pointer may answer, as the system's question; given as the node is made. |
| `checked`, `disabled`, `focusable` | States. `disabled` also selects the `disabled` style. |
| `sort` | `ascending` or `descending`: how a column header sorts its table, reported to assistive technology (absent: not sorted by this column). |
| `multiselectable` | Several options or rows inside may be selected at once (a list box, a grid); reported to assistive technology. |
| `assistive_hidden` | The element and everything inside it is left out of what assistive technology and agents are told (`aria-hidden` in TSX). It still draws and takes input. Nothing in it may take the keyboard's focus: the log names what does. |
| `actions` | What assistive technology can do with the node beside pressing it, by name, in order: `["Open"]`. Each sends `action`. Not reached by the pointer or a key; none while the node is disabled. `null` in the place of a name: not offered now, and the others keep their places. |
| `press_selects` | A press selects the node and does nothing else (a list's row). Assistive technology hears whether it is `selected`, and is offered the press only while it is not: the platforms ask to take a node out of the selection by pressing it, and such a request is then refused. |
| `expanded`, `selected`, `highlighted`, `invalid` | Component states: each selects its style variant (`open`, `selected`, `highlighted`, `invalid`) and is reported to assistive technology (expanded, selected, invalid). `expanded` is three-valued, as ARIA's is: absent for an element that does not expand (a leaf), `false` for a collapsed one (reported as collapsed), `true` for an expanded one; only `true` selects `open`. |
| `inactive` | Draw the node and its subtree as in a window that is not the active one (`inactive` styles apply): a preview of an inactive window. A real window needs nothing. |
| `appearance` | `"dark"` or `"light"`: draw the node and its subtree in that appearance, whatever the window's (`dark` styles and the matching value of every colour follow it). Overlays opened from inside the subtree (popovers, menus) take it too; the innermost node that names one wins. Absent: the window's. For content on a surface that is black in both appearances, such as the desktop's column on black (T225), or a light island in a dark window. |
| `popup` | The kind of popup the node opens: `menu`, `listbox`, `dialog`, `tree` or `grid`; reported with `expanded`. A press on one that opens a `menu` leaves the focus where it is. |
| `active_descendant` | The key of the element inside that is the active one while this node has the focus (a menu's highlighted row); assistive technology is told that one has the focus. |
| `reader_focus` | Assistive technology is told that this node has the focus, wherever the keyboard's is (a submenu's highlighted row, whose keys come through the menu it opened from). One node of a window at a time. |
| `mixed` | With `checked`: neither on nor off (a checkbox for some of a group); reported as mixed to assistive technology. |
| `default_action` | The window's default action: Return presses it whatever has focus (classic macOS: Space presses the focused control, Return the default one), unless the focused element takes Return itself: a field with a submit handler, multi-line text, a link, a menu item or a list option. A focused button does not take Return. |
| `cancel_action` | The window's cancel action: Escape presses it, unless an open popup or the focused field uses Escape first. A dialog's or sheet's Cancel button carries it. |
| `focus_group` | Arrow keys move focus among the focusable nodes inside; Tab enters at the chosen one (a `selected` node, or a `checked` radio; the first where there is none) and leaves the group. |
| `focus_follows` | In a focus group, moving focus also presses the node focused (a radio group: selection follows focus). |
| `keys` | Key names this node handles while it or a descendant has focus; with the key bit in `ev`, each sends `keydown` and does nothing else. A name is the key as in the `keydown` event, for the key with no Command or Control held; a chord is named in the one notation (`Mod+a`: Command on macOS, Control elsewhere; `Ctrl+a`: Control on macOS), and the node claims only the chords it names, so any other Command or Control chord goes on to the window's `key` event and the app's commands ([commands.md](commands.md)). On an `input` the node sees them before the field's own editing (Escape). `*` stands for any typed printable character without Command or Control (type-ahead); its `keydown` carries the character. `ContextMenu` is the menu key and Shift F10: claimed by none, they send `context` ([overlays.md](overlays.md)). |
| `force` | `["press"]`, `["focus"]` or both: paint as if pressed or keyboard-focused whatever input does (previews and snapshots; the components honour it only inside a preview). |
| `ev` | Bit mask of the events the client listens to: press 1, input 2, submit 4, focus 8, hover 16, scroll 32, double press 64, measure 128, zoom 256, key 512, dismiss 1024, context 2048, adjust 4096, track 8192, pointer 16384, load 32768, loadfailed 65536, focuswithin 131072, selection 262144, longpress 524288, drop 1048576, altkey 2097152, dragover 4194304, swipe 8388608, texttop 16777216, offerdrag 33554432. |
| `offer` | `{"files", "text"}`: what a drag that begins on the node carries out of its window (docs/drags.md, "Out of the window"). A template binds it |
| `takes` | `["files", "text"]`: what the node takes of a drag from outside its window; with the drop bit in `ev`, sends `drop`, and with the dragover bit too `drag_over` |
| `range` | `{"v", "min", "max", "step"}`: a range control's value and bounds, for assistive technology (a slider). |
| `overlay` | Draw the node in the window's overlay layer, placed against an anchor node, a point or the window: `{anchor, at, side, align, gap, margin, fit, modal, outside, restore, opener, passive}` ([overlays.md](overlays.md)). `opener` is the key that focus goes back to where the anchor is not the control that opened it. |
| `text` | A `text` node's own text (instead of `raw` children). A `text` with children is a paragraph: its content is its children in order (`raw` text, `text` runs, `icon`s), and it carries no `text` of its own. A run takes only text styles (size, weight, colour, italic, monospace, letter spacing, ligatures, tabular digits, underline), a pressed colour and a keyboard focus ring; the core ignores the rest, with a warning on standard error naming the property and the element. A run with the press bit in `ev` is a link: a Tab stop, pressed by the pointer, Return or Space (`press` with the run's id). An icon in a paragraph is one em of its run, centred on its capitals, in its run's colour. |
| `slot` | A run's name for its place in a message: an arrangement the core gives the paragraph (localization) fills this run with its words by this name (`kit_core::paragraph`). |
| `value`, `placeholder`, `secure`, `multiline` | An input's initial text and configuration. |
| `revealed` | An input with a `password` draws its letters in the place of dots; all else of a `secure` input holds. On any other it is refused with a warning. |
| `password` | `{"key": number, "repeats": key}`: the input asks for a password, whose text the client is never told (see "Passwords"). `key` is the client's number for it; `repeats`, optional, the one it has to be the same as. The input is `secure` and of one line, and takes no `v`. |
| `document` | A `multiline` input whose text is a document (T791): its first line is drawn as the title, and `value` carries its lists as marks at a line's start, two spaces before them for each level: `- `, `1. `, `- [ ] ` and `- [x] `. The input shows them drawn; a number is the one it shows, so a list may start at any, and may go on at another. A backslash before what looks like a mark says that it is text. The string is this input's own to read and write: it looks like Markdown and is not (no other mark means anything in it, and a Markdown reader takes some of its lines for something else). The offsets of `initial_selection`, `selection` and `caret` are the string's. |
| `autofocus` | An element that takes the keyboard focus as it appears: an input, or a focusable element such as a list (T094). It is the first such element that a batch creates, and only when nothing in the window has the focus and the batch moves none. It never takes it this way inside an `ignores_autofocus` node. On an input in a modal, it is the control the modal focuses as it opens. |
| `ignores_autofocus` | An element inside this node, at any depth, that has `autofocus` does not take the focus as it appears; this is for a preview, such as the canvas's stage. Nothing else changes: a press, Tab, a focus the app asks for, and a modal's own focus as it opens work as everywhere. |
| `spelling` | What an input does with misspelled words, with the platform's spell checker: `check` marks them; `correct` also corrects a typing slip when the correction is near certain (D216), and until that rule exists marks exactly as `check` does; absent (or `off`) does nothing. Never anything in a `secure` input, whatever it is given (its text is not handed to a checker). |
| `initial_selection` | A part of an input's text that it selects before it first takes the focus: `[start, end]`, in UTF-16 code units of its text (T639). The core puts the ends in order, clamps them to the text and widens them to whole graphemes; equal ends are a caret. It is spent at that first focus, however it comes: a focus by code, by Tab or by `autofocus` shows it, a click places its own caret. Until then it is set again when the app gives the input another `value`; afterwards nothing sets it, and a later patch of it does nothing. |
| `return_submits` | A multi-line input where Return submits and Shift+Return or Option+Return starts a new line (a compose field); without it Return starts a line and Command+Return submits. |
| `inserts_tab` | A `multiline` input where Tab types a tab, and Control+Tab goes on to the next control (Shift+Tab or Shift+Control+Tab to the one before). In a `document`'s list Tab nests the item instead. Nothing in a one-line or a `secure` input. |
| `spring` | `[duration, bounce]`: in an animated batch, move this node's layout and paint changes on this spring ("Motion"). |
| `layout` | In an animated batch, move this node's position and size on the default layout spring when they change. |
| `matched` | Shared-element id: a node leaving and one arriving with the same id morph into each other. |
| `count`, `estimate` | A `vlist`'s row count and estimated row height (default 28 points); a `tlist` takes `estimate` for the rows it has not built. |
| `template`, `key` | A `tlist`'s row template (its element tree, with fields bound to the records), and the record field that names a record ([lists.md](lists.md)). |
| `counted` | The record field of a `tlist` that says whether a row is one of those assistive technology counts; a row whose field is not `true` has no place in the set. Without it every row has one. |
| `index` | A `vlist` child's row index. |
| `horizontal` | A `scroll` scrolls sideways; with `vertical` too, both ways. |
| `vertical` | With `horizontal`, a `scroll` scrolls both ways. |
| `panning` | `"free"`: a trackpad gesture over a `scroll` that scrolls both ways moves both axes at once; `"locked"` (the default, left out) moves only its dominant axis (docs/scrolling.md, "Both ways"). |
| `zoomable` | A `scroll` that scrolls both ways zooms and pans its one child, which is laid out at `size` whatever the zoom: `{size, zoom, min, max, inset, starts, place}` ([zoom.md](zoom.md)). `zoom` is `"fit"` or a scale; another one than before is a command. `starts` is `"center"` or `"top"`; `place`, `{zoom, center}`, is where it opens instead. |
| `no_scroll_bar` | Draw no scroll bar on this `scroll`, `vlist` or `tlist`; every scrolling element draws one by default. |
| `end_strips` | This `scroll` shows its ends by strips this many points high, as a long menu does: it does not bounce or pass a scroll on, nothing is drawn under a strip at an end with more, a row brought into view stops clear of the strips, and the points hidden at each end are published as `<scroll_value>.above` and `.below`. Its `onScroll` is told only once it has moved: opening it sends nothing.  |
| `inert` | Drawn, and passed through by the pointer, the keyboard and assistive tools. |
| `tw`/`style` `fade`, `fade_s`, `fade_e`, `fade_share`, `fade_min_*`, `fade_reveal_*`, `fade_inset_*` | Not props but style properties (the `scroll-fade-*` classes): a `scroll`, `vlist` or `tlist` whose content fades toward each end along its scroll axis, its length following the scroll offset, evaluated where the offset lives each frame (`kit_core::scroll_fade`; `packages/style/README.md`, "Scroll fade"). |
| `reveal` | `"hover"`: shown only while the row around it (the nearest `group`) is hovered, or is the selected row of a list with keyboard focus; `"rest"`: the other way round. Changes opacity only: the element keeps its place and still takes presses (a sidebar row's chevron). |
| `item_width` | A `tlist`'s records stand side by side, each this many points wide, as many to a line as fit between its paddings; `estimate` is then a line's height (docs/lists.md, "Items side by side"). |
| `kept_key` | With `item_width`: the record, by its key, that keeps its height in the view when a line comes to hold another number of them, while it is in view. |
| `follow_end` | A `tlist` that follows its end (a conversation, a log): it opens at its end (unless `scroll_start` says otherwise), and while it is at its end, records added there are drawn in view in their first frame, with no glide; scrolled away from the end, it stays where it is. |
| `scroll_start` | Where a `scroll`, `vlist`, `tlist` or `multiline` `input` shows from when it is created: `"start"`, `"end"`, `{"offset": points}` from its start or `{"offset": {"x", "y"}}` both ways (a place past its end is its end), a place in a new `multiline` input's text (`{"line": {"at", "into"}}`, as `texttop` tells it: found once the text is laid out, still before the first frame is drawn), or a record's row for a `tlist` (`{"row": key}`, or `{"top": {"key": key}}` for the first in view; the `sh` op has them all). Applied before its first frame is drawn; read at creation only (later moves: the `sh` op). |
| `measure` | Publish the drawn rectangle, read with the `rect` request. |
| `source` | A `surface`'s source: the name its producer presents frames under. |
| `scroll_value`, `drag`, `bind` | Bindings evaluated on the drawing thread each frame, below. |
| `draggable` | The user drags the node: the interface thread draws it where its constraints put it, in the frame of each input, and the app places it there. `{"grab"?, "constraints"?, "drives"?}` ([drags.md](drags.md)). `grab` is `where-pressed` (the default) or `center`. `constraints` is an ordered list of `{"kind": "axis", "axis"}`, `{"kind": "step", "size", "from"?}`, `{"kind": "stops", "places", "distance"?, "measure"?}` and `{"kind": "within", "area", "padding"?}`; a size or a place is a number of points or a share of the node's room, `"25%"`. `drives` is `{"name", "at"}`. |
| `handle_of` | A primary press on this node drags the `draggable` node of this id, which may be itself. One node a handle. |
| `follows_size` | Tell the client the node's laid-out size, by the event `size`. Without it the node's size is not looked at. |
| `glyph`, `stroke`, `filled` | An `icon`'s drawing: `glyph` is `{"v": grid, "o": outline, "f"?: filled twin, "faint"?: parts not lit}` in SVG path syntax on a square grid (`v` defaults to 24); the outline is stroked `stroke` grid units wide (default 2) with round caps and joins; `filled` draws `f` instead, filled with non-zero winding, and so does an empty outline (a drawing that is only filled); `faint` is filled under either, at 30% of the color's strength. The icon's box is its style's width (or the text size); its colour is the inherited text colour. It is rasterised at device pixels from a pixel-snapped origin. |
| `shell` | A `shell_surface`'s place on the display: `{"name", "level", "edge"?, "align"?, "offset"?, "reserves"?, "keyboard"?, "pointer"?, "display"?}`. `name` is unique in the app; `level` is `background`, `belowWindows`, `aboveWindows` or `aboveAll`; `edge` is `top`, `bottom`, `left` or `right` (none: it fills the display); `align` along the edge is `stretch` (the default), `start`, `center` or `end`; `offset` is points from the edge; `reserves` keeps windows out of its size across its edge plus `offset`, as laid out; `keyboard` is `never` (the default), `onPress` or `whileShown`; `pointer` is `all` (the default) or `none` (presses go through it); `display` names a display (none: the main one). A `shell_surface` without it is a warning and is not shown; one inserted under another node is refused (`kit_core::shell`). |
| `window` | What the app says of a `window` node's window, each field left out where there is nothing to say: `{"id", "title", "loading", "closable", "minimizable", "first_size", "size", "size_content", "should_animate_resize", "content_size", "min_size", "tells_late_size", "parent", "modal", "restorable", "hidden_from_captures"}` ("Windows", below). `parent` is another program's window that it is shown over, by the handle that program gave out (`wayland:...`), and `modal` whether it holds that window while it is open; both are told before the window is first shown, and may change. A parent that is gone or refused leaves an ordinary window, with a line in the log. macOS: both left alone. |
| `image` | An `image` element's picture: `{"source": {"path": P}, {"bytes": N} or {"pixels": N}, "fit"?, "align"?}`. `fit` is `contain` (the default), `cover`, `fill` or `none`; `align` is `center` (the default), `top`, `bottom`, `left`, `right`, `topLeft`, `topRight`, `bottomLeft` or `bottomRight`. Bytes are handed over beside the batches by the native module's `putBytes(N, data)` and released by `dropBytes(N)`. Decoded pixels are handed over by `putPixels(width, height, rgba)`, which checks and copies them once and answers an object that holds them, whose `id` is N, or the kind they are refused for (`corrupt`, `tooLarge`); they live while that object, a batch on its way, an element or a record holds them (`docs/images.md`, "Decoded pixels"). Events: `load` (`width`, `height`: the picture's own size), when `ev` has 32768, and `loadfailed` (`kind`: `notFound`, `unreadable`, `unsupported`, `corrupt` or `tooLarge`; `detail`: text for a log), when `ev` has 65536. An `image` without the prop, without a size of its own in its style, or with an empty label is a warning (`kit_core::image`). |
| `claims_drag` | `x` or `y`, with the `track` bit: the press of a node inside becomes this node's once the pointer has travelled 4 points along that axis; the inner node then hears no press, and this node's `track` starts from where the button went down. A node inside that offers (`offer`) keeps its press. |
| `moves_window` | In a window opened without its title bar: pressing and dragging the node moves the window, as a title bar does; what is drawn over it and takes presses keeps them, and a double press does what the platform does on a title bar (on macOS, what System Settings says: zoom, minimize or nothing). Elsewhere it does nothing ("The window's title bar", below). |
| `floating_panel` | A panel beside the work: a press on the node does not reach what is under it, and leaves the keyboard focus where it is, also a press on a control in it that takes no focus (`focusable: false`). A field in it still takes the focus. It does not place the node, draw it above others, handle Escape or close it, and it is not modal. |
| `window_controls` | `{"start", "center"}`: in a window opened without its title bar, the window's own controls go here, the first one's start edge at `start` and their vertical center at `center`, in window points from the window's top and start edge. The backend makes the node as wide as the controls, and takes it out of the layout when the window has none over its content ("The window's title bar", below). |
| `needs_window_controls` | The node takes room only while the window has controls of its own over its content, and is out of the layout otherwise: so that where it has none (full screen, the platform's title bar) an app sees its window's title centered. The components' `WindowTitleRow` says it for the room that balances the controls; an app does not. |
| `window_radius` | In a window opened without its title bar: the window's corners are this round, in points, where the platform rounds and shades the window for the app (on Linux, our compositor). Elsewhere it does nothing ("The window's title bar", below). |
| `is_window_material` | This element's background is the material of its window or shell surface: where the platform blurs what is behind it (on Linux, our compositor), it is asked to, behind this element, and `translucent:` styles apply. Elsewhere it does nothing ("The window's material", below). |
| `window_picture` | `{"window", "front"?, "shade"?}`, in the shell surface that is the desktop's dock: our compositor draws the small picture of the minimized window with that number over this element, cut to its corners, and `front` (x, y, width, height and the radius of its corners, in points from the element's left top corner) is where what the surface draws stays in front of it. `shade` (0 to 1, 0 by default) is how strong the black over the picture is. Elsewhere it does nothing ([shell-surfaces.md](shell-surfaces.md), "A minimized window's picture"). |
| `is_window_content` | This element is the window's content, inside its bar and insets: what a batch's `content_size` is the size of. The backend measures what the window draws around it. Of one inside another, the inner counts; with none, the content is the whole window. |
| `src` | Development builds only: where the element was written, `{"at": [file, line, column] \| null, "use": [file, line, column, component] \| null}`. `at` is a host element's own JSX; `use` is the nearest component use (a Tiwi styled component, a function component). Positions are those the JSX compiler saw, after the style compiler; tools map them back to the file's lines ([canvas-control.md](canvas-control.md)). The core keeps it for the inspect interface and ignores it otherwise. |

A style's text-field parts: `caret` (the caret's colour), `ph` (the placeholder's colour) and
`sel` (the selection's colour), from the classes `caret-*`, `placeholder:text-*` and
`selection:bg-*`.

### Windows

Each `window` node at the top of the tree is a window of the app (T820;
[proposals/several-windows.md](proposals/several-windows.md)). The batch that adds one opens its window,
and the one that removes it closes it; nothing else is asked. What its `window` prop says:

| Field | What it is |
| --- | --- |
| `id` | The app's own name for it, the same after a restart; none in an app with one window. The same `id` is the same window: a node that takes another's place in one batch, with its `id`, is drawn in the window that is there. Of two at once with one `id`, or with none, the second is not drawn, and the log says so. |
| `title` | What a person reads and a screen reader says, in the person's language. None: the app's name. |
| `loading` | It shows its loading state: its first showing waits a little more for its content ([proposals/first-content.md](proposals/first-content.md)). |
| `closable`, `minimizable` | What the person may do with it; both true when left out (T858). A backend refuses the close itself, without an event, and gives the app no say while it does not answer. |
| `first_size` | `[width, height]` in points: the size it is first shown at (T565). Over `content_size`. |
| `size` | `[width, height]` in points. The window opens at this size and takes it again whenever the value changes. |
| `size_content` | A width in points for a window that takes its height from its `WindowFit` and what surrounds it. |
| `should_animate_resize` | Changes of `size` or of the size given by `size_content` while open follow the standard resize motion. False by default. The first size and changes under reduced motion take effect at once. |
| `restorable` | Whether the desktop may put it back where it was when it is opened again, by its `id` (T426); true when left out. False at a start with a size of its own (`--size`) too. |
| `hidden_from_captures` | It stays out of captures as a whole (T1139; [proposals/hidden-from-captures.md](proposals/hidden-from-captures.md)); false when left out. On our desktop only, which also hears of each password field's place from the backend by itself. |
| `content_size` | `{"width", "height", "is_proportional"?}` in points: the size its content is first shown at ([proposals/window-content-size.md](proposals/window-content-size.md)). |
| `min_size` | `[width, height]` in points: the smallest it may be made, whoever resizes it (T439); smaller than a new one, it grows to it. None: the one the app declares, or the framework's. |
| `tells_late_size` | In development: a `content_size` that comes after it is shown is said in the log, and so is one used while the window's layout was still changing. |

Of the two first sizes, what counts is what the node says when its window is shown.

- **A window made before the script runs.** At an ordinary start the app has one already, not on the screen.
  The first node takes it. An app with no node for a window has that one, which draws all that is at the
  top; `{"op":"window"}` opens and closes it in an app that runs without a window.
- **What is at the top in no window** is drawn with the first one's node.
- **What an event is about.** Events that no node is named by (`key`, `navigate`, `menuitem`, `displayscale`,
  `windowresized`, `windowclosed`) carry `root`, the number of the window's node, once it has one.
  `windowshown` and `windowfocus` are said of a node alone: one that takes over an open window hears both
  for itself.
- **A node that makes way for another.** When a batch removes one and adds another with an `id` of its own, the
  first one's window stays as it was until the other has its first frame on the screen, 500 ms at most; when
  the other goes before that, for the one in its place, or no longer. The interface has nothing more to do
  with it: what is told of it names a node that is gone, and is dropped.
- **An app that takes every node away.** One that runs without a window has none then. In any other the
  window used last stays, empty, and draws the next node; the app ends when the person closes it.
- **Frames.** A batch draws a frame in the windows it changed, and in no other.

## The window's title bar

A window opens with the platform's title bar unless the app asks for it hidden, where the window
is opened: `"titleBar": "hidden"` in the `kit` section of its package.json (T561), or, for
development, `kit-react start --title-bar hidden`, `launch({ titleBar })` or `KIT_TITLE_BAR=hidden`
(`kit_core::backend::WindowSpec::title_bar`). It is asked for there, and
not from the app's tree, because the window exists before the app's script has run, and some
platforms choose a window's frame only when they create it. The app then draws its own bar at
the top of its content, marks what moves the window (`moves_window`), and says where the
window's own controls go (`window_controls`), and says how round the window's corners are
(`window_radius`); the components do all four in a frame that is the app's own window (WindowFrame's `isAppWindow`, `packages/components/src/windowFrame.tsx`).

- **macOS:** the content fills the window under a transparent title bar with no title. The
  window's three buttons are the system's, at the system's size and spacing (on macOS 27 each a
  frame 14 points wide and 16 tall round a light of about 12, on a 20-point pitch: 54 points
  from the first's start to the last's end), placed with their centers on `center` and the close
  button's start edge at `start`; they stay there across a move and a resize. Only `moves_window`
  nodes move the window; a double press there does what System Settings says. In full screen the system takes
  the buttons away with the title bar: the `window_controls` node leaves the layout, so the bar
  starts where it would with none.
- **Linux, on our compositor** (one that offers its window shape protocol,
  `desktop/compositor/protocols/rouge-window-shape-v1.xml`): the window opens with no frame of the
  compositor's, and the backend tells the compositor the window's shape, which the compositor
  keeps also when the app does not answer. Its corners are `window_radius` round, with the
  compositor's shadow and the dark line just outside the edge that is part of it; the backend draws
  the light line just inside the edge, over the content, while the window does not fill the screen
  (T622). The compositor says, just before it asks a window to close for a quit or the session's end, that it does
  (`closes_for_quit`, T3032; `windowclosed`'s `isQuit`); a window that keeps the compositor's frame has a
  shape object too, to hear it. The backend says whether the window is drawn light or dark, and the shadow, its line and
  the buttons follow (T812). It says when the window is drawn busy, and the compositor then does not
  darken it once more (T662; [threads.md](threads.md), "The compositor's ping"). The compositor's own three buttons go where `window_controls` asks
  (their start edge and center line; their size is the compositor's, and the `window_controls` node
  is as wide as the design's lights, 52 points), and a press in the `moves_window` nodes, less what is
  drawn over them and takes presses, less the `window_controls` node and the overlays, is the
  compositor's: it moves the window at once, with no round trip to the app, and a double press zooms. The
  backend declares again what changed (a resize, a change of layout, light to dark) just before it
  hands a frame over, so that the frame and its shape are shown together.

  "Drawn over" is the tree's order, wherever the node is in it: a node is drawn over its ancestors
  and over what comes before it. So a button in a row pulled up over the bar, or in a page scrolled
  into the bar, keeps its press, while a page that scrolls behind a bar drawn after it is covered
  by the bar, which moves the window. What takes presses: a node that listens for one (a press, a
  secondary press, a drag, a track, typing), a field, a web view or terminal, selectable text, a
  text with a link, a `floating_panel`, what takes the focus. Each is cut by the scroll areas and
  clipping boxes around it, and a scroll area over a mover also keeps its scroll bar's strip. A maximized or fullscreen window keeps its
  declaration; the compositor decides what applies (no radius when maximized, nothing in full
  screen). A window that keeps the compositor's frame says there only that it is drawn dark (T828),
  that a button does nothing, or that it is drawn busy, each from the first time it is so. Before
  the window opens, the backend asks the compositor in a connection of its own whether it offers the
  protocol, and closes it; a compositor that does not answer within 300 ms is taken as one without
  it, and the app says so in one line.
- **Linux elsewhere, and other platforms for now:** nothing changes. The window keeps its frame,
  nothing moves it from the content, and the `window_controls` node takes no room. A node with
  `needs_window_controls` takes room exactly while the controls do, on every platform.

#### The window's material

An element marked `is_window_material` has the window's material as its background (T530; the
look is D226's). Where the platform draws a blur of what is behind the window, the backend asks
for it behind the marked elements and sets the window's `translucent` state, which the
`translucent:` variant reads (at the rank of `dark:` and `inactive:`); elsewhere the state stays
off. So a style paints the opaque form by default and the translucent tint only where the blur
is: the frame's chrome is `bg-chrome translucent:bg-material`.

- **Linux, on our compositor** (a window opened for its shape, above, whose compositor also
  offers `desktop/compositor/protocols/rouge-material-v1.xml`): the backend tells the compositor
  the marked elements' rectangles (at most 16, whole points), and reads its answer, whether it
  draws the blur (it does not when the desktop turned it off). The blur's size and strength are
  the compositor's own; nothing of what is behind comes back to the app.
  - The rectangles go with the frame that draws the elements there, from the window's first. An
    element that moves on a curve is the exception: it is told as drawn, one frame late.
  - A known limit, left as it is (T815): while such an element moves beside an opaque one, a line one
    pixel wide at its edge can let up to a third of what is behind the window through. Between two
    pixels both edges are smoothed, and the two together do not cover the whole pixel. At rest, on
    whole pixels, there is none. A window's whole frame has nothing beside it, so `WindowFrame` never
    shows it.
  - The background the backend paints behind every window's content is painted beside the marked
    elements only while the window is translucent: under them it would hide the blur.
  - **The compositor paints the marked elements' background** (T815; version 2 of its protocol):
    the backend tells it the background the element resolves to, in the translucent form and in the
    opaque one, and leaves it unpainted. The compositor puts it over the blur, tinted by the
    wallpaper's color (D238). No app is told that color, nor when it changes. Nor is it told of a frame
    that has no room for its blur (32 are drawn at most): the compositor then puts one even color under
    the translucent form, near the blur's own, so that the desktop never shows through it sharp.
    - So a picture an app makes of its own window (`snapshot`) does not have that background in it.
      A check that judges the chrome's color reads the compositor's picture of the screen.
    - What the element resolves to is unchanged: `node` gives its `fill` as ever.
    - The element paints its background itself, untinted, where the compositor could not paint the
      same: when it is not one plain color (a gradient, an opacity, another color under the pointer
      or pressed), when it has an entrance, an exit or a curve of its own, when it lies between
      whole points, when two marked elements have two backgrounds, and in each frame in which it
      moves on a curve that it follows.
- **In a shell surface, on our compositor** (T1068; [shell-surfaces.md](shell-surfaces.md), "The
  material"): the same, but for this.
  - Each rectangle is told with the element's own corner radius, as no window's outline cuts it. Where
    the compositor does not draw such corners, nothing is asked and `translucent:` does not apply.
  - **An element with an entrance or an exit** (T2491; version 3 of the protocol): the whole surface is
    told once, with the opacity of the element's background, and the compositor shows the blur at each
    pixel as far as the surface is painted there. So the blur fades, grows and leaves with the element,
    in the same frame, whatever its corners. All marked elements of that surface paint their own
    background then, without the wallpaper's tint.
  - The state is the surface's own: of two surfaces of a program, one may have the material and the
    other not.
  - Nothing is declared opaque, and the backend paints no background of its own behind the elements.
- **Elsewhere, for now:** nothing is asked, `translucent:` never applies, and the element paints its
  background.

The Rust interface (designed, specs/13-app-framework.md, section 5) takes the same names: the
window spec's `title_bar` and the element builders `.moves_window()` and
`.window_controls(start, center)`; likewise `.ignores_autofocus()` for a node's `ignores_autofocus`, and
`.initial_selection(start..end)` for an input's `initial_selection`, whose range is in bytes there:
the unit in which a Rust `str` is indexed and `str::rfind` answers.

### Style objects

The shape `@rouge-kit/style` emits, decoded by `crates/core/src/style.rs` (the field list there
is the reference; any other key is dropped, and in development an inline `style` that holds one is
named in the log). Lengths are in points; `"full"`, `"fit"` and percentages such as `"50%"` are
accepted for widths and heights. Colours are `"#rrggbbaa"` (or `#rgb`, `#rrggbb`), or
`{"l": light, "d": dark}` for a colour that follows the appearance. With `"a"` beside the two, the
name of a color made from the accent (`accent`, `accent-active`, `on-accent`, `accent-ink`,
`on-accent-ink`, `accent-tint`, `focus-ring`, `selection`; [design/accent.md](../design/accent.md)),
it follows the accent the person chose, and the two are our own. Nested style objects apply
conditionally and are resolved by the core: `dark`, in the dark appearance (the window's, or the
one the nearest node with an `appearance` names); `inactive`, while the window is not the
active one (the backend follows the platform's window activation) or inside a node marked
`inactive`; the breakpoints `sm` (640), `md` (768),
`lg` (1024), `xl` (1280), `xxl` (1536) by window width; `disabled`. The states `hover`, `press`
and `focus` are painted by the backend without a rebuild, and may change only colours,
opacity, scale, offsets, the ring and the shadow (`STATE_PROPS` in `packages/style/src/resolve.mjs`).
Values the core does not know fall back to a documented default (a bad colour draws magenta,
so it is seen).

**Transforms.** `scale` (uniform), `rot` (degrees about the axis facing the viewer) and `off`
(`[x, y]` points) come from the classes (`scale-*`, `rotate-*`, `translate-*`). Six more are
inline style properties for now, named as CSS names them (T146): `rotateX` and `rotateY`
(degrees, with perspective; CSS's signs: a positive `rotateX` tips the top edge away from the
viewer, a positive `rotateY` the end edge), `perspective` (the viewing distance in points,
default 1000, with the vanishing point on the origin; smaller foreshortens more), `scaleX` and
`scaleY` (a scale along one axis, multiplied with `scale`), and `transformOrigin` (the point
`scale`, `scaleX`, `scaleY`, `rot`, `rotateX` and `rotateY` turn about: CSS's keywords `top`,
`bottom`, `center`, `start`, `end`, `left`, `right` and percentages, one or two of them, as
`"top"` or `"50% 100%"`; anything else is the centre; `start` and `end` are the left and right
edges until right-to-left layout is mapped). In an animated batch `scale`, `rot`, `off`,
`rotateX` and `rotateY` move on the element's curve like its other changes; `scaleX`, `scaleY`,
`perspective` and `transformOrigin` land at once. An element turned about X or Y, or scaled along
one axis, is drawn into a layer of its own and composited as a projected quad (hit testing follows
the projection). The GPU painter draws them (checked on macOS, 2026-12-18). One gap, T156: the
software painter (Linux without a GPU, and so the workflow's pictures and checks) takes `rotateX`,
`rotateY`, `rot`, `scaleX` and `scaleY` into the element's bounds but does not draw them; uniform
`scale`, `off` and `opacity` it draws. Frame costs and the measurements are in
`docs/proposals/window-animations.md`, section 7.

**An arc.** `arc`, an inline style property of an `icon`: it draws that share (0 to 1) of a ring
in place of its glyph, from twelve o'clock, clockwise, the ring of radius 9 in the glyphs' 24 unit
grid and its line the icon's `stroke` wide (the spinner, T1925). A share above none is at least a
dot. In a later batch the arc travels to a new share at one speed for the element's `motion`
duration, and lands at once without one. An icon that was on a `turn` loop and gets an `arc` goes
over to it from where the loop has it, turning on to twelve as it takes its length. With an `arc`
and a `turn` loop together the arc goes around, and turns on to twelve when the loop goes. With
reduced motion it fades in place while it has the loop, and every share lands at once.

### Bindings on the drawing thread

- `scroll_value: "feed"` on a `scroll` publishes its vertical offset as the value `feed`.
- `drag: {"axis": "x"|"y"|"both", "value": "card", "spring": [d, b]}` makes the node follow the
  pointer while pressed and spring back on release; its offset is published as `card`.
- `bind: [{"p": "opacity"|"scale"|"rotate"|"blur"|"x"|"y"|"w"|"h", "src": "feed", "i": [a, b], "o": [c, d], "extend": false}]`
  maps a value through a linear interpolation onto a property, every frame. `rotate` is in
  degrees; `x`, `y` and `blur` in points. `w` and `h` are the node's width and height in
  points, laid out again in the frame and not smoothed (a slider's fill beside its dragged
  knob, [drags.md](drags.md)). Without `extend` the output is clamped to `o`. A binding made
  after its value was set starts at that value: the node is drawn there from its first frame,
  not at its place and moved on the next change.
- A `scene` with a `shape` (the id of another node) may move that node: the `liquid` scene
  publishes, as the value named by its `shape`, the offset of its pill (that node) from where it
  is laid out, in points, from the frame the scene node is first built and every frame while it
  moves; the node follows it with a `y` binding to that name ([scenes.md](scenes.md), `liquid`).
  Where scenes are not drawn nothing is published, and the node stays where it is laid out.
- `["sv", name, value]` sets a value from the client (above, "Operations").

No event reaches the client and no rebuild runs while these move.

## Switched off

A node that is `disabled` takes no input, and cannot get the keyboard's focus by Tab, a press or an
op. A node that is switched off while it has the focus (a field or a button of a form that is being
sent) keeps it, so that what the person still types goes nowhere else:

- every key ends there, unheard: letters, Space, Return (the window's default action included),
  Backspace, Delete, the arrows. No `keys` of a node around it and no `key` event hears them;
- a field's text stays as it is: no paste, cut or undo by their keys, nothing from an input method,
  and no `ed` op, one sent in the batch that switches it off included;
- Escape, Tab, Shift+Tab and keys with Command or Control work as if the window had the keyboard, so
  a dialog can be cancelled while something is sent, and Tab goes on from the node's place;
- it looks and is told as disabled: no focus ring, caret, hover or press look; a press, the
  pointer's or a screen reader's, does nothing;
- enabled again it has the focus, with its caret and selection;
- once the focus has left it (Tab, a press elsewhere, an op that moves it, a dialog that opens), it is
  disabled as any other node. So does an op that moves the focus in the same batch.

This holds too for a node with the focus inside a node that is switched off. A node that leaves the
tree loses the focus as any other does, and what takes its place, whatever its `testID`, has not had
it: switched off, it does not keep it.

## Inputs

An `input` is abstract in the protocol: the client sees its text, never a composition. The native
side owns the text's editing, its caret and its selection, so typing never waits for the client: a
client that listens is told where the caret is (`selection`), can ask (the `caret` request),
gives a place for the field to start from (`initial_selection`, `scroll_start`), and can put a
text at the caret (`it`), no more. Each user
edit bumps the field's sequence number and sends `input` with the text and the number. The
client answers with `v` carrying the number it has seen (`ack`). The core drops an answer older
than the field's latest edit, and an answer equal to the field's text (an echo), so a slow
client never undoes typing; an answer to the latest edit that differs (the client rejected or
reformatted the edit) replaces the text.

### Passwords

An `input` with `password` asks for a password that the client never has (D248,
[proposals/password-field.md](proposals/password-field.md)). Its text is in the native side's editor alone.

- It sends no `input` and no `selection`, and its `submit` has an empty `v`. `password` says what the
  client may know, when it changes.
- Of the keys pressed in it, `keydown` and `key` tell Enter, Escape, Tab and those with Command or
  Control, wherever in the tree a node's `keys` ask for more. The others end in the field, or are told
  to nobody.
- `disabled` while it has the focus, it keeps the focus as any element does ([Switched off](#switched-off)).
- It takes 1,024 bytes. A letter or a paste that does not fit goes in not at all.
- It keeps the first `password` it is given, for good: another one, or none, is a warning and changes
  nothing. Of two inputs with the same `key`, a mistake of the client's, the newer one is repeated.
- It is emptied by `cp`, when it leaves the tree, and after five minutes without a key in it, the machine's
  sleep included. What repeats it is told of before the `password` event that says so.
- From before the first letter is in until the last is wiped, the process's own limit for a core dump is
  zero.
- The inspect tree says `empty` or `filled` among its states, and nothing else of it.
- It goes out in one way: `callWithPasswords(method, others, fields)`, one of the native module's functions, sends one
  of the calls that `crates/core/src/password_calls.rs` lists. `fields` has a list for each password: its input, by
  `id` and `key`, and after it every input that has to hold the same (what it repeats, and all that repeat that).
  These have to be the very ones that the tree has. `others` is a JSON object with the rest. The answer is the open
  connection, or why nothing was sent. It is sent once, with what the inputs hold then: all of a list have to hold
  the same, one that repeats another needs that one there, and a new password needs a second one in any case. On
  Linux the keys pressed after the event that it answers wait for it.

## Events

JSON strings passed to `onEvent`, with `t` naming the event.

| Event | Fields |
| --- | --- |
| `press` | `id`; `shift`, `cmd`, `alt`, each present (true) only when held for a press by the pointer: Shift-click extends a list's selection, `cmd` (Command on macOS, Control elsewhere) toggles a row; `count`, present only above 1: the press's place in a run of quick presses by the pointer (2 for the second press of a double press, which opens a list's row), counted against the platform's double-press interval; `early` ("An input that came too early"); `began`, when the pointer or the key that made the press went down, in ms since 1970 as the program read it (absent for a press that no device made), and `repeat` for a held key that came again; `arrow`, for a press that an arrow key, Home or End made in a group whose choice follows the focus. `keydown` has `began` there too |
| `dpress` | `id`, `early` |
| `longpress` | `id`, and `shift`, `cmd`, `alt`, `early` as for `press`: the pointer held still on the node for half a second, sent while it is still down. No `press` follows when it lifts. A scroll under it, or a move off the node, sends neither. Never from a key or assistive technology |
| `action` | `id`, `n`, `early`: assistive technology asked for the node's action at place `n` of its `actions` |
| `input`, `submit` | `id`, `v` (text), `seq`; `submit` has `early` too |
| `password` | `id`, `empty`, `same`: whether a password field holds nothing, and whether it holds the same as the one it repeats (never while empty). Sent when either changes. `expired`, present (true) only when it was emptied because nobody had touched it for five minutes |
| `focus` | `id`, `on`, `keyboard`: true when the focus came by the keyboard, the one a ring is drawn for; left out otherwise |
| `hover` | `id`, `on` |
| `focuswithin` | `id`, `on`: the focus entered the node or a descendant (true), or left the subtree (false): it moved elsewhere in the window, or the focused descendant was removed; a move between two descendants sends nothing, nor does the window losing the keyboard (the focus stays where it is in the window, as for `focus`). With the focuswithin bit only; the node does not become focusable |
| `scroll` | `id`, `x`, `y` (with the scroll bit only); a `multiline` input's too, as its text scrolls |
| `selection` | `id`, `start`, `end`: an input's caret moved (`start` equal to `end`) or its selection changed, however it did: typing, a key, a press, undo, a text the client gave. In the units of `initial_selection`, the ends in order. At most once a frame, after the `input` of the same edit; not as the input appears, and never for a `secure` one (with the selection bit only) |
| `texttop` | `id`, `top` (`{"at", "into"}`, absent where the input is not scrolled): what is at the top of a `multiline` input's text changed, as it scrolled or was laid out anew. `at` is the offset, in the units of `initial_selection`, of the line at the top edge, `into` how much of that line's height is above the edge (negative: room above it). At most once a frame, not for the input's first frame, never for a `secure` one (with the texttop bit only) |
| `edits` | `id`, `can`: the input with the focus, or the web page (a `surface` that takes edits, which is told with all six: what it can do is in its own process), and the edits it can do now, by the names of `ed`, sent when either changes; `id` is absent when no input has the focus, and `can` when it can do none. A menu that opens over the input takes the focus and leaves this as it is. `root`, in an app of shell surfaces: the element of the one it is about. Sent to every client, asked for or not (`addFieldListener`; T1094) |
| `keydown` | `id`, `key`, `shift`, `cmd`, `alt`, `ctrl`, `early`, `repeat` (held, and come again by itself): a key named in the node's `keys` |
| `range` | `id`, `first`, `last` (exclusive): the rows a `vlist` or a `tlist` shows; for a `vlist` the client renders children with `index` props for them, for a `tlist` it is for the app alone (a table's `onRowsInView`). Worked out from the rows' estimate, without a padding above the rows. Sent when they change, never again for the same rows; `first <= last <= count`, at the end the last rows a viewport holds, and empty only for an empty list (T471). A `tlist` with `item_width` tells its records in view and `columns`, how many stand in a line, also when only that changes |
| `rows` | `id`, `first`, `last` (exclusive), `req`: a frame is waiting for these rows of a `vlist`; the client renders them ahead of other work and marks the batch that brings them `answers: req` ([lists.md](lists.md)) |
| `row` | `id`, `key`, `action`, and `shift`, `cmd`, `alt`, `count`, `early` as for `press`: the handler numbered `action` in a `tlist`'s template (of a press, a held press or a named action) fired for the record `key` |
| `key` | `key`, `shift`, `cmd`, `alt`, `ctrl`, `repeat`, `early`: a key no focused element used (a window-level shortcut); `key` is the character typed (lower case with a command modifier held) or a named key, as for `keydown`. `root`: the node of the shell surface, or of the window, that has the keyboard; absent when the window has none. `popup` (else left out): the popup's node, for a Return that nothing took in a popup's surface where it has no default button: it is for the element inside that node that has the keyboard, never one behind it, nor the window's shortcuts |
| `navigate` | `to` (`back` or `forward`): the mouse's back or forward button went down in the window (its release sends nothing). `root`: that window's node, absent when it has none. Not sent while another button's press is held, nor with a menu or a popover open; from a dialog it is. On macOS the system's own swipe between pages, where the person has turned it on for three fingers, comes as the button and so sends it too. The React client's `addNavigateListener`, which `CommandWindow` gives to the Back and Forward commands ([commands.md](commands.md)) |
| `menuitem` | `number`: an item of the window's menu bar is run from outside the app, the one that the window's last `cm` gave this number. `root`: that window's node, absent when it has none. The app runs it as its key would, or nothing where it is gone or cannot run now. The React client's `addMenuItemListener`, which `CommandWindow` hears ([commands.md](commands.md)) |
| `zoom` | `id`, `scale` (multiplies the zoom; above 1 zooms in), `x`, `y` (in the node's points), `phase` (`begin`, `change`, `end`; a wheel step is a lone `change`), `wheel` (from Control with the wheel, not a pinch); with the zoom bit only |
| `zoomed` | `id`, `zoom`, `scale`, `visible` (`[x, y, w, h]`), `center` (`[x, y]`), the last two in the content's own points: a `zoomable` view is at rest (`onZoomSettled`). Once after the first layout, once at the end of each command and gesture, and after a new layout that shows something else |
| `dismiss` | `id`: an overlay should close (Escape, or for a modal one with `outside` a press outside it); with the dismiss bit only |
| `load` | `id`, `width`, `height`: an `image` element's picture is on screen, its own size in pixels; with the load bit only |
| `loadfailed` | `id`, `kind`, `detail`: an `image` element's picture cannot be drawn, the kind to branch on (`notFound`, `unreadable`, `unsupported`, `corrupt`, `tooLarge`) and text for a log; with the loadfailed bit only |
| `drag_over` | `id`, `is_over`: a drag from outside the window that the node takes came over it, or left it (moved away, dropped, Escape, ended elsewhere); with the drop and dragover bits |
| `offer_start` | `id` (the node, or the list), `drag` (its number), `files` and `text`: a drag of an `offer` began, with what it carries; with the offerdrag bit |
| `offer_end` | `id`, `drag`, `is_dropped`: that drag ended, taken by a receiver or canceled |
| `drop` | `id`, `files` (paths, as `launch` gives them) or `text`: something the node takes was let go over it; with the drop bit only |
| `context` | `id`, `x`, `y` (window points): a secondary press on the node; with the context bit only |
| `adjust` | `id` and one of `step` (a number of steps: the arrow keys 1, the Page keys 10, up toward the end of the reading direction; assistive technology's increment and decrement 1), `limit` (`min` or `max`: Home and End) or `value` (set by assistive technology). The node is focusable and a slider unless it has another role; the client moves, snaps and clamps its value. With the adjust bit only |
| `pointer` | `id`, `x`, `y` (window points): the pointer moved over the node; with the pointer bit only |
| `altkey` | `id`, `held`: Option (Alt) goes down or up while the node has the focus; with the `ALT_KEY` bit (2097152) only |
| `swipe` | `id`, `phase` (`down`, `move`, `up`), `dx` (the fingers' travel since the stroke began, in window points, rightward), `w` (the node's width): two fingers swiped sideways along the node (docs/scrolling.md, "A swipe along a control"); with the swipe bit only |
| `track` | `id`, `phase` (`down`, `move`, `up`), `x`, `y` (the node's own points from its start edge, left or right by the reading direction, and its top), `w`, `h` (its size), `dx`, `dy` (the pointer's travel since the press in window points, toward the end edge for `dx`, whatever the node does meanwhile: a node that moves under its own drag places itself at its place at the press plus the travel), `shift`, `cmd` (the modifiers held at this input, sent only when held), `early` (on `up` alone), `canceled` (on `up`: the gesture was taken away, put back what it moved), `input` (the window's number for this pointer input, named back by the batch the app makes after handling it: "Drag delay"): a primary press on the node followed until release; with the track bit only |
| `windowresized` | `width`, `height`, in points: the person resized the window by an edge or a corner, and has let go. Sent once a drag, and only when the size changed; never for a size the app, the framework or the display server chose, nor for a window that is maximized, tiled or full screen. `root`: the window's node, absent when it has none. `<Window onResizeEnd>` |
| `windowshown` | `root`, `ms`, `shown`: the first frame with the content of a window's node is on the screen, since `ms` on the wall clock. Once for each node, however long its window was held for its content; its loading state counts. `shown`: `display`, the time is the display's own; `sent`, the display gives none, and `ms` is when this was said. A frame that never reached the screen is not told: the next one is (but on a Mac whose display gives no times, where the two cannot be told apart: `sent`) |
| `windowfocus` | `root`, `on`, `ms`: the window of the node, or the shell surface that the node is, has the keyboard (`on`), or has it no more, since `ms` on the wall clock. It comes in order with what was typed. A menu of the window's own that takes the keyboard changes nothing. A node hears nothing until its window has it, and at once when it takes over a window that does |
| `commandkey` | No fields. The person's key for shortcuts changed (D257): the module's `isCommandLogo` has another answer, and what shows a shortcut is drawn again. Not among the events the app answers for |
| `accent` | No fields. The person chose another accent: the module's `accent` has another answer, and what an app draws in it in code is drawn again; the colors of classes follow by themselves. Not among the events the app answers for. The React client's `useAccent` |
| `displayscale` | `scale`: the pixels a point of the display the window is on, 1.5 included, sent when it changes. An app takes it to be 1 until told: one that connects when it is known already is told at once, unless it is 1. `root`: the node of the window or the shell surface it is about, absent for a window that has none; each node is told its first, 1 too. A scale in 120ths, as displays give theirs, is the nearest double to it (4/3, not 1.3333334). No zoom of the app's counts, and an off-screen picture sends none. Not among the events the app answers for ("Busy state"). The React client's `useDisplayScale` |
| `motionreduced` | `on`: whether the person has Reduce Motion on, sent when it changes, and as the app connects when it is known already and on. An app takes it to be off until told. Not among the events the app answers for ("Busy state"). The React client's `useIsMotionReduced` |
| `size` | `id`, `w`, `h`: the laid-out size in points, borders included, of a node with `follows_size`: after its first layout, then when it changes, at most once a frame. Not where a motion is on its way there, and not sent for a move, a scroll or another scale of the display that leaves the points alone. Hiding the node sends nothing: a size of 0 by 0 is never sent. A window that waits for its content while `loading` is laid out for it before its first frame, after each batch that changes something; of the sizes tried while the window takes its content's, only the last is sent. An `image` or a `shell_surface` tells a change of more than half a point, any other node every change |
| `drag` | `id` (the `draggable` node, not its handle), `phase` (`down`, `move`, `up`), `placed` (`[x, y]`, the place its constraints gave, from its parent's start edge and top; when canceled, its place at the press), `room` (`[x, y]`, its parent's size less its own), `canceled`, `input` (as `track`'s). Sent for every input that drags a `draggable` node. A handle that listens for `track` too gets that event after, with the same `input` |
| `focusedfirst` | `ask`, `found`: the answer to the op `ff` numbered `ask`, whether the node held something that can take the focus |
| `focusplace` | `ask`, `rect`, `visible`: the answer to the op `fp` numbered `ask`, `[x, y, width, height]` in window points of what has the focus: all of it, and what the areas it scrolls in leave in view (no height or no width: out of view). Both absent when nothing in the node has the focus |
| `presented` | `seq`, `ms` (wall clock, milliseconds since the epoch): the batch that asked is on the screen. Every shell surface it changed shows it, or in an app the first of the windows it changed (one that is wholly covered is given no frames); with none shown, the first that is |
| `presentedin` | `ask`, `shown`: the answer to the op `pi` numbered `ask`. `shown`: a frame of that window with the batch is on the screen; one that the screen dropped does not count. Not `shown`: the window went before it had one, or the node is gone. A window that is hidden or wholly covered is given no frames, so it answers once it is seen |
| `handed` | `ask`, `handed`: the answer to the op `hd` numbered `ask`. `handed`: each shell surface that is shown has committed its picture with the batch, whether or not the display server shows it. Not `handed`: one went, or could not, before it had, or none is shown. A surface that still waits for the display server's word to draw again can be a no too, which is why the client asks again |
| `error` | `message` |
| `ping` | `seq`: answer with `pong(seq)` on reaching it. Worker model only, and only while events wait for the app (docs/threads.md, "Busy state") |
| `closed` | |
| `windowclosed` | The person closed a window, and the process goes on, with no `closing`: another is open, or the app runs without one (`kit.runsWithoutWindow`; docs/app-structure.md). The window is gone, and its node, which the app takes away now, is given no other. `root`: that node, absent for a window that has none. Not sent for the last window of any other app, which ends it. While the app has work under way (T858) it comes with `hold: "asked"` and the window is still there: the app answers with the batch that takes the node away, and one that puts another in its place has that drawn in the same window (for a window with no node it answers with `{"op":"window"}`). Without an answer in 500 ms the window goes, and `hold: "over"` says so. `isQuit: true`: it closes because the app was asked to quit, or the session is ending, not by the person's close of this window (T3032); left out otherwise |
| `quitrequest` | The person asked the app to quit while it has work under way (`{"op":"unfinished"}`): the app goes on, and ends when it asks (`{"op":"quit"}`). Again for each Quit |
| `system-menu-closed` | `id`, `value`, `early`: the menu shown by the system that was asked for as `id` is gone, with the chosen item's value, or `null` when nothing was chosen; once for each ("A menu shown by the system") |
| `launch` | A launch reached the app (docs/app-structure.md, "Launches"): its start's own, or one handed to it on the session bus, checked first by `kit_core::launch`. `kind` is `activate`; `restore` with `windows`, the `id`s of the windows to bring back after a restart, front to back (the framework's own, never from a caller; T426); `open` with `paths`, absolute and as given: each a string, or `{"bytes":"2f61ff"}`, its bytes in hexadecimal, when it is not UTF-8 (T663), which the React client makes a `Buffer`, and with `isInNewWindow`, `true`, when the caller asks for a new window (T2760); `link` with `uri`, one link of a scheme the app declares, as it came (T646); or `action` with `name` and, for an action that takes one, `input`. The React client gives it to `onLaunch`, holding those that come before the first handler. With `ask`, a number (every one but `activate`), the client says which window comes forward for it (`{"op":"launched"}`); after 500 ms without an answer the one used last does (T820). For `restore` the answer says that the windows are drawn, and none comes forward; after 3 s without it the launches that wait go on |
| `activationtoken` | `req` and `environment`, the variables that the started program is given, by name (none where the desktop gives no token): the answer to the request of the same number (`{"op":"activationToken"}`). A secret for a few seconds: never written to a log |
| `heldwindows` | `req`, and `windows`, the `id`s of the app's windows that the desktop may still ask it to bring back: the answer to the request of the same number (`{"op":"heldWindows"}`). Without `windows` nobody knows, which is never the same as none (T1771) |
| `cuttext` | `req`, and `text` (the whole of it) and `rect` (`[x, y, w, h]` in window points) unless no text is drawn cut there: the answer to the request of the same number (`{"op":"cutText"}`) |
| `copied` | `req` and `taken`, whether the clipboard took the text: the answer to the request of the same number (`{"op":"copy"}`) |
| `clipboardread` | `req`, `files` and `text`: the answer to the request of the same number (`{"op":"readClipboard"}`). `files` are the local files on the clipboard, absolute paths in their order, empty when there are none; `text` is left out when there is none. With `error`, `files` is empty and `text` is left out, and it says why in one word: `tooLarge` (more than 1 MiB of names, each file counted 16 bytes more than its name, or of text), `unreadableName` (a file's name is not UTF-8), `noAnswer` (the app that copied did not give what it offered in time, or what is copied changed twice while it was read). All of an answer is of one copy: one that changes meanwhile is read anew. Files that were read are given without a text that did not come or is too long: an error is only where nothing is |
| `clipboard` | `hasFiles` and `hasText`: what kinds the clipboard offers, for an app that watches it (`{"op":"watchClipboard"}`): at once, and when they may have changed. Nothing of the content is read |
| `closing` | `reason` (`closed`, `quit`, `ended`): the process is about to end; answer with `closingDone()` when the app's handlers have settled, or it ends at the bound (200 ms; docs/app-structure.md, "When the process ends") |

### An input that came too early

A press or a key can be meant for what was there a moment before: a dialog opens over the window the person is
typing in. `early` says so of each input that can confirm something (T949; `signals.rs`). The input does all
it did; `mayConfirm()` of the React client answers by it. It is absent for an input that did not come too
early, and in a window that has no node. In a shell surface "window" below is the surface; it is judged
whatever its keyboard, and the client answers no in one that never takes the keyboard.

| `early` | The input began |
| --- | --- |
| `shown` | less than 500 ms after the first frame with the content of the window's node was on the screen, or before |
| `focus` | less than 500 ms after the window got the keyboard |
| `pointer` | as a press in a window without the keyboard, less than 500 ms after the pointer came into it |
| `repeat` | as a held key's repeat |

- A press begins as the button goes down, a double press with its first, and one that follows quickly on
  another with that one. A key begins as it goes down, and assistive technology's press as it arrives.
- **Without the keyboard.** Our compositor sends a first click to the app, and gives the window the keyboard
  after it. A desktop that does it the other way round gives nothing to tell that click by, and it is `focus`.
  So is a click that is let go before the app has answered the input before it: the keyboard is there by then.
- The times are the renderer's: on Linux when the window read the input, on macOS when it was made.

### Merged events

While the app is behind, the React client merges the events where only the latest value counts
before its handlers see them (T119): a drag's moves (`track` and `drag` with phase `move`, and a `swipe`'s), `pointer`,
`scroll` and `size`, each per node. An event of these is held until the JavaScript event loop's next turn;
one of the same kind and node that arrives meanwhile replaces it, in its place. Any other event
for a handler delivers what is held first (a `ping` delivers nothing early: one that comes
while an event is held is answered after it, once what its handler set is committed, T2448), so a press, a release and a cancel (`track` `down` and `up`) are
never merged or reordered, and the last move before a release is delivered before it. An app
that keeps up sees every event, one turn later. Not merged:

- `key`, `keydown`, `navigate`, `menuitem`, `input`, `password`, `submit`, `press`, `dpress`, `longpress`, `action`, `row`, `context`, `dismiss`, `focus`:
  each one matters.
- `adjust`: steps, which would have to be added up, mixed with limits and set values.
- `zoom`: each `change` multiplies the zoom about its own point; merging two would have to
  compose them about different points.
- `hover`: an enter and a leave each call the app's handlers (`onHoverIn`, `onHoverOut`).
- `range` and `rows`: the lists' own exchange, answered by request number (docs/lists.md); a
  frame may be waiting on them.

The host does not merge: a client in another language receives every event.

## Requests

`request` takes `{"op": …}` and returns JSON.

| Request | Returns |
| --- | --- |
| `{"op":"stats"}` | Counters: batches, ops, apply time, rebuilds and their time, nodes built. |
| `{"op":"caret","id":N}` | An input's selection as last drawn, `{"start","end","rect"}`: the range as `selection` gives it, with the keyboard or without, and the place of the caret's line in the window, `[x, y, w, h]`, as the last frame drew it (`null` until one has, and for a field in a popup that is a surface of its own); `null` for a `secure` input, one not drawn yet, and any other node (`native.caret`). |
| `{"op":"zoom","id":N}` | Where a `zoomable` view is going, or stands: `{"zoom","scale","fit","commands"}`: `fit` is the scale that shows all of the content, `commands` how many `zt` it has carried out. `null` before it is drawn (`native.zoom`). |
| `{"op":"rect","id":N}` | The drawn rectangle `[x, y, w, h]` of a node with `measure`, once drawn; `null` for any other node (`native.rect`). Of a window's root (0, or the `window` or `shell_surface` node): `[0, 0, w, h]`, the window's size as last drawn (`native.windowSize`). |
| `{"op":"scroll","id":N}` | The offset `[x, y]` of a list, a template list, or a scroll view or `multiline` `input` that reports its scrolling (`onScroll` or `scrollValue`): `[0, 0]` from its first build, before any scroll. `null` for any other node (`native.scroll`). |
| `{"op":"value","name":S}` | A published value (`scroll_value`, `drag`), or `null`. |
| `{"op":"appearance","dark":true\|false\|null}` | Test only: overrides the light or dark appearance (`null` follows the system). Stands in for the desktop's colour-scheme signal. |
| `{"op":"language","tag":S\|null,"words":{…}}` | The app's language as a BCP 47 tag, for the whole process (D217): the text engine shapes and falls back in it (which regional forms Han takes, which font a script falls back to). `words`, by name (`cut`, `copy`, `paste`, `learnSpelling`, `noGuesses`), are the app's for a text field's own menu, which macOS shows; one left out stays English. The renderer sends it before the first commit and on each change of language (`@rouge-kit/intl`). Returns `null`. |
| `{"op":"marks"}` | Start-up marks from the backend, as wall-clock milliseconds, for measurements. |
| `{"op":"launch","launch":"native"\|"chosen"}` | How fast a flick's glide starts, for the whole process: `native` (the default) or the launch first chosen (docs/scrolling.md). Used by the canvas's scrolling entry. |
| `{"op":"drags"}` | The delay of the recent drags (below, "Drag delay"); `native.drags()`. |
| `{"op":"window","open":true\|false}` | An app that runs without a window opens or closes the window that no node is in, after the batches sent before the request are applied. The React client sends `false` for the window its start opened when the app shows none. While the tree has a `window` node it does nothing: such windows open and close with their nodes. Returns `true`; an error for any other app. |
| `{"op":"unfinished","summary":S\|null,"window":ID}` | What the app is doing that a quit would cut short, in one line, or `null` when there is nothing any more (T858; `setUnfinishedWork`). Answers whether the app may start it: `false` once a quit was accepted, and then nothing is kept (T1055). `true` for `null`. `window`: the `id` of the window it is in, when it is one's: only that one's close then waits for the app's answer, and the last one's |
| `{"op":"quit"}` | Ends the app, with `closing` `quit`. With `"asks":true`, as its Quit command: with work under way it is asked first (`quitrequest`). |
| `{"op":"closeWindow","root":N}` | A window's Close Window command: as the person's close of the window whose node is `root`; without one, of the window they used last. |
| `{"op":"system-menus"}` | Whether the system shows this app's menus, the same for the life of the process (below, "A menu shown by the system"). |
| `{"op":"system-menu","id":N,…}` | Opens one. Returns `true`; an error where the system shows none. |
| `{"op":"launched","ask":N}` | The answer to the `launch` of that number, after the batches sent before it: with `"root":N` the window with that node comes forward, with the keyboard; with `"window":"ID"` the one of that `id`, once a batch opens it; with `"refused":true` none; with nothing more the one used last. The launch's activation token is spent on that window alone. A window that opens while no other is open takes it at once. |
| `{"op":"bringForward","root":N}` | The open window with that node comes to the front, with the keyboard, by the person's last press if that was in the app, or because another window of the app has the keyboard; else it asks for attention. Nothing for the one that has the keyboard, unless another window was asked forward since it last heard of the keyboard: several in one go end in the order asked. `bringForward()` in the React client. |
| `{"op":"activationToken","req":N}` | Asks for what lets a program the app starts now bring its window forward, for the press the app is answering (T511; desktop/compositor/docs/activation.md). Returns `true`; the answer is one `activationtoken` event with the same number, with no variable where the desktop has no token. With `"canOpenNothing":true`, for a press that may open no window, a piece of the shell leaves the keyboard where it is. `launchEnvironment()` in the React client. |
| `{"op":"heldWindows","req":N}` | Asks which windows of the app the desktop may still ask it to bring back, now or after a later start (T1771). Returns `true`; the answer is one `heldwindows` event with the same number, after 6 s at the most. `forgottenWindows()` in the React client, which also leaves out what this run of the app has opened or was told to bring back. |
| `{"op":"cutText","req":N,"id":N,"at":[x,y]}` | Asks whether the text under a point (window points), inside the node `id`, is drawn cut: an ellipsis, a fade, or a clamp that does not hold every line (T861). Returns `true`; the answer is one `cuttext` event with the same number, read from the last frame. For a pointer at rest, not for every move. Nothing is found in a popup drawn on a surface of its own. `native.cutText` in the React client. |
| `{"op":"copy","req":N,"text":"…"}` | Puts plain text on the clipboard. It is for the answer to a press or a key: the system may refuse it at any other time. Returns `true`; the answer is one `copied` event with the same number. `native.copy` in the React client. |
| `{"op":"copy","req":N,"files":["/…"],"text":"…"}` | The same for files (T3076): they go as a `text/uri-list` (on macOS as file URLs on the pasteboard), with `text` beside them, or their names, a line each, without it. An error, with no event, for an empty list, a path that is not absolute or holds a NUL, and more than 1 MiB of names (each file counted 16 bytes more than its name) or of text. In a sandbox they are not taken (`taken: false`) until the portal for files (T1627). |
| `{"op":"readClipboard","req":N}` | Reads the files and the text on the clipboard, for the press, key or command the app is answering: refused (`notPressed`) at any other time, which the backend judges by the last one it told the app of, at most 5 s before. The desktop has its own rule besides, and gives nothing outside it. Returns `true`; the answer is one `clipboardread` event with the same number. One read is on its way at a time: those asked meanwhile get its answer, each by its number. `notPressed` is an error of this call and never an event's `error`. In a sandbox `files` is empty. `native.readClipboard` in the React client, which refuses it outside the handler. |
| `{"op":"watchClipboard","on":true\|false}` | Tells the app, in `clipboard` events, what kinds the clipboard offers, until told `false`. The kinds are kept up to date while a window of the app has the keyboard. `useClipboard` in the React client. |

### A menu shown by the system

Where the system shows an app's menus (macOS, unless `KIT_SYSTEM_MENUS=0`:
[proposals/system-menus.md](proposals/system-menus.md)), `system-menus` is true, and the client
sends a menu as data instead of drawing it as an overlay:

```json
{"op": "system-menu", "id": 7, "anchor": "edit", "minWidth": 160, "gap": 2, "iconSize": 14, "entries": [
  {"value": "copy", "label": "Copy", "icon": {"v": 24, "o": "M4 12h16"}, "shortcut": "Mod+C"},
  {"separator": true},
  {"group": "Change"},
  {"value": "wrap", "label": "Wrap Lines", "isChecked": true},
  {"label": "More", "entries": [{"value": "upper", "label": "Upper Case", "isDisabled": true}]}]}
```

- `id` is the client's own number for this menu, named back when it closes.
- Where it opens is one of `anchor`, the test id of an element in the window (the menu opens below
  it, at its start, and is at least as wide), and `at`, a point `[x, y]` in window points.
- `root` is the element of the `<Window>` it opens in. Left out, it is the window with that element, or
  for a point the one the person used last.
- `selected`, for a select: the chosen item's value. That item then lies over the anchor.
- `minWidth` is the narrowest it and its submenus may be, and `gap` the space between the anchor and
  the menu below it, both in points and 0 when absent.
- An entry is a separator, a group's label, a submenu (`label` with `entries`) or an item. `value`
  is what comes back when it is chosen; two items may have the same. `shortcut` is in our notation
  and only shown: one the system cannot write is left out. `isDisabled`, `isChecked` and
  `isDestructive` are false when absent.
- `icon`, on an item or a submenu, is a drawing in the form of an icon element's `glyph`. The system
  colors it as it does the label. `iconSize` (points, 16 when absent) and `iconStroke` (units of the
  icon's grid, 1.75 when absent) are the same for the whole menu.

The menu is what it was when asked for: a later change of the entries does not reach it. The
system has the pointer and the keys until it closes, and a press held on the anchor becomes the
menu's (the anchor's `track` ends `canceled`). The client cannot close it. It answers with one
`system-menu-closed`, also when it could not open (its anchor is gone).

### Drag delay

Every window records, always, how long each pointer input of a drag (a `track` or `drag` gesture) takes to
reach the screen, so that the delay can be read from a running app after someone has dragged
in it, with no tool attached and nothing to switch on (T135). It is read with the `drags`
request, the inspect request of the same name, or `kit-canvas drags` on the canvas.

For each of the last 400 inputs the backend keeps these stages, in wall-clock milliseconds, in
order:

| Stage | When | Whose clock |
| --- | --- | --- |
| `input` | The platform's own time for the event where it gives one (macOS); else when the window received it. `clock` says which. | The event's own (macOS), mapped onto the system's wall clock by the smallest gap seen between an event's time and its handling; else the system's wall clock |
| `frame` | The start of the frame whose update handled the input, if one did. `input` to `frame` is the wait for that frame; `frame` to `ui` is the part of its update before the handler. | The renderer's, mapped onto the wall clock |
| `ui` | The interface thread handled it and sent it to the app. | The system's wall clock (the backend's `now_ms`) |
| `received`, `handled`, `committing`, `sent` | From the batch's `input`: the app's thread received it; its handler returned; React had rendered the update and started to commit it (absent when no commit followed); the batch was sent. `handled` to `committing` is React's scheduling and render; `committing` to `sent` is its commit and the batch's encoding. | The system's wall clock, read through the native module's `now()`. JavaScript's own clock (`performance.timeOrigin + performance.now()`) runs a few milliseconds apart from it, which made `sent` to `submitted` negative before 2026-12-18. |
| `submitted` | The commit reached the backend. | The system's wall clock |
| `applied` | The interface thread applied it. | The system's wall clock |
| `encoded` | The first frame drawn after it was encoded. | The renderer's, mapped onto the wall clock |
| `presented` | The display time that frame was aimed at, where the display paces the window (macOS: `displayTime`); else its encoding. | The renderer's, mapped onto the wall clock |

An input the app merged away ("Merged events") or answered without a commit of its own is shown
by the next one it answered (`shownBy`). An input that moved a `draggable` element
([drags.md](drags.md)) also has `followed`: the first frame drawn after the interface thread
placed it (in `stages`, `input-followed`).

The answer:

- `inputs`: the last 300, each with `n`, `id`, `phase`, `input`, and each stage as milliseconds
  after `input`.
- `last` (the last gesture, from its press) and `all` (every input kept), each with:
  - `delay`: from `input` to `presented` (`n`, `median`, `p95`, `worst`);
  - `stages`: the same spread for each step, over the inputs that went through the app
    themselves, and `input-frame`, `frame-ui` and `input-followed`;
  - `inputs`, `shown` and `merged`.
- `frames`: the frames drawn while a gesture was held (the last 600), with their parts on the
  interface thread, in milliseconds:
  - `interval`, from the previous frame's start;
  - `update` (events, the view, layout and paint), `encode` (uploads, the renderer's prepare and
    draw, the submit) and `present` (the present call);
  - `busy` (the sum of those three) and `idle` (the rest of the interval: waiting for the display,
    for input, or for nothing to do, as when the pointer is held still);
  - `gpu`, the GPU's own time, where the GPU reports it;
  - `slowest`, the five longest intervals in full, each with its parts, `damage` (percent of the
    window redrawn, GPU), `drawCalls`, `paintMisses` (elements painted again), `inputs` (handled
    in its update) and `answers` (answers from the app it was the first to show);
  - `recent`, the last 60 in full;
  - `hz`, the display's refresh rate where the system reports it (macOS).

  A long interval with a small `busy` is a wait, not a slow frame: on Linux, the longest are the
  pointer held still after the press.
- `held`: a gesture is in progress.

What it costs: per input, one lock and an entry in a ring; per drawn frame, one lock (and, while a
gesture is held, an entry in a ring); per answered input, three calls to the native clock. It does not
ask to be told when each frame reaches the screen: that request, made per commit, made the app
fall behind a drag on Linux (69 ms behind became 475 ms with the app answering 40 ms late).
