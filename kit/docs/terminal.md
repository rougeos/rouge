# The terminal control

A terminal inside an app: `TerminalView` and `useTerminal` of `@rouge-kit/components`. The app owns the
session and the connection; the control draws it. The engine underneath is Ghostty's,
`libghostty-vt` (D483). A build with the Cargo feature `terminal-engine` has it, and so does
the framework that the system's image ships (T2811); one without runs on a
scripted stand-in, which is no terminal emulator ("Building", below).

## Using it

```tsx
const terminal = useTerminal({
  onInput: bytes => stream.write(bytes),
  onTitleChange: ...,
  onBell: ...,
})
// Before an attachment: await terminal.measured(), the size to attach with ("The size to attach with").
// For each attachment: reset(), then each event of the session in order:
//   size -> terminal.setSize, output -> await terminal.write, replayed -> terminal.goLive()
<TerminalView
  terminal={terminal}
  label="Terminal"
  // The control names them. The apps' own stream (`environment sessions`) takes rows first:
  onResize={({ columns, rows }) => session.resize(rows, columns)}
  onInputRefused={...} onOpenLink={...}
  onConfirmPaste={({ lines, signal }) => askToPaste(lines, signal)}
/>
```

What is the terminal's goes to the hook, which owns it, and is told with a view and without; what is the
view's goes to the view. The hook's functions are read when they are called, so new ones at each render are
fine, and the handle stays the same. None is called before the component is mounted or after it is gone.
`onInput` has the type `TerminalInputHandler`.

## On a content panel

The terminal's ground is the content panel's own color, `--color-window-content`: white in a light window,
black in a dark one, so a terminal and its panel are one surface (T2815). Its text, cursor, selection and
program colors follow the appearance too. It takes no prop for this. Put it in a `WindowContent`, or in a
pane of a `SplitView`, which draws one:

```tsx
<WindowContent><TerminalView … /></WindowContent>

// Split: two panels with the window's material between.
<SplitView panes={[
  { id: "first", label: t`First`, minWidth: 240, content: <TerminalView … /> },
  { id: "second", label: t`Second`, width: sizes.second, minWidth: 240, content: <TerminalView … /> },
]} … />
```

The panel keeps its corners and its edge.

## The contract

- **`write` resolves when more can be taken.** Await it before reading the stream again. The control
  parses on a thread of its own and holds about 1 MiB; it draws once a frame whatever arrived.
- **The hook owns the terminal; a view only shows it.** While the component of `useTerminal` is mounted
  the terminal stays, with a `TerminalView` or without one: the screen, the scroll position, the
  selection, and what is written meanwhile, which is parsed as it comes. When the hook's component goes,
  the terminal and its thread end, also for a handle that no view ever showed; there is no call to make.
  Ending it never ends the shell: the session is the app's.
- **A pending `write` always settles.** It never rejects and never hangs, so an app's detach can finish.
  Without a view it resolves as with one, when there is room. At `reset()`, and when the hook goes, every
  pending `write` resolves at once, and its bytes that were not yet parsed are dropped. A `write` after
  the hook is gone resolves at once and does nothing.
- **When the view goes**, the focus is taken and a call of `onResize` that is out is forgotten. One input
  (a paste, a key) goes whole or not at all: typed input of which `onInput` has taken nothing is dropped,
  also the one whose first piece is out and then answers `"full"`, and one of which a piece was taken is
  finished, in order, before anything else is sent. A call of `onInput` that is out stays out and its
  answer counts.
- **Nothing from before a reset is heard after it.** A call, an answer or a copy that was still on its way
  to the app at `reset()` is dropped: no old keys, answer, size or clipboard text reach a new session.
  Nothing said to a view that is gone is heard by the next one.
- **The control cannot know that the app's stream detached.** Call `reset()` before the next session's
  stream takes `onInput`'s place; answers that waited are dropped by it. To go on showing the last screen
  while detached, answer `"over"` from `onInput` meanwhile: what waits is dropped, and `reset()` before
  the next attachment opens input again.
- **Replay is by order, not by time.** A new control, and one after `reset()`, is replaying until
  `goLive()`. A `write` made before `goLive()` is replay even when it is parsed after `goLive()` was
  called: the last output and the end of the history often arrive together. The replay lasts until the
  last of those writes is parsed. Until then the control draws only: it calls neither `onInput` nor
  `onResize`, answers no question, copies nothing and rings no bell. What is typed then is not kept. The
  title is kept, the last one wins.
