---
id: T2968
title: Windows: an app's own dialog opens hidden behind its window, and the app looks frozen (VS Code)
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T16:35Z
parent: T826
---

## Goal

On the test PC (image 35), VS Code's dialogs open behind its main window. Its Open Folder dialog showed only its lower edge. A small question after a changed setting was covered whole.

While such a dialog waits, the main window takes no press and no key and cannot be moved, and a press on its icon in the Dock changes nothing. A person sees a frozen app with no way out but to quit it.

Likely cause, from the compositor's code: `opens_in_front` compares the client's connection. VS Code (Electron) draws its GTK dialogs on a second connection, with the app id `code` instead of `com.visualstudio.code` and no parent named. So it counts as a window that nobody asked for.

## Done when

- [ ] In VS Code from Flathub, Ctrl+K Ctrl+O and the question after a setting that needs a restart both open in front of its window, with the keyboard
- [ ] A press on the app's icon in the Dock brings such a dialog forward too
- [ ] A window of another app still does not come in front unasked

## Log

- 2026-12-31T16:32Z started
- 2026-12-31T16:35Z Rule for the second connection committed on kit/t2968-own-dialog: windows of one program or app (kernel or sandbox, never the window's own app id) count as one for the keyboard. Check step own_dialog added; hosted runs next.
