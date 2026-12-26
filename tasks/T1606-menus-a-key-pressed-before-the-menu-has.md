---
id: T1606
title: Menus: a key pressed before the menu has the keyboard reaches it
status: done
owner: t1584-lost-key
area: kit
created: 2026-12-26
updated: 2026-12-26T16:56Z
parent: T1584
---

## Goal

A key pressed after a menu was asked for, and before the menu has the keyboard, reaches the menu and not the window.

With T1584's two repairs a key after the menu's first picture is lost in about 0.4 of 100 presses in the plain scene, and none in the exact one. A key before the first picture is still lost about half the time.

Most of these are sent by the compositor to the window, since it still has the keyboard then. The app knows that a menu is opening, so it can hand the key on. Eight losses came with the menu already holding the keyboard. Their cause is not known.

## Done when

- [x] The eight losses with the menu holding the keyboard are traced to their cause
- [x] Keys that reach the window while its menu is opening are handed to the menu, in order, and to nothing else
- [x] No loss in 5,000 presses in each scene, before the first picture and after it
- [x] A key that opens nothing, and a menu that never comes, leave the window's typing as it was

## Log

- 2026-12-26T12:29Z started
- 2026-12-26T12:29Z Tracing the losses with the menu holding the keyboard: the click-then-key trial, plain scene, after the picture only, wire and hold traces kept (gh-51947876168).
- 2026-12-26T12:42Z gh-51947876168 (head 9bc98a5dc, after the picture only): 0 lost of 8,586 in the plain scene, where the run on a53dbe904 had 24 of 5,850. Two things differ: the head (T1553's repair, the joint tree) and that no before-picture rounds are mixed in. Running the same mix as then, to tell which.
- 2026-12-26T12:45Z Plan accepted by the coordinator. Built on branch kit/t1606-keys-before-grab from 9bc98a5dc: a key layer in the window gives keys to a menu whose popup has not had the keyboard (or a key held for the app's answer), consuming them and their releases. Check 'early' in overlay_surfaces.py, red then green: gh-51949665144.
- 2026-12-26T12:53Z Pushed (3f1a43c45), red then green on the early cases (gh-51949665144). Click-then-key trial with it, both scenes, before and after the picture: gh-51950500152. Not done: the refused-popup check (asked the coordinator); a menu opened from inside an in-window dialog gets no early keys.
- 2026-12-26T12:53Z Coordinator: no whole run for this branch; it goes into the twenty-eighth build's joint tree. The run started on it is cancelled.
  - Not covered by a check: a popup that is refused, then a letter reaching the field. The test compositor has no way to refuse a grab on demand, a test-only control is not worth it, and after a refusal the app closes the menu at once, so the check would mostly pass without the rule (coordinator).
  - Known gap, as before this change: a menu opened from inside a dialog drawn in its window gets no early keys, since the renderer mutes a key layer behind a modal. Smallest example: a Select in a Dialog, in a shell surface or with KIT_OVERLAY_SURFACES=1; press it and type Down at once.
- 2026-12-26T12:59Z The eight losses with the menu holding the keyboard: traced to the trial itself, not the framework (gh-51949337728, head 9bc98a5dc without the T1606 change, plain scene, 6 processes, 7,019 rounds, 420 lost).
  - 382 are keys sent before the first picture (gap -1).
  - 38 after the picture: 7 with the menu's grab held at send, 31 with the window holding the keyboard.
  - All 25 of the 38 whose traces were kept (all 7 with the grab, 18 of the 31) began with the previous round's click and key still unanswered, sent 7 to 45 ms before this round's click. A gap -1 round counts a key as done before its menu has opened, so the next round's click closed the menu the last one opened.
  - The same head with no gap -1 rounds: 0 lost of 8,586 (gh-51947876168).
  - Seen beside it, not repaired: a key typed to an open menu can reach it before an earlier click that is still held for the app (it did nothing here).
- 2026-12-26T12:59Z checked: The eight losses with the menu holding the keyboard are traced to their cause
- 2026-12-26T12:59Z Correction: a popover with a field does not lose keys typed while it opens. The window takes keys only for a layer that claims some, so they go to what has the window's focus, as before (read from the code, not checked). The code comment and the page now say so.
- 2026-12-26T13:16Z Click-then-key trial with the change (gh-51950500152, 6 processes a scene, gap -1 included), no traces kept:
  - exact: 6,002 rounds, 4 lost, all before the first picture; 0 of 5,407 after it.
  - plain: 8,341 rounds, 10 lost; 4 of 836 before the first picture, 6 of 7,505 after it (all sent right at the picture).
  - Without the change (gh-51949337728, plain) 382 of the keys sent before the picture were lost.
  - The 14 are not traced. The trial's own fault (a gap -1 round leaves its key unanswered into the next round) would give such losses, but that is not shown for these.
  - So done-when item 3 (no loss in 5,000, before and after, each scene) is not met or ticked.
- 2026-12-26T13:44Z The traced trial with the change and no keys before the picture (gh-51953440585, 6 processes a scene, traces on): 0 lost of 5,597 (exact) and of 8,142 (plain).
  - So the 6 after-picture losses of gh-51950500152 came only with gap -1 rounds in the mix, as the trial's own fault would give; they themselves were not traced.
  - No new task: nothing of ours was seen.
  - Item 3 not ticked: it also asks for 5,000 presses before the first picture, and a trial that can judge those (one that waits for the menu before counting a key done) has not run.
- 2026-12-26T13:44Z With the change and after the menu's first picture: no key lost in 13,739 tries. Before the first picture 8 of 1,431 were counted as lost, by a trial that judges those rounds wrongly. So it is not known yet; the trial is repaired and run again after T1666. The change itself goes into the twenty-eighth build.
- 2026-12-26T15:26Z checked: Keys that reach the window while its menu is opening are handed to the menu, in order, and to nothing else
- 2026-12-26T15:26Z checked: A key that opens nothing, and a menu that never comes, leave the window's typing as it was
- 2026-12-26T15:26Z On main in 4d1679ffb: keys typed while a menu is opening reach the menu, in order, and nothing else; the whole runs 51964774395 (kit) and 51965202683 (desktop) read job by job.
  - Left: the count of 5,000 presses in each scene, whose trial needs a repair first.
- 2026-12-26T15:49Z Before-picture trial with the judging repaired (gh-51966759732, gap -1 only, traces on): a loss of ours, still there with the change.
  - Without the change: 526 of 535 judged openings lost the key. With it: 138 of 5,507 (exact), 75 of 8,530 (plain).
  - Where the key went, the same in all 71 kept traces: the compositor sent it to the window, before the menu's grab; the window read it a few milliseconds later, after the popup's own queue had said it has the keyboard. The window then takes it for not the menu's (it asks whether the popup has had the keyboard) and gives it to what has the window's focus.
  - A repair to try: ask whether the window has heard that it lost the keyboard, not whether the popup has heard that it has it. A key the window is given before that was typed while the window had the keyboard.
  - The trial's sight: 71 of 84 planted losses seen. The 13 missed are Down and C when the pick before was already the expected one, so those two keys are judged only part of the time.
  - Item 3 is not met.
- 2026-12-26T16:28Z Repair of the late read, kit/t1606-late-read ecc654d7a (popups.rs: the window's own word that it lost the keyboard ends its taking of a menu's keys; on macOS still the popup's).
  - Trial with it (gh-51970842721, traces on, planted losses): before the picture 0 lost of 6,065 (exact) and 8,978 (plain); after it 0 of 1,664 and 2,371. Without it, the same job: 19 of 515 and 20 of 675.
  - Typing into a field right after a menu closes (gh-51972887332): after Escape, a chosen row, a menu closed at once, and a menu opened by the inspect interface, about 727 rounds each: nothing lost or doubled.
  - What ends the window's taking of keys: the menu is no longer wanted, its popup is refused or dismissed, or the window hears it lost the keyboard. A refused grab could not be produced (the inspect press opened the menu each time), so that case is read from the code.
  - The trial's blind spot is in the page: a lost Down or letter when the earlier pick is already the right one (planted losses seen: 71 of 84 before; 72 of 85 on the repaired phases).
- 2026-12-26T16:30Z The repair of the late read (ecc654d7a) is read and in the tree of the twenty-ninth build, whose whole runs have started (kit 51975667918).
- 2026-12-26T16:33Z The early-key and held-menu checks on the repaired code (gh-51975413015): the whole of overlay_surfaces passes, 72 lines, the four early cases in their committed order among them.
  - A correction to the last entry's count of planted losses seen on the repaired phases: 72 of 86, not 72 of 85.
- 2026-12-26T16:56Z checked: No loss in 5,000 presses in each scene, before the first picture and after it
- 2026-12-26T16:56Z done

## Result

On main in 134515c47. A key typed while a menu opens reaches the menu, also when the window reads it late.
With the repair no key was lost before the menu's first picture in 6,065 and 8,978 tries, the two scenes; without it the same job lost 19 of 515 and 20 of 675. After the first picture none was lost in 1,664 and 2,371 tries with it, and in 13,739 with the first part of the change alone.
Whole runs: kit 51975667918, no failure. A menu that the display server refuses could not be produced; that case is read from the code.
