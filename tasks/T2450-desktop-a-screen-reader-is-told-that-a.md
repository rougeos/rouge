---
id: T2450
title: Desktop: a screen reader is told that a hidden dock is away
status: in-progress
owner: t061-frost
area: kit
created: 2026-12-28
updated: 2026-12-28T20:57Z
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
- 2026-12-28T20:14Z On 07a72fe29b. The renderer's patch compiles on the pin and does what it should: without it a reader is told that the dock's apps are showing while it is away; with it none is, and each says so once as the dock comes and once as it goes (gh-52373537745). The line was still red, as the check looked too early: repaired.
  - The scale: no fault. From 1.0 s after it is called the dock is drawn as it is later, at a scale that came while it was away (pictures of gh-52373547102). The check waits now until nothing moves.
  - Compositor on arm64: 540 lines (gh-52373517962), its five faults seen by their lines (gh-52370855811, gh-52373527497).
  - Running: gh-52376622206, gh-52376631993, gh-52376641997, gh-52376650761, gh-52376660376. The pin of the 66th closes at 01:00Z.
- 2026-12-28T20:35Z Runs on 07a72fe29b, read.
  - The patch is proved: the dock's line is red without it and green with it (gh-52376631993). It goes into the pin of the 66th.
  - With it, the neighbors are green on both processors: folders 20, menubar 68 (one KNOWN on arm64, T577), switcher 12, launcher 56 (gh-52376641997, gh-52376650761), and assistive 18 on arm64. The compositor is green on x86_64 too: 540 lines (gh-52376660376).
  - Red on both processors, with and without the patch: my line on the scale, dock.away-its-scale-is-the-screen-s. Not known yet whether the check or the dock is wrong; a trial in the check's own setting runs (gh-52380219160). If the line is not right by 02:00Z it is left out of the 66th.
- 2026-12-28T20:43Z The scale's line: the dock is drawn right, the check compared too early. A picture every 0.05 s (gh-52380219160) shows the dock at rest the same to the last byte in all three cases. The line waits now until nothing changed for 3.5 s: c8b4eb8a42, only dock.py. Running: gh-52381747862 (arm64, with the scale's fault), gh-52381757406 (x86_64), gh-52381765627 (keeps the pictures it compares).
  - Two findings about the dock that hides (T780), told to the coordinator, neither repaired:
  - After a change of the screen's scale while the dock is away it took up to 2 s to come at the edge (2.05 s once, 0.5 s once). Probable cause: its program draws once a second meanwhile. Not proved.
  - As the dock comes, the item that passes the resting pointer shows its name for about a quarter of a second. Open: no pointer until it is in its place, or the strip under the dock belongs to the item above it (my lean).
- 2026-12-28T20:57Z The scale's line on c8b4eb8a42 is green on right code on both processors: the dock's part 55 passed on arm64 (gh-52381747862) and 55 on x86_64 (gh-52381757406). The pictures it compares were kept and looked at: the dock is drawn sharp at scale 2 (gh-52381765627).
  - The fault that went with it was not seen, and rightly: it told the program scale 1 as the dock left, and the compositor tells a surface its scale again with each of its commits, so that fault mends itself at once.
  - A fault that lasts is on the renderer's side: it takes a surface that left the screen for one at scale 1. Its run: gh-52384044978.
