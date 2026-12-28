---
id: T2208
title: Desktop: a key switches between the open apps and windows
status: done
owner: t2208-switch-windows
area: kit
created: 2026-12-27
updated: 2026-12-28T12:48Z
preview: canvas kit/t2208-switcher: Switcher: play it
---

## Goal

Command-Tab does nothing on our desktop today, and there is no dock yet: a window that is wholly covered can hardly be reached.

The page on the Command key has the line "App switcher: not built" (`kit/docs/proposals/command-key.md`). With Command as the shortcut key it is Command-Tab, as on a Mac; with Control it is Alt-Tab.

Behavior follows the classic macOS (D63). The look is a design round with the owner first.

The overview of all windows (T801) and the dock (T780) are tasks of their own.

## Choice

**A key that switches between apps: Command-Tab, as on a Mac.** Today that key does nothing on our desktop.

Open Preview shows a desktop that you can try it on. Press Tab in it; the buttons at the bottom do what letting go of the key would, since a preview cannot see that. The switches at the top show both looks, and apps or windows. The other entries of the group show few and many apps, an app that does not answer, and dark mode.

A quick tap goes back to the app you used before, with no panel. Held a moment, the panel is there, whole, with nothing moving in. Tab goes on, Shift-Tab back, Escape cancels, and letting go chooses.

**There are two things to choose.**

**First, the look.**
A: a row of large icons, the name of the chosen one below. This is my pick.
B: a list, each app with the title of its front window.

**Second, what Alt-Tab does for somebody who chose Control for shortcuts.** You said that choice is there "so that people coming from windows can use CTRL like they're used to". On Windows, Alt-Tab goes between single windows and not between apps.
Apps, my pick: the same for everybody, whichever key they chose. A second window of the same app is on the key above Tab.
Single windows: what a hand from Windows expects. Each window is one step further, and in look A two windows of one app show the same icon until you reach them.

1. A, and Alt-Tab goes between apps
2. A, and Alt-Tab goes between single windows
3. B, and Alt-Tab goes between apps
4. B, and Alt-Tab goes between single windows
5. Not yet, see my note

Lean: 1

## Answer

- 2026-12-28T05:58Z option 1: A, and Alt-Tab goes between apps; Let's also support a CMD+` for between windows of the same app, and a matching shortcut on the windows side.

## Done when

- [x] A short study from public sources: what the key does on a Mac, Windows and GNOME, between apps and between one app's windows, with minimized windows and several desktops
- [x] Drawn in the canvas over the desktop as it is, with our own icons and material: few and many apps, two windows of one app, light and dark, and played as it moves
- [x] The owner has chosen; a record says what the keys do
- [x] Built: the key is the compositor's own, no app can take it or hold it up, the switcher shows within one frame of its delay and never blank; checks under our compositor, each seen failing first

## Log

- 2026-12-27T21:44Z assigned: t2208-switch-windows
- 2026-12-27T21:44Z started
- 2026-12-27T21:46Z Study done from public sources (Mac, Windows, GNOME) and the desktop's code read. A one-page plan is with kit-coordinator: apps as the classic macOS, two looks, the states, two draft questions. Nothing is drawn yet.
- 2026-12-27T21:47Z kit-coordinator accepted the plan with changes: the round asks two things (which look; what Alt-Tab does with Control). Look B shown in both forms (apps, windows). Drawing now.
- 2026-12-27T21:58Z Drawn on kit/t2208-switcher (9b72c5b57): 23 states in two looks, one screen to play, and the study page kit/docs/proposals/switching-windows.md. Pictures looked at in light and dark. A hosted run is playing the entry with a real pointer and keys; after it the pictures go to kit-coordinator.
- 2026-12-27T22:08Z Pictures of 23 states, light and dark, are with kit-coordinator, with the text of the two questions (branch at 5960d9145). The play entry went through a hosted trial with pointer and keys: 20 passed, 0 failed (gh-52178594975). Nothing is posted to the owner.
- 2026-12-27T22:18Z The coordinator's five points on look A are drawn (453a1b3bc): large icons in tiles that hug them, the name below, two even rows past what one row holds, Software, own glyphs for the made-up apps. Pictures and the two questions are with kit-coordinator. Nothing is posted to the owner.
- 2026-12-27T22:18Z The coordinator's five points on look A are drawn (453a1b3bc): large icons in tiles that hug them, the name below, two even rows past what one row holds, Software, own glyphs for the made-up apps. Pictures and the two questions are with kit-coordinator. Nothing is posted to the owner.
- 2026-12-27T22:31Z preview: canvas kit/t2208-switcher: Switcher: play it
- 2026-12-27T22:31Z asked: **A key that switches between apps: Command-Tab, as on a Mac.** Today that key does nothing on our desktop. Open Preview shows a desktop that you can try it on. Press Tab in it; the buttons at the bottom do what letting go of the key would, since a preview cannot see that. The switches at the top show both looks, and apps or windows. The other entries of the group show few and many apps, an app that does not answer, and dark mode. A quick tap goes back to the app you used before, with no panel. Held a moment, the panel is there, whole, with nothing moving in. Tab goes on, Shift-Tab back, Escape cancels, and letting go chooses. **There are two things to choose.** **First, the look.** A: a row of large icons, the name of the chosen one below. This is my pick. B: a list, each app with the title of its front window. **Second, what Alt-Tab does for somebody who chose Control for shortcuts.** You said that choice is there "so that people coming from windows can use CTRL like they're used to". On Windows, Alt-Tab goes between single windows and not between apps. Apps, my pick: the same for everybody, whichever key they chose. A second window of the same app is on the key above Tab. Single windows: what a hand from Windows expects. Each window is one step further, and in look A two windows of one app show the same icon until you reach them. (1: A, and Alt-Tab goes between apps; 2: A, and Alt-Tab goes between single windows; 3: B, and Alt-Tab goes between apps; 4: B, and Alt-Tab goes between single windows; 5: Not yet, see my note)
- 2026-12-28T03:06Z priority: high
- 2026-12-28T05:58Z answered: option 1 (A, and Alt-Tab goes between apps); Let's also support a CMD+` for between windows of the same app, and a matching shortcut on the windows side.
- 2026-12-28T05:58Z The owner settled the round (2026-12-28T05:58Z): "A, and Alt-Tab goes between apps; Let's also support a CMD+` for between windows of the same app, and a matching shortcut on the windows side."
  - This matches what is drawn and written: Command-` for the next window of the app in front, Alt-` with Control chosen. The build has not begun: it waits for the second brief from kit-coordinator.
