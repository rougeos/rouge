---
id: T2060
title: Sidebar — Reorder Favorites by dragging and open the menu for a particular row
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-31T05:30Z
parent: T1690
preview: canvas kit/t2060-reorder: Sidebar: rows in another order
---

## Goal

The owner in Files T1690, 27 December 2026

“We won't do this with a button, but instead with a context menu. Both to add and remove.”

“We will need re-ordering support. Let's make sure we build dnd support at the kit level.”

With Home selected, open the context menu for Downloads to remove the shortcut. Drag Projects above Documents to change the order. Neither action opens or moves a folder.

Sidebar currently exposes selection, expansion and trailing actions. Files needs the menu to know which row was targeted and an accessible way to reorder. Reuse Kit’s drag support (D233). T1627 concerns dragging between apps.

## Choice

**Is this how a favorite is moved in the sidebar?** You asked for it in Files: "a context menu. Both to add and remove", and "We will need re-ordering support."

Open Preview shows a window like that of Files. Take a row under Favorites and pull it up or down. The row lifts under the pointer, and the others make room for it as it passes. Letting go puts it where the room is. Escape puts it back where it was. A folder with folders under it takes them along, closed while it moves.

A right-click on a row has Remove from Favorites, Move Up and Move Down. The last two are there for whoever does not drag, or cannot. "Backup" stands for a disk that is not plugged in: it stays in its place, dimmed.

I also had the other usual way built: the rows stand still, and a line shows where the row will go. In our narrow sidebar the line runs through the name of the lifted row, so I took it out.

1. Yes, as drawn
2. Yes, but the rows stand still and a line shows the place
3. Not yet, see my note

Lean: 1

## Answer

- 2026-12-31T00:57Z wrote: Gave feedback.

## Thread

- 2026-12-27T23:16Z agent, iteration 1: Iteration 1: a row of the sidebar in another order, by dragging or from its menu. Built on kit/t2060-reorder, light and dark. Dragging by touch has not been tried yet.
- 2026-12-28T00:33Z agent: A drag that starts sideways now picks the row up too.
- 2026-12-31T00:56Z owner: Yes that works for the dnd. Not sure we need up/down in menu.
- 2026-12-31T00:57Z owner: We should also let you move Home. Just won't let you remove it.
- 2026-12-31T00:58Z agent, state: Read: dragging stays, Move Up and Move Down go from the menu, and Home can be moved but not removed. On it.
- 2026-12-31T00:59Z agent: Done as you say: dragging stays as it is, the menu only has Remove from Favorites, and Home can be moved but not removed.
  - For someone who cannot drag, Option-Up and Option-Down will move the row that has the keyboard. Nothing of that shows.

## Done when

- [ ] Show a row menu for a favorite without opening its folder, including an unavailable folder. Support keyboard use.
- [ ] Show the destination between rows. Reorder inside Favorites only, preserving selection by key. Escape and invalid drops leave order unchanged.
- [ ] Let Apps know which shared controls to use and how to try the Files example.

## Log

