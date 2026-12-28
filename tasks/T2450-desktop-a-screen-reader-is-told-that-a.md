---
id: T2450
title: Desktop: a screen reader is told that a hidden dock is away
status: in-progress
owner: t061-frost
area: kit
created: 2026-12-28
updated: 2026-12-28T19:56Z
parent: T780
---

## Goal

A dock that hides (T780) tells a screen reader the same as one that is out: its items are said to be showing, where they are when the dock is out.

They can be reached and pressed, so nothing is lost for the person. What is said of the place is not true while the dock is away.

The way that was proposed: the compositor tells the surface that it left the screen, which the protocol has a message for, and the renderer tells what is in a surface on no screen as there, but not showing.

It is a change to our renderer, so it goes with a later move of its pin. It waits until the dock that hides is on main.

## Done when

- [ ] While the dock is away, a screen reader is told that its items are not showing, and can still reach and press each of them
- [ ] A surface on no screen changes in nothing else, its scale above all: a check of its own, seen red

## Log

- 2026-12-28T19:34Z started: Piece 8 is taken for the 66th, so this begins, on the same head (kit/t780-hides 4d5ecba19b). First what the renderer does today as a surface is told that it left its screen.
- 2026-12-28T19:40Z The way, on kit/t2450-away a5725997c4 (from kit/t780-hides 4d5ecba19b, pushed).
  - The compositor tells the dock's program that its surface left the screen (wl_surface.leave) as it is away, and that it is on it again (enter) with the first frame that has it. It is said by hiding.rs itself, for the layer map enters all it holds at each arranging.
  - The renderer is a proposed patch, kit/patches/rune/proposed/layer-surface-off-screen.patch: the tree of a layer surface on no screen stays and answers, and nothing in it is showing. The fork and the pin are not touched.
  - Checks written: two lines in dock_hides, two in the dock's part (what a reader is told, and the scale). Running: gh-52370845462, gh-52370855811 (five faults), gh-52370865451 (the dock's part without the patch, with it, and with a fault of the scale).
- 2026-12-28T19:56Z First runs on a5725997c4, read: red, for three reasons.
  - The renderer's patch did not compile on the pin (a second place that makes a tree lacked the new field): repaired.
  - Two of my lines in dock_hides judged wrongly: the zoomed window had not drawn its new size, and the program had the screen already, so the fault of a late one was not seen. Both repaired.
  - The dock's new line on the scale is red with the renderer as pinned: at a scale that came while the dock was away, its picture after 1.5 s is not the later one. Cause not known; a trial with pictures runs.
  - Seen by their lines: four of five faults of the compositor. Without the patch, a reader is told that all items are showing while the dock is away (gh-52370865451).
  - On d8fd9a82f4 now: gh-52373517962, gh-52373527497, gh-52373537745, and the trial gh-52373547102.
