---
id: T1007
title: Compositor: wl-copy is ended at its start since a program's first size waits for its toolkit
status: in-progress
owner: t369-scroll
area: kit
created: 2026-12-23
updated: 2026-12-27T21:40Z
blocked: No tool needs it now (D435); it waits for windows from a development environment (D409). Its three ticked items are on kit/t1007-first-size, not on main.
---

## Goal

wl-copy copies again in our compositor. Since T755 a program's first window waits for its first size until the compositor has read which toolkit the program uses. wl-copy does not wait: it attaches its picture after one round trip and is ended with a protocol error, 4 times of 4 (the build before T755: 3 of 3 copied).

It is what editors, tmux setups and scripts copy with, and other small programs may do the same.

The first size goes out at once again, and the toolkit is taken when the answer comes.

## Done when

- [x] A client that commits, makes one round trip and attaches its picture is answered in that round trip, on both renderers; the check fails on today's main
- [x] What T755 needs the toolkit for (the glide's distance) still has it before the first scroll, shown by T755's own checks
- [x] wl-copy from a terminal copies, in the Linux machine

## Log

- 2026-12-23T20:01Z started
- 2026-12-23T20:04Z The cause is as the task says: since T755 the first size waits for the toolkit, up to 100 ms, and wl-copy attaches its picture one round trip after it asks.
  - Changed on kit/t1007-first-size: the first size goes out at once, whatever else is to be known. The toolkit is read from the same moment, and the list of waiting windows and its timer are gone.
  - Only scrolling and its glide use the toolkit, and only for a window under the pointer. A stroke before the answer is sent as every app's was before T755: undivided, so its content goes further until the answer is in. Once known it never changes.
  - The check has a client that draws one round trip after it asks, a stroke while its process is still being read, and one after. A hosted run tries it on this change and on main's code, on both renderers, with wl-copy typed in a terminal.
- 2026-12-23T20:18Z checked: A client that commits, makes one round trip and attaches its picture is answered in that round trip, on both renderers; the check fails on today's main
- 2026-12-23T20:18Z checked: What T755 needs the toolkit for (the glide's distance) still has it before the first scroll, shown by T755's own checks
- 2026-12-23T20:18Z checked: wl-copy from a terminal copies, in the Linux machine
- 2026-12-23T20:18Z Ready on kit/t1007-first-size (a5c3ebc63), and it waits for T1008, as the coordinator decided.
  - wl-copy typed in a terminal in the Linux machine: 4 of 4 copied, read back by the terminal's own paste and by wl-paste typed after it. With main's compositor 0 of 4, each ended with the protocol error.
  - The new check (a client that draws one round trip after it asks) passes on both renderers and fails on main's code on both. The scrolling, toolkits, glides and protocol steps pass, 231 lines; 277 unit tests; clippy clean. All in hosted Linux arm64 jobs; the whole check has not run.
  - The toolkit is known before the first scroll: in 10 starts of a small program the answer was in whenever the window was first seen mapped. The glide's checks have it in every app they try. They now wait for the answer before they scroll, 2 seconds at most.
  - Still wrong, and T1008's: wl-paste straight after wl-copy in one command line brings nothing back and hangs (4 of 4, ended after 3 seconds).
- 2026-12-23T20:19Z Read by the coordinator: kit/t1007-first-size a5c3ebc63 is accepted. It waits for T1008, since alone it would turn a paste that fails at once into an editor that hangs.
- 2026-12-24T05:06Z blocked: Lands with T1008, which waits for the owner's answer. The work is accepted; nothing is open here.
- 2026-12-27T02:24Z blocked: No tool needs it now: an environment has no connection of its own to the desktop's clipboard (D435). It waits for windows from an environment (D409).
- 2026-12-27T21:40Z blocked: No tool needs it now (D435); it waits for windows from a development environment (D409). Its three ticked items are on kit/t1007-first-size, not on main.
