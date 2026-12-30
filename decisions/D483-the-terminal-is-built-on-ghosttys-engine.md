---
id: D483
title: The Terminal is built on Ghostty's text engine
status: decided
date: 2026-12-30
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D152, D502]
specs:
  - specs/17-first-party-apps.md
---

# D483: The Terminal is built on Ghostty's text engine

The part of our Terminal that reads what programs print, and works out which letter goes where, is libghostty-vt, the library from the Ghostty terminal. It is built with its safety checks on. The window, the drawing, the keys and the interface for app authors are our own.

**Status:** decided on 2026-12-30 by the owner, answering task T2721. Not built yet.

## Context

A terminal has two halves. One reads a stream of text and control codes that has grown for fifty years and keeps the screen and its history. The other draws that screen and takes the keys. Our framework does the second. The first is large, and what it gets wrong shows in every program, so it is taken from somebody who maintains one.

The owner had named libghostty as probable when asking for a terminal (D152). D502 left it as a candidate. Four engines were tried on both processor types, and once each on a system with memory pages of 16 KiB, as an M1 laptop has.

## The options

1. **libghostty-vt 1.1.0** (chosen). Written in Zig, with a C interface. MIT.
2. **alacritty_terminal 0.26.0.** Written in Rust. Apache-2.0.
3. rio-vt 0.6.1. Written in Rust. MIT. Slow with a long history, and its interface changes often.
4. The engine of WezTerm. Written in Rust. MIT. Some output stopped it for many seconds, and it crashed with a long history.

What told the first two apart, measured on hosted machines with ARM processors:

| | libghostty-vt | alacritty_terminal |
| --- | --- | --- |
| Our own test cases right, of 79 | 77 | 67 |
| 100,000 colored lines in memory | 113 MiB | 280 MiB |
| 5 MiB of history taken in at once | 34 ms | 41 ms |
| Added to the app | 2.3 MB | 0.2 MB |
| New tool in the system's build | Zig | none |

## Why

- It had the fewest faults. Emoji made of several parts stay whole, and Alacritty's engine takes them apart.
- A long history takes less than half the memory.
- It brings the encoding of keys, the mouse and pasted text, which we would otherwise write.

## What it costs, and what is accepted

- The system's build needs the Zig compiler. D468 already allows the one compiled file that it starts from. Building it from source for ARM had not been tried when this was decided. If it does not work there, the first Terminal begins on Alacritty's engine and changes later.
- Zig guards less against errors in memory than Rust does, and this code reads whatever a program prints. A hostile program could more easily crash the window or, at worst, reach the other terminals of the same app. So it is built with its safety checks on, which cost about a third of its speed on plain text, and it is to be tested with random input.
- We write and keep up our own Rust interface to it.
- Not known when this was decided: a real Mac, its speed with pages of 16 KiB, and a build inside our own system.

No engine is named in anything that an app's author writes against, so another one can take its place without a change to the app.

## Links

- [17-first-party-apps.md](../specs/17-first-party-apps.md)
- [D152](D152-built-in-multiplexing-terminal.md), [D502](D502-terminal-and-development-images.md) and [D468](D468-zigs-one-compiled-file.md)
- Task T2721
