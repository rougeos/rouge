---
id: T2721
title: Terminal: the control that draws a terminal in an app
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T11:24Z
priority: high
---

## Goal

A control that shows a terminal inside an app: it draws the text, takes the keys, selects, copies and pastes. The Terminal app (T507) is built on it.

It is needed first for working on Rouge from an M1 MacBook Air that runs Rouge (the owner, 2026-12-29).

The control takes a stream of bytes and gives one back, with its size. Where the stream comes from, a development environment, is the base system's and the app's (T2354).

Which terminal engine is underneath is open (Q150; libghostty is one candidate). The first step is a short trial of the candidates with a lean, so that the owner can choose, behind an interface of our own that names none of them.

## Choice

Should our Terminal app be built on Ghostty's text engine, or on Alacritty's?

You named Ghostty's as probable when you asked for a terminal. There is no Terminal in the system yet, so nothing changes for what exists.

The engine is the hidden part that works out which letter goes where. We draw the window ourselves either way, so both look the same. We tried four engines; these two are left.

**Ghostty's, which I would take.** Emoji such as a family or a flag show correctly. A very long history takes less than half the memory.

- It needs one more tool to build the system with (Zig, already allowed for this on December 28). Building that tool from source is not yet tried for the laptop's processor, so we cannot give a date.
- It is written in a language that protects less well: a hostile program could more easily crash the window or, at worst, reach your other terminals. We would build it with its safety checks on.

**Alacritty's.** It is written in the same language as most of our system, protects better, and needs no new tool, so nothing unknown stands before the first Terminal on the laptop.

- Some emoji come apart into pieces, and a long history takes about two and a half times the memory.
- We write more of the keyboard and mouse handling ourselves.

Example: you open a terminal that has been running for days. Both show its history in well under a second. In the second, a family emoji shows as several people side by side.

If you take Ghostty's and the tool does not build for the laptop, I would start with Alacritty's and change later. That is work for us, but the Terminal app itself would not have to change.

1. Ghostty's engine (recommended)
2. Alacritty's engine

Lean: 1

## Answer

- 2026-12-30T06:18Z option 1: Ghostty's engine (recommended)

## Done when

- [ ] A trial compares the engines on arm64 with 16 KiB pages and on x86_64: license, size, speed with much output, what they draw wrong; and the owner has chosen
- [ ] Type, scroll back, select, copy and paste, resize, colors in light and dark, wide letters and accents, each checked
- [ ] A flood of output never holds up the window, and a program may set the clipboard but never read it (D435), and nothing that it prints can press a key
- [ ] The screen reader reads the lines

## Log

- 2026-12-30T04:21Z priority: high
- 2026-12-30T04:21Z The base's side, from image 31 on: Terminal gets one socket of its own, com.rougeos.Environments (os/services/environments, specs/43 sections 4 and 6).
  - Attach carries the bytes both ways on one connection: first the repeated history and a mark where it ends, then output, input, the size, and the end with its reason.
  - A session goes on without a window. A stand-in client in the service's tests speaks the whole protocol, for a trial.
  - So the control must take a long history at once without holding up its window.
- 2026-12-30T04:22Z A correction from the base: in image 31 only programs outside a sandbox reach the service; the installed Terminal gets it with T2722, for image 32.
  - Between the size in force and the end of the repeated history, the control draws only and answers nothing: a question in the old output must not be answered again.
  - A stream that stops without an end means "not known": attach again.
