---
id: T2360
title: Menus: a sign for several rows that are on, unlike the check mark of a single choice
status: in-progress
owner: t2360-discs
area: kit
created: 2026-12-28
updated: 2026-12-31T01:50Z
waiting: the owner
parent: T2224
preview: canvas kit/t2360-discs: Desktop/Menu marks/Discs: try it; Desktop/Menu marks/Discs: the states
---

## Goal

Some menus have rows of which several can be on at once: the Bluetooth menu's connected devices, and the apps that may keep the screen awake. Today each such row has a check mark, the same sign that a menu uses where only one row can be chosen.

The owner in T2224's thread, 2026-12-28T10:08Z: "This is now multiple menus that have the multi checkmark pattern (the other being apps that can caffeinate I think). I'm not sure I love that pattern. When there's only one checked, people might thing that it's a mutually exclusive check (since that's how selects behave)."

And: "For the bluetooth menu that's good as-is, because this is a design system issue. Create a new task so that I can see multiple options and pick one."

First a design round: several ways, side by side, each in the two real menus.

- With no row on, one row on and several on. One row on is the case the owner named.
- Beside a menu where only one row can be chosen, so that the difference can be judged.
- Light and dark, with the pointer on a row, and with long names.

The Bluetooth menu lands as it is drawn. What the owner picks here goes into the component, and both menus get it from there.

## Choice

Which sign should a menu row have when several rows can be on at once?

Open Preview shows each in the real menus.

1. A: a disc at the row's icon
2. B: a small switch at the row's end
3. C: a checkbox at the row's end
4. D: a word at the row's end
5. E: a dot at the row's start
6. Not yet, see my note

Lean: 3

## Answer

- 2026-12-31T01:09Z option 6: Not yet, see my note

## Thread

- 2026-12-28T11:06Z agent, iteration 1: Five ways to show that several rows of a menu are on, each in the Bluetooth and Keep Awake menus with none, one and three on, beside Wi-Fi, where only one can be on.
  - A, a disc at the icon: clean, and how a Mac does it, but with none on nothing says rows can be turned on, and one disc can still read as "the current one".
  - B, a small switch: says it clearly, but is heavy and competes with the switch at the top.
  - C, a checkbox: says "as many as you like" with none, one or three on; the empty boxes are faint in dark.
  - D, a word: the menu grows wider as rows turn on, and it reads poorly beside the battery.
  - E, a dot: too quiet.
  - your turn: pick one in the question, or say what to change. My lean: C
- 2026-12-31T01:09Z owner: Disc could work, but we need bigger rows for that situation.
- 2026-12-31T01:10Z agent, state: Drawing the disc with taller rows, in the Bluetooth and Keep Awake menus.
- 2026-12-31T01:50Z agent, iteration 2: Taller rows with the sign in a disc, where several can be on. Press Open Preview.
  - The first page is to try: press the devices under Bluetooth and the apps under Keep Awake. A menu closes after a press; open it again to see what is on.
  - These rows are 40 pt high now, with a 28 pt disc. Yellow is on, gray is off. All other rows keep their height.
  - Where only one can be on, as in Wi-Fi, the check mark stays.
  - An app's icon covers most of its disc, so "on" is a yellow ring round it. That is the weakest spot.
  - It was tried with a real pointer on Linux, not in a window on a Mac.
  - your turn: Are the rows and discs right? And is the ring round an app's icon clear enough? (my pick: yes to both)

## Done when

- [ ] The owner has seen several ways to show that more than one row of a menu can be on, in the real menus, and has picked one
- [ ] The menu component draws it, and every menu of the desktop where several rows can be on uses it
- [ ] A menu where only one row can be on still has the check mark, and the two cannot be mistaken for each other
- [ ] A screen reader says which rows are on, and the rule is in the design docs

## Log

- 2026-12-28T11:06Z preview: canvas kit/t2360-menu-marks: Desktop/Menu marks/Now: a check mark; Desktop/Menu marks/A: a disc at the icon; Desktop/Menu marks/B: a small switch; Desktop/Menu marks/C: a checkbox; Desktop/Menu marks/D: a word; Desktop/Menu marks/E: a dot
- 2026-12-28T11:06Z asked: Which sign should a menu row have when several rows can be on at once? Open Preview shows each in the real menus. (1: A: a disc at the row's icon; 2: B: a small switch at the row's end; 3: C: a checkbox at the row's end; 4: D: a word at the row's end; 5: E: a dot at the row's start; 6: Not yet, see my note)
- 2026-12-28T12:47Z t2224-client: ending. kit/t2360-menu-marks 98c169074 is pushed; only the owner's pick is open.
  - Left after it: draw the picked sign in the menu component and its menus, checks, translations.
- 2026-12-31T01:09Z answered: option 6 (Not yet, see my note)
- 2026-12-31T01:10Z started
- 2026-12-31T01:12Z Iteration 2 drafted on kit/t2360-discs (de0975743c): the disc with taller rows; building the branch's native module on a hosted Mac to look at it
- 2026-12-31T01:32Z Iteration 2 (kit/t2360-discs 662264d780) drawn and looked at in snapshots, light and dark: rows of 40 with a disc of 28; checking the presses on a hosted runner
- 2026-12-31T01:49Z Iteration 2 ready for the coordinator: kit/t2360-discs bc134f6442
  - entries Desktop/Menu marks/Discs: try it, and Desktop/Menu marks/Discs: the states
  - a row that can be on beside others is 40 with a disc of 28; type check, shell tests and presses on a hosted runner passed; one spacing test fails on a file this branch does not touch
- 2026-12-31T01:50Z preview: canvas kit/t2360-discs: Desktop/Menu marks/Discs: try it; Desktop/Menu marks/Discs: the states
- 2026-12-31T01:50Z Iteration 2 posted at bc134f6442 (kit/t2360-discs), looked at by the coordinator: both entries, light and dark.
