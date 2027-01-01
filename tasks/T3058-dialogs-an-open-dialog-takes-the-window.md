---
id: T3058
title: Dialogs: an open dialog takes the window’s commands
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T12:52Z
parent: T3055
---

## Goal

While a question or a form is open in a window, the window’s own commands still run: a shortcut or a menu item can act behind it. Each app has to turn its commands off by hand; Settings would need it in seven places. Asked for by Apps with Command-F (T3055).

An open dialog takes the window’s commands: only what is handled inside it runs, and the menu shows the rest as off. What is not the window’s goes on: quitting, hiding, and copying, pasting and selecting in the dialog’s own fields.

This is what the commands’ documentation says of a dialog already.

## Done when

- [ ] With a dialog open, a window’s shortcut and its menu item do nothing, and work again as it closes, in a check that is red before
- [ ] Copy, paste, select all and undo work in a dialog’s field, and Command-Q quits, with a dialog open
- [ ] A dialog over a dialog, a dialog with a surface of its own, and a dialog in a window with no commands work as before
- [ ] Every app’s dialogs looked at: none relied on a window’s command

## Log

- 2027-01-01T12:38Z started
- 2027-01-01T12:38Z Checks written first (registry rules and a real-keys window), pushed on kit/dialog-commands before the change, to see them red
- 2027-01-01T12:52Z Change on kit/dialog-commands: Dialog is a modal command scope; Quit, Hide, Minimize and Zoom pass it; Close Window is off behind it; a control inside no longer reaches a handler outside. Registry tests and the 18 real-keys checks pass on a hosted arm64 runner; red before. Full kit run started (x86_64 too)
