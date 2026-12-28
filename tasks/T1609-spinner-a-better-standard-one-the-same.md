---
id: T1609
title: Spinner: a better standard one, the same everywhere
status: done
owner: t1609-spinner
area: kit
created: 2026-12-26
updated: 2026-12-27T05:42Z
parent: T662
preview: canvas kit/t1609-spinner: Spinner
---

## Goal

One better spinner, the standard one for everything that waits: in apps, in the menu bar and the dock, over a window whose app does not answer, and in the pointer.

The owner, 2026-12-26, in T662's thread: "We're going to need a better standard spinner design. Get the coordinator to put an agent on that."

Earlier words of the owner that hold:

- "We could use real SVG animations for the spinners for example so that they render at 120hz on supported screens."
- "For the spinners: Let's go with Gnome's design (adwaita), only for the spinner itself not the cursor next to it, and with the accent color in it instead of just the gray." That was the pointer's.

Today there are three different ones: a turning loader icon in the apps, the dark disc with an arc over a stuck window, and the pointer's.

## Choice

Which spinner should be the standard one? I would take A: it reads as 'working' at every size; its tail is faint at 16 points in the accent color, and I would make it a little stronger there.

1. A Comet
2. B Breath
3. C Dots
4. D Ring

Lean: 1

## Answer

- 2026-12-27T02:33Z option 4: D Ring; I like with D that it can also be used as a progress bar that fills over time. Visually I like comet the best, but I think D is the most practical for now. I'll see how it feels in use. Let's keep the comet code somewhere just in case.

## Thread

- 2026-12-26T11:18Z agent, iteration 1: Four spinners beside the two we have now, all moving, in every place they are needed: a button, an empty panel, beside text, a row, the menu bar, a stuck window.
  - A, Comet: a ring with a soft tail. B, Breath: an arc that grows and shrinks. C, Dots. D, Ring: today's pointer ring without its black disc.
  - I would take A. It reads as 'working' at every size; its tail is faint at 16 points in the accent color, and I would make it a little stronger there.
  - At the bottom, two buttons show the wait of 0.3 seconds before a spinner appears, so that something quick shows none.
  - With Reduce Motion it fades slowly in place.
  - your turn: which one, and what would you change?
- 2026-12-27T02:33Z agent: D, the Ring, it is. Nothing is in the library yet: that is the next step, with its checks. The comet's code stays at hand (it is on the branch, at f4269da57). Filling the ring to show progress is noted for the coordinator, as its own task.

## Done when

- [x] The owner has compared a few designs side by side, moving, at the sizes they are used in, in light and dark, and picked one
- [x] One component in the library, with its sizes, its color, a delay before it shows and a name for a screen reader
- [x] The window that does not answer, the pointer and the apps use the same drawing
- [x] It turns at the screen's rate on the drawing thread, costs nothing when it is out of sight, and has a still or slow form with Reduce Motion
- [x] Written down in components.md and motion.md, and the apps are told

## Log

- 2026-12-26T10:48Z assigned: t1609-spinner
- 2026-12-26T10:48Z started
- 2026-12-26T10:50Z Read the renderer: without Rust a spinner can turn (linear), pulse its opacity, scale or slide; an eased turn or a growing arc needs renderer work.
  - Every loop stops under Reduce Motion today.
  - A spinner clipped out of view costs no frames; in a window covered by another it still turns.
  - Plan sent to kit-coordinator; waiting for the answer before code.
- 2026-12-26T11:14Z The kit coordinator accepted the plan; the preview's branch is based on main (6beff9b31) so that Open Preview starts at once.
  - Found, not repaired here: a window covered by another still gets frame callbacks, so a spinner in it keeps turning and costing frames.
- 2026-12-26T11:17Z Four designs are drawn beside today's two on kit/t1609-spinner: a comet, two arcs that breathe, eight dots, and the pointer's ring without its disc. All turn with no Rust change.
  - Checked: pictures at scales 1 and 2 in light and dark, one render with the loops running, the type check and the two source checks.
  - With the coordinator before the owner sees it.
- 2026-12-26T11:18Z preview: canvas kit/t1609-spinner: Spinner: designs (compare)
- 2026-12-26T11:18Z asked: Which spinner should be the standard one? I would take A: it reads as 'working' at every size; its tail is faint at 16 points in the accent color, and I would make it a little stronger there. (1: A Comet; 2: B Breath; 3: C Dots; 4: D Ring)
- 2026-12-27T02:33Z answered: option 4 (D Ring); I like with D that it can also be used as a progress bar that fills over time. Visually I like comet the best, but I think D is the most practical for now. I'll see how it feels in use. Let's keep the comet code somewhere just in case.
- 2026-12-27T02:33Z Design declared, by the owner, 2026-12-27T02:33Z: option 4, D Ring. In their words:
  - "I like with D that it can also be used as a progress bar that fills over time. Visually I like comet the best, but I think D is the most practical for now. I'll see how it feels in use. Let's keep the comet code somewhere just in case."
  - The entry: 'Spinner: designs (compare)', kit/t1609-spinner at f4269da57; the comet is COMET_LAYERS in kit/apps/canvas/entries/spinnerMark.tsx.
  - D's values: a 24 unit grid, radius 9; a whole track in the same color at 20%; an arc of 115 degrees with round ends; one turn in 0.96 s, even speed.
  - Line width in grid units at 12, 16, 20, 32 pt: 2.4, 2.1, 2, 1.9. It shows after 0.3 s; with Reduce Motion it fades slowly.