- **A reset is in force at once.** Nothing of the session before is shown, selected, opened, encoded or
  done for a menu after it.
- **A fault ends the terminal, it does not stall it.** If the engine gives up (out of memory), every
  pending `write` resolves and the terminal does nothing more.
- **One call at a time.** `onInput` and `onResize` answer `"written"` (the next goes), `"full"` (the same
  again shortly) or `"over"` (what waits is dropped; nothing more is sent until `reset()`). A piece is
  64 KiB at most. At most 4 MiB wait; more is refused whole (`onInputRefused`).
- **Size.** Always by name, `{ columns, rows }`: `onResize` gives it and `setSize` takes it, as
  `terminal.setSize({ columns: 80, rows: 24 })`. Columns and rows follow the view's size, never below 2 by 1; only the latest is told.
  `setSize` from the session holds until the view's size changes again: `goLive()` does not change it, and
  the view's first layout is no change. After `reset()` the new session starts at the view's size.
- **When a replay ends**, `onResize` is told the view's size only if it differs from the last `setSize`
  since the `reset()`; without one, always. So a session that was attached with the view's size and says
  it is not told it again, and its program draws itself once. The last `setSize` before `goLive()` has
  to be the size the session is at. Later changes of the view are all told.
- **Sizes in a replay** take effect in order with the output: each `setSize` among the writes. A view
  that changes size during the replay of a session that says its sizes is taken when the replay ends,
  so that no line of the history is read at another width.
  Each change of width lays the whole history out again, about 1 ms over a full one: 256 changes are
  parsed in 0.2 to 0.36 s where one size takes 5 ms (hosted runners, both processors; the figures are
  `figures_for_a_replay_with_many_sizes`). A drawing waits 2 ms at most meanwhile, and the frames show
  the history as it comes.
- **Titles** lose control characters, marks that turn the direction of text and line separators, and are
  cut to 256 characters.
