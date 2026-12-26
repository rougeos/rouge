---
id: T1609
title: Spinner: a better standard one, the same everywhere
status: in-progress
owner: t1609-spinner
area: kit
created: 2026-12-26
updated: 2026-12-26T11:18Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T662
preview: canvas kit/t1609-spinner: Spinner: designs (compare)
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

## Thread

- 2026-12-26T11:18Z agent, iteration 1: Four spinners beside the two we have now, all moving, in every place they are needed: a button, an empty panel, beside text, a row, the menu bar, a stuck window.
  - A, Comet: a ring with a soft tail. B, Breath: an arc that grows and shrinks. C, Dots. D, Ring: today's pointer ring without its black disc.
  - I would take A. It reads as 'working' at every size; its tail is faint at 16 points in the accent color, and I would make it a little stronger there.
  - At the bottom, two buttons show the wait of 0.3 seconds before a spinner appears, so that something quick shows none.
  - With Reduce Motion it fades slowly in place.
  - your turn: which one, and what would you change?

## Done when

- [ ] The owner has compared a few designs side by side, moving, at the sizes they are used in, in light and dark, and picked one
- [ ] One component in the library, with its sizes, its color, a delay before it shows and a name for a screen reader
- [ ] The window that does not answer, the pointer and the apps use the same drawing
- [ ] It turns at the screen's rate on the drawing thread, costs nothing when it is out of sight, and has a still or slow form with Reduce Motion
- [ ] Written down in components.md and motion.md, and the apps are told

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
