---
id: T444
title: Input in order: a click or a key right after another waits for the app's answer to the first
status: in-progress
owner: click agent
area: kit
created: 2026-12-22
updated: 2026-12-22T09:01Z
---

## Goal

A click or a key that comes while the app is still answering the one before it is judged against the screen as it was, not as the app is about to make it. So the second of two quick inputs can be lost or go to the wrong control.

Found in T440, measured on the remote machine with real pointer and key input, 20 tries each:
- a click that enables a control, then a click on that control in one burst: the second click lost 20 times of 20;
- 10 ms apart: 0 of 20 lost on an idle machine, 10 of 20 with every core busy; 20 ms or more apart: none lost;
- Space on a control that enables a group, then Tab, in one burst: Tab skipped the group 16 times of 20.

For a person on an idle machine the window is under 10 ms. It widens when the app's answer is slow (a heavy render, a loaded or slow machine), and typing ahead on the keyboard meets it first. A native app would handle the second input after the first one's handler.

Why: the interface's thread decides where a press or a key goes from the tree it has; the app's change in answer to the first input arrives later.

The first step is a design, not code: what waits for what (presses and keys held while the app has an answer outstanding, with a bound), what never waits (pointer motion, scrolling, the window's own controls), and what it costs in delay.

## Done when

- [x] A written proposal to the coordinator: the options, what each costs in input delay, what the bound is and what happens when it runs out, and whether it is a change on our renderer fork.
- [ ] After the coordinator's word: discrete input is handled in order with the app's answers; T440's reproduction, kept as a check, passes with both inputs in one burst, for the pointer and for the keyboard.
- [ ] Pointer motion and scrolling are no slower: measured.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T08:24Z started
- 2026-12-22T08:24Z Started the written proposal (design only, nothing built), on the coordinator's word.
  - Read where input enters the renderer's host (its window event handler, where pointer motion is already held and coalesced per turn), the hook our backend has before routing (it can drop an event but not hand it back later), and our busy state.
- 2026-12-22T08:25Z Sent the written proposal to the coordinator.
  - The pick: a press, a key or an input method's text that comes while the app has an answer outstanding is held, with everything after it in order, in the renderer's host. It is judged once the app has answered and its tree is laid out.
  - No delay when nothing is outstanding. Motion and scrolling never start a hold.
  - The window's own controls and move bar are the compositor's (AppKit's on macOS), so they are never held.
  - The bound is the busy limit. Past it, held keys stay queued until the app answers (type-ahead through a stall), and presses are taken by the busy layer, as now.
  - A patch on our renderer fork's host, with a hook our backend sets, handed under kit/patches/rune/proposed/.
  - Type-ahead into a window that another process opens is the compositor's; I proposed it as its own task.
  - Four questions for the coordinator, on the bound, keys into a field, across windows and macOS.
- 2026-12-22T08:25Z checked: A written proposal to the coordinator: the options, what each costs in input delay, what the bound is and what happens when it runs out, and whether it is a change on our renderer fork.
- 2026-12-22T08:26Z The proposal came (2026-12-22, by message; to be written to kit/docs/proposals/). The coordinator's choices, its own design and not the owner's word:
  - Discrete input (a press, a release, a key, text) that arrives while the app has an answer outstanding is held in order in the renderer's host and judged against the tree once the app has answered. Nothing waits when nothing is outstanding. Motion and scrolling never start a hold.
  - The bound is the busy limit (1 second): past it, held keys stay queued and arrive when the app answers; presses are taken by the busy layer, as today.
  - Keys into a focused field keep strict order. The cost is accepted with a measurement attached: in a real app, typing at 15 keys a second must show no added delay, loaded machine included; if it does, the choice is opened again.
  - Type-ahead across a window opening is the compositor's and is T455; routing between several windows of one process waits until an app has two.
  - macOS is checked on the test machine before landing.
  - It is a patch of 200 to 300 lines on our renderer fork, which every later move of the fork carries; accepted, with its checks listed beside the patch.
  - Build starts when T440 is on main.
- 2026-12-22T08:28Z The coordinator took the proposal's picks as the design (2026-12-22): the busy limit as the bound, with keys kept through a stall; strict order; the launch case as its own compositor task (T455); macOS checked on the test machine before landing.
  - Wrote it as kit/docs/proposals/held-input.md on branch kit/t444-held-input, with the coordinator's conditions: the typing, drag and key-repeat checks, and the code paths that keep the compositor's close, move and shortcuts out of the queue.
  - Building starts once T440 is on main.
- 2026-12-22T09:01Z Building, on the coordinator's word (T440 is on main as 74b72dee).
  - First the typing check, as asked: a hold trace in the backend (KIT_HOLD_TRACE) logs, for each key, how long strict order would hold it. Each event sent to the app is followed by a ping, so the app's answer is known as soon as it comes.
  - New behaviour part held-typing: 45 keys at 15 a second into the Tasks app's answer field and into a field whose change handler takes 30 ms, idle and with every core busy.
  - Running on the remote build machine (20261222-090109-e768).
