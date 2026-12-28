# The line to the program that draws the locked screen: lines for section 4

A proposal of T2218 for [lock-and-sign-in.md](lock-and-sign-in.md), section 4. The code is
`src/lock_program.rs`, its check the step `lock_line`. When this is settled its text moves there and
this file goes.

## What it is

- The piece whose file says `lock = yes`. One has it: a second that asks is not started. It has no
  `feed`, keeps no space, and the session does not wait for it to be ready.
- It inherits a socket, named in `ROUGE_SHELL_LOCK`. Each line is one JSON object.
- No program that it starts has that socket: its launcher marks it close-on-exec before the program runs, takes the
  variable away, and closes the socket where it cannot be marked.
- It draws one layer surface an output, of the output's size. The compositor keeps them apart from
  the desktop's: they have no zone, no keyboard and no place among the windows. A popup of its is
  dismissed, and a window of its ends it.
- Of the compositor's globals it is offered only what it needs to draw and to have the pointer:
  no clipboard, no idle notices, nothing of other apps.

## What it is told

First `{"lock":1}`, the version. Then the whole state each time it changes, with a number:

```json
{"n":7,"stage":"locked","rests":false,"screens":["eDP-1","HDMI-A-1"],"typed":4,"caps":false,"layout":"English (US)","check":"ready","until":null}
```

| Word | Meaning |
| --- | --- |
| `stage` | `open`, `locking`, `locked`, `opening` |
| `rests` | Draw the finished picture without the time, then nothing |
| `screens` | The outputs, each to have a surface: first the one that has the time and the person |
| `typed` | How many characters, 13 at most: as many as the field shows |
| `caps` | Caps Lock |
| `layout` | What the keyboard types with now, by its name in the keyboard's data |
| `check` | `ready`, `checking`, `wrong`, `wait`, `cannot`. `wait` with no `until`: the service is still busy with another check |
| `until` | When the next password can be tried, in seconds since the machine started, sleeps included. It needs no line for each second, nor for its end: a time that is past is a wait that is over |

While the screen is open, nothing that is typed is in it, so typing in an app sends no line.

Two more lines come while it has a menu: `{"key":"down"}` (also `up`, `left`, `right`, `tab`,
`backtab`, `return`) and `{"menu":"closed"}`.

## What it says

| Line | Counts |
| --- | --- |
| `{"drawn":7}` | Its pictures of state 7 are committed, on every output |
| `{"submit":"now"}` | Return. After a press on it, once for each press, and not with an empty field |
| `{"menu":"open"}`, `{"menu":"closed"}` | `open` after a press on it, once for each press; else it is answered with `closed` |

A press is good for 1 s, counted again from its release, and until the next key. Any other line, a
line with no end, or a `drawn` of a state not told yet ends the program.

## The first locked frame

The program draws its locked picture, without the time, while the screen is still open, and says so.
So the lock's first frame has the approved picture and the cover does not flash before it. A
picture drawn before the screen was open last is never shown: until the new one is said to be drawn,
the cover is.

## A sleep

- "Seen" stays the compositor's own word: nothing of the desktop is on a lit screen.
- The program is told to rest at once. The line on the sleep goes when what is on each screen is its
  resting picture or the cover.
- After 0.3 s without that, the cover is put on the screen and the line goes. The limit of 2 s for a
  screen that takes no frame stays as it is.
- So the picture that a sleep leaves, which is the first thing seen at the wake, never has an old
  time on it.
- **The screens go dark** (T2205) the same way: the program is told to rest as it is due, and it is
  dark once what is on each screen may stay there, or after 0.3 s with the cover. It rests while they
  are dark, so a sleep that comes then waits for nothing. It is told again as they are lit.
- The click that lights them is not the program's. A key that does is typed, as at the cover.

## When it fails

As the page's table has it, with these numbers:

- **It hangs:** the cover after 1 s without an answer, ended after 5 s. Only while the screen is not
  open: nobody looks at it before that, and it is asked for an answer with the next state.
- **It has just started:** 30 s instead of 5 s until its first answer. The cover is there meanwhile.
- **It does not read:** a line that its socket does not take whole ends it.
- **Escape three times** within 2 s shows the cover until the next lock.

## What this leaves open

- A program that stands still while nothing is sent to it is noticed only at the next state: a typed
  character, a sleep. Until then its clock may be old.
- A menu's letters: one that is typed goes to the password, so a menu has no type to select.
- Which key goes from the field to the bar (T2219).
- "This person is chosen", in the greeter, is not built.
