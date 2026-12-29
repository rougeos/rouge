---
id: T2450
title: Desktop: a screen reader is told that a hidden dock is away
status: done
owner: t061-frost
area: kit
created: 2026-12-28
updated: 2026-12-28T22:49Z
parent: T780
---

## Goal

A dock that hides (T780) tells a screen reader the same as one that is out: its items are said to be showing, where they are when the dock is out.

They can be reached and pressed, so nothing is lost for the person. What is said of the place is not true while the dock is away.

The way that was proposed: the compositor tells the surface that it left the screen, which the protocol has a message for, and the renderer tells what is in a surface on no screen as there, but not showing.

It is a change to our renderer, so it goes with a later move of its pin. It waits until the dock that hides is on main.

## Done when

- [x] While the dock is away, a screen reader is told that its items are not showing, and can still reach and press each of them
- [x] A surface on no screen changes in nothing else, its scale above all: a check of its own, seen red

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
- 2026-12-28T21:11Z The scale's line does not see the lasting fault either (gh-52384044978: 55 passed with it in). The cause is not known. By reading, the renderer would then draw the dock at scale 1 until it is told another, and the line should see that. A trial with the same fault keeps the pictures and the program's traffic: gh-52386400618.
- 2026-12-28T21:17Z The renderer's part and the dock's are on the joint tree of the 66th build (c8b4eb8a42, pin-2026-12-28f). Open: the line on the scale, which was not seen red yet.
- 2026-12-28T21:22Z Why the scale's line saw neither fault is known (trial gh-52386400618, with the program's traffic beside the pictures): the check had a hole. It took the dock for gone as its picture was gone and called it back at once, before the movement had ended. So the program was never told between the two pictures that it left, and nothing that hangs on leaving could show.
  - Repaired in the check alone at 647b008275 (kit/t2450-away): the dock is away for 2.5 s in between.
  - Runs: gh-52388362082 (the renderer's fault, must be red), gh-52388371702 (arm64) and gh-52388380423 (x86_64) on right code.
- 2026-12-28T22:05Z The repaired scale line (647b008275) is proved: red, alone, with the renderer's fault (gh-52388362082); green on arm64 (gh-52388371702, 55 passed) and on x86_64 (gh-52388380423).
  - The run on x86_64 is not green as a whole: dock.nobody-could-be-asked is red in it, 54 passed. That line is of piece 9 and has a desktop of its own; it was green in 29 kept runs. The cause is not known yet. The same commit runs again on x86_64 (gh-52395405815), and a trial repeats that part 14 times, with and without load (gh-52395416233).
- 2026-12-28T22:06Z checked: While the dock is away, a screen reader is told that its items are not showing, and can still reach and press each of them
- 2026-12-28T22:06Z checked: A surface on no screen changes in nothing else, its scale above all: a check of its own, seen red
- 2026-12-28T22:06Z The repaired scale line is on the tree of the 66th (5805b7bea2 on kit/joint-66), and the renderer's patch is in its pin (pin-2026-12-28f). Both items hold: the reader's line was red without the patch and green with it (gh-52376631993), and the scale has a line of its own that was seen red (gh-52388362082).
  - The red line dock.nobody-could-be-asked is not of this task; t2414-reader-press leads on its cause, and gets the table of the trial gh-52395416233 from here.
- 2026-12-28T22:26Z The same commit ran again on x86_64 and is green whole: 55 passed (gh-52395405815).
  - The trial of dock.nobody-could-be-asked did not bring the fault back in 14 turns, 9 of them under load (gh-52395416233). Its table is with t2414-reader-press, who leads on the cause.
- 2026-12-28T22:49Z done

## Result

On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.

A screen reader is told that the items of a hidden dock are not showing.
