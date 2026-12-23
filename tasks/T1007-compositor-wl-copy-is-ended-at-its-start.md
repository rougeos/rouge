---
id: T1007
title: Compositor: wl-copy is ended at its start since a program's first size waits for its toolkit
status: in-progress
owner: t369-scroll
area: kit
created: 2026-12-23
updated: 2026-12-23T20:04Z
---

## Goal

wl-copy copies again in our compositor. Since T755 a program's first window waits for its first size until the compositor has read which toolkit the program uses. wl-copy does not wait: it attaches its picture after one round trip and is ended with a protocol error, 4 times of 4 (the build before T755: 3 of 3 copied).

It is what editors, tmux setups and scripts copy with, and other small programs may do the same.

The first size goes out at once again, and the toolkit is taken when the answer comes.

## Done when

- [ ] A client that commits, makes one round trip and attaches its picture is answered in that round trip, on both renderers; the check fails on today's main
- [ ] What T755 needs the toolkit for (the glide's distance) still has it before the first scroll, shown by T755's own checks
- [ ] wl-copy from a terminal copies, in the Linux machine

## Log

- 2026-12-23T20:01Z started
- 2026-12-23T20:04Z The cause is as the task says: since T755 the first size waits for the toolkit, up to 100 ms, and wl-copy attaches its picture one round trip after it asks.
  - Changed on kit/t1007-first-size: the first size goes out at once, whatever else is to be known. The toolkit is read from the same moment, and the list of waiting windows and its timer are gone.
  - Only scrolling and its glide use the toolkit, and only for a window under the pointer. A stroke before the answer is sent as every app's was before T755: undivided, so its content goes further until the answer is in. Once known it never changes.
  - The check has a client that draws one round trip after it asks, a stroke while its process is still being read, and one after. A hosted run tries it on this change and on main's code, on both renderers, with wl-copy typed in a terminal.