- **Clipboard** (D435; the engine's answers: "Copy from a program", below). A program may copy. It never
  reads what was copied, and what it copies presses no key and is pasted by nobody but the person.

## The size to attach with

```ts
const closed = new AbortController()  // aborted by the effect's cleanup: the tab or window closes
const size = await terminal.measured(closed.signal)
if (!size || closed.signal.aborted) return
// Attach (or NewSession) with `size`; then reset(), setSize, write, goLive() as the session says.
```

`measured()` gives the columns and rows of the view that shows the terminal. It sends nothing to the
program, calls no `onResize` and changes no size. It never rejects.

| Case | What the promise does |
| --- | --- |
| A view was laid out before the call | Resolves at once with its latest size, also after the view has gone |
| A view is there, not yet laid out | Resolves at its first layout |
| No view (a tab that was not visited) | Waits. It resolves when the tab is first shown |
| The view goes before its layout, or has no room for a cell | Waits for the next view's layout |
| Two views one after the other | The first that is laid out ends the wait; then the latest size |
| `reset()` | Nothing: the view's size is no session's |
| `signal` aborts, or had aborted | `undefined` |
| The hook's component goes (a pane that is closed) | `undefined`, now and for later calls |

So a wait never outlives its tab, and a layout that comes late attaches nothing: the wait of a closed
tab has ended with `undefined`. **To go on without a view**, give a time limit and keep it apart from
closing:

```ts
const size = await terminal.measured(AbortSignal.any([closed.signal, AbortSignal.timeout(2000)]))
if (closed.signal.aborted) return
const to = size ?? { columns: 80, rows: 24 }   // told the view's size later, if a view comes
```

**A terminal that ends while its view is still there** (a tab that closes: the hook goes a moment
before the view does) is drawn as it was last drawn until the view is gone. It takes no keys and no
pointer, and has no caret for a screen reader.

**A new session** needs its size before there is one, so show its view first: put the pane with its
`TerminalView` on screen at the press, await `measured()`, then `NewSession` and `Attach` with that
size. The view is empty (its cursor only) until the session writes. Where the new view has the same
room as one that is on screen (a new tab in an unsplit window), that one's `measured()` resolves at
once; a split has another size.

## Text size

For the design round of T507, not settled.

`textSize` of `TerminalView` is in points: 13 without it, held within 9 to 24 (what is not a number
is 13). Everything that counts in cells follows it: the grid (`onResize` is told the new size once),
selection, cursor, underlines, box and block letters, links, the pointer, scrolling and what the
screen reader is told. A change while the terminal is open is a change of the view's size to the
engine, with the same effect on the text, the scroll place and the selection.

A cell is a whole number of device pixels, and the font's size is fitted to it, so two sizes can give
one cell and then look the same: at 1× one device pixel of width is about 1.7 points of size.

## Dimming a terminal that is not focused

For the design round of T507, not settled.

There is no prop for it: the app wraps the view in an element with `opacity-80`, over an element
with the terminal's own ground (`bg-window-content`, or a `WindowContent` panel):

```tsx
<Pane /* tiwi.view: w-full h-full bg-window-content */>
  <Contents /* tiwi.view: w-full h-full, opacity-80 when not focused */>
    <TerminalView ... />
  </Contents>
</Pane>
```

Faded over its own color the ground does not change, and letters, cursor, selection and a program's
backgrounds come nearer to it. Over another color the ground would change too.

## Lines and blocks

Terminal draws these characters itself, made for the cell in device pixels, and takes none from the font,
so that they join in every font, at every size and scale (T2933; `crates/backend-rune/src/terminal_glyphs.rs`):

- U+2500 to U+257F: light, heavy, double, mixed and dashed lines, rounded corners, diagonals, half lines.
- U+2580 to U+259F: blocks, eighths, quadrants, and the three shades as an even quarter, half and three
  quarters of the text's color.
- U+E0B0 to U+E0B7: the wedges and half rounds of shell prompts.
- U+1FB00 to U+1FB3B: sextants.

A light line is a thirteenth of the font's size in device pixels, rounded, one at least: 1 at 13 points on a
1x screen, 2 on a 2x one. A heavy line is twice that, a double one two light lines a light one apart. A
line stands on the same pixel in every cell. Arcs, diagonals and wedges are smooth, all else sharp.

Color, reverse, dim, selection, cursor, underline, copying and the screen reader are as for letters.

The font draws the rest: a wide cell, one with a combining mark, the other private-use symbols of prompt
fonts (U+E0A0 to U+E0A3, U+E0B8 and on), the block symbols of U+1FB3C and on, and braille (U+2800 to
U+28FF), whose dots need not join and as rectangles took 190 to 270 ms for a full screen.

On the software painter (200 by 50, a new screen): letters 7 ms, table rules with text 2 ms, nothing but
corners and junctions 26 to 34 ms.

## Without a view

A tab that is not in front, or a split that is being rearranged. The terminal runs, and the hook's
functions are called as with a view: the engine's answers go to `onInput` at once (none ever waits for a
view), and `onTitleChange` and `onBell` are told. What needs a view is not there: nothing is typed, pasted
or reported by the mouse, no size is told (the terminal keeps the one it had; `setSize` changes it), nothing
reaches the clipboard, and a menu's action (`copy`, `paste`, `selectAll`, `clearHistory`) does nothing. The
next view tells its size if it differs from the last one taken.

One handle in two views at once is not supported: the view that came last listens, the two draw one screen
badly, and when that one goes nobody listens although the other is still there.

A part that React hides with `<Activity>` has its effects ended: its terminal ends then, and it has a new,
empty one when it is shown again. Keep the hook in a component that stays mounted. A handle's calls made
while a component renders, before it is mounted, can open a terminal that nothing ends: call them from
effects and events.

## Copy from a program

A program copies with OSC 52: `ESC ] 52 ; c ; base64` ended by BEL or ST. The selection is `c`, or left
empty as tmux leaves it.

- **Taken** only from live output, and only while this terminal has the keyboard in the window that has it:
  both as the output is written and as it is parsed. Otherwise it is dropped; nothing is kept for later.
  The control hears that the keyboard went as it goes: to another element, another window, or because the
  element shows another terminal or none.
- **Dropped whole**, so that nothing is half copied: another selection letter or more than one, base64 that
  is not clean (missing padding passes), bytes that are not UTF-8, an empty copy (a program cannot empty the
  clipboard), more than the limit, and a sequence that was cancelled or cut off by another. Copies of other
  protocols (OSC 1337, OSC 5522) are dropped too.
- **The limit is 1 MiB of text:** about twenty thousand lines of source, and the desktop holds a clipboard in
  memory for as long as it is one. While a sequence is still open the library holds 8 MiB at most, and drops
  a longer one.
- **A read** (`?`) is answered at once with the empty form, `ESC ] 52 ; x ;` and the same ending, whatever is
  on the clipboard: an editor that hears nothing stands and waits. At most 64 KiB of answers are kept of one
  piece of output, and as much waiting for the program.