- 2026-12-30T04:54Z started
- 2026-12-30T04:58Z Trial of terminal engines started: four candidates behind one harness (branch kit/t2721-engines, never merges), runs 52682989009, 52682997159, 52683005541, 52683014899, 52683024334 on hosted arm64.
- 2026-12-30T05:26Z Trial: first results for all four engines on hosted arm64 and x86_64. One (rio) also ran under a 16 KiB page kernel, emulated; the other three are running.
- 2026-12-30T05:42Z Interface sketch of the control, readable now, for Terminal's authors: kit/docs/proposals/terminal-control.md on branch kit/t2721-engines (names no engine). One thing for T507: the read loop has to await the control's write before it reads again. The key table marks four choices still open.
- 2026-12-30T05:42Z Engine trial measured on hosted arm64 and x86_64, and all four under an emulated 16 KiB page kernel on arm64. Job ids and figures are in the report to the coordinator. The owner's choice is still to be asked.
- 2026-12-30T05:42Z Engine trial measured on hosted arm64 and x86_64, and all four under an emulated 16 KiB page kernel on arm64. Job ids and figures are in the report to the coordinator. The owner's choice is still to be asked.
- 2026-12-30T05:43Z asked: Should our Terminal app be built on Ghostty's text engine, or on Alacritty's? You named Ghostty's as probable when you asked for a terminal. There is no Terminal in the system yet, so nothing changes for what exists. The engine is the hidden part that works out which letter goes where. We draw the window ourselves either way, so both look the same. We tried four engines; these two are left. **Ghostty's, which I would take.** Emoji such as a family or a flag show correctly. A very long history takes less than half the memory. It costs one more tool to build the system with (Zig, which was already allowed for this on December 28). It is also written in a language that protects less well: a hostile program could more easily crash the window or, at worst, reach your other terminals. We would build it with its safety checks on. **Alacritty's.** It is written in the same language as most of our system, protects better, and needs no new tool. Some emoji come apart into pieces, a long history takes about two and a half times the memory, and we write more of the keyboard and mouse handling ourselves, so the Terminal comes later. Example: you open a terminal that has been running for days. Both show its history in well under a second. In the second, a family emoji shows as several people side by side. Changing later is work for us, but the Terminal app itself would not have to change. (1: Ghostty's engine (recommended); 2: Alacritty's engine)
- 2026-12-30T05:43Z The trial is read and accepted by the coordinator: four engines on both processor types, and once each on a kernel with 16 KiB pages. The table is in the agent's report and on kit/t2721-engines (2549886bed), which never merges.
  - Ghostty's engine had 77 of 79 cases right, Alacritty's 67. Not measured: a real Mac, speed with 16 KiB pages, a build inside the base.
  - The control's proposed interface went to the Terminal app's authors. What does not depend on the engine goes on meanwhile.
