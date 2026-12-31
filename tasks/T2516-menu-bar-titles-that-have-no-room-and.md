---
id: T2516
title: Menu bar — Titles that have no room, and menus that an app fills only as they open
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-31T04:36Z
parent: T741
preview: canvas kit/t2516-late-menus: Menu bar: more menus than fit
---

## Goal

The bar shows the menus of the app in front (T2369). Two things are missing before apps from other makers can use it, so both come before the desktop takes the name com.canonical.AppMenu.Registrar: from then on Qt and Electron take the menus out of their own windows, and the bar is the only place left for them.

Titles with no room. An app with eleven menus has its last title under the player when something plays, and on a narrow screen the last ones are cut. Nobody can reach a title that is cut.

Menus that an app fills only as they open. The bar reads a menu whole when it opens, with the menus in it. Electron fills a menu inside a menu only as that one opens, so its row is gray today.

What is there already: the reader asks an app to show its menus for the launcher's list of commands (AboutToShow), and the status icons' menus fill the empty ones in the same way (T2301).

The entry to start from is "Menu bar: the app's menus" in the canvas.

## Thread

- 2026-12-29T02:44Z agent, iteration 1: The menus of an app that has more of them than there is room for in the bar.
  - Now the last ones go under what plays, and nobody can reach them. The entry shows two ways:
  - A: those without room are in one last menu, », at the end; each opens to its side with what it holds in the bar.
  - B: what plays gives up its title first and keeps its picture and its level; the » comes only where that is not enough, as on a small display.
  - I lean to B: the menus stay where a hand finds them, and what plays shows its title again as soon as an app with fewer menus is in front.
  - your turn: A or B, or what to change (also the sign » itself)
- 2026-12-31T04:35Z owner: I'm pretty sure I've seen another version of this. Combine with the other task. The other task didn't plan for a mini version of the now playing indicator, we can make a mini version, but it will be next to the status icons, like already specced in that other task.
  - Merge with that other task, and get me to review.
- 2026-12-31T04:36Z agent: Yes: the other task is T606, and it has the mini version already. With many menus the song moves beside the status icons, and with less room only its artwork and level stay there.
  - The two designs are one now, and T606's is the one kept. The version shown here is dropped.
  - Please review it in T606: Open Preview there. Nothing more is needed here.

## Done when

- [ ] The titles that have no room in the bar can still be reached, by the pointer and by the keys, also while something plays. How that looks was designed with the owner in an entry of the canvas before it was checked
- [ ] A menu inside a menu that an app fills only as it opens shows its items, for one of our stand-ins and for an Electron app on a hosted runner. The app is asked for them as the menu around it opens, once an opening, and is told of no menu that it is open but the one that the person opened
- [ ] An app that does not answer for such a menu holds up neither the menu it is in nor the rest of the bar
- [ ] Each new check was seen to fail once, and the parts are green on arm64 and x86_64

## Log

- 2026-12-29T02:30Z started
- 2026-12-29T02:30Z Begun with the menus in a menu, on kit/t2516-late-menus over kit/t2369-bar-menus. The titles that have no room need the owner's choice of a look, so they come as an entry after it
- 2026-12-29T02:44Z preview: canvas kit/t2516-late-menus: Menu bar: more menus than fit
- 2026-12-29T02:47Z reworded item 2 of 'Done when'; it was: A menu inside a menu that an app fills only as it opens shows its items, for one of our stand-ins and for an Electron app on a hosted runner. The app is told that it opened and that it closed
- 2026-12-29T03:16Z The reader fills the menus in a menu as the one around it opens (310dae0a66 on kit/t2516-late-menus).
  - A real Electron app, 45.8.2 (gh-52435312242, arm64): a menu with two menus in it is told whole 1.6 ms after it opens, and an item two menus deep runs. Without the change the row was gray at the first opening and filled after 254 ms, not gray for good, as this task said: Electron says that the menu changed, and the bar reads it again.
  - menus.py: 113 lines pass three times on x86_64 (gh-52437205303), with the icons' own check; arm64 is running with the last two faults.
  - The first round (gh-52434010256, gh-52434030319) found a real fault: a menu that the app empties again was not asked for again. Repaired.
  - The app is asked for the inner menus and not told that they opened, since the person did not open them; item 2 says so now.
- 2026-12-29T03:26Z The first of two outside readings of the reader's half is received and judged by the coordinator; its points are with the builder.
- 2026-12-29T03:27Z One of two outside readings received and judged. Its repairs are being written
- 2026-12-29T03:30Z Both outside readings of the reader's half are received and judged by the coordinator. The repairs are with the builder; no further reading is needed unless the shape changes.
- 2026-12-29T03:30Z Both outside readings received and judged. The repairs are in 9a0ef3c092, each with a check of its own, and run now on both processors
- 2026-12-29T04:18Z The repairs passed on both processors at 9a0ef3c092: menus.py 117 three times, the icons' check 107, and each of the four faults was caught by its own check (gh-52441394190, gh-52441414277).
  - One more repair and its check are in 4c1cdf1007, which runs now with the bar's own parts and a real Electron app whose menu changes while it is open
- 2026-12-29T04:24Z The piece is with the coordinator now: its author's session has ended, its runs go on, and the coordinator reads their results.
- 2026-12-29T06:30Z assigned: kit-coordinator
- 2026-12-29T06:30Z Joined into kit/joint-70. What is left is the whole runs of that branch and its landing.
- 2026-12-31T04:36Z The owner, in the thread, 2026-12-31T04:35Z: "I'm pretty sure I've seen another version of this. Combine with the other task. The other task didn't plan for a mini version of the now playing indicator, we can make a mini version, but it will be next to the status icons, like already specced in that other task." And: "Merge with that other task, and get me to review."
  - The other task is T606. Its entry "Menu bar: many menus" holds both: what plays goes beside the status icons, then only its artwork and level are left there; the last menus go under ».
  - So the design of the titles that have no room is judged in T606 and built from there. This task keeps the menus that an app fills only as they open, which are on main.
