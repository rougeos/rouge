# The terminal control: its interface (sketch, T2721)

Not built. It names no engine (Q150). The control draws, takes keys, selects, copies and pastes.
The app (T507) owns the session and the connection.

## React

```ts
export type Took = "written" | "full" | "over" // StreamWrite of @rouge-kit/system (T2723)

export interface TerminalHandle {                  // from useTerminal()
  readonly reset: () => void                       // forget everything; a replay begins
  readonly goLive: () => void                      // the history ended
  readonly write: (bytes: Uint8Array) => Promise<void> // resolves when more can be taken
  readonly setSize: (columns: number, rows: number) => void // a size the session says
  readonly focus: () => void
  readonly copy: () => void
  readonly paste: () => void
  readonly selectAll: () => void
  readonly clearHistory: () => void
}

export interface TerminalViewProps {
  readonly terminal: TerminalHandle
  readonly label: string                           // for the screen reader
  readonly scrollbackLines: number
  readonly isReadOnly: boolean                     // lost or ended: scroll, select and copy only
  readonly onInput: (bytes: Uint8Array) => Promise<Took>
  readonly onResize: (columns: number, rows: number) => Promise<Took>
  readonly onInputRefused: () => void              // a paste too large to hold; nothing was sent
  readonly onSelectionChange: (hasSelection: boolean) => void
  readonly onTitleChange: (title: string) => void
  readonly onBell: () => void
  readonly onOpenLink: (url: string) => void
}
```

## 1. Replay

For each attachment: `reset()`, then for each event of the session, in order: `size` -> `setSize`,
`output` -> `write`, `replayed` -> `goLive()`. No per-byte mark is needed: the control is replaying
from `reset()` to `goLive()`. While it is, it draws only. It calls neither `onInput` nor `onResize`,
answers no query, copies nothing, rings no bell, and ignores typing and paste (they are not stored
for later). The title is kept, the last one wins. A new control starts as after `reset()`.
At `goLive()` it calls `onResize` with what the window holds.

## 2. Input

`onInput` gets the bytes to send as they are: typed keys, paste (bracketed if the program asked),
mouse and focus reports, and answers to the program's questions. Pieces are 64 KiB at most, so one
is one frame and `full` means none of it was taken. The control has one call out at a time, resizes
included:

- `written`: the next piece goes.
- `full`: the same piece is tried again shortly. Nothing is dropped.
- `over`: what waits is dropped and never sent again (part of a paste may have arrived). The app
  shows that the connection is gone.

It holds at most 4 MiB. A paste over that is refused whole (`onInputRefused`). Answers to a program
that floods questions are capped, and the extra ones are dropped.

## 3. Output

The app awaits `write` before it reads the stream again. The control parses off the window's thread,
holds about 1 MiB, and draws once a frame whatever arrived. A full control delays the promise, the
app stops reading, and the socket then holds the service back (T2723).

**T507 has to change one thing:** today `onEvent` returns nothing and the read loop goes on at once
(`apps/terminal/src/sessions.ts`, `follow`). `onEvent` should return the promise, and the loop await it.

## 4. Keys

The shortcut setting (D257, D277) makes `Mod` Command or Control. On a PC keyboard Command is the
Windows key. Command and Control stay two different keys in both settings.

| Key | Command chosen | Control chosen |
| --- | --- | --- |
| Control-C with a selection | copies | copies |
| Control-C without | interrupts (sent to the program) | interrupts |
| Control-V | pastes | pastes |
| Command-C with a selection | copies | nothing (choice B) |
| Command-C without | nothing | nothing |
| Command-V | pastes | nothing (choice B) |
| Control-Shift-C, Control-Shift-V | copy, paste | copy, paste |
| Other Control keys (A, D, Q, W, T, Z...) | to the program | to the program (choice C) |

Decided by the owner (T1796): the first three rows, in both settings. Open, with a lean:

- **A.** After Control-C copies, does the selection go away? Lean: yes, so the next one interrupts.
- **B.** With Control chosen, should Command-C and V also copy and paste? Lean: no.
- **C.** With Control chosen, our apps close and quit with Control-W and Control-Q. In Terminal, lean:
  they go to the program, and the app's commands are Control-Shift-W, Q, T, N.
- **D.** How a program gets a real Control-V. Lean: it does not; editors have another key for it
  (Control-Q in Vim on many systems).

The app's packaging must say that it follows the choice itself (`follows-shortcut-key`, D277), or
the desktop rewrites Command for it. Check that the packager does.

## 5. Size, title, bell, links, clipboard, focus

- **Size.** The control works out columns and rows from its own size and font and calls `onResize`
  (never below 2 by 1; only the latest is sent). `setSize` from the session wins until the window
  changes again: a session shared with a smaller window leaves space around the text.
- **Title.** Control characters removed, cut at 256 characters. The app shows it.
- **Bell.** `onBell`, at most a few a second.
- **Links.** A Mod-click calls `onOpenLink`; a hover shows the address. The app decides what opens.
- **Clipboard.** A program's copy (OSC 52) goes to the clipboard from inside the control, live only,
  up to 1 MiB. A read gets an empty answer at once (D435). The app gets no call that reads it. Whether
  the desktop takes a copy from a window without focus is not tried.
- **Focus.** `focus()`; focus reports go out by themselves when the program asked for them.

## 6. The app's own part

Which environment and session; making, attaching, detaching and ending one; reconnecting (with
`reset()`); what is said over the control when the connection is lost or the program ends (with
`isReadOnly`, the last screen stays); tabs and windows; the title bar; opening links. Never a host
shell as a fallback, and never repeat an uncertain request for a new session.

Colors (light and dark) and the font come from the theme.

## Behind it, in Rust

One trait of ours, with the engine only in the backend: `feed(bytes, Live | Replay) -> Effects
{ replies, copy, title, has_bell }`, `resize`, `take_damage`, `row` (cells), `line` (text and whether
it wraps, for the screen reader and copy), `history_length`, `cursor`, `modes`. Scrolling, selection,
find, and key, mouse and paste encoding are used through our own types, so a change of engine does
not reach the app.