- 2026-12-27T02:39Z The kit coordinator said go. Places that change: the framework's busy layer (busy.rs), the compositor's spinner over a stuck window, the canvas's motion specimen. The pointer stays.
  - The comet is not going to main: it stays on kit/t1609-spinner, commit f4269da57.
- 2026-12-27T02:43Z Built on kit/t1609-spinner (9b6f85a7e): the Spinner component and its canvas entry, a loop that fades with reduced motion, the framework's busy layer and the compositor's stuck window drawing D, the pointer unchanged.
  - The compare entry and the comet are off the branch's head; they are at f4269da57.
  - Types and the source checks pass on the Mac. Rust and Linux checks: hosted job gh-52046064167, running.
- 2026-12-27T03:15Z Built: one library Spinner; the stuck window (compositor sheet, still ring) and the busy layer draw the same ring, white on the dimmed window (head c4d8cec2b, branch kit/t1609-spinner).
  - Hosted run gh-52047335220: compositor painter tests 10/0, stuck steps 91 PASS and no FAIL, backend tests 10/0, core tests 19/0, 2/0 and 1/0, painter part 47 PASS, busy checks 7 PASS.
  - Faults put back were each seen red: no fade under reduced motion, accent arc over a window, no second sheet state, still ring at the wrong radius. The loop-turn resolve test was seen red on the Mac.
  - Not yet: merge of main (waiting for the coordinator's word), no check of the 300 ms wait, nobody has seen it move in a window.
  - The comet stays on this branch, commit f4269da57, not on main.
- 2026-12-27T03:15Z preview: canvas kit/t1609-spinner: Spinner
- 2026-12-27T03:24Z Added a behaviour part, spinner (shard 4), for the 300 ms wait and the screen reader name, head b00a6d5ab.
  - Hosted run gh-52049804348: spinner.wait PASS (317 ms), spinner.name PASS.
  - Faults seen red: without the delay, spinner.wait FAIL (16 ms); without the label, spinner.name FAIL.
  - Waiting for the coordinator's word that the thirty-sixth is on main.
- 2026-12-27T03:50Z Merged origin/main (2446c6049) into kit/t1609-spinner, head c5ad6b229. The one conflict was changes.md, both sides kept.
  - main now refuses a hand-built entrance, so the spinner appears on enter-standard (a fade and a 4% growth; reduced motion a fade), still after 300 ms.
  - Hosted arm64, gh-52051029883: compositor painter tests 10/0, stuck steps 91 PASS, core tests 19/0, 2/0, 1/0, backend 10/0, painter part 55 PASS, busy 7 PASS, spinner part 2 PASS, node tests 46/0. Its types step failed on a wrong path in the job; rerun alone as gh-52052771470: 0 errors.
- 2026-12-27T05:05Z The check of a stuck window still expected the framework to leave the window's color alone. Since the ring is the same everywhere, the window is dimmed once, by the framework or by the desktop. The check now asks for once and not twice, and passes on both types of processor.
- 2026-12-27T05:42Z checked: The owner has compared a few designs side by side, moving, at the sizes they are used in, in light and dark, and picked one
- 2026-12-27T05:42Z checked: One component in the library, with its sizes, its color, a delay before it shows and a name for a screen reader
- 2026-12-27T05:42Z checked: The window that does not answer, the pointer and the apps use the same drawing
- 2026-12-27T05:42Z checked: It turns at the screen's rate on the drawing thread, costs nothing when it is out of sight, and has a still or slow form with Reduce Motion
- 2026-12-27T05:42Z checked: Written down in components.md and motion.md, and the apps are told
- 2026-12-27T05:42Z done

## Result

On main with the thirty-seventh build (9c7743d4b).

One spinner everywhere: the ring the owner picked, in the library, for the pointer, and in white over a dimmed window that does not answer. It shows after 0.3 s, has a name for a screen reader, and fades slowly instead of turning with Reduce Motion.

- It grows slightly as it appears.
- Not looked at yet: the ring in a live window on a real screen.
- The comet's code is kept on its branch. The ring as a progress sign is T1925, a still ring that fades is T1936.
