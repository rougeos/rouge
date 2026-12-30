# The terminal control

A terminal inside an app: `TerminalView` and `useTerminal` of `@rouge-kit/components`. The app owns the
session and the connection; the control draws it. The engine underneath is Ghostty's,
`libghostty-vt` (D483). It is not in yet: what runs today is a scripted stand-in, which is no terminal
emulator.

## Using it

```tsx
const terminal = useTerminal()
// For each attachment: reset(), then each event of the session in order:
//   size -> terminal.setSize, output -> await terminal.write, replayed -> terminal.goLive()
<TerminalView
  terminal={terminal}
  label="Terminal"
  onInput={bytes => stream.write(bytes)}
  // The control names them. The apps' own stream (`environment sessions`) takes rows first:
  onResize={({ columns, rows }) => session.resize(rows, columns)}
  onInputRefused={...} onTitleChange={...} onBell={...}
/>
```

## The contract

- **`write` resolves when more can be taken.** Await it before reading the stream again. The control
  parses on a thread of its own and holds about 1 MiB; it draws once a frame whatever arrived.
- **A pending `write` always settles.** It never rejects and never hangs, so an app's detach can finish.
  At `reset()`, and when the view goes away, every pending `write` resolves at once, and its bytes that
  were not yet parsed are dropped. A `write` after the view is gone resolves at once and does nothing.
- **A call that is out is forgotten the same way.** If `onInput` or `onResize` has not answered at
  `reset()`, or when the view goes, its answer is ignored.
- **Nothing from before a reset is heard after it.** A call or a copy that was still on its way to the
  app at `reset()`, or when the view went, is dropped: no old keys, size or clipboard text reach a new
  session.
- **Replay is by order, not by time.** A new control, and one after `reset()`, is replaying until
  `goLive()`. A `write` made before `goLive()` is replay even when it is parsed after `goLive()` was
  called: the last output and the end of the history often arrive together. While replaying, the control
  draws only: it calls neither `onInput` nor `onResize`, answers no question, copies nothing and rings no
  bell. What is typed then is not kept. The title is kept, the last one wins.
- **One call at a time.** `onInput` and `onResize` answer `"written"` (the next goes), `"full"` (the same
  again shortly) or `"over"` (what waits is dropped; nothing more is sent until `reset()`). A piece is
  64 KiB at most. At most 4 MiB wait; more is refused whole (`onInputRefused`).
- **Size.** Always by name, `{ columns, rows }`: `onResize` gives it and `setSize` takes it, as
  `terminal.setSize({ columns: 80, rows: 24 })`. Columns and rows follow the view's size, never below 2 by 1; only the latest is told.
  `setSize` from the session holds until the view's size changes again.
- **Clipboard.** A program's copy goes to the clipboard from the control, live only, up to 1 MiB. No call
  reads the clipboard for a program (D435).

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

A row that only moved (output scrolling the screen) is not built again.

## Where it is

| Part | Where |
| --- | --- |
| What an engine is (`Engine`) | `crates/core/src/terminal/engine.rs` |
| The stand-in and its script | `crates/core/src/terminal/stand_in.rs` |
| Queues, replay, calls | `crates/core/src/terminal/control.rs` |
| Which rows are built again | `crates/core/src/terminal/screen.rs` |
| Colors, light and dark | `crates/core/src/terminal/palette.rs` |
| Drawing | `crates/backend-rune/src/terminal.rs` |
| Node calls | `crates/node-host/src/terminal.rs` |
| The handle | `packages/components/src/terminal-session.ts` |

Checks: `crates/core/tests/terminal.rs` and `packages/components/test/terminal-session.test.mjs`. The
canvas entry is "Terminal".

## Not built yet

- Keys, typed text, typing methods, paste, mouse and focus reports: the control's side of input is there
  (`Terminal::input`), nothing in the view calls it.
- Selection, copy, scrolling back, the key table.
- Of the sketch (docs/proposals/terminal-control.md on `kit/t2721-engines`): `focus`, `copy`, `paste`,
  `selectAll`, `clearHistory`, `scrollbackLines`, `isReadOnly`, `onSelectionChange`, `onOpenLink`.
- The screen reader's lines come from the renderer's grid (a line a row, a wrapped line read as one, the
  cursor as the caret); no check of ours reads them yet.
