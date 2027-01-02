---
id: T2938
title: Dialogs: which button is highlighted, and what Return does
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2027-01-01T23:23Z
preview: canvas kit/dialog-main-button: Dialog: what the main button loses
priority: high
---

## Goal

The owner on the Trash dialogs of Files (T2885), 2026-12-31:

"We need to more clearly decide the rules for primary buttons in dialogs. As a general rule I think the highlighted button should be the main action. Isn't that the macOS rule?"

It is. Apple's guide for alerts says that Cancel should not be the default button. An action that the person chose, with Empty Trash as its example, keeps the highlight and Return. Where people should stop and read, it advises no default button at all.

The library does otherwise today: a dialog marked destructive makes Cancel the default, and its comment says wrongly that the Mac's guidelines ask for that. Three dialogs of our apps use it: removing an app or closing it to update, replacing a file, and Force Quit.

## Choice

No dialog will have Cancel as its highlighted button any more. You said so today, and it is being changed everywhere, also in Terminal's paste warning.

One thing is left: what a warning looks like.

Most dialogs only confirm what you chose by name, such as Empty Trash or Force Quit. There the main button is highlighted and Return presses it. That is the Mac's rule, and both choices below have it. It also settles the dialogs of the Trash (T2885).

A few dialogs warn you of a loss that you did not ask for: saving over another file, closing an app to update it, pasting several lines into Terminal. Should the risky button be highlighted there too?

1. No: in a warning no button is highlighted, Return does nothing, and the button that loses something is red
2. Yes: the main button is always highlighted, also in a warning, and Return presses it

Lean: 1

## Answer

- 2027-01-01T21:50Z option 1: No: in a warning no button is highlighted, Return does nothing, and the button that loses something is red

## Thread

- 2027-01-01T21:54Z agent, state: Seen: as it is built, and the comparison goes
- 2027-01-01T22:09Z agent, state: Settled and built: it comes with desktop 95

## Done when

- [x] The owner has settled the rule for which button of a dialog is highlighted
- [x] Dialog follows it, and its comment and kit/design/components.md say it; checks for Return, Escape and the highlight are red without the change
- [x] Every dialog of our apps and of the desktop is gone through against it, and Apps is told

## Log

- 2026-12-31T11:18Z asked: Which button should a dialog highlight? You asked whether the main action is the Mac's rule: it is, and our library has it wrong for destructive actions, where Cancel is the default today. The rule I propose: - You chose the action by name, and the dialog only confirms it (Empty Trash, Remove App, Force Quit): its button is highlighted, Return does it, and it is not red. - The dialog warns of a loss you did not ask for (saving over another file, closing an app to update it): no button is highlighted, Return does nothing, and the button that loses something is red. - Cancel is never highlighted. Escape always cancels. The paste warning in Terminal, which has Cancel as its default, stays as it is unless you want it under this rule too. (1: Yes, this rule, and the paste warning stays as it is; 2: Yes, this rule, and the paste warning follows it: no button highlighted; 3: Simpler: the main action is always highlighted, also in a warning)
- 2026-12-31T22:31Z priority: high
- 2027-01-01T19:18Z The owner, 2027-01-01, through the lead (T3097): 'Also, I see we still have dialogs where the primary action is "Cancel", I don't think that's a good pattern and we should review all of them.'
  - So Cancel is highlighted in no dialog, the paste warning in Terminal included. The first choice of the question from before is gone with that; what is left is asked anew, shorter. The work is T3097
- 2027-01-01T19:19Z reworded: No dialog will have Cancel as its highlighted button any more. You said so today, and it is being changed everywhere, also in Terminal's paste warning. One thing is left: what a warning looks like. Most dialogs only confirm what you chose by name, such as Empty Trash or Force Quit. There the main button is highlighted and Return presses it. That is the Mac's rule, and both choices below have it. It also settles the dialogs of the Trash (T2885). A few dialogs warn you of a loss that you did not ask for: saving over another file, closing an app to update it, pasting several lines into Terminal. Should the risky button be highlighted there too? (1: No: in a warning no button is highlighted, Return does nothing, and the button that loses something is red; 2: Yes: the main button is always highlighted, also in a warning, and Return presses it)
- 2027-01-01T19:41Z preview: canvas kit/dialog-main-button: Dialog: what the main button loses
- 2027-01-01T19:41Z Open Preview now shows both answers side by side: in the middle a warning as it is built (choice 1), on the right choice 2. On the left a dialog that confirms what was chosen by name, the same in both
- 2027-01-01T21:34Z Open Preview works again: it refused the owner's press on branches with the window rule of T2924, since the Tasks app has been open from before that rule. Repaired on main (85199e2de9)
- 2027-01-01T21:50Z answered: option 1 (No: in a warning no button is highlighted, Return does nothing, and the button that loses something is red)
- 2027-01-01T21:58Z Built as the owner chose, in kit/joint-95: a warning highlights no button, Return does nothing, the losing button is red. That is how desktop 94 has it already; the comparison picture and the open question are gone
- 2027-01-01T23:23Z checked: The owner has settled the rule for which button of a dialog is highlighted
- 2027-01-01T23:23Z checked: Dialog follows it, and its comment and kit/design/components.md say it; checks for Return, Escape and the highlight are red without the change
- 2027-01-01T23:23Z checked: Every dialog of our apps and of the desktop is gone through against it, and Apps is told
- 2027-01-01T23:23Z done

## Result

On main with desktop 95 (238692235e); its whole run was green on both processors (53209731947). The owner chose: in a warning no button is highlighted, Return does nothing, and the button that loses something is red. Every dialog was gone through with T3097, and the rule is in kit/design/components.md
