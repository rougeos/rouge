---
id: T3070
title: Windows: one with no parent that grows by itself stays on the screen
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-02T03:29Z
---

## Goal

In a Save dialog, a press on Browse makes the window larger. Where the program that asks has no window of its own, the dialog grows to the right and down from its corner, and Cancel and Save are off a screen of 1280 by 800. The M1 Air has that screen.

Seen on image 40 (desktop 90), x86_64, in three tries of three: run 53155720461. The window goes from 420,282 with 440 by 183 to 420,282 with 980 by 600. Save is then at 1338,842. Escape still cancels, and Return saved in the one try made.

The cause, read in the code and not yet proved by a test: `dialog_sized` in `desktop/compositor/src/dialogs.rs` keeps a growing dialog in the usable area (T2309), but returns at once for a window that has no parent, as it reads the last size from `over`.

Not tried yet: a program with a window of its own, where the rule should hold.

## Done when

- [x] A window with no parent that was whole on the screen, and takes a larger size from its app, is whole on the screen after it, in a check that is red before
- [x] One that the person pushed half off stays there, and a resize or a move by hand is not disturbed
- [x] A Save dialog whose program has no window shows Cancel and Save after Browse on a screen of 1280 by 800, on an installed image

## Log

- 2027-01-01T15:23Z started
- 2027-01-01T15:23Z Read by the coordinator: the cause is as written. The rule that keeps a growing dialog whole on the screen leaves out every window with no parent. Given to an agent for desktop 93 (kit/t3070-grown)
- 2027-01-01T15:27Z Rule written on kit/t3070-grown: a window with no parent keeps its top left corner when its app gives it another size, and one that was whole on its screen is moved as far as it takes to stay whole. Cases added to the step dialog_grown. Now running on hosted runners, red before and green after, with each condition broken on purpose.
- 2027-01-01T15:37Z Seen on image 40, x86_64 (runs 53155720461, 53158112838): after Browse a Save dialog with no parent goes from 420,282 440x183 to 980x600 at the same corner, so Cancel and Save are off a 1280x800 screen, 3 of 3. Dragging its title bar brings it back and its left and top edges make it smaller. Open and a folder's choice come up whole.
- 2027-01-01T15:37Z Image 40 (run 53158192194): a caller with a window of its own (a small Wayland test program, handle given by xdg-foreign) gets a dialog that stays whole: 420,281 440x183 before Browse, 150,119 980x600 after, Cancel at 997,679 and Save at 1068,679. So only a dialog without a parent leaves the screen, and dragging its title bar brings it back.
- 2027-01-01T15:54Z Image 40, x86_64 (run 53159832800): pressed straight after Browse, Return does not save in a Save dialog with no parent window (2 of 2); focus is on the file list, not the name field (apps/files/src/saveFields.tsx, shouldAutoFocus={isSimple}). Escape cancels both times. It saved only after the name field was pressed. This corrects any earlier note that Return saves while browsing.
- 2027-01-01T17:09Z checked: A window with no parent that was whole on the screen, and takes a larger size from its app, is whole on the screen after it, in a check that is red before
- 2027-01-01T17:09Z checked: One that the person pushed half off stays there, and a resize or a move by hand is not disturbed
- 2027-01-01T17:09Z Done and checked on kit/t3070-grown at 1edf78543c. Runs gh-53166589912 (x86_64) and gh-53166596434 (arm64), both painters: the step and its neighbours pass (13 steps, 0 failed), clippy passes.
  - Red before: a Save dialog of 440 by 183 at 420,282 stayed at 420,282 when it grew to 980 by 600; with the rule it goes to 300,200.
  - Broken on purpose, each condition turns a check red, except the two that skip a window in another mode (older, not changed).
  - Left: the try on an installed image (third item).
- 2027-01-01T17:09Z For the coordinator: ready to join desktop 93. The item about an installed image is not checked.
- 2027-01-01T17:12Z Read by the coordinator and joined into desktop 93 (fb9d68c21e). Compositor checks green on both processors (gh-53166589912, gh-53166596434), each rule broken on purpose once.
  - Left: desktop 93 on main, and seen once on an image
- 2027-01-01T19:14Z On main with desktop 93 (7ee7867797). It is looked at once on image 43, then closed
- 2027-01-01T23:56Z Image 43, x86_64 VM at 1280x800: right. A Save dialog of a program with no window shows Cancel and Save after Browse, 11 dialogs (gh-53209473148).
- 2027-01-01T23:56Z checked: A Save dialog whose program has no window shows Cancel and Save after Browse on a screen of 1280 by 800, on an installed image
- 2027-01-02T03:29Z On the build of 53219419430, x86_64 VM (gh-53240517370): Cancel and Save stay on the screen after Browse in every one of the Save dialogs tried.