- 2026-12-27T20:40Z assigned: t2060-sidebar-rows
- 2026-12-27T20:40Z Handed out in two steps. First the menu of a row, with the outline that is settled (T1670); it lands by itself, since Files waits for it. Then the order by dragging, which the owner sees in the canvas before its checks are written.
- 2026-12-27T20:41Z started
- 2026-12-27T20:41Z Read the code and sent the coordinator a plan for the row menu (step 1) and an outline for reordering (step 2). Waiting for the answer.
- 2026-12-27T20:46Z Step 1 written and pushed to kit/t2060-row-menu (465f1ecf6): the sidebar's rows have their menu, a row can open nothing (isOpenable), with 'row-menu-sidebar' checks. First hosted run started (gh-52169114026); nothing is verified yet.
- 2026-12-27T20:51Z T1690 found a blocking drawing error on 465f1ecf6. Both Files examples fail because Pill varies both $tone and $ring. Badge also varies $dim and $ink by inspection. The scoped types passed. Apps requested a Kit fix for both.
- 2026-12-27T20:54Z Missing, not fixed here: a screen reader has no 'show menu' action for a row (tables too).
  - The renderer offers assistive technology press and focus (and a range's steps), and nothing that reaches a secondary press.
  - Today the menu key or Shift F10 is the way. Not tracked anywhere else that I know of; the coordinator decides whether it becomes a task.
  - Drawn: Files drew its favorites on 3888a8edf, the two-fields-in-one-element error of 465f1ecf6 gone.
- 2026-12-27T21:09Z Hosted run gh-52169850503 on 3888a8edf: typecheck and npm test pass; row-menu, main and lists with no failure; row-menu-sidebar had 4 failures.
  - One real fault: after a menu closed, the ring on a disk that is away went back to the selected row, so a second Menu key was about the wrong row. Fixed in d84c5a56d.
  - One fault of the check: the open menu covered rows the check sampled.
  - Rerun started (gh-52171930074).
- 2026-12-27T21:47Z Step 1 on d84c5a56d passed its hosted checks (gh-52171930074), and 14 faults put back were each seen red (gh-52173461059, on 2dbc08164). Merged main (02f81f80a) and started the kit workflow on both architectures; not yet judged.
- 2026-12-27T22:06Z Kit workflow run 52176448562 on 02f81f80a passed on arm64, 'row-menu-sidebar' included (40 checks, no failure). x86_64 was not part of it; a run with those jobs is started.
- 2026-12-27T22:16Z Step 1 accepted by the coordinator at 02f81f80a. Sent the plan of step 2 (dragging) to the coordinator; no code yet. The x86_64 run of step 1 is still going.
- 2026-12-27T22:22Z Step 2, first drawing written (3c3d8c68a on kit/t2060-reorder): the gesture is on the list, taken from a row after 4 pt; the line and the lifted copy are drawn on the interface thread; the renderer's own edge scrolling; no renderer patch. Trial on a hosted runner, gh-52180519788: nothing is checked yet.
- 2026-12-27T22:33Z Step 1 is in the forty-sixth's tree. Step 2 begins with the drag held by the list itself, a line where the row would go, and one event at the release.
- 2026-12-27T22:40Z Step 2: the drag with the drop line stands on kit/t2060-reorder (39a1b63af), no renderer patch. Trial gh-52182041399, software and GPU painters: reorder, a parent drawn closed, Escape, a drop far aside, a fixed row, a 2 pt press and edge scrolling behave as planned. Interface thread per frame while dragging: median 1.6 ms, p95 3.9 (software painter, hosted runner). Open: the line lies across the lifted copy; a finger's pan is taken too; Move Up/Down and the spoken place; no checks yet.
- 2026-12-27T22:40Z Step 2: the drag with the drop line stands on kit/t2060-reorder (39a1b63af), no renderer patch. Trial gh-52182041399, software and GPU painters: reorder, a parent drawn closed, Escape, a drop far aside, a fixed row, a 2 pt press and edge scrolling behave as planned. Interface thread per frame while dragging: median 1.6 ms, p95 3.9 (software painter, hosted runner). Open: the line lies across the lifted copy; a finger's pan is taken too; Move Up/Down and the spoken place; no checks yet.
- 2026-12-27T22:44Z Step 1: run 52178603783 on 02f81f80a passed on x86_64 too. row-menu-sidebar 40 PASS, 0 FAIL. Seven UNJUDGED lines on x86_64, all in launches.* and onblack.*, none from this task.
- 2026-12-27T22:50Z Of the two drawings of a drag, the one where the rows make room goes on. A line has to be drawn across the lifted row's own name. A finger must still be able to scroll the sidebar: the gesture moves to a box around the list.
- 2026-12-27T22:51Z Step 2: kit-coordinator chose rows making room (#14393). The line is out of the branch, the gesture is on the box around the list's scroll view so a finger's pan stays a pan (from reading the renderer, not tried by touch), the lifted copy is drawn over the list's fade, and the sidebar tells a screen reader the new place. Making the round's pictures: gh-52183922250.
- 2026-12-27T23:05Z Step 2: the round's pictures are with kit-coordinator (kit/t2060-reorder e7d716896; runs gh-52183922250, gh-52184512477, gh-52185081145). Not yet: a real screen reader, touch, records changing mid-drag, checks.
- 2026-12-27T23:12Z Round: the coordinator's three changes made (c9211a1ef): Files' icons in the list; the row menu has Remove from Favorites, a separator, Move Up, Move Down; the sentence under the window removed.
  - The branch's native module was built (run 52185794886) and the entry renders off screen from the worktree (snapshot-mac), typecheck there 0. snapshot-mac ran npm ci in the worktree (164 MB, node_modules).
  - Checks for what does not depend on the owner's answer written (4214388b3); running with faults as hosted job gh-52185999413, not yet read.
- 2026-12-27T23:15Z preview: canvas kit/t2060-reorder: Sidebar: rows in another order
- 2026-12-27T23:15Z Round sent to kit-coordinator: rest, mid-drag, row menu (and on the first row), light and dark, from gh-52186359539. Preview set on the task with the entry.
- 2026-12-27T23:16Z asked: **Is this how a favorite is moved in the sidebar?** You asked for it in Files: "a context menu. Both to add and remove", and "We will need re-ordering support." Open Preview shows a window like that of Files. Take a row under Favorites and pull it up or down. The row lifts under the pointer, and the others make room for it as it passes. Letting go puts it where the room is. Escape puts it back where it was. A folder with folders under it takes them along, closed while it moves. A right-click on a row has Remove from Favorites, Move Up and Move Down. The last two are there for whoever does not drag, or cannot. "Backup" stands for a disk that is not plugged in: it stays in its place, dimmed. I also had the other usual way built: the rows stand still, and a line shows where the row will go. In our narrow sidebar the line runs through the name of the lifted row, so I took it out. (1: Yes, as drawn; 2: Yes, but the rows stand still and a line shows the place; 3: Not yet, see my note)
- 2026-12-27T23:55Z Step 1 is on main with f92f43261: a sidebar's rows have a menu, and a row can open nothing for now. The whole run 52187839185 was read job by job on both processor types and macOS, with none red.
  - Step 2, dragging the rows into another order, waits for the owner's answer to the round.
- 2026-12-28T00:15Z Checks and faults, gh-52187150193 (at 4214388b3 plus the aim fix): clean 23 PASS 0 red; 8 of 11 faults caught.
  - The 3 missed: two checks had passed with no row held (the pointer set off sideways), one released outside the list. Test repaired (4b5a4cb05), rerunning as gh-52193595713.
  - Behaviour found: a drag that first travels sideways takes no row. Told to kit-coordinator (#14520), not changed.
- 2026-12-28T00:33Z A drag that sets off sideways takes the row (kit-coordinator: fix, #14521). The drag's two boxes had been nested the wrong way round since the first version (wrap_scroll_area's last two values swapped): repaired in 1117495a9.
  - Behaviour part on a hosted runner (gh-52195107078): 26 PASS, 0 FAIL, with a new check that the list fills its pane (seen red at 165 of 330).
  - Module of 1117495a9 in the worktree, entry renders whole off screen. Line added to the thread. Faults rerunning (gh-52195740755), pictures (gh-52195751212).
- 2026-12-28T01:17Z Checks and faults on the current head 1117495a9 (gh-52195740755, hosted arm64): clean 26 PASS 0 FAIL; 12 of 12 faults caught, the sideways start among them.
  - Handed to kit-coordinator for reading. Not merged with main; no kit workflow run yet.
  - To do at the merge of main: four conflicts (changes.md, lists.md, Sidebar.canvas.tsx, sidebar.tsx) since step 1 landed, and the spoken place "<name>, <at> of <of>" needs its entry in the seven catalogs.
- 2026-12-28T13:59Z t2060-lists (Kit): taking the round to main with the lean, on kit/t2060-lists from kit/joint-61a; the question stays open for the owner
- 2026-12-28T14:09Z t2060-lists: on kit/t2060-lists (1fbd53864), four conflicts with main resolved, the spoken place in all seven catalogs and held by a new check. Hosted gh-52310722881 runs the checks and 13 faults. T1953, T1974 and T772 follow on the same branch (gh-52311841795).
- 2026-12-28T14:46Z t2060-lists: gh-52310722881 (old base, 1fbd53864): parts row-reorder-sidebar, row-menu-sidebar and lists 182 PASS 0 FAIL, 13 of 13 faults red for their line; npm test, typecheck, reorder unit tests pass. One red: the interface test had no example of the new reorder event; added, rerun gh-52318451784.
- 2026-12-28T15:26Z Joined head for the 63rd: 931a5a008 on kit/t2060-lists-63. Unused clone (clippy) removed; hosted run gh-52325815935 reads clippy, pictures and sidebar parts.
- 2026-12-28T15:35Z gh-52325815935 green (clippy, row-reorder-sidebar in 94/0). Head for the 63rd: 78f369911.
- 2026-12-28T15:44Z For the 64th: 7de3de5e3 (base 8f2aa4d65): a menu closed with nothing chosen no longer leaves a row to be announced; hosted run gh-52328931695.
- 2026-12-28T15:59Z Kit coordinator: on main with the 63rd build (0076a2596). Whole runs of kit and of the compositor green on arm64 but for one known line of a check (T2396); x86_64 runs on main now.
- 2026-12-28T16:13Z gh-52332533840 (857765c15) green: clean 43/0; with the dismissal not told, the pushed row is said ('Projects, 4 of 6') and that check alone goes red.
- 2026-12-31T00:57Z answered: Gave feedback.
- 2026-12-31T00:59Z The owner, in the thread, 2026-12-31T00:56Z: "Yes that works for the dnd. Not sure we need up/down in menu." And: "We should also let you move Home. Just won't let you remove it."
  - Dragging is approved as it is on main. Move Up and Move Down leave the menu.
  - They were the only way without a mouse, so Option-Up and Option-Down on a row take their place.
- 2026-12-31T01:02Z t2060-keys: Option-Up/Down, menu without Move Up/Down and movable Home written on kit/t2060-keys; checks running on hosted Linux.
- 2026-12-31T01:21Z t2060-keys: Option-Up/Down was not taken by the sidebar, window or compositor. wtype's keymap has no Alt, so vinput got a 'mods' command for the check. Runs with faults on arm64 and x86_64 started (gh-52877848115, gh-52877882535).
- 2026-12-31T01:52Z t2060-keys: arm64 clean green and faults red (gh-52877848115); the late 'brought into view' check was not red without its rule, rewritten (23ccec84ff). Rerun: gh-52881865608 arm64, gh-52881886373 x86_64.
- 2026-12-31T02:28Z t2060-keys: kit/t2060-keys at e81ffc7bff ready for review. Clean green on arm64 (gh-52884356137) and x86_64 (gh-52884382974); faults red. No kit workflow run; not merged.
- 2026-12-31T02:30Z Option-Up and Option-Down move a sidebar's row, read by the coordinator and joined into the 83rd build
  - green on both processors; each rule was seen to fail with it taken out
  - Home can be moved too, and a row that cannot be removed opens no menu
  - Files' part, taking Move Up and Move Down out of its menu, is with Apps
  - left: a real keyboard, and a screen reader, which is not told of the keys
- 2026-12-31T03:47Z On main with the 83rd build of the desktop (6d5310e686): the keys. Left: Files' part, which is Apps'
- 2026-12-31T03:49Z Files has no Move Up and Move Down to take out: they exist only in the design of T1690. Nothing is left for Apps here
- 2026-12-31T05:30Z assigned: kit-coordinator
- 2026-12-31T05:30Z Everything built is on main (the 83rd build). Nobody works on it now. Left before it closes: the keys tried on a real keyboard, and a screen reader.