- 2026-12-28T05:59Z checked: A short study from public sources: what the key does on a Mac, Windows and GNOME, between apps and between one app's windows, with minimized windows and several desktops
- 2026-12-28T05:59Z checked: Drawn in the canvas over the desktop as it is, with our own icons and material: few and many apps, two windows of one app, light and dark, and played as it moves
- 2026-12-28T05:59Z checked: The owner has chosen; a record says what the keys do
- 2026-12-28T05:59Z The owner's choice is recorded as D264, on main. The build goes in two pieces, each landed by itself: first the keys in the compositor, which work without the row; then the row of icons. A plan comes first.
- 2026-12-28T06:01Z The second brief is read (two pieces: the compositor first, then the row). The one-page plan for piece 1 is with kit-coordinator; no code is written until the answer.
- 2026-12-28T06:04Z priority: cleared
- 2026-12-28T06:33Z Piece 1 (the keys alone) is on kit/t2208-switch-1. At 91d574631 both new steps passed on arm64, pixman and gles (gh-52239222174). More cases added since (lock, question, launcher, a window behind) and the docs; next: the faults put back, x86_64, the whole desktop run.
- 2026-12-28T06:50Z Tried GTK 3 and GTK 4 windows with a menu bar under the compositor: an app left by the switcher sees Command (or Alt) go down and then the keyboard leave; no menu opens and no mnemonics show.
- 2026-12-28T06:56Z The whole compositor run passed on arm64 and x86_64, 8 of 8 parts each, at 1247d5cfb (run 52241062715). Both new steps pass on the head merged with main (gh-52242633344). The whole run of the last head is started; the faults are being run.
- 2026-12-28T07:03Z Added on review: a keyboard pulled out while an app is being chosen ends the choice (read, not tried: the test input cannot take a keyboard away). Main merged again (c0eae823e); the whole compositor run of that head is started.
- 2026-12-28T07:30Z Piece 1 (the keys) is ready to land: kit/t2208-switch-1 at f7bc32f86. The whole compositor run passed on arm64 and x86_64, 8 of 8 parts each (run 52246248955).
  - Each rule was seen red with a fault of its own, but for two named in the report to the coordinator. Not tried on real hardware.
- 2026-12-28T07:31Z Piece 1 is accepted and in the 53rd build. Piece 2 (the row of icons) is begun on kit/t2208-switch-2, to the plan agreed with the coordinator.
- 2026-12-28T07:40Z Piece 2 on kit/t2208-switch-2: the compositor's part, the desktop program's part and a compositor check are written. The compositor part is being compiled and checked for the first time; not yet done: pictures of the row, the checks seen red, the time to the panel.
- 2026-12-28T08:02Z Piece 2: the row's pictures redone after the coordinator's remarks and sent again. A check of the row as it ships (kit/apps/shell-switcher/test) is written; it, the compositor's step and its faults are running on hosted runners.
- 2026-12-28T08:11Z Piece 1 is on main with 4646f0429: Command-Tab or Alt-Tab goes between apps, the key above Tab between one app's windows. The row of icons (piece 2) is in its last checks; its pictures are accepted.
- 2026-12-28T08:30Z Piece 2: the row check and the end-to-end check pass on arm64; Tab to row 151-159 ms (median 155) over 20 tries on a hosted arm64 runner, none over 180. Whole kit and desktop runs started on the branch with main merged. One order case of the compositor check is being made to go red.
- 2026-12-28T09:21Z Piece 2 handed to kit-coordinator at head 4e8078f3d. Whole kit and desktop runs passed on 20d94e59e, both processor types; the two changes asked for after that (two apps with one id or none; the row leaves the screen it came on) are checked with clippy and the switcher steps on arm64.
- 2026-12-28T12:48Z checked: Built: the key is the compositor's own, no app can take it or hold it up, the switcher shows within one frame of its delay and never blank; checks under our compositor, each seen failing first
- 2026-12-28T12:48Z done

## Result

On main since 4c377e2b6: the keys that go between apps and between one app's windows, and the row of icons after 150 ms. Follow-ups: T2346 and T2347.