- 2026-12-30T05:44Z reworded: Should our Terminal app be built on Ghostty's text engine, or on Alacritty's? You named Ghostty's as probable when you asked for a terminal. There is no Terminal in the system yet, so nothing changes for what exists. The engine is the hidden part that works out which letter goes where. We draw the window ourselves either way, so both look the same. We tried four engines; these two are left. **Ghostty's, which I would take.** Emoji such as a family or a flag show correctly. A very long history takes less than half the memory. - It needs one more tool to build the system with (Zig, already allowed for this on December 28). Building that tool from source is not yet tried for the laptop's processor, so we cannot give a date. - It is written in a language that protects less well: a hostile program could more easily crash the window or, at worst, reach your other terminals. We would build it with its safety checks on. **Alacritty's.** It is written in the same language as most of our system, protects better, and needs no new tool, so nothing unknown stands before the first Terminal on the laptop. - Some emoji come apart into pieces, and a long history takes about two and a half times the memory. - We write more of the keyboard and mouse handling ourselves. Example: you open a terminal that has been running for days. Both show its history in well under a second. In the second, a family emoji shows as several people side by side. If you take Ghostty's and the tool does not build for the laptop, I would start with Alacritty's and change later. That is work for us, but the Terminal app itself would not have to change. (1: Ghostty's engine (recommended); 2: Alacritty's engine)
- 2026-12-30T05:44Z Control: started the engine-independent half (trait, scripted stand-in, drawing, output, replay) on branch kit/t2721-control. It does not depend on which engine is chosen.
- 2026-12-30T05:44Z Control: started the engine-independent half (trait, scripted stand-in, drawing, output, replay) on branch kit/t2721-control. It does not depend on which engine is chosen.
- 2026-12-30T06:18Z answered: option 1 (Ghostty's engine (recommended))
- 2026-12-30T06:19Z The owner chose Ghostty's engine: decision D483. The base's coordinator is asked to build Zig and the engine from source, on the laptop's processor first.
  - If that does not work there, the first Terminal begins on Alacritty's engine, as the owner was told. The control goes on; it names no engine.
- 2026-12-30T06:51Z Control, engine-independent part pushed on kit/t2721-control (c9d95738a7): the trait and a scripted stand-in, drawing, output off the window's thread, replay, and the calls back to the program.
  - The trait now hands over a view's changed rows, so that the chosen engine (D483) fits without a copy per cell; the engine holds the scroll position.
  - Both rules asked for by the Terminal app's authors hold and have checks: a pending write always settles, and the replay ends by order, not by time.
  - Not built: keys and typing, selection and copy, scrolling back in the view, the key table. Full run 52697905553 is going.
- 2026-12-30T06:56Z Apps connects the Terminal to the control (c9d95738a7) and found one fault: what was typed or copied before a reset could still arrive after it. Being repaired, with a check for each kind.
- 2026-12-30T07:18Z Control: new head 935ad07676 on kit/t2721-control. Nothing sent before a reset is heard after it, with checks that fail without the repair. Sizes now go by name, columns and rows. First run: every arm64 job passed with no FAIL line. The new head's run 52701665339 is going.
- 2026-12-30T07:18Z New head 935ad07676: what was typed, copied or resized before a reset is dropped before anyone hears it, with checks that were red without it. Sizes go by name now ({ columns, rows }), so they can not be mixed up with the Terminal's stream. Apps connected the Terminal to it, 36 checks passed. Run 52701665339 is going.
- 2026-12-30T07:22Z The base's answer: Ghostty's engine builds from source on the M1's kind of processor too (T2734).
- 2026-12-30T07:24Z The base's coordinator built Ghostty's engine from source on the laptop's processor type, with no ready-made compiler and no network (T2734): 77 of our 79 cases, as with the release's build. So the Terminal stays on it (D483); the fallback is not needed.
  - Not shown yet: with 16 KiB pages, and on x86_64 with the same patch.
- 2026-12-30T09:54Z Terminal engine, branch kit/t2721-ghostty (16eaae716c, not landed): libghostty-vt 1.1.0 is behind the control's trait, with keys, pointer, wheel, paste, selection, links.
  - In a hosted arm64 job the library built from the release archives with Zig 0.17.1; 11 of 14 engine cases passed, 3 to fix (graphemes, Control-[, one wrong expectation).
  - 50 MB of output through the control: 0.10 s plain, 0.21 s colored. 10,000 lines back: about 17 MiB.
- 2026-12-30T10:09Z Two parts are left before the owner can open a preview with the new engine: an entry that names the features its module needs, and the workflow for the Mac's module taking them. They are the engine agent's next step, after the engine's remaining red cases.
- 2026-12-30T10:21Z Terminal engine, branch kit/t2721-ghostty (f8c32da452, not landed): on kit-coordinator's request, a canvas entry's app can now name the module's features for Open Preview, and kit-mac-module takes a features input (the list is in the module's name and stamp).
  - The macOS module checks pass locally (90 run, 9 skipped). The workflow itself and Open Preview with a feature are not run yet.
  - Waiting on a hosted macOS build for the first off-screen look (T507) and a hosted arm64 run of the engine and view checks.
- 2026-12-30T11:24Z The library's preparing in the workflow is repaired on kit/t2721-ghostty (268b2cffe5): my own step to mark the library's stack failed there; it is gone, and the module's link refuses an executable stack instead (checked in a hosted arm64 job: GNU_STACK RW).
  - Still red: 3 of 4 view checks. After output is drawn, the check's keys and pointer reach nothing; keys sent with a frame after each do. A run is going to see whether it is the check or the control.
