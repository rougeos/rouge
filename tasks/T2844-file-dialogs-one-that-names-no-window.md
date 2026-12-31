---
id: T2844
title: File dialogs: one that names no window comes in front when its app is in front
status: in-progress
owner: dialog-in-front
area: kit
created: 2026-12-31
updated: 2026-12-31T02:15Z
parent: T659
---

## Goal

A file dialog comes to the front when the app that asked for it is in front, also when that app does not say which of its windows it is for.

Today such a dialog opens behind the window in front, without the keyboard. The dialog is the Files app's window, so the desktop sees a window of another app that nobody pressed for.

A dialog that an app in the background asks for still opens behind and asks for attention: nothing takes the keyboard from the person.

## Done when

- [ ] A dialog for a request with no parent window opens in front, with the keyboard, when the asking app has the keyboard
- [ ] Asked for by an app that is not in front, or by a program with no window, it opens behind and asks for attention, as today
- [ ] No program can use this to bring a window of its own forward
- [ ] Going to the asking app (its window, or its icon in the dock) brings its waiting dialog
- [ ] Checks for each of these in the compositor's and the portal's parts
- [ ] Landed on main; Apps and OS told

## Log

- 2026-12-31T02:05Z Read in the code only so far, not seen running: an app in front that names no window for its dialog.
  - the first step is a check that shows where such a dialog lands today; the change is built only if it shows the fault
- 2026-12-31T02:15Z Seen on the compositor as it is (hosted run gh-52884046748, pixman): the asking app (Flatpak sandbox) has the keyboard, another program shows a modal dialog with no parent. The dialog lands directly under the asker's window, without the keyboard, marked, and the feed's attention names the dialog's app.
  - The same with a press in the asker a moment before, with the dialog's program started after that press, and with no recent press.
  - The dock reads no attention: of the shell's pieces only the app switcher (a dot) shows it, and the development strip.
- 2026-12-31T02:15Z Seen running (gh-52884046748): an app in front asks for a dialog and names no window, and the dialog opens directly under it, also a moment after a press in it. So the change is needed.
  - the design is agreed: the desktop finds the asking app's own window and gives it as the dialog's; every rule for dialogs that name their window then holds
  - an app that is not in front: its dialog opens over its own window, behind, and comes when the person goes to that app
  - the dock shows no mark for a window that asks for attention; that is a task of its own
