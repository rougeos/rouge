---
id: T2208
title: Desktop: a key switches between the open apps and windows
status: in-progress
owner: t2208-switch-windows
area: kit
created: 2026-12-27
updated: 2026-12-28T03:06Z
blocked: waiting for the owner's answer
waiting: the owner
preview: canvas kit/t2208-switcher: Switcher: play it
priority: high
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

## Done when

- [ ] A short study from public sources: what the key does on a Mac, Windows and GNOME, between apps and between one app's windows, with minimized windows and several desktops
- [ ] Drawn in the canvas over the desktop as it is, with our own icons and material: few and many apps, two windows of one app, light and dark, and played as it moves
- [ ] The owner has chosen; a record says what the keys do
- [ ] Built: the key is the compositor's own, no app can take it or hold it up, the switcher shows within one frame of its delay and never blank; checks under our compositor, each seen failing first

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
