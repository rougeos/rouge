---
id: T3058
title: Dialogs: an open dialog takes the window’s commands
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T18:56Z
parent: T3055
---

## Goal

While a question or a form is open in a window, the window’s own commands still run: a shortcut or a menu item can act behind it. Each app has to turn its commands off by hand; Settings would need it in seven places. Asked for by Apps with Command-F (T3055).

An open dialog takes the window’s commands: only what is handled inside it runs, and the menu shows the rest as off. What is not the window’s goes on: quitting, hiding, and copying, pasting and selecting in the dialog’s own fields.

This is what the commands’ documentation says of a dialog already.

## Done when

- [x] With a dialog open, a window’s shortcut and its menu item do nothing, and work again as it closes, in a check that is red before
- [x] Copy, paste, select all and undo work in a dialog’s field, and Command-Q quits, with a dialog open
- [x] A dialog over a dialog, a dialog with a surface of its own, and a dialog in a window with no commands work as before
- [x] Every app’s dialogs looked at: none relied on a window’s command

## Log

- 2027-01-01T12:38Z started
- 2027-01-01T12:38Z Checks written first (registry rules and a real-keys window), pushed on kit/dialog-commands before the change, to see them red
- 2027-01-01T12:52Z Change on kit/dialog-commands: Dialog is a modal command scope; Quit, Hide, Minimize and Zoom pass it; Close Window is off behind it; a control inside no longer reaches a handler outside. Registry tests and the 18 real-keys checks pass on a hosted arm64 runner; red before. Full kit run started (x86_64 too)
- 2027-01-01T13:36Z An app's own Quit runs behind a dialog by key and menu item, its own Close Window by neither: checked (registry test and real keys). Full kit run 53141102974 on e246960376, x86_64 too: red only in behaviour-7, the known window-order fault of T3057; the added checks passed in a hosted job (run 53145668236)
- 2027-01-01T13:36Z checked: With a dialog open, a window’s shortcut and its menu item do nothing, and work again as it closes, in a check that is red before
- 2027-01-01T13:36Z checked: Copy, paste, select all and undo work in a dialog’s field, and Command-Q quits, with a dialog open
- 2027-01-01T13:36Z checked: A dialog over a dialog, a dialog with a surface of its own, and a dialog in a window with no commands work as before
- 2027-01-01T13:36Z checked: Every app’s dialogs looked at: none relied on a window’s command
- 2027-01-01T13:40Z Read by the coordinator and joined into desktop 92 (613f0049c5). Software's dialogs and one of Files' stand outside the window's commands: Apps moves them in
- 2027-01-01T13:42Z Apps: Files' question for a window that cannot be saved stood outside the window's commands, so Command-W closed the window under it. Moved inside on kit/t3058-files-dialog; the new test failed before. Files' other dialogs were already inside. Types and the Files suite pass on the Mac (959, 104 Linux ones skipped). Linux runs next.
- 2027-01-01T13:42Z Files’ part read by the apps coordinator: kit/t3058-files-dialog, 0050c9c52b. The question of a window that cannot be saved is drawn inside the window’s commands now, so Close Window waits for its answer. A question with no window of its own to stand in keeps its own window, as before. Files’ whole suite runs on both processors (53146622357, 53146633429).
- 2027-01-01T13:47Z Apps: Files' half is ready on kit/t3058-files-dialog at 0050c9c52b, from desktop 92 (613f0049c5). Files' whole suite passes on both processors: 1063 pass, 1 skipped (53146622357, 53146633429). No window check was run for it.
- 2027-01-01T15:07Z On main with desktop 92 (466f14c760). Left: seen once on image 42
- 2027-01-01T17:46Z Image 42, x86_64 hosted (run 53173215669), Settings with Rename open: Control-F, Control-W, Control-N, Alt-Left do nothing, File > Close Window is off, select all, copy and paste work in the field, and Control-F works again after. Right. Files' half is in a further run.
- 2027-01-01T18:10Z Seen on image 42: right in Settings. Files follows
- 2027-01-01T18:30Z Image 42, x86_64 hosted (run 53179442633), Files with 'Couldn't Open' up: Control-N, Control-Shift-N, Control-W, Control-F, Delete, Control-A, Control-Z, Alt-Up and Control-O do nothing, File and Edit are off in the bar, and all is back after it closes. Right, with Settings' half.
- 2027-01-01T18:56Z done

## Result

With a dialog open, the shortcuts and menu items of the window behind it do nothing, and they work again when it closes. Copy and paste go on working in a dialog's own field. Seen by Apps on image 42 in Settings and in Files; a field in a dialog was tried in Settings only. On main with desktop 92.
