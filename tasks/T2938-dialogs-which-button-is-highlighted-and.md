---
id: T2938
title: Dialogs: which button is highlighted, and what Return does
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T22:31Z
blocked: waiting for the owner's answer
waiting: the owner
priority: high
---

## Goal

The owner on the Trash dialogs of Files (T2885), 2026-12-31:

"We need to more clearly decide the rules for primary buttons in dialogs. As a general rule I think the highlighted button should be the main action. Isn't that the macOS rule?"

It is. Apple's guide for alerts says that Cancel should not be the default button. An action that the person chose, with Empty Trash as its example, keeps the highlight and Return. Where people should stop and read, it advises no default button at all.

The library does otherwise today: a dialog marked destructive makes Cancel the default, and its comment says wrongly that the Mac's guidelines ask for that. Three dialogs of our apps use it: removing an app or closing it to update, replacing a file, and Force Quit.

## Choice

Which button should a dialog highlight? You asked whether the main action is the Mac's rule: it is, and our library has it wrong for destructive actions, where Cancel is the default today.

The rule I propose:
- You chose the action by name, and the dialog only confirms it (Empty Trash, Remove App, Force Quit): its button is highlighted, Return does it, and it is not red.
- The dialog warns of a loss you did not ask for (saving over another file, closing an app to update it): no button is highlighted, Return does nothing, and the button that loses something is red.
- Cancel is never highlighted. Escape always cancels.

The paste warning in Terminal, which has Cancel as its default, stays as it is unless you want it under this rule too.

1. Yes, this rule, and the paste warning stays as it is
2. Yes, this rule, and the paste warning follows it: no button highlighted
3. Simpler: the main action is always highlighted, also in a warning

Lean: 1

## Done when

- [ ] The owner has settled the rule for which button of a dialog is highlighted
- [ ] Dialog follows it, and its comment and kit/design/components.md say it; checks for Return, Escape and the highlight are red without the change
- [ ] Every dialog of our apps and of the desktop is gone through against it, and Apps is told

## Log

- 2026-12-31T11:18Z asked: Which button should a dialog highlight? You asked whether the main action is the Mac's rule: it is, and our library has it wrong for destructive actions, where Cancel is the default today. The rule I propose: - You chose the action by name, and the dialog only confirms it (Empty Trash, Remove App, Force Quit): its button is highlighted, Return does it, and it is not red. - The dialog warns of a loss you did not ask for (saving over another file, closing an app to update it): no button is highlighted, Return does nothing, and the button that loses something is red. - Cancel is never highlighted. Escape always cancels. The paste warning in Terminal, which has Cancel as its default, stays as it is unless you want it under this rule too. (1: Yes, this rule, and the paste warning stays as it is; 2: Yes, this rule, and the paste warning follows it: no button highlighted; 3: Simpler: the main action is always highlighted, also in a warning)
- 2026-12-31T22:31Z priority: high