- **What says it can:** DA1 lists 52 (`ESC [ ? 62 ; 22 ; 52 c`), and XTGETTCAP answers `Ms`.
- In the history that is said again, nothing is copied and nothing answered.

## The engine's side

`Engine` differs from the sketch's list (`take_damage` and `row`) so that libghostty-vt's render state fits it,
and Alacritty's damage still does (D483):

- What is drawn is the engine's **view**, and the engine holds the scroll position (`scroll`, `scrolled`). A
  render state walks the rows of a viewport that the terminal scrolls; reading any row of the history by its
  number, cell by cell, is its slow way.
- `read_changes` visits the view's changed rows and fills one `Row` that the control owns: a cell a column and
  all letters in one string, so a binding allocates nothing for a cell.
- `damage_all` for a drawing that is new; `line(index)` for one line's text, for copying and reading.
- An engine is `Send`: the control calls it under its own lock only.

A row that only moved (output scrolling the screen) is not built again. It is found by looking where the
last one was found, then by a hash of the row (keyed anew for each screen), so a drawing's cost grows with
the cells and not with rows times rows.

## Where it is

| Part | Where |
| --- | --- |
| What an engine is (`Engine`) | `crates/core/src/terminal/engine.rs` |
| The stand-in and its script | `crates/core/src/terminal/stand_in.rs` |
| The engine: libghostty-vt behind the trait | `crates/terminal-engine` (nothing else names it) |
| What a key does | `crates/core/src/terminal/keys.rs` |
| Queues, replay, calls | `crates/core/src/terminal/control.rs` |
| Which rows are built again | `crates/core/src/terminal/screen.rs` |
| Colors, light and dark | `crates/core/src/terminal/palette.rs` |
| Drawing | `crates/backend-rune/src/terminal.rs` |
| Lines, blocks, wedges | `crates/backend-rune/src/terminal_glyphs.rs` |
| Node calls | `crates/node-host/src/terminal.rs` |
| The handle | `packages/components/src/terminal-session.ts` |

Checks: `crates/core/tests/terminal.rs` and `packages/components/test/terminal-session.test.mjs`. The
canvas entries are "Terminal" and "Terminal panels".

## Selection

`terminal.hasSelection()` says whether something is selected, and `useHasTerminalSelection(terminal)`
follows it in a component, which renders again only when the answer changes, not at each cell a drag
comes to:

```tsx
const hasSelection = useHasTerminalSelection(terminal)
useCommandHandler(Copy, () => terminal.copy(), { isEnabled: hasSelection })
```

A reset, and the end of the terminal, leave nothing selected. Code that is no component takes
`terminal.onSelectionChange(listener)`, which returns what stops it.

## A context menu over a terminal

Put `CommandContextMenu` or `ContextMenu` around the view:

```tsx
<CommandContextMenu label={t`Edit`} items={EDIT_ITEMS} shouldFill>
  <TerminalView … />
</CommandContextMenu>
```

A right press (a two-finger click on a touchpad) that the terminal hands to a program that asked for
the mouse opens no menu: the program alone gets it. The menu opens with Shift, and the program hears
nothing of that press; with the menu key and a screen reader's "show menu", always
(Shift-F10 is a key the program gets, as F10 is); and once
the way to the program is over (`onInput` answered `"over"`), although it had asked for the mouse.
A finger held on a terminal opens no menu, whatever the program asked.

A press that the program got calls neither `items` nor `onOpenChange`. An app that makes a pane the one
in use from there does so by the focus too, or not at all for such a press.

## Keys

What the person's shortcuts are with (Command or Control, D257, D277) makes the difference. The program
hears every key that this table does not take, encoded as its modes ask.

