---
id: T444
title: Input in order: a click or a key right after another waits for the app's answer to the first
status: queued
owner: click agent
area: kit
created: 2026-12-22
updated: 2026-12-22T06:55Z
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

- [ ] A written proposal to the coordinator: the options, what each costs in input delay, what the bound is and what happens when it runs out, and whether it is a change on our renderer fork.
- [ ] After the coordinator's word: discrete input is handled in order with the app's answers; T440's reproduction, kept as a check, passes with both inputs in one burst, for the pointer and for the keyboard.
- [ ] Pointer motion and scrolling are no slower: measured.
- [ ] Checked by the coordinator and on main.
