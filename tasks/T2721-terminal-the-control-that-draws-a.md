---
id: T2721
title: Terminal: the control that draws a terminal in an app
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T23:24Z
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
- 2026-12-30T14:05Z The three red view checks were the check, not the control: it drew no frame after a key, and its window never had the keyboard, so each press was the one that brings a window forward, which the control ignores (D213).
  - All 4 view checks pass in a hosted arm64 job (52764042289). Key to the frame with its echo: median 1.0 ms, on 22 rows of 78 columns.
- 2026-12-30T14:06Z The coordinator has read how the Terminal preview gets its module: accepted at f9dbcf616b. Once the module's run is green, Apps may show the preview (T507).
- 2026-12-30T14:07Z The framework's side of fetching the engine from the base is on kit/t2721-ghostty (b087178155): the base's script will say the library's tag, the build job pulls that image and runs the engine's and the view's checks with it, and a missing tag is said in one sentence.
  - Until the base's script is in the tree, that stage prints UNJUDGED.
  - Tried against a stand-in registry only (4 checks); no real pull yet.
- 2026-12-30T14:29Z Seen: the engine draws a program's output, light and dark, with the very module a preview fetches (hosted Mac, 52769731521; module of run 52766145712, its stamp matched).
  - Found on the way: the fetch could not find a module with a feature in its name (repaired at f0c4f3cb14, with a test), a canvas snapshot that drew nothing passed (now fails), and a module built by hand with the engine could be taken for the workflow's (now not stamped).
  - Which library: the one tests/ci/terminal-engine.sh builds, not the base's.
- 2026-12-30T14:29Z The coordinator looked at the pictures drawn off screen with the module that the preview fetches, light and dark: right. Apps shows the preview to the owner in T507.
  - For later: lines of drawn boxes are a touch brighter where two cells overlap.
- 2026-12-30T14:51Z The base's build of the engine is pulled by its tag and used, on arm64 (52771071906) and x86_64 (52771099898): the engine's 16 checks and the view's 4 pass, the native module links with no executable stack, and the library has the same 211 public names as our own build.
  - A missing tag ends in one sentence that names it.
  - The tool and the base's files were taken from the base's branch in the job only; they reach main with image 33, and the kit workflow's stage stays UNJUDGED until then.
- 2026-12-30T15:25Z Apps, T507 and T1031. OS measured a 10 s stall in Neovim 0.11 when Terminal stays silent on a clipboard read. At 07d43c380f the engine test only rejects the known payload, so silence passes. The device attributes callback lists color alone.
  - Require an immediate, empty OSC 52 reply to a live read, no replay effect, and text copies with either c or an empty selector as sent by tmux. Check that DA1 includes 52 and XTGETTCAP answers Ms. Apps will check the installed editor and tmux.
- 2026-12-30T15:38Z A program's copy (OSC 52) now reaches the clipboard from the terminal that has the keyboard, in the window that has it, and from nowhere else; a read gets the empty form at once; DA1 lists 52.
  - The library already did the decoding, the empty answer and the answer for Ms. It did not hold to the selection letter or to how the sequence ended: the framework does, from the library's own parser.
  - Checks on arm64: engine 19, hostile 2, control 24. Five of them are red without the change.
  - Main at Build 81 (c0b80c9d85) is joined into the branch (512baa0917); hosted checks on both processors and a full kit run are under way.
- 2026-12-30T20:21Z Full kit run with x86_64 is green at 668961b056 (52818897628), Build 81 joined.
  - The first run (52782628283) had two reds: one clippy finding of this branch, repaired, and one zoom check that does not touch the terminal and passed in the second run.
  - Engine, hostile, control and view checks pass on both processors on the joined tree (52782646998, 52782667434, at 512baa0917).
  - UNJUDGED until image 33 brings the base's tag tool: the kit workflow's terminal-engine stage, so that run compiles and checks nothing with the engine.
- 2026-12-30T20:25Z assigned: kit-coordinator
- 2026-12-30T20:25Z The engine is read by the framework's coordinator, accepted, and joined into the 82nd build's branch (fb0efc685d). Its full run 52818897628 is green. Until an image brings the engine's library the control still runs on its stand-in.
- 2026-12-30T20:35Z The framework's Rust tests on the joined branch (68e616cf9f) pass on arm64, none failing (gh-52833243571). Two tests that need the engine's library stay for the image's pull.
- 2026-12-30T20:35Z Correction to the entry before: this run does not build the engine itself (it needs the library), so it says nothing of the engine's own tests. Those passed on both processors on the engine's own branch, and run again in the framework's workflow once the image's library can be fetched.
- 2026-12-30T21:56Z Both outside readings of the control are in, and a second round of changes has begun from them. The control ships in no app yet and its engine is off, so the 82nd build does not wait for it. It is finished before Terminal ships.
- 2026-12-30T22:24Z Second round of the control: changes and checks under way.
- 2026-12-30T22:57Z Second round of the control: committed on kit/t2721-second-round; the engine, core and view checks are running on hosted arm64 and x86_64.
- 2026-12-30T23:04Z Second round of the control: the engine, core and view checks and the session tests passed on hosted arm64 and x86_64. Branch kit/t2721-second-round is ready for the coordinator's reading; the whole workflow has not been run.
- 2026-12-30T23:05Z Second round read whole by the coordinator at 43418a13e7: right, and goes into the 83rd build. No prop or method changes for an app; its author's note is in kit/docs/changes.
  - Drawing a very large screen takes 11 to 15 ms where it took up to 4 s; an ordinary one a tenth of what it took.
  - Checked on both processors; the framework's whole workflow follows with the build. Not tried in a real window.
  - One point is a task of its own (a handle that is never shown keeps its terminal).
- 2026-12-30T23:24Z What is built of this is on main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build, which OS decides. Open for the points left under "Done when".