| Key | Command chosen | Control chosen |
| --- | --- | --- |
| Control-C with a selection | copies, and lets the selection go | the same |
| Control-C without | the program's | the program's |
| Control-V, Shift-Insert | pastes | pastes |
| Control-Shift-C, Control-Shift-V | copy, paste | copy, paste |
| Command-C with a selection, Command-V | copy, paste | the window's |
| Control-Shift-W, Q, T, N | the program's | the window's (our apps' own commands) |
| Other chords with Command | the window's | the window's |
| Shift-PageUp, PageDown, Home, End | scroll the view | scroll the view |

The first two rows are the owner's (T1796). That Control-C lets the selection go, that Command-C and V do
nothing with Control chosen, what the window keeps and that a program gets no real Control-V are the leans
of the control's proposal, not yet the owner's word. Each is a line of `keys::action`.

Typing goes back to the newest line and lets the selection go.

## Paste

A program can ask for pastes to be marked (bracketed paste). Then line breaks in a paste are text to it,
and a paste goes to it at once, between the marks. A program that did not ask would run each line as it
arrives. So a paste with a line break is **held**, nothing of it is sent, and the app is asked:

```tsx
onConfirmPaste: (paste: { lines: number; signal: AbortSignal }) => Promise<boolean>
```

```tsx
const [asked, setAsked] = useState<{ lines: number; answer: (isPasted: boolean) => void }>()

<TerminalView
  onConfirmPaste={({ lines, signal }) =>
    new Promise(answer => {
      setAsked({ lines, answer })
      signal.addEventListener("abort", () => setAsked(undefined))
    })}
  ...
/>
// The app's dialog: "These lines may run at once"; Cancel, the default, answers false; Paste answers true.
```

- Only `true` sends it. `false`, a rejected promise and a function that throws send nothing.
- **A line break** is a carriage return, a line feed, or the two together, also one alone at the very
  end. `lines` counts what would run or be typed: `"ls\n"` is 1, `"a\nb"` is 2.
- The app is not handed the text: the question needs the number only, and the clipboard may hold a password.
- **It is dropped**, and `signal` aborts, at `reset()`, when the view goes, and when `onInput` or `onResize`
  answers `"over"` (or the hook goes, or the terminal gave up). An answer after that does nothing.
  `signal` does not abort once the app has answered.
- While one is held, another paste is let go, of one line too.
- If the program asks for marked pastes meanwhile, a yes sends it marked: the modes are read as it goes.
- **What is in it.** No paste can end its own mark: escape and the controls U+0080 to U+009F become spaces,
  with those that the library replaces (Control-C and others). Where nothing marks it, every control
  character but tab and the line breaks becomes a space, since each is a key to a shell, and a carriage
  return with a line feed is one Return.
- The paste keys, `handle.paste()` and so an app's menu go this way. There is no paste by the middle
  button, and the control takes no drops.

## Pointer

A drag selects cells; two presses a word, three a line; Shift and a press moves the selection's end. A drag
past an edge scrolls a row for each movement, not by itself while the pointer rests. A program that asked
for the mouse gets it, and Shift keeps it for selecting (the menu around the terminal: "A context menu
over a terminal", above). The wheel is the program's if it asked for the
mouse, types arrows on the alternate screen, and otherwise scrolls. A press with `cmd` on a link that the
program marked (OSC 8) calls `onOpenLink`; an address in plain text is not found, and no hover shows it.
Only `http`, `https` and `mailto` addresses reach the app. One of another scheme, one longer than 2048
bytes, or one with a control, direction or line separator character is no link. The text in the cells
stays as the program wrote it.

## A program's output is hostile

The library is built with its safety checks (ReleaseSafe): a fault in it ends the app and does not run on.
Nothing of the library calls Rust; `csrc/vt.c` copies what it says into bounded buffers: answers 64 KiB a
feed, a copy 1 MiB, a title 1 KiB, a cell 16 code points, history 10,000 lines and 128 MiB. A program sets
the clipboard and never reads it (D435). `crates/terminal-engine/tests/hostile.rs` feeds it broken and
oversized sequences.

## Building

On Linux, the workflow fetches the library as the image builds it: from source, by OS, pushed under
a tag that says what it was built from (`tests/ci/terminal-engine-pull.py`;
`os/tools/libghostty-vt-tag`). A missing tag is said, and nothing is built in its place. The build
job runs the engine's and the view's checks with it.

The library is not in the repository. `tests/ci/terminal-engine.sh` builds it (the official Zig
release and the release archives, each pinned by its sum) and prints `KIT_VT_PREFIX`:

```sh
eval "$(bash tests/ci/terminal-engine.sh)"
cargo test -p kit-terminal-engine --features linked
cargo test -p kit-backend-rune --features terminal-engine terminal::
KIT_ADDON_FEATURES=terminal-engine crates/node-host/build-addon.sh
```

On a developer's Mac nothing is needed: the control builds without the feature, with the stand-in. The image's element
does not name the feature yet.

The canvas entry "Terminal" is written in the stand-in's script, so it shows that script as text where the
engine is in.

## Not built yet

- `scrollbackLines`, `isReadOnly` of the proposal; an app's own "Select All" key.
- The colors a program asks about (OSC 10, 11) are not answered.
- The screen reader's lines come from the renderer's grid (a line a row, a wrapped line read as one, the
  cursor as the caret); no check of ours reads them yet.
